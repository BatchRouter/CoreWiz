import os
import subprocess
import tempfile
import unittest
from pathlib import Path

import live

MANIFEST = """[package]
name = "{name}"
version = "0.1.0"
edition = "2024"
default-run = "{name}"

[dependencies]
eframe = "0.34"

[[bin]]
name = "{name}"
path = "main.rs"

[[bin]]
name = "helper"
path = "main.rs"
"""


class Live(unittest.TestCase):
    def setUp(self):
        hold = tempfile.TemporaryDirectory()
        self.addCleanup(hold.cleanup)
        self.root = Path(hold.name).resolve()

    def checkout(self, path, name, time):
        folder = self.root / path
        folder.mkdir(parents=True)
        (folder / "Cargo.toml").write_text(MANIFEST.format(name=name))
        (folder / "main.rs").write_text("fn main() {}\n")
        git = ["git", "-C", folder, "-c", "user.name=Test", "-c", "user.email=test@example.test"]
        dates = {**os.environ, "GIT_COMMITTER_DATE": f"{time} +0000", "GIT_AUTHOR_DATE": f"{time} +0000"}
        subprocess.run(["git", "init", "-q", folder], check=True)
        subprocess.run([*git, "add", "."], check=True)
        subprocess.run([*git, "commit", "-qm", "Test"], check=True, env=dates)
        return folder

    def test_the_checkout_with_the_newest_work_is_used(self):
        first = self.checkout("SortWiz", "sortwiz", 1_700_000_000)
        second = self.checkout(".worktrees/SortWiz-new", "sortwiz", 1_700_000_100)
        self.assertEqual(live.newest(self.root, "SortWiz"), second)
        # Work that is not committed counts as well.
        (first / "main.rs").write_text("fn main() { }\n")
        self.assertEqual(live.newest(self.root, "SortWiz"), first)
        self.assertIsNone(live.newest(self.root, "KeyWiz"))

    def test_a_saved_added_or_removed_file_is_seen(self):
        folder = self.checkout("SortWiz", "sortwiz", 1_700_000_000)
        before = live.state([folder])
        self.assertEqual(before, live.state([folder]))
        new = folder / "new.rs"
        new.write_text("")
        added = live.state([folder])
        self.assertNotEqual(before, added)
        new.unlink()
        self.assertEqual(before, live.state([folder]))

    def test_the_program_with_the_window_is_found(self):
        folder = self.checkout("SortWiz", "sortwiz", 1_700_000_000)
        self.assertEqual(live.program("SortWiz", folder), (folder / "Cargo.toml", "sortwiz", "sortwiz", []))
        folder = self.checkout("TaskWiz", "twz", 1_700_000_000)
        self.assertEqual(live.program("TaskWiz", folder), (folder / "Cargo.toml", "twz", "twz", ["desktop"]))
        (folder / "Cargo.toml").write_text(MANIFEST.format(name="twz").replace("eframe", "clap"))
        self.assertIsNone(live.program("TaskWiz", folder))


if __name__ == "__main__":
    unittest.main()
