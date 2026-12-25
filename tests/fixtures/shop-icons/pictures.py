"""The pictures the AVIF files are made of. Writes them beside itself."""
import struct
import zlib


def chunk(kind, body):
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))


def packed(width, height, pixel):
    rows = (b"".join(bytes(pixel(x, y)) for x in range(width)) for y in range(height))
    return zlib.compress(b"".join(b"\0" + row for row in rows), 9)


def png(name, width, height, channels, pixel, second=None):
    """With `second` the picture moves: that is its second frame."""
    head = struct.pack(">IIBBBBB", width, height, 8, {3: 2, 4: 6}[channels], 0, 0, 0)
    data = chunk(b"IDAT", packed(width, height, pixel))
    if second:
        frame = lambda at: chunk(b"fcTL", struct.pack(">5I2H2B", at, width, height, 0, 0, 1, 2, 0, 0))
        data = chunk(b"acTL", struct.pack(">2I", 2, 0)) + frame(0) + data + frame(1)
        data += chunk(b"fdAT", struct.pack(">I", 2) + packed(width, height, second))
    with open(name, "wb") as file:
        file.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + data + chunk(b"IEND", b""))


RED, GREEN, BLUE, YELLOW = (220, 20, 20), (20, 180, 20), (20, 20, 220), (230, 220, 20)


def corners(width, height):
    """Red, green / blue, yellow: whichever way it is turned, the corners tell."""
    return lambda x, y: ((RED, GREEN), (BLUE, YELLOW))[2 * y // height][2 * x // width]


png("upright.png", 640, 320, 3, corners(640, 320))
# What the camera wrote down when it was held a quarter turn: turned back, it is upright.png.
png("sideways.png", 320, 640, 3, lambda x, y: corners(640, 320)(y, 319 - x))
png("mirrored.png", 640, 320, 3, lambda x, y: corners(640, 320)(639 - x, y))
png("blue.png", 640, 320, 3, lambda x, y: BLUE)
png("moving.png", 640, 320, 3, corners(640, 320), second=lambda x, y: BLUE)
png(
    "seethrough.png", 640, 320, 4,
    lambda x, y: (*RED, 255) if (x - 320) ** 2 + (y - 160) ** 2 < 150**2 else (*GREEN, 0),
)

# In the wide colours of Display P3; tests/f020_shop_pictures.rs has the same four in sRGB.
WIDE = ((200, 100, 50), (90, 150, 100), (70, 90, 180), (180, 180, 180))
png("wide.png", 400, 200, 3, lambda x, y: WIDE[x // 100])
