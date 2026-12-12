"""Check static Pages assets and CoreWiz source links without network access."""

from collections import Counter
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.path = path
        self.ids = Counter()
        self.tags = Counter()
        self.urls = []
        self.feed(path.read_text(encoding="utf-8"))
        self.close()

    def handle_starttag(self, tag, attributes):
        self.tags[tag] += 1
        attrs = dict(attributes)
        if identifier := attrs.get("id"):
            self.ids[identifier] += 1
        self.urls.extend(attrs[key] for key in ("href", "src") if key in attrs)


def reference_error(page, reference, pages):
    link = urlsplit(reference)
    if link.scheme == "https":
        if link.netloc == "github.com":
            for prefix in ("/BatchRouter/CoreWiz/blob/main/", "/BatchRouter/CoreWiz/tree/main/"):
                if link.path.startswith(prefix) and not (ROOT / unquote(link.path.removeprefix(prefix))).exists():
                    return "CoreWiz source path is missing"
        return None
    if link.scheme or link.netloc or link.path.startswith("/"):
        return "expected HTTPS or a URL relative to the project site"

    target = (page.path.parent / unquote(link.path)).resolve() if link.path else page.path
    if target.is_dir():
        target /= "index.html"
    if not target.is_relative_to(SITE) or not target.is_file():
        return "site asset or page is missing"
    if link.fragment and target in pages and unquote(link.fragment) not in pages[target].ids:
        return "fragment does not match an element ID"
    return None


def main():
    pages = {path: Page(path) for path in SITE.rglob("*.html")}
    if SITE / "index.html" not in pages:
        raise SystemExit("The CoreWiz site requires site/index.html.")

    errors = []
    for path, page in pages.items():
        label = path.relative_to(ROOT)
        for tag in ("title", "main", "h1"):
            if page.tags[tag] != 1:
                errors.append(f"{label}: expected exactly one <{tag}> element")
        for identifier, count in page.ids.items():
            if count > 1:
                errors.append(f"{label}: duplicate ID {identifier!r}")
        for reference in page.urls:
            if error := reference_error(page, reference, pages):
                errors.append(f"{label}: {reference!r}: {error}")

    if errors:
        raise SystemExit("\n".join(errors))
    print(f"Checked {len(pages)} HTML page(s) and {sum(len(page.urls) for page in pages.values())} references.")


if __name__ == "__main__":
    main()
