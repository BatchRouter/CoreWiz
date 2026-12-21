from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import zipfile

from windows import pack


class PreviewArchiveTests(unittest.TestCase):
    def setUp(self):
        self.path = Path(self.enterContext(TemporaryDirectory())) / "preview.zip"

    def write(self, product, changed):
        exe = b"MZ" + bytes(58) + b"\x40\0\0\0PE\0\0\x64\x86"
        paths = pack.COMMON | (pack.SHELL if product == "ShellWiz" else pack.GUIDES | {product + ".exe"})
        files = {p: exe if p.endswith(".exe") else b"data" for p in paths}
        with zipfile.ZipFile(self.path, "w") as archive:
            for name, data in (files | changed).items():
                if data is not None:
                    archive.writestr(name, data)

    def test_only_the_expected_files_ship(self):
        for name in ("FileWiz", "KeyWiz", "ShellWiz"):
            with self.subTest(name=name):
                self.write(name, {"notices/": b""})
                pack.verify_zip(self.path, name)
        for change in ({"LICENSE": None}, {"KeyWiz.exe": None}, {"opengl32.dll": b"driver"},
                       {"unrelated/": b""}, {"notices/": b"hidden"}, {"NOTICE": b""},
                       {"ShellWiz.exe": b"MZ"}, {"FileWiz.exe": b"MZ" + bytes(62)}):
            with self.subTest(change=list(change)), self.assertRaises(ValueError):
                self.write("ShellWiz", change)
                pack.verify_zip(self.path, "ShellWiz")
