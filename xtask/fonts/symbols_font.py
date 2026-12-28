"""oXySol Symbols: the glyphs of the game without any text.

A terminal asks this font only for characters that the font of the player does not have, so it maps
the code points of the glyphs and nothing else: no letter, no digit, no space and no box drawing.
Nothing in it comes from the base font of oXySol Mono, so it has the MIT licence of the artwork.
"""

from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

UPM = 2048
ADVANCE = 1200
ASCENT = 1900
DESCENT = 480
FAMILY = "oXySol Symbols"
POSTSCRIPT_NAME = "oXySolSymbols-Regular"
VERSION = "Version 1.000"
LICENSE = Path(__file__).resolve().parents[2] / "LICENSE"
NOTDEF_FRAME = ((100, 0, 1100, 1400), (250, 150, 950, 1250))
PANOSE_LATIN_TEXT = 2
PANOSE_MONOSPACED = 9
# Windows lists a font under a character set; without one, GDI takes a font of private characters
# for an old symbol font and moves its code points.
CODE_PAGE_LATIN_1 = 1
USE_TYPO_METRICS_AND_REGULAR = (1 << 7) | (1 << 6)


def notdef_glyph():
    """An empty frame, which only a program that uses this font for its text ever shows."""
    pen = TTGlyphPen(None)
    (x0, y0, x1, y1), (a0, b0, a1, b1) = NOTDEF_FRAME
    for corners in (
        ((x0, y0), (x0, y1), (x1, y1), (x1, y0)),
        ((a0, b0), (a1, b0), (a1, b1), (a0, b1)),
    ):
        pen.moveTo(corners[0])
        for corner in corners[1:]:
            pen.lineTo(corner)
        pen.closePath()
    return pen.glyph()


def names():
    license_text = LICENSE.read_text(encoding="utf-8").strip()
    owner = next(line for line in license_text.splitlines() if line.startswith("Copyright"))
    return {
        "copyright": owner,
        "familyName": FAMILY,
        "styleName": "Regular",
        "uniqueFontIdentifier": f"{POSTSCRIPT_NAME};oXySol build",
        "fullName": f"{FAMILY} Regular",
        "version": VERSION,
        "psName": POSTSCRIPT_NAME,
        "typographicFamily": FAMILY,
        "typographicSubfamily": "Regular",
        "licenseDescription": license_text,
        "licenseInfoURL": "https://opensource.org/license/mit",
    }


def build_symbols(path, glyphs, created):
    """Writes the font; `created` is a fixed date, so that two builds give the same bytes."""
    outlines = {".notdef": notdef_glyph()}
    outlines.update({name: glyph for name, _, glyph in glyphs})
    builder = FontBuilder(UPM, isTTF=True)
    builder.setupGlyphOrder(list(outlines))
    builder.setupCharacterMap({code_point: name for name, code_point, _ in glyphs})
    builder.setupGlyf(outlines)
    table = builder.font["glyf"]
    builder.setupHorizontalMetrics(
        {name: (ADVANCE, table[name].xMin if table[name].numberOfContours else 0) for name in outlines}
    )
    builder.setupHorizontalHeader(ascent=ASCENT, descent=-DESCENT, lineGap=0)
    builder.setupNameTable(names())
    builder.setupOS2(
        sTypoAscender=ASCENT,
        sTypoDescender=-DESCENT,
        sTypoLineGap=0,
        usWinAscent=ASCENT,
        usWinDescent=DESCENT,
        xAvgCharWidth=ADVANCE,
        fsSelection=USE_TYPO_METRICS_AND_REGULAR,
        fsType=0,
        version=4,
        ulCodePageRange1=CODE_PAGE_LATIN_1,
    )
    os2 = builder.font["OS/2"]
    os2.panose.bFamilyType = PANOSE_LATIN_TEXT
    os2.panose.bProportion = PANOSE_MONOSPACED
    os2.recalcUnicodeRanges(builder.font)
    builder.setupPost(isFixedPitch=1)
    builder.updateHead(created=created, modified=created, fontRevision=1.0)
    builder.font.recalcTimestamp = False
    builder.save(path)
