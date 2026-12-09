#!/usr/bin/env python3
"""Subset a font to the characters another font covers, as WOFF2.

orangui ships Iosevka Aile cut down to JetBrains Mono's character set, so the
two faces cover the same text and the bundle stays small. Both are under the
SIL Open Font License; see assets/fonts/OFL-*.txt.

Every name record of SOURCE is kept, including its copyright and license
(name IDs 0, 13 and 14).

Usage: scripts/subset_font.py SOURCE REFERENCE OUT
    SOURCE     the full font (woff2, ttf or otf), e.g. IosevkaAile-Regular.woff2
               from the PkgWebFont-IosevkaAile release package
    REFERENCE  the font whose characters to keep, e.g. assets/fonts/jetbrains-mono-400.woff2 (this repo)
    OUT        where the subset goes, e.g. assets/fonts/iosevka-aile-400.woff2

Needs fontTools and brotli (pip install fonttools brotli).
"""

import sys

from fontTools import subset
from fontTools.ttLib import TTFont


def main() -> int:
    if len(sys.argv) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    source, reference, out = sys.argv[1:]
    keep = set(TTFont(reference).getBestCmap())
    font = TTFont(source)
    kept = len(keep & set(font.getBestCmap()))
    options = subset.Options()
    options.flavor = "woff2"
    options.layout_features = ["*"]
    # Keep every name record: the OFL requires the copyright (ID 0), and the
    # license description (ID 13) and URL (ID 14) travel with the font.
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.name_legacy = True
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=keep)
    subsetter.subset(font)
    # The subsetter keeps any code point that maps to a kept glyph, so a character
    # the reference lacks survives when it shares a glyph with one it has.
    for table in font["cmap"].tables:
        table.cmap = {u: g for u, g in table.cmap.items() if u in keep}
    font.flavor = "woff2"
    font.save(out)
    print(f"{out}: {kept} of the reference's {len(keep)} characters kept")
    return 0


if __name__ == "__main__":
    sys.exit(main())
