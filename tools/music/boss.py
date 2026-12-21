"""Faixas estilo chefe (chiptune 8-bit) do NEXORIA. Composicao original.
Uso (na raiz): PYTHONPATH=backups/album/lib python tools/music/boss.py [nome ...]
Precisa de numpy e imageio-ffmpeg. Nao altera as faixas existentes (menu, dia, noite...)."""
import sys, tempfile, wave, subprocess
from pathlib import Path
import numpy as np
from imageio_ffmpeg import get_ffmpeg_exe

RATE = 32000
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "apps/client-godot/audio/music"
SCALES = {
    "hminor": [0, 2, 3, 5, 7, 8, 11], "minor": [0, 2, 3, 5, 7, 8, 10],
    "major": [0, 2, 4, 5, 7, 9, 11], "mixo": [0, 2, 4, 5, 7, 9, 10],
    "dorian": [0, 2, 3, 5, 7, 9, 10],
}
# melodia relativa ao acorde: 1-7 graus, a-g oitava acima, 0/9/8 abaixo da raiz
REL = {**{str(i + 1): i for i in range(7)}, **{c: 7 + i for i, c in enumerate("abcdefg")},
       "0": -1, "9": -2, "8": -3}
BASS = {"R": 0, "O": 7, "F": 4, "T": 2}
BASS_PAT = {
    "gallop": "R..RR..RR..RR.RR", "drive": "R.R.R.R.R.R.R.R.", "octave": "R.O.R.O.R.O.R.O.",
    "walk": "R.F.R.O.R.F.T.F.", "pump": "R.....R.R.....R.", "sustain": "R---------------",
    "bounce": "R..R..O.R..R..F.",
}
DRUMS = {
    "half": ("x.....x...x.....", "........x.......", "x.x.x.x.x.x.x.x."),
    "rock": ("x.....x.x.x...x.", "....x.......x...", "x.x.x.x.x.x.x.x."),
    "drive": ("x...x...x...x...", "....x.......x...", "..o...o...o...o."),
    "rush": ("x.x...x.x.x...x.", "....x..x....x..x", "xxxxxxxxxxxxxxxx"),
    "bounce": ("x.....x...x..x..", "....x.......x..x", "x.x.x.x.x.x.x.xx"),
    "break": ("x.......x.......", "................", "................"),
    "soft": ("x...............", "........x.......", "x...x...x...x..."),
}
ARP = {"fast": [0, 2, 4, 7], "zig": [0, 4, 2, 7], "slow": [0, 2, 4, 2], "high": [4, 7, 9, 7]}


def P(*bars):
    return [(b + "." * 16)[:16] for b in bars]


# ---------------------------------------------------------------- faixas
TRACKS = {}

# 1. Lobo: tenso, rapido, Lá menor harmônico
TRACKS["lobo"] = dict(
    title="Presas na Névoa", key=57, scale="hminor", bpm=168,
    ph={
        "A": ([1, 6, 4, 5, 1, 6, 4, 5], P("1.1.a.1.5.1.3.1.", "1.1.a.1.e.c.a.5.", "1.1.a.1.5.1.3.1.",
            "1-.3.5.7-.5.3.2-", "1.1.a.1.5.1.3.1.", "3.3.5.3.a.5.3.1.", "5.5.e.5.c.a.5.3.", "2-.2-.2.3.5.7.a-")),
        "B": ([6, 4, 1, 5, 6, 4, 5, 5], P("a---.e.c.a.5.7.a", "c-..a.5.c.e.c.a.", "e-.e.c.a.e---.c.",
            "d.c.b.a.7.5.7.b-", "a---.e.c.a.5.7.a", "c-..a.5.c.e.g.e.", "g-.e.c.a.7.5.3.2", "1---.2.3.5.7.a.b")),
        "C": ([1, 1, 6, 6, 4, 4, 5, 5], P("5---------------", "3---------.5.3.1", "a---------------",
            "e---------.c.a.5", "c---------------", "a-------5-------", "7---------------", "7-.7-.7-.7.7.7.7.")),
    },
    seq=[
        dict(ph="A", lead=0, arp="fast", bass="gallop", drums="half"),
        dict(ph="A", bass="gallop", drums="rock", arp="slow"),
        dict(ph="A", harm=1, bass="gallop", drums="rush", arp="fast"),
        dict(ph="B", harm=1, bass="octave", drums="drive", arp="fast"),
        dict(ph="B", harm=1, bass="gallop", drums="rush", arp="high"),
        dict(ph="C", duty=.25, bass="sustain", drums="break", arp="slow", vol=.8),
        dict(ph="A", harm=1, bass="gallop", drums="rush", arp="fast", oct=1),
        dict(ph="B", harm=1, bass="gallop", drums="rush", arp="high", tr=2),
        dict(ph="B", harm=1, bass="octave", drums="rush", arp="fast", tr=2, oct=1),
        dict(ph="A", lead=0, arp="fast", bass="gallop", drums="half", tr=2),
        dict(ph="A", lead=0, arp="fast", bass="gallop", drums="half"),
    ])

# 2. Tempestade: arpejos velozes, Ré menor
TRACKS["tempestade"] = dict(
    title="Tempestade no Vale", key=50, scale="minor", bpm=184,
    ph={
        "A": ([1, 7, 6, 5, 1, 7, 6, 7], P("1.3.5.a.5.3.1.3.", "1.3.5.a.c.a.5.3.", "1.3.5.a.e.c.a.5.",
            "7.5.3.5.7.a.7.5.", "1.3.5.a.5.3.1.3.", "1.3.5.a.c.e.c.a.", "1.3.5.a.e.g.e.c.", "a---.c.b.a.7.5.3")),
        "B": ([6, 7, 1, 1, 6, 7, 5, 5], P("a---e---c-a-5-7-", "b---a---7-5-7-b-", "a---e---c-a-e-c-",
            "a-------e-c-a-c-", "a---e---c-a-5-7-", "b---a---7-5-7-b-", "e---c---a-7-5-3-", "5---------7-5-3-")),
        "C": ([1, 1, 6, 6, 7, 7, 5, 5], P("a---------------", "e---------c-a-5-", "g---------------",
            "e---------c-a-c-", "d---------------", "b---------a-7-5-", "a-------e-------", "7-7-7-7-7.7.7.7.")),
    },
    seq=[
        dict(ph="A", lead=0, arp="fast", bass="drive", drums="rush"),
        dict(ph="A", arp="fast", bass="drive", drums="rush"),
        dict(ph="A", harm=1, arp="fast", bass="gallop", drums="rush"),
        dict(ph="B", harm=1, arp="high", bass="octave", drums="drive"),
        dict(ph="B", harm=1, arp="fast", bass="gallop", drums="rush"),
        dict(ph="C", duty=.25, arp="zig", bass="sustain", drums="break", vol=.8),
        dict(ph="A", harm=1, arp="fast", bass="gallop", drums="rush", oct=1),
        dict(ph="B", harm=1, arp="high", bass="gallop", drums="rush", tr=3),
        dict(ph="B", harm=1, arp="fast", bass="octave", drums="rush", tr=3, oct=1),
        dict(ph="A", lead=0, arp="fast", bass="drive", drums="half"),
    ])

# 3. Desafio: tema principal de chefe, Mi menor com virada para Mi maior
TRACKS["desafio"] = dict(
    title="Desafio do Vale", key=52, scale="minor", bpm=156,
    ph={
        "A": ([1, 1, 6, 7, 1, 1, 4, 5], P("1.1.3.5.a.5.3.1.", "1.1.3.5.c.a.5.3.", "6.6.1.3.a.3.1.6.",
            "7.7.2.4.7.5.4.2.", "1.1.3.5.a.5.3.1.", "1.1.3.5.c.e.c.a.", "4.4.6.a.c.a.6.4.", "5---.5.7.b.a.7.5")),
        "B": ([1, 5, 6, 4, 1, 5, 4, 5], P("a---e---c-a-e-g-", "g---e---b-g-e-b-", "a-c-e---c---a-5-",
            "a---c-e-d-c-b-a-", "a---e---c-a-e-g-", "g---e---b-g-e-b-", "c-e-g---e-c-a-c-", "e-----..e-g-a-b-")),
        "C": ([6, 6, 7, 7, 1, 1, 5, 5], P("a---------------", "c-------a-------", "b---------------",
            "d-------b-------", "e-------c-a-5---", "a-------e-c-a---", "c-e-g-e-c-e-g-b-", "b-b-b-b-b.b.b.b.")),
    },
    seq=[
        dict(ph="A", lead=0, arp="fast", bass="gallop", drums="half"),
        dict(ph="A", bass="gallop", drums="rock", arp="slow"),
        dict(ph="A", harm=1, bass="octave", drums="drive", arp="fast"),
        dict(ph="B", harm=1, bass="octave", drums="drive", arp="high", scale="major"),
        dict(ph="B", harm=1, bass="gallop", drums="rush", arp="fast", scale="major", oct=1),
        dict(ph="C", duty=.25, bass="sustain", drums="break", arp="slow", vol=.8),
        dict(ph="A", harm=1, bass="gallop", drums="rush", arp="fast", oct=1),
        dict(ph="B", harm=1, bass="gallop", drums="rush", arp="high", scale="major", tr=2),
        dict(ph="B", harm=1, bass="octave", drums="rush", arp="fast", scale="major", tr=2, oct=1),
        dict(ph="A", lead=0, arp="fast", bass="gallop", drums="half"),
    ])

# 4. Forja: animada e brincalhona, Sol mixolídio
TRACKS["forja"] = dict(
    title="Forja e Fogueira", key=55, scale="mixo", bpm=132,
    ph={
        "A": ([1, 1, 4, 4, 1, 1, 5, 4], P("1.5.3.5.1.5.3.5.", "1.5.3.5.a.5.3.1.", "1.5.3.5.1.5.3.1.",
            "3.1.3.5.a-.5.3.1", "1.5.3.5.1.5.3.5.", "1.3.5.a.c.a.5.3.", "1.5.3.5.a.5.3.5.", "5-.3.5-.7.a---..")),
        "B": ([4, 1, 5, 1, 4, 1, 5, 5], P("a-.a.c-.a.e-.c.a.", "a-.5.a-.c.e-.c.a.", "b-.b.d-.b.e-.d.b.",
            "a-.e.c-.a.5-.7.a.", "a-.a.c-.a.e-.c.a.", "a-.5.a-.c.e-.g.e.", "d-.d.b-.d.g-.e.d.", "5.7.a.c.e-..d.b.")),
        "C": ([1, 1, 4, 4, 1, 1, 5, 5], P("5---3---1---3---", "5---3---a-------", "a---6---4---6---",
            "a---c-------e---", "5---3---1---3---", "5---7---a---c---", "d---b---7---5---", "5-5-5-5-7.7.7.7.")),
    },
    seq=[
        dict(ph="A", lead=0, arp="slow", bass="bounce", drums="soft"),
        dict(ph="A", bass="bounce", drums="bounce", arp="slow"),
        dict(ph="A", harm=1, bass="walk", drums="bounce", arp="fast", duty=.5),
        dict(ph="B", harm=1, bass="walk", drums="rock", arp="fast"),
        dict(ph="B", harm=1, bass="bounce", drums="bounce", arp="high", oct=1),
        dict(ph="C", duty=.25, bass="sustain", drums="soft", arp="slow", vol=.8),
        dict(ph="A", harm=1, bass="walk", drums="bounce", arp="fast", oct=1),
        dict(ph="B", harm=1, bass="walk", drums="rock", arp="high", tr=2),
        dict(ph="B", harm=1, bass="bounce", drums="bounce", arp="fast", tr=2, oct=1),
        dict(ph="A", lead=0, arp="slow", bass="bounce", drums="soft"),
    ])

# 5. Legado: emotiva, que cresce, Dó menor
TRACKS["legado"] = dict(
    title="Legado", key=48, scale="minor", bpm=88,
    ph={
        "A": ([1, 6, 3, 7, 1, 6, 4, 5], P("5-------3-------", "a-------e---c---", "e-------c-------",
            "d-------b---5---", "5-------3---1---", "a-------e---c---", "c---a---6---4---", "5-------7-------")),
        "B": ([6, 4, 1, 5, 6, 4, 5, 1], P("a---c---e-------", "a---c---a-------", "e---c---a---e---",
            "d---b---7---5---", "a---c---e---g---", "a---c---a---6---", "d---b---d---g---", "e---c---a---5---")),
        "C": ([1, 1, 6, 6, 4, 4, 5, 5], P("5---------------", "3---------------", "a---------------",
            "e---------------", "c---------------", "a---------------", "7---------------", "5---------------")),
    },
    seq=[
        dict(ph="C", lead=0, arp="slow", bass="sustain", drums=None, vol=.7),
        dict(ph="A", bass="sustain", drums=None, arp="slow", kind="tri"),
        dict(ph="A", harm=1, bass="pump", drums="soft", arp="fast", kind="pulse"),
        dict(ph="B", harm=1, bass="octave", drums="half", arp="fast"),
        dict(ph="B", harm=1, bass="octave", drums="half", arp="high", oct=1),
        dict(ph="C", duty=.25, bass="sustain", drums=None, arp="slow", vol=.7),
    ])


# ---------------------------------------------------------------- sintese
def dm(key, scale, idx):
    o, i = divmod(idx, 7)
    return key + 12 * o + scale[i]


def pan_gain(p):
    return np.sqrt((1 - p) / 2), np.sqrt((1 + p) / 2)


class Mix:
    def __init__(self, n):
        self.L = np.zeros(n)
        self.R = np.zeros(n)

    def add(self, pos, sig, pan=0.0):
        end = min(pos + len(sig), len(self.L))
        if pos >= end:
            return
        gl, gr = pan_gain(pan)
        self.L[pos:end] += sig[:end - pos] * gl
        self.R[pos:end] += sig[:end - pos] * gr


def tone(n, midi, kind="pulse", duty=.5, vib=True):
    t = np.arange(n) / RATE
    f = 440 * 2 ** ((midi - 69) / 12) * np.ones(n)
    if vib and n > .22 * RATE:
        f *= 1 + .005 * np.clip((t - .15) / .2, 0, 1) * np.sin(2 * np.pi * 5.8 * t)
    ph = np.cumsum(f) / RATE
    if kind == "tri":
        w = 4 * np.abs(ph % 1 - .5) - 1
    else:
        d = duty + (.07 * np.sin(2 * np.pi * 2.5 * t) if n > .3 * RATE else 0)
        w = np.where(ph % 1 < d, 1.0, -1.0) * .8
    a = np.minimum(1, t / .003)
    env = a * (.72 + .28 * np.exp(-t / .09))
    r = min(int(.012 * RATE), n // 3)
    if r > 0:
        env[-r:] *= np.linspace(1, 0, r)
    return w * env


rng = np.random.default_rng(7)
_t = lambda s: np.arange(int(s * RATE)) / RATE
tk = _t(.2)
KICK = np.sin(2 * np.pi * np.cumsum(46 + 110 * np.exp(-tk * 30)) / RATE) * np.exp(-tk * 16)
ts = _t(.16)
SNARE = (rng.uniform(-1, 1, len(ts)) * np.exp(-ts * 24) * .8 + np.sin(2 * np.pi * 190 * ts) * np.exp(-ts * 34) * .5)
th = _t(.05)
HAT = np.diff(rng.uniform(-1, 1, len(th) + 1)) * np.exp(-th * 85) * .8
to = _t(.14)
OHAT = np.diff(rng.uniform(-1, 1, len(to) + 1)) * np.exp(-to * 22) * .8


def render(name):
    tr = TRACKS[name]
    spp = RATE * 15 / tr["bpm"]
    seq = tr["seq"]
    bars = len(seq) * 8
    N = int(round(bars * 16 * spp))
    m = Mix(N + 2 * RATE)
    at = lambda g: int(round(g * spp))
    for si, sec in enumerate(seq):
        root_prog, mel = tr["ph"][sec["ph"]]
        scale = SCALES[sec.get("scale", tr["scale"])]
        key = tr["key"] + sec.get("tr", 0)
        vol = sec.get("vol", 1.0)
        kind = {"tri": "tri", "pulse": "pulse"}.get(sec.get("kind"), "pulse")
        duty = sec.get("duty", .5)
        for b in range(8):
            gb = si * 8 + b
            root = root_prog[b] - 1
            base = gb * 16
            # lead e harmonia
            row = mel[b]
            i = 0
            while i < 16:
                c = row[i]
                if c in REL:
                    j = i + 1
                    while j < 16 and row[j] == "-":
                        j += 1
                    n = int((j - i) * spp * (.82 if j - i == 1 else .95))
                    idx = root + REL[c]
                    midi = dm(key, scale, idx) + 12 + 12 * sec.get("oct", 0)
                    while midi > 92:
                        midi -= 12
                    acc = 1.0 if i % 4 == 0 else .85
                    if sec.get("lead", 1):
                        m.add(at(base + i), tone(n, midi, kind, duty) * .30 * vol * acc, 0.0)
                    if sec.get("harm"):
                        h = dm(key, scale, idx - 2) + 12 + 12 * sec.get("oct", 0)
                        while h > 88:
                            h -= 12
                        m.add(at(base + i), tone(n, h, "pulse", .125) * .13 * vol * acc, .35)
                    i = j
                else:
                    i += 1
            # arpejo
            if sec.get("arp"):
                pat = ARP[sec["arp"]]
                hold = 2 if sec["arp"] == "slow" else 1
                for s in range(0, 16, hold):
                    off = pat[(s // hold) % 4]
                    midi = dm(key, scale, root + off) + 24
                    while midi > 96:
                        midi -= 12
                    m.add(at(base + s), tone(int(hold * spp * .8), midi, "pulse", .125, False) * .085 * vol, -.4)
            # baixo
            if sec.get("bass"):
                pat = BASS_PAT[sec["bass"]]
                hits = [s for s in range(16) if pat[s] in BASS]
                for k, s in enumerate(hits):
                    e = hits[k + 1] if k + 1 < len(hits) else 16
                    midi = dm(key, scale, root + BASS[pat[s]]) - 12
                    m.add(at(base + s), tone(int((e - s) * spp * .88), midi, "tri", vib=False) * .36 * vol, 0.0)
            # bateria
            d = sec.get("drums")
            if d:
                kk, sn, hh = DRUMS[d]
                fill = b == 7
                for s in range(16):
                    pos = at(base + s)
                    if kk[s] == "x":
                        m.add(pos, KICK * .55 * vol)
                    if fill and b == 7 and s >= 8:
                        m.add(pos, SNARE * (.25 + .05 * (s - 8)) * vol)
                    elif sn[s] == "x":
                        m.add(pos, SNARE * .30 * vol)
                    if hh[s] == "x" and not (fill and s >= 8):
                        m.add(pos, HAT * (.16 if s % 4 else .24) * vol, .25)
                    elif hh[s] == "o":
                        m.add(pos, OHAT * .18 * vol, .25)
    # loop sem emenda: a cauda volta ao inicio
    L, R = m.L, m.R
    L[:2 * RATE] += 0
    tail = min(len(L) - N, 2 * RATE)
    L[:tail] += L[N:N + tail]
    R[:tail] += R[N:N + tail]
    x = np.stack([L[:N], R[:N]], 1)
    x *= .17 / np.sqrt(np.mean(x ** 2))
    x = np.tanh(x * 1.25) / np.tanh(1.25)
    x *= .93 / np.abs(x).max()
    return x, bars / (tr["bpm"] / 4)


def save(name, x, tmp):
    wav = Path(tmp) / (name + ".wav")
    with wave.open(str(wav), "wb") as w:
        w.setnchannels(2); w.setsampwidth(2); w.setframerate(RATE)
        w.writeframes((x * 32767).astype("<i2").tobytes())
    OUT.mkdir(parents=True, exist_ok=True)
    ogg = OUT / f"boss_{name}.ogg"
    subprocess.run([get_ffmpeg_exe(), "-y", "-loglevel", "error", "-i", str(wav), "-c:a", "libvorbis",
                    "-q:a", "4", str(ogg)], check=True)
    return ogg


if __name__ == "__main__":
    names = sys.argv[1:] or list(TRACKS)
    with tempfile.TemporaryDirectory() as tmp:
        for n in names:
            x, minutes = render(n)
            ogg = save(n, x, tmp)
            seam = float(np.abs(x[0] - x[-1]).max())
            print(f"{n:11s} {TRACKS[n]['title']:22s} {TRACKS[n]['bpm']} BPM  {len(x) / RATE:6.1f}s  "
                  f"emenda={seam:.3f}  {ogg.stat().st_size // 1024} KB", flush=True)
