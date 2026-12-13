"""Build the desktop apps' Inter subset from the websites' variable WOFF2.

Usage: python build.py INPUT.woff2 OUTPUT.ttf  (needs fonttools and brotli)
"""

import io
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

UNICODES = (
    list(range(0x20, 0x7F))
    + list(range(0xA0, 0x180))
    + list(range(0x2010, 0x2027))
    + [0x2030, 0x2039, 0x203A, 0x2044, 0x20AC, 0x2122, 0x2116, 0x2212]
    + [0x2190, 0x2191, 0x2192, 0x2193, 0x21E7, 0x2303, 0x2318, 0x2325, 0x25CF, 0x2713]
)


def main(source: str, target: str) -> None:
    font = TTFont(source, recalcTimestamp=False)
    font.flavor = None
    font = instancer.instantiateVariableFont(font, {"opsz": 14, "wght": (400, 400, 750)})
    # Reload eagerly: the subsetter needs every table decoded.
    buffer = io.BytesIO()
    font.save(buffer)
    buffer.seek(0)
    font = TTFont(buffer, lazy=False, recalcTimestamp=False)
    options = subset.Options()
    options.layout_features = ["kern"]
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.notdef_outline = True
    options.hinting = False
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=UNICODES)
    subsetter.subset(font)
    font.save(target)


if __name__ == "__main__":
    main(*sys.argv[1:])
