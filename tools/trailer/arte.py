"""Pinta as camadas originais da animação (céus, serras, vale, caverna, o viajante de capuz) em pixel art,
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


def hooded_back():
    """O viajante de costas: 16 quadros da capa ao vento, 48x64."""
    N, H, W = 16, 64, 52
    sheet = np.zeros((H, W * N, 4), np.float32)
    for k in range(N):
        ph = k / N * 2 * np.pi
        im = np.zeros((H, W, 4), np.float32)
        Y, X = np.mgrid[:H, :W].astype(float)
        # botas e pernas
        for x0 in (19, 26):
            m = (X >= x0) & (X < x0 + 5) & (Y >= 50) & (Y < 60)
            im[m] = [*rgb("2a1d2c"), 1]
            m = (X >= x0 - (x0 < 22)) & (X < x0 + 5 + (x0 > 22)) & (Y >= 57) & (Y < 60)
            im[m] = [*rgb("4b2f2f"), 1]
        # capa: presa nos ombros, solta na barra
        u = ((Y - 19) / 35).clip(0, 1)
        push = u ** 1.6 * (6.5 + 2.6 * np.sin(ph - u * 4.2))
        half = 8.5 + 3.2 * np.minimum(1, u * 5) + u * (3.0 + 1.5 * np.sin(ph - u * 3 + 1))
        cx = 25 + push
        hem = 53 + np.round(1.8 * np.sin(X * .55 - ph * 1 + 1)) + (X - 25) * .10
        r = (X - cx) / half
        m = (Y >= 19) & (Y < hem) & (np.abs(r) <= 1)
        fold = np.sin(r * 7.5 - u * 2.2 + ph) * .5 + np.sin(r * 3.1 + 1.2 - ph + u * 3) * .5
        lit = .40 + fold * .23 * (0.35 + u) - r * .13 - u * .10
        col = ramp(lit, CLOAK)
        im[m] = np.dstack([col, np.ones((H, W))])[m]
        # mantelete dos ombros, com barra dourada
        s = ((X - 25.5) / 12.2) ** 2 + ((Y - 25) / 8.6) ** 2
        m = (s <= 1) & (Y >= 17)
        im[m] = np.dstack([ramp(.62 - (Y - 17) / 26 - np.abs(X - 25.5) / 60, CLOAK), np.ones((H, W))])[m]
        m = (s <= 1) & (s > .80) & (Y > 25)
        im[m] = [*rgb("e2a14a"), 1]
        m = (s <= 1) & (s > .90) & (Y > 25)
        im[m] = [*rgb("9a5a35"), 1]
        # capuz: gota com a ponta caída para trás
        w = 8.6 * np.sqrt((1 - ((Y - 13.5) / 10.2) ** 2).clip(0, 1))
        sway = np.where(Y < 8, (8 - Y) * .35 * (1 + .4 * np.sin(ph)), 0)
        m = (Y >= 3) & (Y < 23) & (np.abs(X - 25.5 - sway) <= w)
        l2 = .60 - np.abs(X - 23.5) / 20 - (Y - 6) / 44
        im[m] = np.dstack([ramp(l2, CLOAK), np.ones((H, W))])[m]
        m = m & (np.abs(X - 25.5 - sway - np.sin(Y * .3)) < .6) & (Y > 6)
        im[m] = [*rgb("4a1828"), 1]
        sheet[:, k * W:(k + 1) * W] = outline(im)
    write("capuz_costas", sheet)


def hooded_side():
    """O viajante andando de lado para a direita: 12 quadros, 56x56."""
    N, H, W = 12, 56, 56
    sheet = np.zeros((H, W * N, 4), np.float32)
    for k in range(N):
        ph = k / N * 2 * np.pi
        im = np.zeros((H, W, 4), np.float32)
        Y, X = np.mgrid[:H, :W].astype(float)
        bob = np.round(np.abs(np.sin(ph)) * -1.6)
        for leg in (1, 0):
            a = ph + leg * np.pi
            fx, lift = np.sin(a) * 6.5, max(0, np.cos(a)) * 3.2
            for y in range(38, 53):
                v = (y - 38) / 14
                x = 29 + fx * v ** 1.2 + (1.8 * np.sin(v * np.pi) if np.cos(a) > 0 else 0)
                yy = y - int(lift * v)
                x0 = int(round(x))
                im[yy, x0 - 2:x0 + 2] = [*rgb("241826" if leg else "3a2734"), 1]
                if y > 49:
                    im[yy, x0 - 2:x0 + 4] = [*rgb("3a2528" if leg else "5a3934"), 1]
        # capa que arrasta atrás
        u = ((Y - 17 - bob) / 28).clip(0, 1)
        back = 21 - u * 7 - u ** 1.7 * (5 + 2.6 * np.sin(ph * 1 - u * 4))
        front = 35 + u * 1.5 - u ** 2 * 3
        hem = 44 + bob + np.round(1.6 * np.sin(X * .6 + ph))
        m = (Y >= 17 + bob) & (Y < hem) & (X >= back) & (X <= front)
        r = (X - back) / (front - back + .01)
        fold = np.sin(r * 9 - u * 3 - ph) * .2 * (0.3 + u)
        im[m] = np.dstack([ramp(.30 + r * .30 + fold - u * .1, CLOAK), np.ones((H, W))])[m]
        # mantelete e capuz
        s = ((X - 28.5) / 9) ** 2 + ((Y - 22 - bob) / 6.5) ** 2
        m = (s <= 1) & (Y >= 17 + bob)
        im[m] = np.dstack([ramp(.35 + (X - 20) / 36 - (Y - 17 - bob) / 40, CLOAK), np.ones((H, W))])[m]
        m = (s <= 1) & (s > .78) & (Y > 22 + bob)
        im[m] = [*rgb("e2a14a"), 1]
        s = ((X - 29) / 8.4) ** 2 + ((Y - 11.5 - bob) / 8.6) ** 2
        tip = (X < 26) & (X > 17 + (Y - 5 - bob) * .2) & (np.abs(Y - 7.5 - bob - (24 - X) * .35) < (X - 16) * .42)
        m = (s <= 1) | tip
        im[m] = np.dstack([ramp(.28 + (X - 18) / 34 - (Y - 5 - bob) / 40, CLOAK), np.ones((H, W))])[m]
        s = ((X - 33.5) / 4.2) ** 2 + ((Y - 12.5 - bob) / 5) ** 2
        im[s <= 1] = [*rgb("1a0f1c"), 1]
        m = (s <= 1) & (X > 33) & (Y > 11 + bob) & (Y < 16 + bob)
        im[m] = [*rgb("a96a48"), 1]
        im[(s <= 1) & (np.abs(X - 35) < .6) & (np.abs(Y - 12 - bob) < .9)] = [*rgb("fff1d0"), 1]
        # braço à frente segurando o cajado
        for q in np.linspace(0, 1, 16):
            x, y = 31 + q * 11, 24 + bob - q * 2 + np.sin(q * 3) * 1.5
            im[int(y):int(y) + 3, int(x):int(x) + 2] = [*rgb("9b3933" if q < .8 else "d79763"), 1]
        sheet[:, k * W:(k + 1) * W] = outline(im)
    write("capuz_lado", sheet)


def rock_layer(name, h, w, floor, roof, seed, cols, tooth):
    rng = np.random.default_rng(seed)
    base = noise1(w, 48, rng) * .6 + noise1(w, 15, rng) * .4
    spikes = np.zeros(w)
    x = 6
    while x < w - 6:
        size = rng.integers(4, 12)
        r = np.arange(-size, size + 1)
        i = (x + r).clip(0, w - 1)
        spikes[i] = np.maximum(spikes[i], (1 - np.abs(r) / size) ** 1.5 * rng.uniform(.4, 1) * tooth)
        x += rng.integers(8, 26)
    low = h - floor - base * floor * .5 - np.roll(spikes, 37) * .45
    high = roof * .55 + base[::-1] * roof * .5 + spikes
    Y, X = np.mgrid[:h, :w].astype(float)
    solid = (Y > low) | (Y < high)
    d = np.where(Y > low, Y - low, high - Y)
    cells = noise2(h, w, 9, 13, rng) + noise2(h, w, 4, 5, rng) * .5
    gx = np.gradient(cells, axis=1) + np.gradient(cells, axis=0) * -1
    lit = .5 + gx * 2.6 - d / 90 + (d < 2.5) * .3
    write(name, np.dstack([ramp(lit.clip(0, 1), cols), solid]).astype(np.float32))


def crystals():
    rng = np.random.default_rng(12)
    for name, cols in {"azul": ["0f4b6e", "1c86a8", "3fc3d8", "94f0f2", "effffb"], "roxo": ["3a2470", "6a3fae", "a266dd", "d6a3ff", "fbeaff"]}.items():
        H, W = 84, 96
        im = np.zeros((H, W, 4), np.float32)
        for ang, L, w in sorted([(-.62, 46, 7), (.55, 50, 8), (-.28, 62, 9), (.22, 70, 10), (0, 40, 11), (-.95, 28, 5), (.9, 30, 6)], key=lambda q: -q[1]):
            Y, X = np.mgrid[:H, :W].astype(float)
            dx, dy = X - W / 2 - ang * 12, H - 4 - Y
            along = dy * np.cos(ang) + dx * np.sin(ang)
            side = dx * np.cos(ang) - dy * np.sin(ang)
            width = w * np.minimum(1, (L - along) / (w * 1.7)).clip(0, 1)
            m = (along > -4) & (np.abs(side) <= width) & (along < L)
            r = side / w
            v = np.where(r < -.35, .78, np.where(r < .25, .52, .22)) + (along / L - .5) * .35 + rng.uniform(-.05, .05)
            v = np.where((np.abs(r + .35) < .09), 1, v)
            im[m] = np.dstack([ramp(v.clip(0, 1), cols), np.ones((H, W))])[m]
            edge = m & ((np.abs(side) > width - 1.1))
            im[edge, :3] *= .55
        write(f"cristal_{name}", im)


def glow():
    """Luz radial em degraus pontilhados: brilho que ainda parece pixel art."""
    n = 128
    Y, X = np.mgrid[:n, :n]
    r = np.hypot(X - 63.5, Y - 63.5) / 64
    v = (1 - r).clip(0, 1) ** 2.1
    q = np.floor(v * 14 + bayer(n, n)) / 14
    write("luz", np.dstack([np.ones((n, n, 3)), q * .5 + v * .5]))


def wolf():
    """Lobo da animação, de perfil para a direita: 8 quadros de passo e 1 de salto, 84x56."""
    H, W, N = 56, 84, 8
    cols = ["171c2b", "28324a", "3f4e69", "62738d", "93a3b5", "cfd8de"]
    grain = noise2(H, W, 2, 4, np.random.default_rng(3)) - .5
    Y, X = np.mgrid[:H, :W].astype(float)
    sheet = np.zeros((H, W * (N + 1), 4), np.float32)

    def limb(im, pts, base):
        for (x0, y0, r0), (x1, y1, r1) in zip(pts, pts[1:]):
            dx, dy = x1 - x0, y1 - y0
            u = (((X - x0) * dx + (Y - y0) * dy) / (dx * dx + dy * dy + 1e-6)).clip(0, 1)
            r = r0 + (r1 - r0) * u
            ox, oy = X - x0 - dx * u, Y - y0 - dy * u
            m = ox ** 2 + oy ** 2 <= r ** 2
            lit = base - oy / r * .26 + grain * .34
            im[m] = np.dstack([ramp(lit.clip(0, 1), cols), np.ones((H, W))])[m]

    for k in range(N + 1):
        im = np.zeros((H, W, 4), np.float32)
        leap = k == N
        ph = k / N * 2 * np.pi
        bob = -abs(np.sin(ph)) * 1.2 if not leap else -3

        def leg(x, y, a, front, base):
            if leap:
                fx, fy = (x + 15, 42) if front else (x - 15, 45)
                fx += 3 * np.cos(a)
            else:
                fx, fy = x + np.sin(a) * 7.5 + (1 if front else -1), 53 - max(0, np.cos(a)) * 5
            bend = 3.0 if front else -4.2
            kx, ky = (x + fx) / 2 + bend * (.4 + .6 * max(0, np.cos(a))), (y + fy) / 2 - 1
            limb(im, [(x, y, 5.2 if front else 6.2), (kx, ky, 2.7), (fx - .5, fy - 1, 1.8), (fx + 2, fy, 1.6)], base)
        leg(47, 32 + bob, ph + np.pi, True, .20)
        leg(22, 31 + bob, ph + np.pi * .5, False, .20)
        wag = np.sin(ph) * 1.5
        limb(im, [(17, 25 + bob, 3), (9, 28 + bob + (-4 if leap else 0), 4.4), (3, 34 + wag + (-10 if leap else 0), 3.2), (0, 38 + wag + (-13 if leap else 0), 1)], .42)
        limb(im, [(21, 27 + bob, 7.8), (35, 27.5 + bob, 7.0), (48, 26 + bob, 10.2)], .46)
        limb(im, [(47, 24 + bob, 9.4), (59, 17 + bob, 6.8)], .52)
        # crina em pontas sobre a nuca
        for q in range(9):
            x0 = 40 + q * 2.4
            y0 = 17.5 - q * .9 + bob
            m = (Y < y0 + 4) & (Y > y0 - 2.5) & (np.abs(X - x0 + (Y - y0) * .5) < (Y - y0 + 2.5) * .45)
            im[m] = [*rgb("28324a"), 1]
        leg(22, 31 + bob, ph + np.pi * 1.5, False, .42)
        leg(48, 32 + bob, ph, True, .46)
        for x0, base in ((58, .25), (63, .5)):
            m = (Y >= 3 + bob) & (Y < 13 + bob) & (np.abs(X - x0 - (13 + bob - Y) * -.12) < (Y - 3 - bob) * .36 + .4)
            im[m] = np.dstack([ramp(np.full((H, W), base), cols), np.ones((H, W))])[m]
        limb(im, [(62, 15 + bob, 6.2), (67, 16.5 + bob, 4.4)], .55)
        limb(im, [(66, 20 + bob, 2.6), (74, 21.5 + bob, 1.4)], .75)
        limb(im, [(67, 17 + bob, 3.6), (76, 18.6 + bob, 2.1)], .60)
        im[(np.abs(X - 77.5) < 1.2) & (np.abs(Y - 17.6 - bob) < 1.3)] = [*rgb("0b0d14"), 1]
        m = (Y > 19.5 + bob) & (Y < 20.8 + bob) & (X > 68) & (X < 77)
        im[m] = [*rgb("0b0d14"), 1]
        for x0 in (70, 74):
            im[(np.abs(X - x0) < .6) & (np.abs(Y - 21 - bob) < 1)] = [*rgb("f2f5ee"), 1]
        im[(X >= 65) & (X < 68) & (np.abs(Y - 14 - bob) < 1.1)] = [*rgb("ffd34a"), 1]
        im[(X >= 66.6) & (X < 67.6) & (np.abs(Y - 14 - bob) < 1.1)] = [*rgb("2a1408"), 1]
        sheet[:, k * W:(k + 1) * W] = outline(im, "0c0f18")
    write("lobo", sheet)


def backs():
    """Moradores de costas, como o viajante do menu do jogo: o cabelo cobre o rosto."""
    for i, name in enumerate(["person0", "person1", "person2", "person3", "models/mulher0", "models/mulher1", "models/mulher2", "models/mulher3"]):
        im = read(name)
        a = im[..., 3] > .5
        px = im[4:9, 6:14][a[4:9, 6:14]][:, :3]
        hair = np.median(px, 0)
        Y, X = np.mgrid[:im.shape[0], :im.shape[1]]
        face = a & (Y >= 9) & (Y < 16) & (X >= 4) & (X < 16) & (im[..., :3].sum(2) > .75)
        im[face, :3] = np.where((Y[face] < 14)[:, None], hair, hair * .75)
        write(f"costas{i}", im)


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
    cliff()
    hooded_back()
    hooded_side()
    rock_layer("gruta0", 270, 700, 44, 60, 21, ["0b1120", "111a2e", "1a2740", "26385a", "385479"], 38)
    rock_layer("gruta1", 270, 820, 40, 46, 22, ["080c18", "0f1626", "182338", "24344e", "355069"], 60)
    rock_layer("gruta2", 270, 940, 26, 34, 23, ["020409", "04070e", "070b14", "0a101b", "0f1826"], 80)
    crystals()
    backs()
    glow()
    wolf()
