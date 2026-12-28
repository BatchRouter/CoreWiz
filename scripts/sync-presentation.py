#!/usr/bin/env python3
"""Refresh or check the static shared Wiz navigation across public checkouts."""

import argparse
from dataclasses import dataclass
from html import escape
from html.parser import HTMLParser
from pathlib import Path
import re
from string import Template


CORE = Path(__file__).resolve().parents[1]
PRESENTATION = CORE / "presentation"
PAGES = "https://batchrouter.github.io"
GITHUB = "https://github.com/BatchRouter"
SUITE = f"{PAGES}/StartWiz/#downloads"
MEASUREMENT_ID = "G-6HKJ3SD5HG"
ANALYTICS_ASSETS = {
    "wiz-analytics.css": "analytics/wiz-analytics.css",
    "wiz-analytics.js": "analytics/wiz-analytics.js",
}
ASSETS = {
    "wiz-shell.css": "wiz-shell.css",
    "wiz-inter.woff2": "fonts/wiz-inter.woff2",
    "Inter-LICENSE.txt": "fonts/Inter-LICENSE.txt",
    **ANALYTICS_ASSETS,
}
TEXT_ASSETS = {"wiz-shell.css", "Inter-LICENSE.txt", *ANALYTICS_ASSETS}


@dataclass(frozen=True)
class Project:
    name: str
    mark: str
    docs: str
    action: str
    target: str
    site: str = "site"
    articles: tuple[str, ...] = ()
    license: str = "LICENSE"
    shared_navigation: bool = True


PROJECTS = {
    project.name: project
    for project in (
        Project("StartWiz", "startwiz.svg", "#verify", "Downloads", "downloads", site="src"),
        Project("SpaceWiz", "spacewiz.svg", f"{GITHUB}/SpaceWiz#readme", "Download", "download"),
        Project("SearchWiz", "searchwiz.svg", f"{GITHUB}/SearchWiz#readme", "Install", "install"),
        Project(
            "CopyWiz", "copywiz.svg", "research.html", "Install", "download",
            articles=("research.html",), license="LICENSE-APACHE",
        ),
        Project(
            "ZipWiz", "zipwiz.svg", "#features", "Download", "download",
            articles=(
                "research/index.html",
                "research/release/index.html",
                "research/lab/combinations/benchmarks.html",
                "research/lab/combinations/combinations.html",
                "research/lab/combinations/scores.html",
                "research/lab/combinations/software.html",
                "research/lab/combinations/top5.html",
            ),
        ),
        Project("McpWiz", "mcpwiz.svg", f"{GITHUB}/McpWiz/blob/main/docs/clients.md", "Install", "install"),
        Project(
            "CoreWiz", "corewiz.svg", f"{GITHUB}/CoreWiz/blob/main/AI/instructions/README.md",
            "Set up", "setup",
        ),
        Project("DiskWiz", "diskwiz.svg", f"{PAGES}/DocWiz/diskwiz/", "Install", "install", site="docs"),
        Project("ApiWiz", "apiwiz.svg", f"{PAGES}/DocWiz/apiwiz/", "Install", "install", site="docs"),
        Project("GrepWiz", "grepwiz.svg", f"{PAGES}/DocWiz/grepwiz/", "Install", "install", site="docs"),
        Project("HashWiz", "hashwiz.svg", f"{PAGES}/DocWiz/hashwiz/", "Install", "install", site="docs"),
        Project("WatchWiz", "watchwiz.svg", f"{PAGES}/DocWiz/watchwiz/", "Install", "install", site="docs"),
        Project("BenchWiz", "benchwiz.svg", f"{PAGES}/DocWiz/benchwiz/", "Install", "install", site="docs"),
        Project("TaskWiz", "taskwiz.svg", f"{PAGES}/DocWiz/taskwiz/", "Install", "install", site="docs"),
        Project("DocWiz", "docwiz.svg", "#tools", "Guides", "tools", shared_navigation=False),
    )
}


class Landmarks(HTMLParser):
    def __init__(self, source):
        super().__init__()
        self.ids = []
        self.main = []
        self.feed(source)
        self.close()

    def handle_starttag(self, tag, attributes):
        attrs = dict(attributes)
        if identifier := attrs.get("id"):
            self.ids.append(identifier)
        if tag == "main":
            self.main.append(attrs)


def markers(name):
    return f"<!-- wiz:{name} -->", f"<!-- /wiz:{name} -->"


def fill_block(source, name, content):
    start, end = markers(name)
    if source.count(start) != 1 or source.count(end) != 1:
        raise ValueError(f"expected exactly one {name} marker pair")
    pattern = rf"^([ \t]*){re.escape(start)}[ \t]*(\r?\n).*?^\1{re.escape(end)}[ \t]*(?=\r?$)"
    match = re.search(pattern, source, flags=re.MULTILINE | re.DOTALL)
    if match is None:
        raise ValueError(f"put the {name} markers on separate lines with matching indentation")
    indent, newline = match.groups()
    block = newline.join(indent + line for line in (start, *content.splitlines(), end))
    return source[:match.start()] + block + source[match.end():]


def asset_link(source, prefix, newline):
    start, end = markers("assets")
    if start not in source and end not in source:
        head_end = re.search(r"^([ \t]*)</head>", source, flags=re.MULTILINE | re.IGNORECASE)
        if head_end is None:
            raise ValueError("expected </head> at the start of a line")
        indent = head_end[1] + "  "
        empty_block = f"{indent}{start}{newline}{indent}{end}{newline}"
        source = source[:head_end.start()] + empty_block + source[head_end.start():]
    return fill_block(source, "assets", "\n".join((
        f'<link rel="stylesheet" href="{prefix}assets/wiz-shell.css">',
        f'<link rel="stylesheet" href="{prefix}assets/wiz-analytics.css">',
        f'<script defer src="{prefix}assets/wiz-analytics.js" data-measurement-id="{MEASUREMENT_ID}"></script>',
    )))


# These sites use the shared shell and keep discovery metadata in the product repo.
PREVIEWS = {
    name: Project(name, name.lower() + ".svg", f"{GITHUB}/{name}#readme", "Quick start", "quick-start", site="docs")
    for name in ("ShellWiz", "FileWiz", "KeyWiz")
}
PREVIEWS["ExeWiz"] = Project("ExeWiz", "exewiz.svg", f"{PAGES}/DocWiz/exewiz/", "Download", "download")
PREVIEWS["StoreWiz"] = Project("StoreWiz", "storewiz.svg", f"{GITHUB}/StoreWiz#readme", "Install", "install")
PREVIEWS["SortWiz"] = Project("SortWiz", "sortwiz.svg", f"{GITHUB}/SortWiz#readme", "Install", "install")
PREVIEWS["BootWiz"] = Project("BootWiz", "bootwiz.svg", f"{GITHUB}/BootWiz#readme", "Install", "install")
PREVIEWS["TermWiz"] = Project("TermWiz", "termwiz.svg", f"{PAGES}/DocWiz/termwiz/", "Install", "download")
PREVIEWS["NoteWiz"] = Project("NoteWiz", "notewiz.svg", f"{PAGES}/DocWiz/notewiz/", "Install", "install")
PREVIEWS["ContextWiz"] = Project("ContextWiz", "contextwiz.svg", f"{PAGES}/DocWiz/contextwiz/", "Set up", "setup")


NAV_DESTINATIONS = {
    "DesignWiz": (Path("index.html"),),
    "batchrouter.github.io": (Path("index.html"),),
    "DocWiz": (Path("templates/page.html"), Path("templates/home.html"), Path("src/main.rs")),
}
NAV_LABEL_ICONS = {
    "all tools": "windows-tools",
    "tools": "windows-tools",
    "wiz tools": "windows-tools",
    "docs": "file-document",
    "common tasks": "to-do",
    "github": "file-code",
    "download": "folder-downloads",
    "downloads": "folder-downloads",
    "install": "file-installer",
    "set up": "file-installer",
    "quick start": "file-document",
}
NAV_PATTERN = re.compile(r'<nav\b[^>]*\bclass="[^"]*\bwiz-nav\b[^"]*"[^>]*>.*?</nav>', re.DOTALL)
CONTROL_PATTERN = re.compile(r'(?P<start><(?P<tag>a|button)\b[^>]*>)(?P<body>.*?)</(?P=tag)>', re.DOTALL)
ICON_PATTERN = re.compile(r'<svg\b[^>]*\bdata-wiz-nav-icon="[^"]+"[^>]*>.*?</svg>', re.DOTALL)
DOCWIZ_RUST_SEARCH = re.compile(
    r'r(?P<quotes>#+)"(?P<markup>[^\r\n]*<button[^>]+data-search-open[^>]*>.*?</button>)"(?P=quotes)'
)
HREF_PATTERN = re.compile(r'(?P<left>\bhref=")(?P<value>[^"]*)(?P<right>")')


def navigation_icon(icon):
    asset = (PRESENTATION / "navigation-icons" / f"{icon}.svg").read_text(encoding="utf-8").strip()
    if not asset.startswith('<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">'):
        raise ValueError(f"{icon} must be a canonical 32-unit DesignWiz SVG")
    return asset.replace(
        'width="32" height="32"',
        f'width="18" height="18" data-wiz-nav-icon="{icon}" aria-hidden="true" focusable="false" '
        'style="flex:none;margin-inline-end:.375rem;vertical-align:middle"',
        1,
    )


def guide_url(project):
    if project == "batchrouter.github.io":
        return "/DocWiz/"
    return f"{PAGES}/DocWiz/{project.lower()}/"


def decorate_control(match, project):
    start, tag, body = (match[name] for name in ("start", "tag", "body"))
    body = ICON_PATTERN.sub("", body)
    label = body.strip().lower()
    icon = "search" if tag == "button" and "data-search-open" in start else NAV_LABEL_ICONS.get(label)
    if icon is None:
        return match[0]
    if label == "docs":
        start = HREF_PATTERN.sub(lambda href: href["left"] + guide_url(project) + href["right"], start, count=1)
    return f"{start}{navigation_icon(icon)}{body}</{tag}>"


def decorate_navigation(source, project):
    return NAV_PATTERN.sub(
        lambda nav: CONTROL_PATTERN.sub(lambda link: decorate_control(link, project), nav[0]), source,
    )


def decorate_design_masthead(source):
    if "data-wiz-docs" in source:
        return CONTROL_PATTERN.sub(
            lambda link: decorate_control(link, "DesignWiz") if "data-wiz-docs" in link["start"] else link[0],
            source,
        )
    pattern = re.compile(r'(?P<caption><p class="wiz-caption">Pattern library [^\r\n]+?</p>)')
    caption = pattern.search(source)
    if caption is None:
        raise ValueError("expected the DesignWiz pattern library masthead")
    href = guide_url("DesignWiz")
    link = f'<a href="{href}" data-wiz-docs>{navigation_icon("file-document")}Docs</a>'
    return (
        source[:caption.start()]
        + f'<div style="text-align:end">{caption[0]}<nav aria-label="Documentation">{link}</nav></div>'
        + source[caption.end():]
    )


def plan_navigation(root, name, project=None):
    if name in NAV_DESTINATIONS:
        files = [root / path for path in NAV_DESTINATIONS[name]]
    else:
        site = root / project.site
        index = site / "index.html"
        if not index.is_file():
            raise ValueError(f"missing published page {index}")
        files = [index]
        files.extend(
            page for page in sorted(site.rglob("*.html"))
            if page != index and b"<!-- wiz:header -->" in page.read_bytes()
        )

    output = {}
    for path in files:
        source = path.read_bytes().decode("utf-8")
        if name == "DesignWiz":
            updated = decorate_design_masthead(source)
        elif name == "DocWiz" and path.suffix == ".rs":
            def decorate_rust_search(match):
                markup = CONTROL_PATTERN.sub(lambda control: decorate_control(control, name), match["markup"])
                return f'r##"{markup}"##'

            updated, count = DOCWIZ_RUST_SEARCH.subn(decorate_rust_search, source)
            if count != 1:
                raise ValueError(f"expected a single raw DocWiz search button in {path}")
        elif name == "DocWiz" and path.name != "page.html":
            updated = CONTROL_PATTERN.sub(
                lambda control: decorate_control(control, name) if "data-search-open" in control["start"] else control[0],
                source,
            )
        elif NAV_PATTERN.search(source):
            updated = decorate_navigation(source, name)
        else:
            raise ValueError(f"missing Wiz navigation in {path}")
        output[path] = updated.encode("utf-8")
    return output


def product_links(current):
    links = []
    for name in (*PROJECTS, *PREVIEWS, "DesignWiz"):
        selected = ' aria-current="page"' if name == current else ""
        links.append(f'          <li><a href="{PAGES}/{name}/"{selected}>{name}</a></li>')
    return "\n".join(links)


def render_page(source, project, page, header, footer):
    landmarks = Landmarks(source)
    if len(landmarks.main) != 1:
        raise ValueError("expected exactly one main landmark")
    main = landmarks.main[0]
    if not main.get("id") or main.get("tabindex") != "-1" or landmarks.ids.count(main["id"]) != 1:
        raise ValueError('give <main> a unique id and tabindex="-1" for the skip link')
    if page == Path("index.html"):
        targets = [project.target]
        if project.docs.startswith("#"):
            targets.append(project.docs[1:])
        for target in targets:
            if landmarks.ids.count(target) != 1:
                raise ValueError(f"expected a unique #{target} navigation target")

    prefix = "../" * (len(page.parts) - 1) or "./"
    at_home = page == Path("index.html")
    docs = project.docs
    if not docs.startswith("https://") and not (at_home and docs.startswith("#")):
        docs = prefix + docs
    source_url = f"{GITHUB}/{project.name}"
    values = {
        "product_key": project.name.lower(),
        "product_name": project.name,
        "home_href": prefix,
        "main_id": main["id"],
        "mark_href": f"{prefix}assets/{project.mark}",
        "suite_href": SUITE,
        "docs_href": docs,
        "source_href": source_url,
        "action_href": f"{'' if at_home else prefix}#{project.target}",
        "action_label": project.action,
        "license_href": f"{source_url}/blob/main/{project.license}",
        "sitemap_href": f"{prefix}sitemap.xml",
    }
    values = {key: escape(value, quote=True) for key, value in values.items()}
    values["product_links"] = product_links(project.name if at_home else None)

    newline = "\r\n" if "\r\n" in source else "\n"
    source = fill_block(source, "header", header.substitute(values))
    source = fill_block(source, "footer", footer.substitute(values))
    return asset_link(decorate_navigation(source, project.name), prefix, newline)


def plan_project(root, project, header, footer):
    site = root / project.site
    mark = site / "assets" / project.mark
    canonical_mark = PRESENTATION / "marks" / project.mark
    required = {site / name for name in ("index.html", *project.articles)}
    for path in sorted(required):
        if not path.is_file():
            raise ValueError(f"missing published page {path}")
    if not project.docs.startswith(("#", "https://")) and not (site / project.docs).is_file():
        raise ValueError(f"missing local Docs destination {project.docs}")

    output = {}
    if canonical_mark.is_file():
        output[mark] = asset_bytes(canonical_mark)
    elif not mark.is_file():
        raise ValueError(f"missing product mark {mark}")
    if not project.shared_navigation:
        return output

    shell_markers = (*markers("header"), *markers("footer"), *markers("assets"))
    for path in sorted(site.rglob("*.html")):
        source = path.read_bytes().decode("utf-8")
        if path not in required and not any(marker in source for marker in shell_markers):
            continue
        try:
            rendered = render_page(source, project, path.relative_to(site), header, footer)
        except ValueError as error:
            raise ValueError(f"{path}: {error}") from error
        output[path] = rendered.encode("utf-8")
    return output


def asset_bytes(path):
    data = path.read_bytes()
    # Git can translate text files to CRLF in a Windows checkout.
    return data.replace(b"\r\n", b"\n") if path.name in TEXT_ASSETS or path.suffix == ".svg" else data



def plan_shared_presentation(args, available):
    header = Template((PRESENTATION / "header.html").read_text(encoding="utf-8"))
    footer = Template((PRESENTATION / "footer.html").read_text(encoding="utf-8"))
    assets = {name: asset_bytes(PRESENTATION / path) for name, path in ASSETS.items()}
    output = {}
    for name in (dict.fromkeys(args.projects) if args.projects else PROJECTS):
        project = available[name]
        root = CORE if name == "CoreWiz" else args.workspace.resolve() / name
        output.update(plan_project(root, project, header, footer))
        for filename, data in assets.items():
            # DocWiz stages analytics for Pages separately from its offline site.
            if filename in ANALYTICS_ASSETS and not project.shared_navigation:
                continue
            output[root / project.site / "assets" / filename] = data
    return output


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="report drift without writing any files")
    parser.add_argument("--navigation-only", action="store_true",
                        help="update only navigation links and action icons in the public sites")
    parser.add_argument("--workspace", type=Path, default=CORE / "projects",
                        help="directory containing the other public checkouts (default: CoreWiz/projects)")
    parser.add_argument("projects", nargs="*", metavar="PROJECT",
                        help="public project name(s), or all sites by default")
    args = parser.parse_args(argv)
    # BuildWiz builds CoreWiz's own website with DesignWiz's files.
    available = {name: project for name, project in (PROJECTS | PREVIEWS).items() if name != "CoreWiz"}
    if args.navigation_only:
        available |= dict.fromkeys(NAV_DESTINATIONS)
    if unknown := set(args.projects).difference(available):
        parser.error(f"unknown project(s): {', '.join(sorted(unknown))}")

    if args.navigation_only:
        output = {}
        for name in (dict.fromkeys(args.projects) if args.projects else available):
            root = CORE if name == "CoreWiz" else args.workspace.resolve() / name
            planned = plan_navigation(root, name, available[name])
            print(f"{name}: {len(planned)} navigation source(s)")
            output.update(planned)
    else:
        output = plan_shared_presentation(args, available)

    read_output = asset_bytes if args.check else Path.read_bytes
    changed = [path for path, data in output.items() if not path.is_file() or read_output(path) != data]
    for path in changed:
        if args.check:
            print(f"Drift: {path}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(output[path])
            print(f"Updated {path}")
    if args.check:
        print(f"Checked {len(output)} files; {len(changed)} out of sync.")
    else:
        print(f"Synchronized {len(output)} files; {len(changed)} updated.")
    return int(args.check and bool(changed))


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError) as error:
        raise SystemExit(str(error)) from error
