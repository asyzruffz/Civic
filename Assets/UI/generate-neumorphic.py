"""Generate nine-sliceable, antialiased UI bevels using only the Python standard library."""
from math import exp, hypot
from pathlib import Path
import struct
import zlib

SIZE = 64
SAMPLES = 3
OUTPUT = Path(__file__).parent / "surfaces"
OUTPUT.mkdir(exist_ok=True)


def chunk(kind, data):
    body = kind + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xffffffff)


def surface(name, base, radius, relief, strength):
    rows = []
    for y in range(SIZE):
        row = bytearray([0])
        for x in range(SIZE):
            sums = [0.0, 0.0, 0.0, 0.0]
            for sy in range(SAMPLES):
                for sx in range(SAMPLES):
                    px = x + (sx + 0.5) / SAMPLES - SIZE / 2
                    py = y + (sy + 0.5) / SAMPLES - SIZE / 2
                    half = SIZE / 2 - 1.0
                    qx = abs(px) - (half - radius)
                    qy = abs(py) - (half - radius)
                    distance = hypot(max(qx, 0), max(qy, 0)) + min(max(qx, qy), 0) - radius
                    alpha = max(0.0, min(1.0, 0.5 - distance))
                    if qx > 0 and qy > 0:
                        length = hypot(qx, qy)
                        nx = (1 if px >= 0 else -1) * qx / length
                        ny = (1 if py >= 0 else -1) * qy / length
                    elif qx > qy:
                        nx, ny = (1 if px >= 0 else -1), 0
                    else:
                        nx, ny = 0, (1 if py >= 0 else -1)
                    # Raised surfaces catch light at top-left; inset surfaces reverse it.
                    directional = -(nx + ny) * 0.5 * relief
                    bevel = exp(-max(0, -distance) / 3.1)
                    shade = directional * strength * bevel
                    # A restrained edge glint gives the rounded lip definition.
                    edge = exp(-abs(distance + 1.2) / 1.1) * directional * strength * 0.23
                    for i, component in enumerate(base):
                        sums[i] += max(0, min(255, component + shade + edge)) * alpha
                    sums[3] += alpha
            count = SAMPLES * SAMPLES
            alpha = sums[3] / count
            row.extend([round(sums[i] / sums[3]) if sums[3] else 0 for i in range(3)] + [round(alpha * 255)])
        rows.append(row)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0))
    data += chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b"")
    (OUTPUT / f"{name}.png").write_bytes(data)


surface("base", (241, 235, 225), 14, 1, 12)
surface("raised", (245, 239, 229), 14, 1, 34)
surface("inset", (234, 226, 214), 12, -1, 48)
surface("inset-pill", (234, 226, 214), 31, -1, 48)
surface("pressed", (220, 209, 194), 12, -1, 58)
surface("primary", (14, 98, 95), 14, 1, 40)
surface("primary-pill", (14, 98, 95), 31, 1, 40)
surface("primary-hover", (22, 118, 109), 14, 1, 42)
surface("primary-pressed", (9, 75, 73), 14, -1, 35)
surface("secondary", (245, 239, 229), 14, 1, 34)
surface("secondary-hover", (252, 248, 240), 14, 1, 40)
