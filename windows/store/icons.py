#!/usr/bin/env python3
"""Draws the Microsoft Store package's pictures: icons.py <the .ico or .png> <folder>."""
import pathlib, sys
from PIL import Image

src, out = Image.open(sys.argv[1]), pathlib.Path(sys.argv[2])
if src.format == 'ICO':
    src.size = max(src.info['sizes'])
icon = src.convert('RGBA')
out.mkdir(parents=True, exist_ok=True)


def draw(name, w, h, part):
    side = round(min(w, h) * part)
    canvas = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    small = icon.resize((side, side), Image.LANCZOS)
    canvas.alpha_composite(small, ((w - side) // 2, (h - side) // 2))
    canvas.save(out / f'{name}.png', optimize=True)


for scale in (100, 200):
    z = scale / 100
    draw(f'Square44x44Logo.scale-{scale}', round(44 * z), round(44 * z), 1)
    draw(f'Square150x150Logo.scale-{scale}', round(150 * z), round(150 * z), .6)
    draw(f'Wide310x150Logo.scale-{scale}', round(310 * z), round(150 * z), .6)
    draw(f'StoreLogo.scale-{scale}', round(50 * z), round(50 * z), 1)
# The taskbar and Start: nothing behind the icon, on dark and on light.
for size in (16, 24, 32, 48, 256):
    for form in ('', '_altform-unplated', '_altform-lightunplated'):
        draw(f'Square44x44Logo.targetsize-{size}{form}', size, size, 1)
