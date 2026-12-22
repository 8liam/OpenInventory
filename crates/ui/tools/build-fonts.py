"""Cuts the app's fonts out of the upstream variable fonts.

GPUI starts with no fonts in the browser, so the app ships its own. Each file here is one weight,
reduced to the characters the app can show. Characters outside these ranges (Chinese names, emoji)
are drawn by the browser or by the system's own fonts.

    pip install fonttools
    python3 build-fonts.py <folder with inter.ttf, jbmono.ttf and newsreader.ttf> ../assets/fonts

The three come from github.com/google/fonts: ofl/inter, ofl/jetbrainsmono and ofl/newsreader.
"""

import sys
from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

LATIN = [*range(0x20, 0x7F), *range(0xA0, 0x180)]
PUNCTUATION = [*range(0x2010, 0x2027), 0x202F, 0x2030, 0x2032, 0x2033, 0x2039, 0x203A, 0x2122, 0x2212, 0x2605]
CURRENCY = [*range(0x20A0, 0x20C1)]
GREEK_AND_CYRILLIC = [*range(0x370, 0x400), *range(0x400, 0x530)]
TEXT = LATIN + PUNCTUATION + CURRENCY + GREEK_AND_CYRILLIC
FIGURES = LATIN + PUNCTUATION + CURRENCY
FEATURES = ["kern", "mark", "mkmk", "ccmp", "locl", "calt", "tnum", "cv11", "ss01"]

FONTS = [
    ("inter.ttf", "Inter-Regular.ttf", {"opsz": 14, "wght": 400}, TEXT),
    ("inter.ttf", "Inter-Medium.ttf", {"opsz": 14, "wght": 500}, TEXT),
    ("inter.ttf", "Inter-SemiBold.ttf", {"opsz": 14, "wght": 600}, TEXT),
    ("jbmono.ttf", "JetBrainsMono-Regular.ttf", {"wght": 400}, FIGURES),
    ("jbmono.ttf", "JetBrainsMono-Medium.ttf", {"wght": 500}, FIGURES),
    ("newsreader.ttf", "Newsreader-Regular.ttf", {"opsz": 72, "wght": 400}, FIGURES),
]


def cut(source: Path, target: Path, axes: dict[str, float], characters: list[int]) -> None:
    font = instantiateVariableFont(TTFont(source), axes, updateFontNames=True)
    options = Options(layout_features=FEATURES, name_IDs=["*"], hinting=False)
    subsetter = Subsetter(options)
    subsetter.populate(unicodes=characters)
    subsetter.subset(font)
    font.save(target)


def main() -> None:
    source, target = Path(sys.argv[1]), Path(sys.argv[2])
    for name, output, axes, characters in FONTS:
        cut(source / name, target / output, axes, characters)


main()
