#!/usr/bin/env python3
"""Convert the canonical square logo to desktop and PortableApps icon formats."""
import io
import struct
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "docs/images/Logo.png"
PORTABLE = ROOT / "packaging/portableapps"
FLATPAK = ROOT / "packaging/flatpak"

def bitmap(image, bits):
    """Build a Windows icon DIB with a transparency mask and, for 8-bit, a palette."""
    size = image.width
    rgba = image.convert("RGBA")
    mask = bytearray()
    for y in reversed(range(size)):
        row = bytearray(((size + 31) // 32) * 4)
        for x in range(size):
            if rgba.getpixel((x, y))[3] < 128:
                row[x // 8] |= 128 >> (x % 8)
        mask.extend(row)
    if bits == 8:
        indexed = rgba.convert("RGB").quantize(colors=256)
        palette = indexed.getpalette()
        palette.extend([0] * (768 - len(palette)))
        colors = bytes(channel for i in range(0, 768, 3)
                       for channel in (palette[i + 2], palette[i + 1], palette[i], 0))
        raw = indexed.tobytes()
        stride = (size + 3) // 4 * 4
        pixels = b"".join(raw[y * size:(y + 1) * size] + bytes(stride - size)
                          for y in reversed(range(size)))
    else:
        colors = b""
        raw = rgba.tobytes("raw", "BGRA")
        stride = size * 4
        pixels = b"".join(raw[y * stride:(y + 1) * stride] for y in reversed(range(size)))
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, bits, 0,
                         len(pixels) + len(mask), 0, 0, 256 if bits == 8 else 0, 0)
    return header + colors + pixels + mask

def main():
    image = Image.open(SOURCE).convert("RGBA")
    assert image.size == (512, 512)
    image.save(ROOT / "assets/Icon.png")
    for size in (16, 32, 75, 128):
        image.resize((size, size), Image.Resampling.LANCZOS).save(PORTABLE / f"appicon_{size}.png")
    for size in (128, 256):
        image.resize((size, size), Image.Resampling.LANCZOS).save(FLATPAK / f"icon-{size}.png")
    frames = []
    for size in (16, 32, 48):
        scaled = image.resize((size, size), Image.Resampling.LANCZOS)
        for bits in (8, 32):
            frames.append((size, bits, bitmap(scaled, bits)))
    png = io.BytesIO()
    image.resize((256, 256), Image.Resampling.LANCZOS).save(png, format="PNG")
    frames.append((256, 32, png.getvalue()))
    # Store six required bitmap entries plus the optional 256px alpha PNG.
    header = struct.pack("<HHH", 0, 1, len(frames))
    offset = len(header) + 16 * len(frames)
    directory = bytearray()
    data = bytearray()
    for size, bits, content in frames:
        directory.extend(struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0,
                                     1, bits, len(content), offset))
        data.extend(content)
        offset += len(content)
    ico = header + directory + data
    (ROOT / "docs/images/Logo.ico").write_bytes(ico)
    (PORTABLE / "appicon.ico").write_bytes(ico)

if __name__ == "__main__":
    main()
