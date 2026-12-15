import contextlib
from importlib.util import module_from_spec, spec_from_file_location
from io import StringIO
import json
from pathlib import Path
import re
from string import Template
import sys
from tempfile import TemporaryDirectory
import unittest
from xml.etree import ElementTree


PRESENTATION = Path(__file__).resolve().parent
SCRIPT = PRESENTATION.parent / "scripts" / "sync-presentation.py"
SPEC = spec_from_file_location("sync_presentation", SCRIPT)
sync = module_from_spec(SPEC)
sys.modules[SPEC.name] = sync
SPEC.loader.exec_module(sync)

PAGE = """<!doctype html>
<html lang="en">
<head>
  <title>Product study</title>
</head>
<body>
  <!-- wiz:header -->
  <!-- /wiz:header -->
  <main id="content" tabindex="-1">
    <h1>Experiment &amp; method</h1>
    <section id="download"><a href="../study.html">Study notes</a></section>
  </main>
  <!-- wiz:footer -->
  <!-- /wiz:footer -->
</body>
</html>
"""


class SharedPresentationTest(unittest.TestCase):
    def setUp(self):
        self.header = Template((PRESENTATION / "header.html").read_text(encoding="utf-8"))
        self.footer = Template((PRESENTATION / "footer.html").read_text(encoding="utf-8"))
        self.project = sync.PROJECTS["CopyWiz"]

    def render(self, page, source=PAGE):
        return sync.render_page(source, self.project, Path(page), self.header, self.footer)

    def test_root_targets_and_second_render(self):
        rendered = self.render("index.html")
        for expected in (
            'class="wiz-brand" href="./"',
            'href="#content">Skip to content</a>',
            'href="#download"><svg ',
            'data-wiz-nav-icon="file-installer"',
            'href="https://batchrouter.github.io/DocWiz/copywiz/"><svg ',
            'data-wiz-nav-icon="file-document"',
            'href="./sitemap.xml">Sitemap</a>',
            'href="./assets/wiz-shell.css"',
            'href="./assets/wiz-analytics.css"',
            '<script defer src="./assets/wiz-analytics.js" data-measurement-id="G-6HKJ3SD5HG"></script>',
            'href="https://batchrouter.github.io/CopyWiz/" aria-current="page"',
        ):
            self.assertIn(expected, rendered)
        for name in sync.PROJECTS:
            self.assertIn(f'href="{sync.PAGES}/{name}/"', rendered)
        self.assertEqual(rendered.count('data-measurement-id='), 1)
        self.assertEqual(self.render("index.html", source=rendered), rendered)

    def test_nested_links_preserve_unmanaged_content_and_crlf(self):
        rendered = self.render("research/lab/study.html", PAGE.replace("\n", "\r\n"))
        for expected in (
            'class="wiz-brand" href="../../"',
            'href="../../#download"><svg ',
            'href="https://batchrouter.github.io/DocWiz/copywiz/"><svg ',
            'href="../../sitemap.xml">Sitemap</a>',
            'href="../../assets/wiz-shell.css"',
            'href="../../assets/wiz-analytics.css"',
            '<script defer src="../../assets/wiz-analytics.js" data-measurement-id="G-6HKJ3SD5HG"></script>',
            'src="../../assets/copywiz.svg"',
            '<section id="download"><a href="../study.html">Study notes</a></section>',
        ):
            self.assertIn(expected, rendered)
        self.assertNotIn('aria-current="page"', rendered)
        self.assertNotIn("\n", rendered.replace("\r\n", ""))

    def test_missing_required_markers_or_focus_target(self):
        with self.assertRaisesRegex(ValueError, "footer marker pair"):
            self.render("index.html", PAGE.replace("  <!-- /wiz:footer -->\n", ""))
        with self.assertRaisesRegex(ValueError, "tabindex"):
            self.render("index.html", PAGE.replace(' tabindex="-1"', ""))
        with self.assertRaisesRegex(ValueError, "#download"):
            self.render("index.html", PAGE.replace(' id="download"', ""))

    def test_metadata_writers_can_use_other_line_endings(self):
        rendered = self.render("index.html")
        # A separate metadata or body edit may preserve its own line endings.
        mixed = rendered.replace("</head>\n", "</head>\r\n")
        self.assertEqual(self.render("index.html", source=mixed), mixed)

    def test_adjacent_head_and_body_tags(self):
        rendered = self.render("index.html", source=PAGE.replace("</head>\n<body>", "</head><body>"))
        self.assertIn('<!-- /wiz:assets -->\n</head><body>', rendered)

    def test_check_sibling_worktree_and_preserve_unbranded_snapshot(self):
        with TemporaryDirectory() as temporary:
            workspace = Path(temporary)
            site = workspace / "CopyWiz" / self.project.site
            assets = site / "assets"
            assets.mkdir(parents=True)
            (assets / self.project.mark).touch()
            for name in ("index.html", "research.html"):
                (site / name).write_bytes(PAGE.encode())
            snapshot = site / "raw.html"
            original = b"<!doctype html>\r\n<title>Measured output</title>"
            snapshot.write_bytes(original)

            args = ["--workspace", str(workspace), "CopyWiz"]
            command_log = StringIO()
            with contextlib.redirect_stdout(command_log):
                self.assertEqual(sync.main(["--check", *args]), 1)
                self.assertFalse((assets / "wiz-shell.css").exists())
                self.assertEqual(sync.main(args), 0)
                self.assertEqual(sync.main(["--check", *args]), 0)
                for filename in sync.TEXT_ASSETS:
                    asset = assets / filename
                    self.assertEqual(asset.read_bytes(), sync.asset_bytes(PRESENTATION / sync.ASSETS[filename]))
                    asset.write_bytes(asset.read_bytes().replace(b"\n", b"\r\n"))
                self.assertEqual(sync.main(["--check", *args]), 0)
                with (assets / "wiz-analytics.js").open("ab") as loader:
                    loader.write(b"/* unrelated edit */")
                self.assertEqual(sync.main(["--check", *args]), 1)
            self.assertIn("Drift:", command_log.getvalue())
            self.assertEqual(snapshot.read_bytes(), original)
            for name in ("wiz-inter.woff2", "Inter-LICENSE.txt"):
                self.assertEqual(sync.asset_bytes(assets / name), sync.asset_bytes(PRESENTATION / "fonts" / name))

    def test_project_inventory_matches_navigation_and_discovery(self):
        repositories = json.loads((PRESENTATION.parent / "repositories.json").read_text(encoding="utf-8"))
        discovery = json.loads((PRESENTATION / "discovery.json").read_text(encoding="utf-8"))
        self.assertEqual(
            {entry["name"] for entry in repositories["projects"]} | {"CoreWiz"},
            sync.PROJECTS.keys(),
        )
        self.assertEqual(discovery["projects"].keys(), sync.PROJECTS.keys())
        for name, project in sync.PROJECTS.items():
            self.assertEqual(discovery["projects"][name].get("source", "site"), project.site, name)
        public = set(sync.PROJECTS) | {entry["name"] for entry in repositories["previewProjects"]}
        self.assertEqual(
            set(re.findall(rf'href="{re.escape(sync.PAGES)}/([^/]+)/"', sync.product_links("CoreWiz"))),
            public,
        )
        self.assertEqual(
            discovery["projects"]["DocWiz"]["pages"].keys(),
            {"index.html", "privacy/index.html"} | {f"{name.lower()}/index.html" for name in public},
        )

    def test_installs_canonical_mark_and_preserves_generated_navigation(self):
        with TemporaryDirectory() as temporary:
            site = Path(temporary) / "DocWiz" / "site"
            site.mkdir(parents=True)
            page = site / "index.html"
            original = b'<!doctype html><main><button type="button">Search guides</button></main>'
            page.write_bytes(original)
            args = ["--workspace", temporary, "DocWiz"]
            with contextlib.redirect_stdout(StringIO()):
                self.assertEqual(sync.main(["--check", *args]), 1)
                self.assertFalse((site / "assets").exists())
                self.assertEqual(sync.main(args), 0)
                self.assertEqual(sync.main(["--check", *args]), 0)
            self.assertEqual(page.read_bytes(), original)
            for filename in sync.ANALYTICS_ASSETS:
                self.assertFalse((site / "assets" / filename).exists())
            self.assertEqual(
                (site / "assets" / "docwiz.svg").read_bytes(),
                sync.asset_bytes(PRESENTATION / "marks" / "docwiz.svg"),
            )

    def test_core_site_and_readme_copy_all_sunset_marks(self):
        names = {project.mark for project in (sync.PROJECTS | sync.PREVIEWS).values()}
        names.update(("designwiz.svg", "wiz-tools.svg"))
        marks = PRESENTATION / "marks"
        self.assertEqual({source.name for source in marks.glob("*.svg")}, names)
        for name in sorted(names):
            source = sync.asset_bytes(marks / name)
            self.assertEqual(ElementTree.fromstring(source).get("viewBox"), "0 0 32 32", name)
            self.assertEqual(sync.asset_bytes(sync.CORE / "site" / "assets" / name), source, name)
        self.assertEqual(
            sync.asset_bytes(sync.CORE / ".github" / "wiz-mark.svg"),
            sync.asset_bytes(marks / "corewiz.svg"),
        )



class NavigationOnlyTest(unittest.TestCase):
    def test_scoped_plan_and_idempotent_apply(self):
        with TemporaryDirectory() as temporary:
            site = Path(temporary) / "BenchWiz" / "docs"
            site.mkdir(parents=True)
            index = site / "index.html"
            archived = site / "benchmark.html"
            before = (
                '<!doctype html>\n'
                '<nav class="wiz-frame wiz-nav" aria-label="Main navigation">\n'
                '  <a class="wiz-brand" href="./"><img src="assets/benchwiz.svg" alt="">BenchWiz</a>\n'
                '  <a href="manual.html" data-tracking="doc">Docs</a>\n'
                '  <a href="https://github.com/BatchRouter/BenchWiz">GitHub</a>\n'
                '  <a class="wiz-action" href="#install">Install</a>\n'
                '</nav>\n'
                '<main><a href="manual.html">Local manual</a></main>\n'
            ).replace("\n", "\r\n").encode()
            index.write_bytes(before)
            archived.write_bytes(before)
            args = ["--workspace", temporary, "--navigation-only", "BenchWiz"]
            with contextlib.redirect_stdout(StringIO()):
                self.assertEqual(sync.main(["--check", *args]), 1)
                self.assertEqual(index.read_bytes(), before)
                self.assertEqual(sync.main(args), 0)
                self.assertEqual(sync.main(["--check", *args]), 0)

            after = index.read_bytes()
            self.assertEqual(archived.read_bytes(), before)
            self.assertEqual(set(site.iterdir()), {index, archived})
            self.assertIn(b'href="https://batchrouter.github.io/DocWiz/benchwiz/" data-tracking="doc"', after)
            self.assertIn(b'aria-hidden="true" focusable="false"', after)
            self.assertIn(b'<main><a href="manual.html">Local manual</a></main>', after)
            self.assertIn(b'<img src="assets/benchwiz.svg" alt="">BenchWiz', after)
            self.assertNotIn(b"\n", after.replace(b"\r\n", b""))

    def test_design_masthead_and_docwiz_search(self):
        masthead = '<header class="masthead"><p class="wiz-caption">Pattern library <span>v0.5.1</span></p></header>'
        rendered = sync.decorate_design_masthead(masthead)
        self.assertIn('/DocWiz/designwiz/', rendered)
        self.assertIn('Pattern library <span>v0.5.1</span>', rendered)
        self.assertEqual(sync.decorate_design_masthead(rendered), rendered)
        with TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "templates").mkdir()
            (root / "src").mkdir()
            (root / "templates" / "home.html").write_text(
                '<button type="button" data-search-open hidden>Search guides</button>', encoding="utf-8"
            )
            (root / "templates" / "page.html").write_text(
                '<nav class="wiz-nav"><a href="$root#tools">All tools</a></nav>', encoding="utf-8"
            )
            rust = root / "src" / "main.rs"
            rust.write_text(
                'const BUTTON: &str = r#"<button type="button" data-search-open>Search</button>"#;', encoding="utf-8"
            )
            result = sync.plan_navigation(root, "DocWiz")
            self.assertIn(b'r##"<button', result[rust])
            self.assertIn(b'data-wiz-nav-icon="search"', result[rust])
            self.assertIn(b'</button>"##;', result[rust])
            for path, contents in result.items():
                path.write_bytes(contents)
            self.assertEqual(sync.plan_navigation(root, "DocWiz"), result)


if __name__ == "__main__":
    unittest.main()
