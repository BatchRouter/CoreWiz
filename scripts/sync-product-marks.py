#!/usr/bin/env python3
"""Import DesignWiz product marks into CoreWiz's site and README, and into the desktop crate of DesignWiz."""

import argparse
from base64 import b64encode
from io import BytesIO
import json
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory


CORE = Path(__file__).resolve().parents[1]
RESOLUTIONS = (16, 32, 64, 128, 256)
WEB_ONLY = {"designwiz", "wiz-tools"}
CARDS = {
    "social-card.html": ("site/assets/social-card.png", 1200, 630),
    "workspace.html": ("docs/media/readme.png", 1200, 568),
}


def product_sources(design):
    inventory = json.loads((CORE / "repositories.json").read_text(encoding="utf-8"))
    products = inventory["projects"] + inventory["previewProjects"]
    names = {product["name"].lower() for product in products} | {"corewiz", "wiz-tools"}
    return [design / "marks" / f"{name}.svg" for name in sorted(names)]


def svg_outputs(sources):
    for source in sources:
        svg = source.read_bytes().replace(b"\r\n", b"\n")
        yield CORE / "presentation" / "marks" / source.name, svg
        yield CORE / "site" / "assets" / source.name, svg
        if source.stem == "corewiz":
            yield CORE / ".github" / "wiz-mark.svg", svg


def png_bytes(image):
    with BytesIO() as data:
        image.save(data, format="PNG", optimize=True)
        return data.getvalue()


def raster_outputs(design, browser, sources):
    from PIL import Image

    rasterize = runpy.run_path(str(design / "marks" / "export.py"))["rasterize"]
    native = design / "crates" / "wiz-ui" / "src" / "marks"
    for name, image in rasterize(browser, sources):
        if name in WEB_ONLY:
            continue
        for size in RESOLUTIONS:
            raster = image.resize((size, size), Image.Resampling.LANCZOS)
            data = png_bytes(raster)
            yield native / f"{name}-{size}.png", data
            if name == "corewiz" and size == 128:
                yield CORE / "site" / "assets" / "corewiz-mark.png", data


def data_url(mime_type, contents):
    return f"data:{mime_type};base64,{b64encode(contents).decode('ascii')}"


def card_outputs(browser, mark):
    from PIL import Image

    presentation = CORE / "presentation"
    font = (presentation / "fonts" / "wiz-inter.woff2").read_bytes()
    with TemporaryDirectory(prefix="corewiz-cards-") as directory:
        root = Path(directory)
        for template, (target, width, height) in CARDS.items():
            source = (presentation / "cards" / template).read_text(encoding="utf-8")
            source = source.replace("@mark@", data_url("image/svg+xml", mark))
            source = source.replace("@font@", data_url("font/woff2", font))
            html = root / template
            png = html.with_suffix(".png")
            html.write_text(source, encoding="utf-8")
            result = subprocess.run(
                [str(browser), "--headless=new", "--no-first-run", "--disable-background-networking",
                 "--disable-gpu", "--force-device-scale-factor=1", "--hide-scrollbars",
                 f"--window-size={width},{height}", f"--user-data-dir={root / 'browser'}",
                 f"--screenshot={png}", html.as_uri()],
                timeout=60, capture_output=True, check=True,
            )
            if not png.is_file():
                raise RuntimeError(result.stderr.decode(errors="replace"))
            with Image.open(png) as image:
                if image.size != (width, height):
                    raise ValueError(f"{template} rendered at {image.size} instead of {(width, height)}")
                yield CORE / target, png_bytes(image.convert("RGB"))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--design", required=True, type=Path, help="DesignWiz checkout")
    parser.add_argument("--browser", type=Path, help="Chromium or Chrome executable")
    parser.add_argument("--svg-only", action="store_true", help="refresh only the SVG copies")
    parser.add_argument("--check", action="store_true", help="report drift without writing")
    args = parser.parse_args(argv)
    if not args.svg_only and args.browser is None:
        parser.error("--browser is required unless you use --svg-only")

    design = args.design.resolve()
    sources = product_sources(design)
    outputs = dict(svg_outputs(sources))
    if not args.svg_only:
        browser = args.browser.resolve()
        outputs.update(raster_outputs(design, browser, sources))
        outputs.update(card_outputs(browser, outputs[CORE / ".github" / "wiz-mark.svg"]))

    changed = []
    for target, data in outputs.items():
        existing = target.read_bytes() if target.is_file() else None
        if args.check and existing is not None and target.suffix == ".svg":
            existing = existing.replace(b"\r\n", b"\n")
        if existing == data:
            continue
        changed.append(target)
        print(f"{'Drift' if args.check else 'Updated'}: {target.relative_to(CORE if target.is_relative_to(CORE) else design)}")
        if not args.check:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
    result = "differ" if args.check else "updated"
    print(f"Checked {len(outputs)} marks and branded assets; {len(changed)} {result}.")
    return int(args.check and bool(changed))


if __name__ == "__main__":
    raise SystemExit(main())
