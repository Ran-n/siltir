#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/27 19:49:24.778060
Revised: 2026/12/28 02:18:32.489808

Writes `assets/brand/siltir.ico` and `.png` from the drawing in `assets/brand/siltir.svg`.

Run it from the repository root after changing the drawing. It needs Pillow, and Inkscape on the PATH.
"""

import subprocess
import tempfile
from pathlib import Path

from PIL import Image

BRAND = Path("assets/brand")
LARGE = 1024
SIZES = [16, 24, 32, 48, 64, 128, 256]


def draw_icon(folder: Path) -> Image.Image:
    """The whole icon, large."""
    picture = folder / "icon.png"
    size = ["--export-width", str(LARGE), "--export-height", str(LARGE)]
    command = ["inkscape", str(BRAND / "siltir.svg"), "--export-filename", str(picture), *size]
    subprocess.run(command, check=True, capture_output=True)
    with Image.open(picture) as drawn:
        return drawn.convert("RGBA")


def main() -> None:
    """Writes the icon in every size."""
    with tempfile.TemporaryDirectory() as folder:
        icon = draw_icon(Path(folder))
    icon.resize((512, 512), Image.LANCZOS).save(BRAND / "siltir.png")
    small = icon.resize((256, 256), Image.LANCZOS)
    small.save(BRAND / "siltir.ico", sizes=[(size, size) for size in SIZES])


if __name__ == "__main__":
    main()
