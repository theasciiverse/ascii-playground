# The order sort() in src/modules/sort.js gives a string of chars: by ink
# coverage, densest first, drawn at 32 px. Used for circle.rs, whose JS sorts
# its chars at start in the playground's font.
#   python3 asciiverse/inksort.py '/\\MXYZabc!?=-. '
import sys
from PIL import Image, ImageDraw, ImageFont
f = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', 32)
for chars in sys.argv[1:]:
    lst = []
    for c in chars:
        im = Image.new('L', (64, 64), 0); d = ImageDraw.Draw(im)
        d.text((32, 32), c, font=f, fill=255, anchor='mm')
        lst.append((c, sum(im.tobytes())))
    lst.sort(key=lambda e: -e[1])  # stable, densest first
    print(repr(''.join(c for c, _ in lst)))
