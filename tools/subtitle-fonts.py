#!/usr/bin/env python3
"""Writes the fonts drawn subtitles can be in besides Inter, cut to what subtitles use, and Inter-More: what the app's own
Inter hasn't got (it only has Western European letters), which stands in for any glyph a font lacks. All under the SIL
Open Font License, from github.com/google/fonts (ofl/firasans, ofl/nunito, ofl/notoserif, ofl/inter, ofl/notosanssymbols):

    tools/subtitle-fonts.py <folder with FiraSans-SemiBold.ttf and Nunito-, NotoSerif-, Inter- and Symbols-var.ttf> assets/fonts

Needs fontTools (pip install fonttools).
"""
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

# Latin with every accent of the languages Crunchyroll has (Vietnamese too), Greek, Cyrillic, and the signs subtitles use
UNICODES = [(0x20, 0x7E), (0xA0, 0x17F), (0x192, 0x192), (0x1A0, 0x1A1), (0x1AF, 0x1B0), (0x218, 0x21B), (0x300, 0x303),
            (0x309, 0x309), (0x323, 0x323), (0x384, 0x3CE), (0x400, 0x45F), (0x490, 0x491), (0x1EA0, 0x1EF9),
            (0x2010, 0x2026), (0x2030, 0x2033), (0x2039, 0x203A), (0x20AC, 0x20AC), (0x2122, 0x2122), (0x2190, 0x2193),
            (0x2212, 0x2212), (0x2669, 0x266F)]
SOURCES = {
    'FiraSans-SemiBold': ('FiraSans-SemiBold.ttf', None),
    'Nunito-Bold': ('Nunito-var.ttf', {'wght': 700}),
    'NotoSerif-SemiBold': ('NotoSerif-var.ttf', {'wght': 600, 'wdth': 100}),
    'Inter-More': ('Inter-var.ttf', {'wght': 600, 'opsz': 14}),
    # the notes around songs, which none of the others has
    'NotoSansSymbols-SemiBold': ('Symbols-var.ttf', {'wght': 600}),
}


def coverage(font):
    has = set(font.getBestCmap())
    blocks = {'latin': (0x20, 0x17F), 'vietnamese': (0x1EA0, 0x1EF9), 'greek': (0x388, 0x3CE), 'cyrillic': (0x400, 0x45F)}
    return ', '.join(f'{name} {sum(c in has for c in range(a, b + 1))}/{b - a + 1}' for name, (a, b) in blocks.items()) + (' ♪' if 0x266A in has else '')


def main():
    source, out = map(Path, sys.argv[1:3])
    for name, (file, axes) in SOURCES.items():
        font = TTFont(source / file)
        if axes:
            font = instancer.instantiateVariableFont(font, axes)
        options = subset.Options(layout_features=['kern'], hinting=False, legacy_kern=True, name_IDs=[0, 1, 2, 4, 6, 13, 14])
        cut = subset.Subsetter(options)
        cut.populate(unicodes=[c for a, b in UNICODES for c in range(a, b + 1)])
        cut.subset(font)
        font.save(out / f'{name}.ttf')
        print(f'{name}: {(out / f"{name}.ttf").stat().st_size} bytes, {coverage(font)}')


if __name__ == '__main__':
    main()
