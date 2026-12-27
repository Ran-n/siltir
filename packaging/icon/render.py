#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/27 19:49:24.778060
Revised: 2026/12/27 19:49:24.778060

Draws the game's icon, a young plant on a mound of earth, and writes `assets/brand/siltir.ico` and `.png`.

Run it from the repository root after changing the drawing. It needs Pillow.
"""

import math
from pathlib import Path

from PIL import Image, ImageDraw

LARGE = 1024
SIZES = [16, 24, 32, 48, 64, 128, 256]


def leaf(draw: ImageDraw.ImageDraw, foot: tuple, tip: tuple, wide: float, colour: str) -> None:
    """Draws two arcs that meet at the foot and at the tip."""
    (x, y), (dx, dy) = foot, (tip[0] - foot[0], tip[1] - foot[1])
    long = math.hypot(dx, dy)
    side = (-dy / long, dx / long)
    steps = [step / 40 for step in range(41)]
    edge = [(x + dx * t, y + dy * t, math.sin(math.pi * t**0.8) * wide) for t in steps]
    left = [(px + side[0] * w, py + side[1] * w) for px, py, w in edge]
    right = [(px - side[0] * w, py - side[1] * w) for px, py, w in reversed(edge)]
    draw.polygon(left + right, fill=colour)
    draw.line([foot, (x + dx * 0.8, y + dy * 0.8)], fill="#2f6b2a", width=16)


def draw_icon() -> Image.Image:
    """The whole icon, large."""
    icon = Image.new("RGBA", (LARGE, LARGE))
    plate = Image.new("L", (LARGE, LARGE))
    ImageDraw.Draw(plate).rounded_rectangle((32, 32, 992, 992), 220, fill=255)
    scene = Image.new("RGBA", (LARGE, LARGE), "#8fcdf0")
    draw = ImageDraw.Draw(scene)
    draw.ellipse((620, 130, 830, 340), fill="#ffe08a")
    draw.ellipse((-260, 610, 1284, 1700), fill="#7cc04e")
    draw.ellipse((150, 690, 874, 1300), fill="#7a4a2b")
    draw.ellipse((210, 690, 814, 900), fill="#96603a")
    draw.line([(512, 780), (505, 620), (512, 430)], fill="#3f8a35", width=46, joint="curve")
    leaf(draw, (510, 560), (205, 330), 105, "#58a83f")
    leaf(draw, (510, 500), (800, 235), 110, "#6cc04a")
    icon.paste(scene, (0, 0), plate)
    return icon


def main() -> None:
    """Writes the icon in every size."""
    folder = Path("assets/brand")
    icon = draw_icon()
    icon.resize((512, 512), Image.LANCZOS).save(folder / "siltir.png")
    small = icon.resize((256, 256), Image.LANCZOS)
    small.save(folder / "siltir.ico", sizes=[(size, size) for size in SIZES])


if __name__ == "__main__":
    main()
