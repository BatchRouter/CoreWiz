"""Generate and verify metadata for the public Wiz GitHub Pages projects."""

import argparse
import json
import re
from collections import defaultdict
from html import escape, unescape
from html.parser import HTMLParser
from pathlib import Path, PurePosixPath
from stat import S_IMODE
from tempfile import NamedTemporaryFile
from urllib.parse import urldefrag, urljoin
from urllib.request import urlopen
from xml.etree import ElementTree


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "presentation" / "discovery.json"
IMAGE = "assets/social-card.png"
IMAGE_SIZE = (1200, 630)
SITEMAP = "sitemap.xml"
SITEMAP_NS = "http://www.sitemaps.org/schemas/sitemap/0.9"
HEAD = re.compile(r"<head\b[^>]*>(.*?)</head\s*>", re.IGNORECASE | re.DOTALL)
MARKER = re.compile(r"(?m)^[ \t]*<!-- /?wiz:seo -->[ \t]*\r?\n")
NON_INDEXABLE = re.compile(r"\b(noindex|none)\b", re.IGNORECASE)
PUBLISHER = {"@type": "Organization", "name": "BatchRouter", "url": "https://batchrouter.com/"}


def canonical(base, filename):
    route = filename.removesuffix("index.html") if filename.split("/")[-1] == "index.html" else filename
    return urljoin(base, route)


def metadata(name, site, base, filename):
    page = site["pages"][filename]
    url = canonical(base, filename)
    image = urljoin(base, IMAGE)
    title, description = page["title"], page["description"]
    kind = page["type"]
    schema = {
        "@context": "https://schema.org",
        "@type": kind,
        "url": url,
        "description": description,
        "publisher": PUBLISHER,
    }
    if kind == "SoftwareApplication":
        schema.update(
            name=name,
            image=image,
            applicationCategory="UtilitiesApplication",
            operatingSystem=["Windows", "macOS", "Linux"],
            offers={"@type": "Offer", "price": 0},
        )
        if "softwareVersion" in page:
            schema["softwareVersion"] = page["softwareVersion"]
    elif kind == "TechArticle":
        schema["headline"] = title.split(" | ")[0]
        schema["mainEntityOfPage"] = url
    else:
        schema["name"] = name if kind == "WebSite" else title

    return {
        "title": title,
        "description": description,
        "canonical": url,
        "robots": "max-image-preview:large",
        "og:type": "article" if kind == "TechArticle" else "website",
        "og:site_name": name,
        "og:title": title,
        "og:description": description,
        "og:url": url,
        "og:image": image,
        "og:image:type": "image/png",
        "og:image:width": str(IMAGE_SIZE[0]),
        "og:image:height": str(IMAGE_SIZE[1]),
        "og:image:alt": site["imageAlt"],
        "twitter:card": "summary_large_image",
        "twitter:title": title,
        "twitter:description": description,
        "twitter:image": image,
        "twitter:image:alt": site["imageAlt"],
        "jsonld": schema,
    }


class Head(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.source = source
        self.line_offsets = [0, *(match.end() for match in re.finditer("\n", source))]
        self.elements = []
        self.index_restrictions = []
        self.open_element = None
        self.feed(source)
        self.close()

    def source_offset(self):
        line, column = self.getpos()
        return self.line_offsets[line - 1] + column

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        key = (attrs.get("property") or attrs.get("name") or "").lower()
        start = self.source_offset()
        end = start + len(self.get_starttag_text())
        if tag == "link" and "canonical" in (attrs.get("rel") or "").lower().split():
            self.elements.append(("canonical", attrs.get("href"), start, end))
        elif tag == "meta" and (key in {"description", "robots"} or key.startswith(("og:", "twitter:"))):
            self.elements.append((key, attrs.get("content"), start, end))
        elif tag == "meta" and key in {"googlebot", "bingbot"} and NON_INDEXABLE.search(attrs.get("content") or ""):
            self.index_restrictions.append(key)
        elif tag == "title" or (tag == "script" and (attrs.get("type") or "").lower() == "application/ld+json"):
            self.open_element = (tag, start, end)

    def handle_endtag(self, tag):
        if self.open_element is None or self.open_element[0] != tag:
            return
        _, start, text_start = self.open_element
        text_end = self.source_offset()
        end = self.source.index(">", text_end) + 1
        key = "jsonld" if tag == "script" else "title"
        self.elements.append((key, self.source[text_start:text_end], start, end))
        self.open_element = None


class Body(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.links = []
        self.parts = []
        self.skipped = []
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attrs):
        if tag in {"script", "style", "template"}:
            self.skipped.append(tag)
        if tag == "a" and not self.skipped:
            attrs = dict(attrs)
            if attrs.get("href") and "nofollow" not in (attrs.get("rel") or "").lower().split():
                self.links.append(attrs["href"])

    def handle_endtag(self, tag):
        if self.skipped and tag == self.skipped[-1]:
            self.skipped.pop()

    def handle_data(self, data):
        if not self.skipped and data.strip():
            self.parts.append(data.strip())


def seo_block(values, indent, newline):
    lines = ["<!-- wiz:seo -->"]
    for key, value in values.items():
        if key == "title":
            lines.append(f"<title>{escape(value, quote=False)}</title>")
        elif key == "canonical":
            lines.append(f'<link rel="canonical" href="{escape(value)}">')
        elif key == "jsonld":
            data = json.dumps(value, ensure_ascii=False, indent=2).replace("<", "\\u003c")
            lines.extend(['<script type="application/ld+json">', *data.splitlines(), "</script>"])
        else:
            attribute = "property" if key.startswith("og:") else "name"
            lines.append(f'<meta {attribute}="{key}" content="{escape(value)}">')
    lines.append("<!-- /wiz:seo -->")
    return newline.join(indent + line for line in lines) + newline


def strip_head_metadata(source):
    source = MARKER.sub("", source)
    for _, _, start, end in reversed(Head(source).elements):
        line_start = source.rfind("\n", 0, start) + 1
        newline = source.find("\n", end)
        if newline >= 0 and not source[line_start:start].strip() and not source[end:newline].strip():
            start, end = line_start, newline + 1
        source = source[:start] + source[end:]
    return source


def update_html(source, values):
    head = HEAD.search(source)
    if not head:
        raise ValueError("missing explicit HTML head")
    newline = "\r\n" if "\r\n" in head[1] else "\n"
    content = strip_head_metadata(head[1])
    closing_indent = re.search(r"(?m)^[ \t]*\Z", content)
    indent = closing_indent[0] if closing_indent else ""
    content = content[:closing_indent.start()] if closing_indent else content + newline
    return source[:head.start(1)] + content + seo_block(values, indent + "  ", newline) + indent + source[head.end(1):]


def atomic_write(path, before, after):
    if before == after:
        return
    with NamedTemporaryFile(dir=path.parent, delete=False) as file:
        file.write(after)
        temporary = Path(file.name)
    try:
        temporary.chmod(S_IMODE(path.stat().st_mode) if before is not None else 0o644)
        if (path.read_bytes() if path.exists() else None) != before:
            raise ValueError(f"{path} changed while preparing metadata. Retry after concurrent edits finish.")
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


def sitemap(urls):
    entries = [f"  <url><loc>{escape(url)}</loc></url>" for url in urls]
    return "\n".join(['<?xml version="1.0" encoding="UTF-8"?>', f'<urlset xmlns="{SITEMAP_NS}">', *entries, "</urlset>", ""])


def legacy_robots(base):
    return "# Crawlers use /robots.txt at the hostname root.\n" f"Sitemap: {urljoin(base, SITEMAP)}\n"


def public_file(url, types):
    with urlopen(url, timeout=20) as response:
        if response.status != 200 or response.url != url:
            raise ValueError(f"expected HTTP 200 without redirects, got {response.status} at {response.url}")
        content_type = response.headers.get_content_type()
        if content_type not in types:
            raise ValueError(f"expected {', '.join(types)}, got {content_type}")
        robots = ",".join(response.headers.get_all("X-Robots-Tag", []))
        if NON_INDEXABLE.search(robots):
            raise ValueError(f"X-Robots-Tag prevents indexing ({robots})")
        return response.read()


def check_page(source, values, evidence, sitemap_url, *, generated=False):
    head = HEAD.search(source)
    if not head:
        return ["missing explicit HTML head"], set()
    metadata_head = Head(head[1])
    found = defaultdict(list)
    for key, value, _, _ in metadata_head.elements:
        if key == "jsonld":
            try:
                value = json.loads(value)
            except json.JSONDecodeError:
                value = None
        elif key == "title":
            value = unescape(value)
        found[key].append(value)
    if generated:
        # A product generator can provide richer structured data and its own
        # markup. Verify the canonical metadata without rewriting that output.
        required = {
            "title", "description", "canonical", "og:type", "og:site_name",
            "og:title", "og:description", "og:url", "og:image",
            "og:image:width", "og:image:height", "og:image:alt", "twitter:card",
        }
        errors = [f"expected exactly one correct {key}" for key in sorted(required) if found[key] != [values[key]]]
        schema_values = found["jsonld"]
        schema = schema_values[0] if len(schema_values) == 1 else None
        if not isinstance(schema, dict) or any(
            schema.get(key) != values["jsonld"][key]
            for key in ("@context", "@type", "url", "description")
        ):
            errors.append("expected structured data for this canonical page")
        if any(NON_INDEXABLE.search(value or "") for value in found["robots"]):
            errors.append("robots meta tag prevents indexing")
    else:
        errors = [f"expected exactly one correct {key}" for key, value in values.items() if found[key] != [value]]
        errors.extend(f"unexpected metadata field: {key}" for key in found.keys() - values.keys())
        markers = [line.strip() for line in MARKER.findall(head[1])]
        if markers != ["<!-- wiz:seo -->", "<!-- /wiz:seo -->"]:
            errors.append("expected one managed metadata block in the head")
    errors.extend(f"{key} meta tag prevents indexing" for key in metadata_head.index_restrictions)
    body = Body(source[head.end():])
    body_text = " ".join(" ".join(body.parts).casefold().split())
    for phrase in evidence:
        if phrase.casefold() not in body_text:
            errors.append(f"missing supporting page text: {phrase!r}")
    links = {urldefrag(urljoin(values["canonical"], href)).url for href in body.links}
    if sitemap_url not in links:
        errors.append("missing a crawlable link to the project sitemap")
    return errors, links


def check_sitemap(data, urls):
    ns = f"{{{SITEMAP_NS}}}"
    root = ElementTree.fromstring(data)
    actual = [node.text or "" for node in root.findall(f"{ns}url/{ns}loc")]
    if root.tag != f"{ns}urlset" or sorted(actual) != sorted(urls):
        raise ValueError("sitemap must list each canonical public page exactly once")


def check_image(data):
    header = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR"
    dimensions = (int.from_bytes(data[16:20], "big"), int.from_bytes(data[20:24], "big"))
    if not data.startswith(header) or dimensions != IMAGE_SIZE or b"IEND" not in data[-12:]:
        raise ValueError(f"expected a {IMAGE_SIZE[0]}×{IMAGE_SIZE[1]} PNG")


def unreachable_pages(base, graph):
    frontier, seen = [base], set()
    while frontier:
        url = frontier.pop()
        if url not in seen:
            seen.add(url)
            frontier.extend(graph.get(url, set()) & graph.keys())
    return sorted(graph.keys() - seen)


def project_discovery(name, site, base, directory, *, write=False, published=False, staged=False):
    errors, graph = [], {}
    generated_site = site.get("generated", False)
    write = write and not generated_site

    def read(filename, url, types):
        return public_file(url, types) if published else (directory / filename).read_bytes()

    pages = site["pages"]
    urls = [canonical(base, filename) for filename in pages]
    sitemap_url = urljoin(base, SITEMAP)
    for filename, page in pages.items():
        values = metadata(name, site, base, filename)
        url = values["canonical"]
        label = url if published else str(directory / filename)
        try:
            original = read(filename, url, ("text/html",))
            source = original.decode("utf-8")
            if write:
                source = update_html(source, values)
                atomic_write(directory / filename, original, source.encode("utf-8"))
            evidence = page["body"]
            if staged or published:
                evidence = [*evidence, *page.get("renderedBody", [])]
            messages, graph[url] = check_page(source, values, evidence, sitemap_url, generated=generated_site)
            errors.extend(f"{label}: {message}" for message in messages)
        except (OSError, ValueError) as error:
            errors.append(f"{label}: {error}")

    generated = {SITEMAP: sitemap(urls)}
    if site.get("legacyRobots"):
        generated["robots.txt"] = legacy_robots(base)
    for filename, content in generated.items():
        path = directory / filename
        url = urljoin(base, filename)
        try:
            if write:
                atomic_write(path, path.read_bytes() if path.exists() else None, content.encode("utf-8"))
            if filename == SITEMAP:
                check_sitemap(read(filename, url, ("application/xml", "text/xml")), urls)
            elif read(filename, url, ("text/plain",)).decode("utf-8").splitlines() != content.splitlines():
                raise ValueError("expected compatibility sitemap reference without crawler directives")
        except (OSError, ValueError, ElementTree.ParseError) as error:
            errors.append(f"{name}/{filename}: {error}")

    try:
        check_image(read(IMAGE, urljoin(base, IMAGE), ("image/png",)))
    except (OSError, ValueError) as error:
        errors.append(f"{name}/{IMAGE}: {error}")

    for url in unreachable_pages(base, graph):
        errors.append(f"{url}: unreachable from its project homepage through canonical links")
    if not published:
        unlisted = {path.relative_to(directory).as_posix() for path in directory.rglob("*.html")} - pages.keys() - {"404.html"}
        errors.extend(f"{directory / filename}: HTML route missing from discovery.json" for filename in sorted(unlisted))
    return errors


def check_manifest(projects):
    fields = {"title": set(), "description": set()}
    for name, site in projects.items():
        if "index.html" not in site["pages"]:
            raise ValueError(f"{name}: sitemap requires a project homepage")
        for filename, page in site["pages"].items():
            path = PurePosixPath(filename)
            if path.is_absolute() or ".." in path.parts or path.suffix != ".html":
                raise ValueError(f"{name}: invalid page filename {filename!r}")
            for key, seen in fields.items():
                value = page[key].strip().casefold()
                if not value or value in seen:
                    raise ValueError(f"{name}/{filename}: empty or duplicate {key}")
                seen.add(value)


def main():
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    projects = manifest["projects"]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", action="append", choices=projects, help="limit to the selected project(s)")
    default_workspace = ROOT / "projects" if (ROOT / "projects").is_dir() else ROOT.parent
    parser.add_argument("--workspace", type=Path, default=default_workspace, help="directory containing the product checkouts")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="verify the source offline (the default)")
    mode.add_argument("--write", action="store_true", help="update managed heads, sitemaps and existing robots references")
    mode.add_argument("--artifact", type=Path, help="verify the staged Pages directory for exactly one --project")
    mode.add_argument("--published", action="store_true", help="verify the live production URLs over HTTPS")
    args = parser.parse_args()
    if args.artifact and len(args.project or []) != 1:
        parser.error("--artifact requires exactly one --project")
    check_manifest(projects)

    errors, count = [], 0
    selected = args.project or list(projects)
    for name in selected:
        site = projects[name]
        checkout = ROOT if name == "CoreWiz" else args.workspace / name
        directory = args.artifact or checkout / site.get("source", "site")
        base = urljoin(manifest["origin"], f"{name}/")
        errors.extend(project_discovery(name, site, base, directory, write=args.write, published=args.published, staged=args.artifact is not None))
        count += len(site["pages"])
    if errors:
        raise SystemExit("\n".join(errors))
    print(f"Verified discovery metadata, sitemaps, and social images for {count} pages across {len(selected)} projects.")


if __name__ == "__main__":
    main()
