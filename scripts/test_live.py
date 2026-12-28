"""Runs live.py with a small app that has no window, and changes its code."""

import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

import live

SCRIPT = Path(__file__).with_name("live.py")
STAYS = 'fn main() { println!("NAME"); std::thread::sleep(std::time::Duration::from_secs(60)); }'


class Discovery(unittest.TestCase):
    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))

    def package(self, name, *, binary=True, directory=""):
        manifest = self.root / directory / "Cargo.toml"
        manifest.parent.mkdir(parents=True, exist_ok=True)
        manifest.write_text(f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2024"\n'
                            '[dependencies]\neframe = "0.34"\n')
        source = manifest.parent / "src"
        source.mkdir()
        (source / ("main.rs" if binary else "lib.rs")).write_text("fn main() {}" if binary else "")
        return manifest

    def test_skip_library_and_find_desktop(self):
        self.package("contextwiz", binary=False)
        self.assertIsNone(live.program("ContextWiz", self.root))
        desktop = self.package("contextwiz-studio", directory="desktop")
        self.assertEqual(live.program("ContextWiz", self.root), (desktop, "contextwiz-studio", "contextwiz-studio", []))

    def test_gallery_in_the_selected_design_checkout(self):
        self.package("wiz-ui", binary=False)
        gallery = self.package("designwiz-gallery", directory="examples/gallery")
        with patch.object(live, "CACHE", self.root / "cache"), patch.object(live, "Screen"):
            watcher = live.Live("DesignWiz", self.root, self.root / "other", ["tile"])
        self.assertEqual(watcher.manifest, gallery)
        self.assertEqual(watcher.name, "designwiz-gallery")
        self.assertEqual(watcher.words, ["tile"])
        self.assertIsNone(watcher.design)

    def test_system_programs_are_skipped_before_cargo_runs(self):
        self.package("setup")
        with patch.object(subprocess, "run") as cargo:
            for name in ("ShellWiz", "LoginWiz", "StartWiz"):
                self.assertIsNone(live.program(name, self.root))
            cargo.assert_not_called()

    def test_menu_uses_registered_projects_only(self):
        projects = self.root / "projects"
        for app in ("ShellWiz", "StartWiz", "ExtraWiz", "NoteWiz"):
            (projects / app / ".git").mkdir(parents=True)
            self.package(app.lower(), directory=f"projects/{app}")
        (self.root / "repositories.json").write_text(
            '{"projects":[{"name":"ShellWiz"},{"name":"StartWiz"}],"previewProjects":[{"name":"NoteWiz"}]}'
        )
        self.assertEqual(list(live.previews(projects, self.root)), ["NoteWiz"])


class Watching(unittest.TestCase):
    def setUp(self):
        self.enterContext(folder := tempfile.TemporaryDirectory())
        self.root = Path(folder.name)
        self.app = self.root / "TestWiz"
        self.write("Cargo.toml", """[package]
name = "testwiz"
version = "0.1.0"
edition = "2024"
[dependencies]
eframe = { path = "eframe" }
""")
        self.write("eframe/Cargo.toml", '[package]\nname = "eframe"\nversion = "0.0.0"\nedition = "2024"\n')
        self.write("eframe/src/lib.rs", "")
        self.write("src/main.rs", STAYS.replace("NAME", "first"))
        # Without a DesignWiz next to it, and without a message on this desktop.
        script = self.write("scripts/live.py", SCRIPT.read_text())
        self.write("bin/notify-send", "#!/bin/sh\n").chmod(0o755)
        for command in (["git", "init", "-q"], ["cargo", "generate-lockfile", "--offline", "-q"]):
            subprocess.run(command, cwd=self.app, check=True)
        env = {key: value for key, value in os.environ.items() if key != "DISPLAY"}
        env |= {"XDG_CACHE_HOME": str(self.root / "cache"), "PATH": f"{self.root / 'bin'}{os.pathsep}{env['PATH']}"}
        self.log = self.root / "log"
        with self.log.open("w") as log:
            command = [sys.executable, str(script), "--from", str(self.root), "TestWiz"]
            self.live = subprocess.Popen(command, stdout=log, stderr=log, env=env)
        self.addCleanup(self.live.wait)
        self.addCleanup(self.live.terminate)
        self.read = 0

    def write(self, name, text):
        inside = self.root if name.startswith(("scripts/", "bin/")) else self.app
        path = inside / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        return path

    def wait(self, words):
        for _ in range(300):
            text = self.log.read_text()
            if (found := text.find(words, self.read)) >= 0:
                self.read = found + len(words)
                return
            time.sleep(0.1)
        self.fail(f"no {words!r} in:\n{text}")

    def test_mistakes_and_crashes(self):
        self.wait("Running.")
        self.write("src/main.rs", "fn main() { mistake }")
        self.wait(f"The change does not build. {Path('src/main.rs')}:1:13: error")
        self.assertIsNone(self.live.poll())
        self.write("src/main.rs", 'fn main() { panic!("at the start") }')
        self.wait("The new version stopped at the start. The last one stays open.")
        self.write("src/part.rs", 'pub const NAME: &str = "second";')
        self.write("src/main.rs", "mod part;\n" + STAYS.replace('"NAME"', '"{}", part::NAME'))
        self.wait("second")
        self.wait("Updated.")
        late = STAYS.replace("60)); }", '4)); panic!("later") }').replace("NAME", "third")
        self.write("src/main.rs", late)
        self.wait("Updated.")
        self.wait("It crashed. It opens again after the next change.")
        self.write("src/main.rs", STAYS.replace("NAME", "fourth").replace("60));", "4));"))
        self.wait("fourth")
        self.wait("Closed.")
        self.assertEqual(self.live.wait(timeout=5), 0)


if __name__ == "__main__":
    unittest.main()
