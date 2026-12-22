"""Makes the font files for pictures that are compared with the reference.

React's pictures were taken on a Linux machine that has neither the system font nor the web fonts
the app names, so they show DejaVu and Liberation. With those files under our fonts' names, what is
left to compare is the layout.

    python3 crates/ui/tools/stand-in-fonts.py <new folder>
"""

import sys
from pathlib import Path

from fontTools.ttLib import TTFont

DEJAVU = Path("/usr/share/fonts/truetype/dejavu")
LIBERATION = Path("/usr/share/fonts/truetype/liberation")
# File: the font to put there, its family's new name, and its weight.
FONTS = {
    "Inter-Regular.ttf": (DEJAVU / "DejaVuSans.ttf", "Inter", 400),
    "Inter-Medium.ttf": (DEJAVU / "DejaVuSans.ttf", "Inter", 500),
    "Inter-SemiBold.ttf": (DEJAVU / "DejaVuSans-Bold.ttf", "Inter", 600),
    "JetBrainsMono-Regular.ttf": (DEJAVU / "DejaVuSansMono.ttf", "JetBrains Mono", 400),
    "JetBrainsMono-Medium.ttf": (DEJAVU / "DejaVuSansMono.ttf", "JetBrains Mono", 500),
    "Newsreader-Regular.ttf": (LIBERATION / "LiberationSerif-Regular.ttf", "Newsreader", 400),
}
FAMILY_NAMES = (1, 16)
OTHER_NAMES = (3, 4, 6)
STYLE_NAMES = (2, 17)

folder = Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)
for file, (source, family, weight) in FONTS.items():
    font = TTFont(source)
    names = font["name"]
    for record in list(names.names):
        if record.nameID in FAMILY_NAMES:
            record.string = family
        elif record.nameID in STYLE_NAMES:
            record.string = str(weight)
        elif record.nameID in OTHER_NAMES:
            record.string = f"{family}-{weight}".replace(" ", "")
    font["OS/2"].usWeightClass = weight
    font.save(folder / file)
    print(f"{file}: {source.name}")
