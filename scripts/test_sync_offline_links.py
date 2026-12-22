import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest


SCRIPT = Path(__file__).with_name("sync-offline-links.py")
LATEST = "https://github.com/BatchRouter/StartWiz/releases/latest/download/"
OFFLINE = "https://github.com/BatchRouter/StartWiz/releases/download/v0.3.0/"
APPS = ("SpaceWiz", "SearchWiz", "CopyWiz", "ZipWiz", "McpWiz", "DiskWiz", "ApiWiz", "GrepWiz",
        "HashWiz", "WatchWiz", "BenchWiz", "TaskWiz", "ShellWiz", "FileWiz", "KeyWiz")


class SyncOfflineLinks(unittest.TestCase):
    def setUp(self):
        workspace = self.enterContext(TemporaryDirectory())
        self.workspace = Path(workspace)

    def command(self, *args, published=APPS):
        release = {"tag_name": "v0.3.0", "draft": False, "prerelease": False,
                   "assets": [{"browser_download_url": OFFLINE + asset, "size": 1, "state": "uploaded"}
                              for asset in ["SHA256SUMS", *(name + ".ewz" for name in published)]]}
        # Only the test process supplies the synthetic GitHub response.
        wrapper = ("import io, runpy, sys, urllib.request; "
                   "data = sys.argv.pop(1).encode(); sys.argv.pop(0); "
                   "urllib.request.urlopen = lambda *a, **k: io.BytesIO(data); "
                   "runpy.run_path(sys.argv[0], run_name='__main__')")
        return subprocess.run(
            [sys.executable, "-B", "-c", wrapper, json.dumps(release),
             str(SCRIPT), "--workspace", str(self.workspace), *args],
            capture_output=True, encoding="utf-8",
            env={**os.environ, "PYTHONIOENCODING": "cp1252"},
        )

    def files(self, product="ShellWiz", with_panel=True):
        readme = self.workspace / product / "README.md"
        page = readme.with_name("docs") / "index.html"
        page.parent.mkdir(parents=True)
        text = (f"## Install\n\n**[Download the universal installer]({LATEST}{product}-Setup.ewz)**\n\n"
                f"Windows 11 x64 only.\n\nOpen the file with ExeWiz. [Installer SHA-256]({LATEST}SHA256SUMS)\n\n"
                "[Native ZIP](https://example.test/native.zip)\n")
        readme.write_bytes(text.replace("\n", "\r\n").encode() + b"Keep this legacy byte \x92.\r\n")
        panel = (f'    <div class="ewz-panel">\n'
                 f'      <a class="button primary ewz-download" href="{LATEST}{product}-Setup.ewz">Setup</a>\n'
                 f'      <p class="ewz-platforms">Windows 11 x64 only</p>\n'
                 f'    </div>\n')
        page.write_text((panel if with_panel else "") + '<div class="actions">↓ Native ZIP</div>\n', encoding="utf-8")
        return readme, page

    def test_check_preview_and_apply_preserve_native_links_and_existing_bytes(self):
        readme, page = self.files()
        before = {path: path.read_bytes() for path in (readme, page)}
        preview = self.command("--check", "--diff", "ShellWiz")
        self.assertEqual(preview.returncode, 1, preview.stderr)
        self.assertIn("↓ Native ZIP", preview.stdout)
        self.assertIn(OFFLINE + "ShellWiz.ewz", preview.stdout)
        self.assertEqual({path: path.read_bytes() for path in before}, before)

        applied = self.command("--apply", "ShellWiz")
        self.assertEqual(applied.returncode, 0, applied.stderr)
        product = (OFFLINE + "ShellWiz.ewz").encode()
        for path in before:
            current = path.read_bytes()
            self.assertEqual(current.count(product), 1)
            self.assertLess(current.index(b"ShellWiz-Setup.ewz"), current.index(product))
            self.assertIn(b"Windows 11 x64 only", current)
            self.assertIn(b"Native ZIP", current)
            self.assertIn((OFFLINE + "SHA256SUMS").encode(), current)
        self.assertNotIn(b"\n", readme.read_bytes().replace(b"\r\n", b""))
        self.assertTrue(readme.read_bytes().endswith(b"Keep this legacy byte \x92.\r\n"))
        self.assertEqual(self.command("--check", "ShellWiz").returncode, 0)
        after = {path: path.read_bytes() for path in before}
        self.assertEqual(self.command("--apply", "ShellWiz").returncode, 0)
        self.assertEqual({path: path.read_bytes() for path in before}, after)

    def test_unpublished_asset_leaves_all_files_untouched(self):
        paths = self.files()
        before = [p.read_bytes() for p in paths]
        result = self.command("--apply", "ShellWiz", published=())
        self.assertEqual(result.returncode, 2)
        self.assertIn("Missing published downloads", result.stderr)
        self.assertEqual([p.read_bytes() for p in paths], before)

    def test_missing_site_panel_leaves_readme_untouched(self):
        readme, _ = self.files(with_panel=False)
        before = readme.read_bytes()
        result = self.command("--apply", "ShellWiz")
        self.assertEqual(result.returncode, 2)
        self.assertIn(".ewz-panel", result.stderr)
        self.assertEqual(readme.read_bytes(), before)

    def test_each_existing_installer_panel_gets_an_offline_link(self):
        _, page = self.files("DiskWiz")
        page.write_bytes(page.read_bytes() * 2)
        result = self.command("--apply", "DiskWiz")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(page.read_bytes().count((OFFLINE + "DiskWiz.ewz").encode()), 2)
        self.assertEqual(self.command("--check", "DiskWiz").returncode, 0)

    def test_taskwiz_keeps_its_separate_offline_bundle_section(self):
        _, page = self.files("TaskWiz")
        original = page.read_bytes()
        bundle = (
            '    <div class="offline-download">\n'
            f'      <p><a href="{OFFLINE}TaskWiz.ewz">Download TaskWiz.ewz</a> · '
            f'<a href="{OFFLINE}SHA256SUMS">Offline bundle SHA-256 checksums</a></p>\n'
            '    </div>\n'
        ).encode()
        page.write_bytes(original + bundle)

        result = self.command("--apply", "TaskWiz")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(page.read_bytes(), original + bundle)
        self.assertEqual(self.command("--check", "TaskWiz").returncode, 0)

        for filename in (b"TaskWiz.ewz", b"SHA256SUMS"):
            with self.subTest(filename=filename):
                page.write_bytes(original + bundle.replace(OFFLINE.encode() + filename, LATEST.encode() + filename))
                result = self.command("--check", "TaskWiz")
                self.assertEqual(result.returncode, 2)
                self.assertIn("review the offline app and checksum URLs", result.stderr)

    def test_directory_keeps_online_setup_before_offline_app(self):
        directory = self.workspace / "batchrouter.github.io"
        directory.mkdir()
        page = directory / "index.html"
        cards = [f'<p class="more"><a href="{LATEST}{name}-Setup.ewz">Download .ewz</a> <a href="/guide">Guide</a></p>'
                 for name in APPS]
        page.write_text('<p class="install-note">The online installers require ExeWiz.</p>\n' + '\n'.join(cards),
                        encoding="utf-8")
        readme = directory / "README.md"
        readme.write_text("When you open a tool's `.ewz` file from the directory, StartWiz opens.\n", encoding="utf-8")
        validator = directory / ".github/check-directory.py"
        validator.parent.mkdir()
        validator.write_text('def check():\n    expected = {f"{setup}{name}-Setup.ewz" for name in installers}\n',
                             encoding="utf-8")
        result = self.command("--apply", "batchrouter.github.io")
        self.assertEqual(result.returncode, 0, result.stderr)
        result = page.read_text(encoding="utf-8")
        for product in APPS:
            self.assertRegex(result, rf'{product}-Setup\.ewz">Online setup</a> <a href="{re.escape(OFFLINE)}{product}\.ewz"')
        self.assertIn("`-Setup.ewz`", readme.read_text(encoding="utf-8"))
        self.assertIn(OFFLINE + "SHA256SUMS", result)
        self.assertIn('installers - {"StartWiz"}', validator.read_text(encoding="utf-8"))
        self.assertEqual(self.command("--check", "batchrouter.github.io").returncode, 0)


if __name__ == "__main__":
    unittest.main()
