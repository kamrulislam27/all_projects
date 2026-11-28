from __future__ import annotations

import os
import struct
import zlib

BG = (0, 0, 0, 0)
BLUE = (114, 135, 253, 255)
WHITE = (230, 230, 240, 255)


def png_chunk(kind: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(kind + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", crc)


def png_image(size: int, pixels: list[list[tuple[int, int, int, int]]]) -> bytes:
    raw = bytearray()
    for row in pixels:
        raw.append(0)
        for r, g, b, a in row:
            raw += bytes((r, g, b, a))

    ihdr = struct.pack(">IIBBBB", size, size, 8, 6, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + png_chunk(b"IHDR", ihdr)
        + png_chunk(b"IDAT", zlib.compress(raw, 9))
        + png_chunk(b"IEND", b"")
    )


def outside_rounded(x: int, y: int, size: int, radius: int) -> bool:
    if x < radius and y < radius:
        return (x - radius) * (x - radius) + (y - radius) * (y - radius) > radius * radius
    if x >= size - radius and y < radius:
        return (x - (size - radius - 1)) * (x - (size - radius - 1)) + (y - radius) * (y - radius) > radius * radius
    if x < radius and y >= size - radius:
        return (x - radius) * (x - radius) + (y - (size - radius - 1)) * (y - (size - radius - 1)) > radius * radius
    if x >= size - radius and y >= size - radius:
        return (
            (x - (size - radius - 1)) * (x - (size - radius - 1))
            + (y - (size - radius - 1)) * (y - (size - radius - 1))
            > radius * radius
        )
    return False


def draw_icon(size: int) -> list[list[tuple[int, int, int, int]]]:
    radius = max(2, int(size * 0.24))
    star_radius = max(1, int(size * 0.30))
    center = (size - 1) / 2.0
    pixels: list[list[tuple[int, int, int, int]]] = []

    for y in range(size):
        row: list[tuple[int, int, int, int]] = []
        for x in range(size):
            if outside_rounded(x, y, size, radius):
                row.append(BG)
            elif abs(x - center) + abs(y - center) <= star_radius:
                row.append(WHITE)
            else:
                row.append(BLUE)
        pixels.append(row)

    return pixels


def make_ico(path: str, sizes: tuple[int, ...] = (16, 32, 48, 256)) -> None:
    images: list[bytes] = []
    for size in sizes:
        images.append(png_image(size, draw_icon(size)))

    header = struct.pack("<HHH", 0, 1, len(images))
    entries: list[bytes] = []
    offset = len(header)

    for size, image in zip(sizes, images):
        width = 0 if size >= 256 else size
        height = 0 if size >= 256 else size
        entries.append(struct.pack("<BBBHHII", width, height, 0, 1, 32, len(image), offset))
        offset += len(image)

    data = header + b"".join(entries) + b"".join(images)
    with open(path, "wb") as handle:
        handle.write(data)


def main() -> None:
    output = os.path.join(os.path.dirname(os.path.dirname(__file__)), "assets", "nova.ico")
    os.makedirs(os.path.dirname(output), exist_ok=True)
    make_ico(output)
    print(output)


if __name__ == "__main__":
    main()
