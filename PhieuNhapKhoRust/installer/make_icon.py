"""Generate a warehouse receipt icon without third-party packages.

This script is project tooling written for this application; it is not an
untrusted download. Run with Python's isolated mode from a safe directory.
"""
from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets"
SIZES = (16, 24, 32, 48, 64, 128, 256)


def blend(background, foreground, alpha):
    return tuple(round(b * (255 - alpha) / 255 + f * alpha / 255) for b, f in zip(background, foreground))


def polygon(points, size, scale):
    """Return a scanline polygon rasterizer."""
    scaled = [(x * scale, y * scale) for x, y in points]
    min_y = max(0, int(min(y for _, y in scaled)))
    max_y = min(size - 1, int(max(y for _, y in scaled)) + 1)
    rows = {}
    for y in range(min_y, max_y + 1):
        py = y + 0.5
        intersections = []
        for index, (x1, y1) in enumerate(scaled):
            x2, y2 = scaled[(index + 1) % len(scaled)]
            if y1 == y2:
                continue
            if min(y1, y2) <= py < max(y1, y2):
                intersections.append(x1 + (py - y1) * (x2 - x1) / (y2 - y1))
        intersections.sort()
        for left, right in zip(intersections[::2], intersections[1::2]):
            for x in range(max(0, int(left + 0.5)), min(size, int(right + 0.5) + 1)):
                rows.setdefault(y, set()).add(x)
    return rows


def draw_icon(size):
    # Draw at 4x resolution and downsample for smooth, correctly rounded corners.
    factor = 4
    large_size = size * factor
    scale = large_size / 256.0
    blue = (37, 99, 235, 255)
    dark_blue = (30, 58, 138, 255)
    white = (255, 255, 255, 255)
    amber = (217, 119, 6, 255)
    gold = (251, 191, 36, 255)
    light_gold = (253, 230, 138, 255)
    pixels = [[(0, 0, 0, 0) for _ in range(large_size)] for _ in range(large_size)]

    def paint(points, color):
        for y, xs in polygon(points, large_size, scale).items():
            for x in xs:
                pixels[y][x] = color

    radius = 56 * scale
    for y in range(large_size):
        for x in range(large_size):
            px, py = x + 0.5, y + 0.5
            left, right = 8 * scale, 248 * scale
            top, bottom = 8 * scale, 248 * scale
            nearest_x = min(max(px, left + radius), right - radius)
            nearest_y = min(max(py, top + radius), bottom - radius)
            if (px - nearest_x) ** 2 + (py - nearest_y) ** 2 > radius ** 2:
                continue
            t = min(1.0, max(0.0, (px + py - 16 * scale) / (464 * scale)))
            pixels[y][x] = blend(blue, dark_blue, round(t * 255))

    paint([(58, 119), (128, 84), (198, 119), (128, 154)], light_gold)
    paint([(58, 119), (128, 154), (128, 224), (58, 189)], gold)
    paint([(198, 119), (128, 154), (128, 224), (198, 189)], amber)
    paint([(50, 153), (88, 153), (110, 175), (88, 197), (50, 197)], white)
    paint([(40, 193), (114, 193), (114, 205), (40, 205)], (191, 219, 254, 255))

    # Box each output pixel from its 4x4 supersampled source pixels.
    raw_pixels = []
    for y in range(size):
        row = []
        for x in range(size):
            samples = [pixels[y * factor + dy][x * factor + dx]
                       for dy in range(factor) for dx in range(factor)]
            alpha = round(sum(pixel[3] for pixel in samples) / len(samples))
            if alpha == 0:
                row.append((0, 0, 0, 0))
                continue
            channels = []
            for channel in range(3):
                value = sum(pixel[channel] * pixel[3] for pixel in samples) / max(1, sum(pixel[3] for pixel in samples))
                channels.append(round(value))
            row.append((*channels, alpha))
        raw_pixels.append(row)
    pixels = raw_pixels

    raw = bytearray()
    for row in pixels:
        raw.append(0)
        for red, green, blue, alpha in row:
            raw.extend((red, green, blue, alpha))

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
    png += chunk(b"IEND", b"")
    return png


def make_ico(images):
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries = bytearray()
    payload = bytearray()
    for size, png in images:
        entries.extend(struct.pack("<BBBBHHII", size if size < 256 else 0, size if size < 256 else 0,
                                   0, 0, 1, 32, len(png), offset))
        payload.extend(png)
        offset += len(png)
    return header + bytes(entries) + bytes(payload)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    images = []
    for size in SIZES:
        png = draw_icon(size)
        (OUT / f"warehouse-icon-{size}.png").write_bytes(png)
        images.append((size, png))
    (OUT / "warehouse-icon.png").write_bytes(images[-1][1])
    (OUT / "warehouse-icon.ico").write_bytes(make_ico(images))
    print(f"Created {OUT / 'warehouse-icon.ico'}")


if __name__ == "__main__":
    main()
