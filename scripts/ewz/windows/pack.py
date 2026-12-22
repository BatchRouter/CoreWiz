"""Stage the Windows preview ZIP without including test data or graphics drivers."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import zipfile

TARGET = "x86_64-pc-windows-msvc"
FONT_LICENSES = ("Hack-Regular.txt", "OFL.txt", "UFL.txt", "emoji-icon-font-mit-license.txt")
COMMON = {"LICENSE", "NOTICE", "README.md", "notices/CoreWiz-LICENSE.txt",
          "notices/Inter-LICENSE.txt", "notices/wiz-ui-NOTICE.txt", "notices/dependency-versions.txt",
          *("notices/egui-" + name for name in FONT_LICENSES)}
SHELL = {"ShellWiz.exe", "FileWiz.exe", "KeyWiz.exe", "ShellWizSetup.exe",
         "notices/FileWiz-NOTICE.txt", "notices/KeyWiz-NOTICE.txt",
         "notices/icon-licenses.txt", "notices/shellwiz.svg"}
GUIDES = {".github/wiz-mark.svg", "CONTRIBUTING.md", "SECURITY.md", "docs/assets/app-preview.png"}


def verify_zip(path, product):
    expected = COMMON | (SHELL if product == "ShellWiz" else GUIDES | {product + ".exe"})
    with zipfile.ZipFile(path) as archive:
        folders = {parent.as_posix() + "/" for path in expected for parent in Path(path).parents
                   if str(parent) != "."}
        files = []
        for info in archive.infolist():
            if info.is_dir():
                if info.filename not in folders or info.file_size:
                    raise ValueError("Unexpected preview directory")
                folders.remove(info.filename)
            else:
                files.append(info)
        if len(files) != len(expected) or {i.filename for i in files} != expected:
            raise ValueError(f"Unexpected preview contents for {product}")
        for info in files:
            data = archive.read(info)
            if not data:
                raise ValueError(f"Empty {info.filename}")
            if info.filename.endswith(".exe"):
                if len(data) < 64 or data[:2] != b"MZ":
                    raise ValueError("Invalid Windows executable")
                offset, = struct.unpack_from("<I", data, 60)
                if data[offset:offset + 6] != b"PE\0\0\x64\x86":
                    raise ValueError("Expected Windows x64")


def standalone(product, root, binary, packages, archive):
    def package_dir(name):
        package, = (p for p in packages if p["name"] == name)
        return Path(package["manifest_path"]).parent

    ui = package_dir("wiz-ui")
    fonts = package_dir("epaint_default_fonts") / "fonts"
    files = {f: root / f for f in GUIDES | {"LICENSE", "NOTICE"}}
    files.update({product + ".exe": binary, "notices/CoreWiz-LICENSE.txt": ui.parents[1] / "LICENSE",
                  "notices/Inter-LICENSE.txt": ui / "fonts/Inter-LICENSE.txt",
                  "notices/wiz-ui-NOTICE.txt": ui / "NOTICE"})
    for filename in FONT_LICENSES:
        files["notices/egui-" + filename] = fonts / filename
    versions = []
    for p in packages:
        license_name = p["license"] or ("See CoreWiz-LICENSE.txt" if p["name"] == "wiz-ui" else None)
        if not license_name:
            raise ValueError(f"Review license for {p['name']}")
        versions.append(f"{p['name']} {p['version']}  {license_name}  {p['repository'] or ''}".rstrip())
    readme = (root / "README.md").read_text(encoding="utf-8")
    start = readme.index("## Quick start")
    guide = f"# {product} for Windows x64\n\nExtract all files and open {product}.exe.\n\n" + readme[start:]
    contents = {name: path.read_bytes() for name, path in files.items()}
    contents["README.md"] = guide.encode("utf-8")
    contents["notices/dependency-versions.txt"] = ("\n".join(sorted(versions)) + "\n").encode("utf-8")
    with zipfile.ZipFile(archive, "x") as z:
        for name, data in sorted(contents.items()):
            z.writestr(zipfile.ZipInfo(name), data, compress_type=zipfile.ZIP_DEFLATED)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("product", choices=("FileWiz", "KeyWiz", "ShellWiz"))
    product = parser.parse_args().product
    root = Path.cwd()
    out = root / "preview"
    out.mkdir()
    archive = out / f"{product}-windows-x64.zip"
    if product == "ShellWiz":
        source = root / "dist" / archive.name
        archive.write_bytes(source.read_bytes())
    else:
        binary = root / "target" / TARGET / "release" / (product.lower() + ".exe")
        if product == "KeyWiz":
            subprocess.run([binary, "--self-check"], check=True, timeout=60)
        else:
            (root / "evidence").mkdir(exist_ok=True)
            subprocess.run([binary, root, "--verify-files"], check=True, timeout=90)
        metadata = subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1",
                                            "--filter-platform", TARGET])
        standalone(product, root, binary, json.loads(metadata)["packages"], archive)
    verify_zip(archive, product)
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    (out / "SHA256SUMS").write_bytes(f"{digest}  {archive.name}\n".encode("ascii"))


if __name__ == "__main__":
    main()
