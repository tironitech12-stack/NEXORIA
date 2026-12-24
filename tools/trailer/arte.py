"""Pinta as camadas originais da animação (céus, serras, matas, vale) em pixel art,
reaproveitando as árvores e casas do jogo. Tudo nasce de números: a mesma semente dá sempre os mesmos quadros.
Uso: PYTHONPATH=<numpy> python arte.py <pasta de saída> <ffmpeg>"""
import json
import struct
import subprocess
import sys
import zlib
from pathlib import Path

import numpy as np

ART = Path(__file__).resolve().parents[2] / "apps/client-godot/art"
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 + 1 / 32
FFMPEG = "ffmpeg"
OUT = Path(".")


def read(name):
    p = ART / f"{name}.png"
    w, h = struct.unpack(">II", p.read_bytes()[16:24])
    raw = subprocess.run([FFMPEG, "-loglevel", "error", "-i", str(p), "-f", "rawvideo", "-pix_fmt", "rgba", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.uint8).reshape(h, w, 4).astype(np.float32) / 255


def write(name, a):
    a = (np.clip(a, 0, 1) * 255 + .5).astype(np.uint8)
    h, w = a.shape[:2]
    raw = np.hstack([np.zeros((h, 1), np.uint8), a.reshape(h, -1)]).tobytes()

    def k(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    (OUT / f"{name}.png").write_bytes(b"\x89PNG\r\n\x1a\n" + k(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + k(b"IDAT", zlib.compress(raw, 6)) + k(b"IEND", b""))


def rgb(s):
    return np.array([int(s[i:i + 2], 16) / 255 for i in (0, 2, 4)])


def bayer(h, w):
    return np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]


def ramp(v, cols):
    """v de 0 a 1 vira uma das cores, com pontilhado entre vizinhas."""
    h, w = v.shape
    q = np.clip(v, 0, .9999) * (len(cols) - 1)
    i = np.floor(q + bayer(h, w)).astype(int).clip(0, len(cols) - 1)
    return np.array([rgb(c) for c in cols])[i]


def noise1(n, step, rng):
    k = rng.random(n // step + 3)
    x = np.arange(n) / step
    i = x.astype(int)
    f = x - i
    f = f * f * (3 - 2 * f)
    return k[i] * (1 - f) + k[i + 1] * f


def noise2(h, w, sy, sx, rng):
    k = rng.random((int(h / sy) + 3, int(w / sx) + 3))
    y, x = np.arange(h) / sy, np.arange(w) / sx
    i, j = y.astype(int), x.astype(int)
    fy, fx = (y - i)[:, None], (x - j)[None]
    fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
    a = k[i][:, j] * (1 - fx) + k[i][:, j + 1] * fx
    b = k[i + 1][:, j] * (1 - fx) + k[i + 1][:, j + 1] * fx
    return a * (1 - fy) + b * fy


def opaque(c):
    return np.dstack([c, np.ones(c.shape[:2])])


def paste(dst, src, x, y):
    """Cola com os pés em (x, y)."""
    h, w = src.shape[:2]
    x0, y0 = int(x - w // 2), int(y - h)
    a, b = max(0, x0), max(0, y0)
    c, d = min(dst.shape[1], x0 + w), min(dst.shape[0], y0 + h)
    if a >= c or b >= d:
        return
    s = src[b - y0:d - y0, a - x0:c - x0]
    m = s[..., 3:] > .5
    dst[b:d, a:c] = np.where(m, s, dst[b:d, a:c])


def shrink(img, f):
    h, w = img.shape[:2]
    H, W = max(3, round(h * f)), max(3, round(w * f))
    out = np.zeros((H, W, 4), np.float32)
    for y in range(H):
        for x in range(W):
            c = img[int(y / f):max(int(y / f) + 1, int((y + 1) / f)), int(x / f):max(int(x / f) + 1, int((x + 1) / f))].reshape(-1, 4)
            a = c[:, 3].mean()
            if a > .42:
                out[y, x, :3] = (c[:, :3] * c[:, 3:]).sum(0) / c[:, 3].sum()
                out[y, x, 3] = 1
    return out


def skies():
    pal = {
        "noite": ["050b1f", "081230", "0c1b40", "12264f", "1b335c", "284566", "3a5a70"],
        "aurora": ["0d1533", "1a2147", "332c5c", "59396a", "8d4c6c", "c86a63", "f29a62", "ffc97e"],
        "dia": ["3f86b8", "5aa3c6", "7dbdcf", "a5d3d3", "d0e5cf", "f6ecc0", "ffe6a0"],
        "tarde": ["231a45", "45285c", "743b67", "ab4f64", "dc6f55", "f7974f", "ffc262", "ffe395"],
        "tempestade": ["070a16", "0d1322", "151d30", "1f2a40", "2b394f", "38485c"],
        "mata": ["04070f", "060c17", "0a1421", "0f1e2c", "162a36"],
    }
    for name, cols in pal.items():
        v = np.repeat(np.linspace(0, 1, 330)[:, None], 640, 1)
        write(f"ceu_{name}", opaque(ramp(v ** (1.0 if name != "noite" else .9), cols)))


def ridge(name, w, h, amp, seed, steps, sharp):
    """Serra neutra (tons de cinza): a cor de cada hora do dia entra na cena por cima."""
    rng = np.random.default_rng(seed)
    y = sum(noise1(w, s, rng) * a for s, a in steps)
    y = (y - y.min()) / np.ptp(y)
    if sharp:
        y = y ** 1.35
    top = (h - 6 - amp + (1 - y) * amp).astype(int)
    slope = np.gradient(noise1(w, steps[0][0], np.random.default_rng(seed)) * 3 + noise1(w, 9, rng) * .5)
    Y, X = np.mgrid[:h, :w]
    d = Y - top[None]
    side = slope[(X + (d * .55).astype(int)).clip(0, w - 1)]
    rough = noise2(h, w, 5, 9, rng) - .5
    lit = .55 + np.tanh(side * 26) * .3 + rough * .5 - d / h * .35
    c = ramp(lit.clip(0, 1), ["8c8c98", "a5a5ae", "c2c2c6", "e2e2e0", "ffffff"])
    write(name, np.dstack([c, d >= 0]).astype(np.float32))


def woods(name, w, seed, n, scale, low, dark):
    rng = np.random.default_rng(seed)
    trees = [shrink(read(f"tree{i}"), scale) if scale < 1 else read(f"tree{i}") for i in range(6)]
    h = int(82 * scale + low + 12)
    out = np.zeros((h, w, 4), np.float32)
    base = h - low + (noise1(w, 60, rng) * low * .7).astype(int)
    for k in range(n):
        x = int(k / n * w + rng.integers(-8, 8)) % w
        t = trees[rng.integers(0, 6)].copy()
        t[..., :3] *= rng.uniform(.72, 1)
        paste(out, t, x, base[x] + rng.integers(-3, 4))
    for x in range(w):
        out[base[x] - 2:, x] = [*rgb(dark), 1]
    write(name, out)


def valley():
    """O vale visto do penhasco: o mesmo rio, areia e árvores do mapa do jogo, em perspectiva."""
    rng = np.random.default_rng(31)
    W, H = 720, 170
    Y, X = np.mgrid[:H, :W].astype(float)
    p = (Y + 5) / (H + 5)
    n = noise2(H, W, 9, 30, rng) * .6 + noise2(H, W, 4, 11, rng) * .4
    ground = ramp((.25 + n * .62 + (p - .5) * .2).clip(0, 1), ["1d5147", "27654c", "33764c", "44884a", "5d9b4e"])
    cx = lambda q: W / 2 + 34 + np.sin(2.3 / (q + .13) + .3) * (26 + 150 * q)
    half = lambda q: 1.6 + 44 * q ** 1.75
    dist = np.abs(X - cx(p)) / half(p)
    out = ground.copy()
    for lim, col in [(1.28, "c08a4e"), (1.14, "f4e0a4"), (1.0, "62cfcb"), (.8, "36b0c0"), (.52, "1f93b2")]:
        out[dist < lim] = rgb(col)
    out = opaque(out)
    trees = {}
    spots = []
    y = 4.0
    while y < H - 2:
        q = (y + 5) / (H + 5)
        for _ in range(int(9 - 4 * q)):
            x = rng.uniform(0, W)
            grove = np.sin(x / (30 + 90 * q)) + np.cos(y / 11)
            if abs(x - cx(q)) < half(q) * 1.4 + 6 or grove < -.1:
                continue
            spots.append((y, x, .1 + .62 * q, int(rng.integers(0, 6))))
        y += 1.2 + 4.2 * q
    for y, x, f, k in sorted(spots):
        key = (round(f, 1), k)
        if key not in trees:
            trees[key] = shrink(read(f"tree{k}"), max(.1, key[0]))
        paste(out, trees[key], x, y)
    write("vale", out)
    ys = np.arange(H)
    q = (ys + 5) / (H + 5)
    (OUT / "rio.json").write_text(json.dumps({"cx": [round(float(v), 1) for v in cx(q)], "meia": [round(float(v), 1) for v in half(q)]}))
    for n in ["house", "hut", "shop", "sawmill", "depot"]:
        write(f"mini_{n}", shrink(read(n), .34))


def cliff():
    rng = np.random.default_rng(5)
    W, H = 640, 150
    top = (26 + noise1(W, 70, rng) * 9 + noise1(W, 17, rng) * 3 + np.abs(np.arange(W) - W / 2) * -.02).astype(int)
    Y, X = np.mgrid[:H, :W]
    d = Y - top[None]
    n = noise2(H, W, 6, 22, rng) * .6 + noise2(H, W, 3, 7, rng) * .4
    c = ramp((n * .7 + .3 - d / 150).clip(0, 1), ["12222b", "1a303a", "25434a", "34575a", "47706a"])
    g = ramp((noise2(H, W, 3, 6, rng) * .8 + .2 - d / 40).clip(0, 1), ["1c4a3c", "2b6444", "43824a", "6ea254", "a3c465"])
    c = np.where((d < 15 + noise1(W, 5, rng) * 9)[..., None], g, c)
    write("penhasco", np.dstack([c, d >= 0]).astype(np.float32))
    (OUT / "penhasco.json").write_text(json.dumps(top.tolist()))


def blob(h, w, f):
    Y, X = np.mgrid[:h, :w].astype(float)
    return f(X, Y)


def outline(img, col="1c1220"):
    a = img[..., 3] > .5
    g = np.zeros_like(a)
    g[1:] |= a[:-1]
    g[:-1] |= a[1:]
    g[:, 1:] |= a[:, :-1]
    g[:, :-1] |= a[:, 1:]
    img[g & ~a] = [*rgb(col), 1]
    return img


CLOAK = ["3a1524", "5b1e2b", "842b31", "ad3f35", "d1603c", "f08b4b"]


def glow():
    """Luz radial em degraus pontilhados: brilho que ainda parece pixel art."""
    n = 128
    Y, X = np.mgrid[:n, :n]
    r = np.hypot(X - 63.5, Y - 63.5) / 64
    v = (1 - r).clip(0, 1) ** 2.1
    q = np.floor(v * 14 + bayer(n, n)) / 14
    write("luz", np.dstack([np.ones((n, n, 3)), q * .5 + v * .5]))


if __name__ == "__main__":
    OUT, FFMPEG = Path(sys.argv[1]), sys.argv[2]
    OUT.mkdir(parents=True, exist_ok=True)
    skies()
    ridge("serra0", 900, 120, 92, 3, [(120, 1), (41, .45), (13, .16)], True)
    ridge("serra1", 900, 100, 66, 8, [(90, 1), (28, .4), (9, .13)], True)
    ridge("serra2", 900, 90, 42, 15, [(75, 1), (20, .25)], False)
    woods("mata0", 900, 4, 60, .42, 16, "16382f")
    woods("mata1", 900, 9, 34, 1, 26, "10291f")
    valley()
    glow()
