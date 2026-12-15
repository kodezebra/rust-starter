#!/usr/bin/env python3
"""Regenerate the app icon set from the orange-tile/N design.

Outputs (committed, so builds need no Python):
  crates/app-egui/assets/notes-starter.png          512px (runtime window icon)
  crates/app-egui/assets/notes-starter.ico          multi-size (Windows EXE/shortcuts)
  packaging/icons/hicolor/{48x48,256x256}/apps/notes-starter.png  (Linux desktop)

Requires Pillow and a bold sans font (Liberation Sans Bold or DejaVu Sans Bold).
"""

import os

from PIL import Image, ImageDraw, ImageFont

SIZE = 1024
ORANGE = (234, 123, 50, 255)  # palette accent family (screenshot orange)

FONT_CANDIDATES = [
    "/usr/share/fonts/liberation-sans-fonts/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono-Bold.ttf",
    "C:\\Windows\\Fonts\\arialbd.ttf",
]


def find_font(size: int) -> ImageFont.FreeTypeFont:
    for path in FONT_CANDIDATES:
        if os.path.exists(path):
            return ImageFont.truetype(path, size)
    raise SystemExit("no bold sans font found; install fonts-liberation or fonts-dejavu-core")


def master() -> Image.Image:
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    radius = 210
    draw.rounded_rectangle([0, 0, SIZE - 1, SIZE - 1], radius=radius, fill=ORANGE)
    # Gentle vertical shading toward the bottom edge, clipped to the tile.
    shade = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    sdraw = ImageDraw.Draw(shade)
    for y in range(SIZE // 2, SIZE):
        alpha = int(30 * (y - SIZE // 2) / (SIZE // 2))
        sdraw.line([(0, y), (SIZE, y)], fill=(120, 45, 0, alpha))
    tile = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(tile).rounded_rectangle([0, 0, SIZE - 1, SIZE - 1], radius=radius, fill=255)
    img.paste(Image.composite(shade, Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0)), tile),
              (0, 0), shade)
    # Bold white N, optically centred.
    font = find_font(640)
    draw = ImageDraw.Draw(img)
    draw.text((SIZE / 2, SIZE / 2 + 24), "N", font=font, fill=(255, 255, 255, 255),
              anchor="mm")
    return img


def main() -> None:
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    img = master()

    assets = os.path.join(root, "crates", "app-egui", "assets")
    os.makedirs(assets, exist_ok=True)
    img.resize((512, 512), Image.LANCZOS).save(os.path.join(assets, "notes-starter.png"))
    img.save(
        os.path.join(assets, "notes-starter.ico"),
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )

    for px in (48, 256):
        out_dir = os.path.join(root, "packaging", "icons", "hicolor", f"{px}x{px}", "apps")
        os.makedirs(out_dir, exist_ok=True)
        img.resize((px, px), Image.LANCZOS).save(os.path.join(out_dir, "notes-starter.png"))

    print("icons written")


if __name__ == "__main__":
    main()
