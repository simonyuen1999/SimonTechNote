#!/usr/bin/env python3
"""Generate AppIcon.icns for the app bundle (development helper)."""
import subprocess
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
SIZE = 1024
FONT = "/System/Library/Fonts/Hiragino Sans GB.ttc"
FONT_INDEX = 2  # Hiragino Sans GB W6

def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))

# Diagonal blue-to-peach background.
bg = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
start, end = (74, 122, 255), (255, 158, 122)
pixels = bg.load()
for y in range(SIZE):
    for x in range(SIZE):
        t = (x + y) / (2 * (SIZE - 1))
        r, g, b = lerp(start, end, t)
        pixels[x, y] = (r, g, b, 255)

# Rounded macOS-style icon mask.
mask = Image.new("L", (SIZE, SIZE), 0)
ImageDraw.Draw(mask).rounded_rectangle((32, 32, SIZE - 32, SIZE - 32), radius=232, fill=255)
icon = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
icon.paste(bg, (0, 0), mask)

draw = ImageDraw.Draw(icon, "RGBA")
# A faint inner highlight, without covering the gradient.
draw.rounded_rectangle((56, 56, SIZE - 56, SIZE - 56), radius=208, outline=(255, 255, 255, 90), width=6)

# Main character.
font = ImageFont.truetype(FONT, 470, index=FONT_INDEX)
text = "聲"
cx, cy = SIZE / 2, 420
draw.text((cx + 8, cy + 12), text, font=font, anchor="mm", fill=(18, 34, 80, 50))
draw.text((cx, cy), text, font=font, anchor="mm", fill=(255, 255, 255, 248))

# Tone contours: flat, rising, dipping, falling.
def tone(draw, ox, oy, kind):
    w, h = 100, 52
    color = (255, 255, 255, 235)
    width = 14
    if kind == "flat":
        draw.line((ox, oy + h / 2, ox + w, oy + h / 2), fill=color, width=width)
    elif kind == "rising":
        draw.line((ox, oy + h, ox + w, oy), fill=color, width=width)
    elif kind == "dipping":
        draw.line((ox, oy, ox + w / 2, oy + h), fill=color, width=width)
        draw.line((ox + w / 2, oy + h, ox + w, oy), fill=color, width=width)
    else:
        draw.line((ox, oy, ox + w, oy + h), fill=color, width=width)

base_y = 810
for i, kind in enumerate(("flat", "rising", "dipping", "falling")):
    tone(draw, 250 + i * 150, base_y, kind)

# Save an iconset and convert it to ICNS with iconutil.
iconset = ROOT / "assets" / "AppIcon.iconset"
iconset.mkdir(parents=True, exist_ok=True)
for name, size in {
    "icon_16x16.png": 16,
    "icon_16x16@2x.png": 32,
    "icon_32x32.png": 32,
    "icon_32x32@2x.png": 64,
    "icon_128x128.png": 128,
    "icon_128x128@2x.png": 256,
    "icon_256x256.png": 256,
    "icon_256x256@2x.png": 512,
    "icon_512x512.png": 512,
    "icon_512x512@2x.png": 1024,
}.items():
    icon.resize((size, size), Image.Resampling.LANCZOS).save(iconset / name)

icon.resize((512, 512), Image.Resampling.LANCZOS).save(ROOT / "assets" / "AppIcon-preview.png")
subprocess.run(
    [
        "iconutil",
        "-c",
        "icns",
        str(iconset),
        "-o",
        str(ROOT / "assets" / "AppIcon.icns"),
    ],
    check=True,
)
print("wrote", iconset)
print("wrote", ROOT / "assets" / "AppIcon.icns")
