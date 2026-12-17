"""Deterministic loopback fixture for all five image adapters. No external assets."""
from functools import lru_cache
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from math import sin, sqrt
from struct import pack
from urllib.parse import urlsplit
import time
import zlib

PORT = 18637
PALETTES = [
    ("abd8ee", "fff3cd", "467a98", "20576d"), ("facfa2", "fff6de", "db826c", "773d51"),
    ("b5d5c5", "fff3cf", "5f9b79", "275965"), ("bfb6ee", "fff1cf", "8166bc", "393963"),
    ("ffd4c9", "fffbee", "d77583", "783b68"), ("b7d1ff", "fff3dc", "5279bb", "2e3560"),
    ("eee2b1", "fffcee", "acaf6c", "476554"), ("d7bad9", "fcf5ed", "865e88", "49335b"),
]


def chunk(tag, data):
    return pack(">I", len(data)) + tag + data + pack(">I", zlib.crc32(tag + data))


@lru_cache(maxsize=16)
def picture(number):
    width, height = 768, 512
    colors = tuple(bytes.fromhex(hex_color) for hex_color in PALETTES[number % len(PALETTES)])
    phase = number * 0.84
    center = (220 + number * 97 % 310, 156 + number * 37 % 66)
    sky, sun, hills, front = colors
    rows = [bytearray(b"\0" + sky * width) for _ in range(height)]
    for dy in range(-79, 80):
        dx = round(sqrt(79**2 - dy**2))
        rows[center[1]+dy][1+3*(center[0]-dx):1+3*(center[0]+dx)] = sun * (2*dx)
    for x in range(width):
        top = int(295 + 55*sin(x*0.009+phase) + 25*sin(x*0.018+phase))
        edge = int(400 + 48*sin(x*0.011-phase))
        for y in range(top, height):
            rows[y][1+3*x:4+3*x] = hills if y < edge else front
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", pack(">2I5B", width, height, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(rows))) + chunk(b"IEND", b""))


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        path = urlsplit(self.path)
        if path.path not in {f"/photo/{i}.png" for i in range(16)}:
            self.send_error(404)
            return
        index = int(path.path[7:-4])
        data = picture(index)
        time.sleep(0.45 if index == 0 else 0.06)
        self.send_response(200)
        self.send_header("Content-Type", "image/png")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "public, max-age=3600")
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Expose-Headers", "Age, Date")
        self.end_headers()
        try:
            self.wfile.write(data)
        except (BrokenPipeError, ConnectionResetError):
            pass


if __name__ == "__main__":
    for n in range(16):
        picture(n)
    server = ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
    print(f"RNKit fixture listening on 127.0.0.1:{PORT}", flush=True)
    server.serve_forever()
