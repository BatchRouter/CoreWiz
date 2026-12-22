#!/usr/bin/env python3
"""Check or insert the verified StartWiz offline app links in public checkouts."""

import argparse
import json
from urllib.request import urlopen
from difflib import unified_diff
from pathlib import Path
import re
import sys


CORE = Path(__file__).resolve().parents[1]
DIRECTORY = "batchrouter.github.io"
PRODUCTS = {
    **dict.fromkeys(("SpaceWiz", "SearchWiz", "CopyWiz", "ZipWiz", "McpWiz"), "site"),
    **dict.fromkeys(("DiskWiz", "ApiWiz", "GrepWiz", "HashWiz", "WatchWiz", "BenchWiz",
                     "TaskWiz", "ShellWiz", "FileWiz", "KeyWiz"), "docs"),
}
STARTWIZ_RELEASES = "https://github.com/BatchRouter/StartWiz/releases/"
OFFLINE_RELEASE = STARTWIZ_RELEASES + "download/v0.3.0/"
OFFLINE_CHECKSUMS = OFFLINE_RELEASE + "SHA256SUMS"
SETUP_RELEASE = re.escape(STARTWIZ_RELEASES) + r"(?:latest/download|download/v\d+\.\d+\.\d+)/"
LAUNCHER = "https://batchrouter.github.io/ExeWiz/#download"
LAUNCHER_VERSION = "ExeWiz 0.5.0"

PANELS = re.compile(
    r'^(?P<indent>[ \t]*)<div class="ewz-panel">(?P<newline>\r?\n).*?^(?P=indent)</div>',
    re.MULTILINE | re.DOTALL,
)
OFFLINE_SECTION = re.compile(
    r'^(?P<indent>[ \t]*)<div class="offline-download">\r?\n.*?^(?P=indent)</div>',
    re.MULTILINE | re.DOTALL,
)


def offline_anchor(product, label):
    return (f'<a href="{OFFLINE_RELEASE}{product}.ewz" '
            f'aria-label="Download {product} offline app (.ewz)">{label}</a>')


def site(source, product):
    setup = re.compile(rf"{SETUP_RELEASE}{product}-Setup\.ewz")
    panels = [match for match in PANELS.finditer(source) if setup.search(match[0])]
    if not panels or len(panels) != len(setup.findall(source)):
        raise ValueError(f"expected each {product} setup link in its own .ewz-panel")

    offline = OFFLINE_RELEASE + product + ".ewz"
    if product == "TaskWiz" and OFFLINE_SECTION.search(source):
        section = exactly_one(OFFLINE_SECTION.finditer(source), "TaskWiz offline bundle section")
        # TaskWiz documents its offline bundle under Install, apart from the online setup panel.
        if (len(panels) == 1
                and source.count(f'href="{offline}"') == 1
                and f'href="{offline}"' in section[0]
                and f'href="{OFFLINE_CHECKSUMS}"' in section[0]):
            return source
        raise ValueError("review the offline app and checksum URLs in the TaskWiz offline bundle section")
    action = offline_anchor(product, "Download offline app (.ewz)")
    paragraph = (f'<p>{action}. Run the downloaded app with <a href="{LAUNCHER}">{LAUNCHER_VERSION}</a>. '
                 f'<a href="{OFFLINE_CHECKSUMS}">Offline app SHA-256</a></p>')
    for panel in reversed(panels):
        if paragraph in panel[0]:
            continue
        if re.search(rf"{SETUP_RELEASE}{product}\.ewz", panel[0]):
            raise ValueError(f"review the existing offline link in the {product} installer panel")
        closing = panel.end() - len(panel["indent"] + "</div>")
        line = panel["indent"] + "  " + paragraph + panel["newline"]
        source = source[:closing] + line + source[closing:]
    if source.count(offline) != len(panels):
        raise ValueError(f"expected one offline link per {product} installer panel")
    return source


def readme(source, product):
    installer = re.compile(
        rf"^\*\*\[[^\r\n]+\]\({SETUP_RELEASE}{product}-Setup\.ewz\)\*\*"
        rf"(?P<newline>\r?\n)(?:(?!## ).*\r?\n)*?[^\r\n]*\]\({SETUP_RELEASE}SHA256SUMS\)(?=\r?$)",
        re.MULTILINE,
    )
    match = exactly_one(installer.finditer(source), f"{product} README installer and checksum block")
    offline = OFFLINE_RELEASE + product + ".ewz"
    paragraph = (f"[Download offline app (.ewz)]({offline}). Run the downloaded app with "
                 f"[{LAUNCHER_VERSION}]({LAUNCHER}). [Offline app SHA-256]({OFFLINE_CHECKSUMS})")
    addition = match["newline"] * 2 + paragraph
    if source[match.end():].startswith(addition) and source.count(offline) == 1:
        return source
    if re.search(rf"{SETUP_RELEASE}{product}\.ewz", source):
        raise ValueError(f"review the existing offline link in the {product} README")
    return source[:match.end()] + addition + source[match.end():]


def exactly_one(matches, description):
    matches = list(matches)
    if len(matches) != 1:
        raise ValueError(f"expected one {description}, found {len(matches)}")
    return matches[0]


def directory_site(source):
    for product in PRODUCTS:
        setup = re.compile(
            rf'<p class="more"><a href="{SETUP_RELEASE}{product}-Setup\.ewz"[^>]*>'
            r'(?P<label>Download \.ewz|Online setup)</a>'
        )
        match = exactly_one(setup.finditer(source), f"directory card for {product}")
        offline = OFFLINE_RELEASE + product + ".ewz"
        addition = " " + offline_anchor(product, "Offline app")
        if source[match.end():].startswith(addition) and source.count(offline) == 1:
            continue
        if re.search(rf"{SETUP_RELEASE}{product}\.ewz", source):
            raise ValueError(f"review the existing offline link in the directory card for {product}")
        source = source[:match.start("label")] + "Online setup</a>" + addition + source[match.end():]

    marker = re.compile(r'^(?P<indent>[ \t]*)<p class="install-note">The online installers require [^\r\n]+</p>(?P<newline>\r?\n)',
                        re.MULTILINE)
    match = exactly_one(marker.finditer(source), "directory installer help paragraph")
    line = (f'{match["indent"]}<p class="install-note">Offline apps include their native files. Open them with '
            f'<a href="{LAUNCHER}">{LAUNCHER_VERSION}</a> after downloading. '
            f'<a href="{OFFLINE_CHECKSUMS}">Offline app SHA-256</a></p>{match["newline"]}')
    if not source[match.end():].startswith(line):
        source = source[:match.end()] + line + source[match.end():]
    return source.replace("Developer preview 0.4.1.</p>", "Developer preview 0.5.0.</p>")


def directory_readme(source):
    source = source.replace("When you open a tool's `.ewz` file from the directory",
                            "When you open a tool's `-Setup.ewz` file from the directory")
    marker = re.compile(r"^When you open a tool's `-Setup\.ewz` file from the directory[^\r\n]+(?P<newline>\r?\n)",
                        re.MULTILINE)
    match = exactly_one(marker.finditer(source), "directory README installer guidance")
    paragraph = (f'{match["newline"]}Choose **Offline app** on a product card for a package containing the native '
                 f'app files. Open it with [{LAUNCHER_VERSION}]({LAUNCHER}) after downloading. '
                 f'[Offline app SHA-256]({OFFLINE_CHECKSUMS}){match["newline"]}')
    if not source[match.end():].startswith(paragraph):
        source = source[:match.end()] + paragraph + source[match.end():]
    return source.replace("0.4.1 developer preview.", "0.5.0 developer preview.")


def directory_validator(source):
    marker = re.compile(r'^(?P<indent>[ \t]+)expected = \{f"\{setup\}\{name\}-Setup\.ewz" for name in installers\}(?P<newline>\r?\n)',
                        re.MULTILINE)
    match = exactly_one(marker.finditer(source), "directory validator's online setup expectation")
    lines = (
        f'offline = "{OFFLINE_RELEASE}"',
        'expected |= {f"{offline}{name}.ewz" for name in installers - {"StartWiz"}}',
        'assert f"{offline}SHA256SUMS" in page.links, "Missing offline app checksums"',
    )
    addition = "".join(match["indent"] + line + match["newline"] for line in lines)
    if source[match.end():].startswith(addition):
        return source
    return source[:match.end()] + addition + source[match.end():]


def changes(workspace, projects):
    planned = []
    for project in projects:
        if project == DIRECTORY:
            files = [("README.md", directory_readme), ("index.html", directory_site),
                     (".github/check-directory.py", directory_validator)]
        else:
            files = [("README.md", lambda source: readme(source, project)),
                     (f"{PRODUCTS[project]}/index.html", lambda source: site(source, project))]
        for name, transform in files:
            path = workspace / project / name
            try:
                # Preserve line endings and any unrelated legacy text bytes.
                before = path.read_bytes().decode("utf-8", errors="surrogateescape")
                after = transform(before)
            except (OSError, ValueError) as error:
                raise ValueError(f"{path}: {error}") from error
            if before != after:
                planned.append((path, before, after))
    return planned


def verify_publication(projects):
    """Do not generate live links from an unpublished catalog proposal."""
    tag = OFFLINE_RELEASE.rstrip("/").rsplit("/", 1)[1]
    with urlopen(f"https://api.github.com/repos/BatchRouter/StartWiz/releases/tags/{tag}", timeout=20) as response:
        release = json.load(response)
    if release.get("tag_name") != tag or release.get("draft", True) or release.get("prerelease", True):
        raise ValueError(f"StartWiz {tag} is not a published stable release")
    products = PRODUCTS if DIRECTORY in projects else projects
    required = {OFFLINE_CHECKSUMS, *(OFFLINE_RELEASE + product + ".ewz" for product in products)}
    uploaded = {asset["browser_download_url"] for asset in release.get("assets", [])
                if asset.get("state") == "uploaded" and asset.get("size", 0) > 0}
    missing = required - uploaded
    if missing:
        raise ValueError("Missing published downloads: " + ", ".join(sorted(missing)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="report planned changes without writing")
    mode.add_argument("--apply", action="store_true", help="write links after verifying the published release")
    parser.add_argument("--diff", action="store_true", help="show the exact text changes")
    parser.add_argument("--workspace", type=Path, default=CORE / "projects", help="directory of sibling Wiz checkouts")
    parser.add_argument("projects", nargs="*", metavar="PROJECT", help="product names or batchrouter.github.io")
    args = parser.parse_args()
    supported = [*PRODUCTS, DIRECTORY]
    if unknown := set(args.projects) - set(supported):
        parser.error(f"unknown project(s) {', '.join(sorted(unknown))}")
    if args.diff:
        sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace")
    try:
        projects = dict.fromkeys(args.projects or supported)
        planned = changes(args.workspace, projects)
        if args.apply and planned:
            verify_publication(projects)
        for path, before, after in planned:
            if args.diff:
                for line in unified_diff(before.splitlines(), after.splitlines(), str(path), str(path), lineterm=""):
                    print(line)
            if args.apply:
                path.write_bytes(after.encode("utf-8", errors="surrogateescape"))
            print(f"{'Updated' if args.apply else 'Would update'} {path}")
    except (OSError, ValueError) as error:
        parser.exit(2, f"{error}\n")
    if not planned:
        print("Offline links are current.")
    return int(args.check and bool(planned))


if __name__ == "__main__":
    raise SystemExit(main())
