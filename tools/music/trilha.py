"""Trilha completa do NEXORIA (10 faixas). Composicao e sintese originais.
Uso (na raiz): PYTHONPATH=backups/album/lib python tools/music/trilha.py [faixa ...]
Precisa de numpy, pyloudnorm e imageio-ffmpeg. Gera apps/client-godot/audio/music/<faixa>.ogg

Melodia: 8 colcheias por compasso. 1-7 = graus da escala, a-g = oitava acima,
A-G = oitava abaixo, '-' segura a nota, '.' pausa. Tudo e somado em anel, entao o laco nao tem emenda."""
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np
import pyloudnorm
from imageio_ffmpeg import get_ffmpeg_exe

RATE = 44100
OUT = Path(__file__).resolve().parents[2] / "apps/client-godot/audio/music"
MAJOR, MINOR = [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10]
DEGREE = {**{str(i + 1): i for i in range(7)}, **{c: 7 + i for i, c in enumerate("abcdefg")},
          **{c: i - 7 for i, c in enumerate("ABCDEFG")}}


def S(ph, lead=None, **k):
    """Secao: frase + instrumento da melodia + camadas."""
    return dict(ph=ph, lead=lead, **k)


# (acordes, 8 compassos de melodia)
T = {
    "menu": dict(titulo="Nexoria", key=62, scale=MAJOR, bpm=126, lufs=-16.5, ph={
        "A": ("16451625", "1.5.b-a- 6.3.c-a- 4.6.a-6- 5---7.b- 1.5.b-a- c-b-a-6- 4.6.b-a- 7---5---"),
        "B": ("45364511", "a-a-6-a- b-b-7-b- c--b7-5- a-6-e-c- d-c-a-6- b-d-7-5- a---5-3- 1-----.."),
        "C": ("64156425", "c-----b- a---6--- 5-----6- 7---5--- c-----e- d---a--- 6---4--- 5---7---")},
        seq=[S("A", harp=1, pad=1), S("A", "ocarina", harp=1, bass="calmo", perc="leve"),
             S("B", "chip", harp=1, pad=1, bass="anda", perc="marcha"),
             S("C", "sino", pad=1, counter=1, bass="longo"),
             S("A", "chip", orn=1, harp=1, pad=1, counter=1, bass="anda", perc="marcha"),
             S("B", "chip", dobra=1, orn=1, harp=1, pad=1, counter=1, bass="anda", perc="cheio"),
             S("C", "ocarina", harp=1, pad=1, bass="longo", perc="leve")]),
    "dia": dict(titulo="Manhã no Vale", key=67, scale=MAJOR, bpm=92, lufs=-17.5, ph={
        "A": ("15641345", "3--.5.6- 5--.2--- 1--.3.6- 6--.4--- 3--.5.a- 7--.5--- 6-a-6-4- 5-----.."),
        "B": ("41264151", "a--6a-c- c.a.5--- 4--66-a- a.6.3--- a--6a-d- c.b.a-5- 7--67-b- a-----.."),
        "C": ("63416325", "a---3--- 5---7--- 6---a--- 5-----3- 6---a--- b---7--- a-6-4-6- 5-----..")},
        seq=[S("A", "kalimba", harp=1, pad=1), S("A", "ocarina", harp=1, bass="calmo", perc="leve"),
             S("B", "ocarina", harp=1, pad=1, bass="calmo", perc="leve", counter=1),
             S("C", "kalimba", pad=1, bass="longo"),
             S("A", "ocarina", orn=1, harp=1, pad=1, counter=1, bass="calmo", perc="leve"),
             S("B", "sino", harp=1, pad=1, bass="longo")]),
    "tarde_calor": dict(titulo="Tarde de Calor", key=65, scale=MAJOR, bpm=84, swing=.16, lufs=-17.5, ph={
        "A": ("16253645", "..3-5-6- 5---3--- ..4-6-a- 7--65--- ..5-7-b- a---6--- ..6-4-6- 5-----.."),
        "B": ("44362511", "a---6-a- c---a--- b---7-5- a-----.. 6-4-6-a- b---7--- a-5-3-5- 1-----.."),
        "C": ("62516245", "c-a-6--- 6-4-2--- b-7-5--- 5-3-1--- c-a-6--- d-b-a--- a---6--- 7---5---")},
        seq=[S("A", "kalimba", violao=1, bass="longo"), S("A", "ocarina", violao=1, bass="calmo", perc="bossa"),
             S("B", "ocarina", violao=1, pad=1, bass="calmo", perc="bossa"),
             S("C", "kalimba", pad=1, counter=1, bass="longo", perc="leve"),
             S("A", "sino", orn=1, violao=1, pad=1, counter=1, bass="calmo", perc="bossa")]),
    "noite": dict(titulo="Noite Incerta", key=69, scale=MINOR, bpm=66, lufs=-19, ph={
        "A": ("16451625", "5-----3- 1-----.. 4-----6- 5-----.. 5-----a- 6---3--- 4---2--- 7-----.."),
        "B": ("67114155", "3-----1- 2-----.. 3---5--- 1-----.. a---6--- 5---3--- 2---4--- 7-----..")},
        seq=[S("A", "sino", pad=1), S("A", "ocarina", pad=1, harp=1, bass="longo"),
             S("B", "sino", pad=1, counter=1, bass="longo"),
             S("A", "ocarina", pad=1, harp=1, counter=1, bass="longo"), S("B", None, pad=1, harp=1)]),
    "caverna": dict(titulo="Ecos de Pedra", key=64, scale=MINOR, bpm=74, lufs=-18.5, ph={
        "A": ("11671425", "1...5... ..3-2-1- 6...3... 2-----.. 1...5... 6---4--- ..4-2--- 7-----.."),
        "B": ("44116655", "a---..6- 4-----.. 5---..3- 1-----.. a---..6- 3-----.. 5---..4- 7-----..")},
        seq=[S("A", "kalimba", pad=1), S("A", "sino", pad=1, bass="longo", perc="gotas"),
             S("B", "ocarina", pad=1, harp=1, bass="longo", perc="gotas"),
             S("A", "kalimba", orn=1, pad=1, counter=1, bass="longo", perc="gotas"),
             S("B", "sino", pad=1, bass="longo")]),
    "boss_lobo": dict(titulo="Presas na Névoa", key=69, scale=MINOR, bpm=138, lufs=-16.5, ph={
        "A": ("11651451", "1.1.3.5. a-..5-3- 6.6.a.c. 7-..5--- 1.1.3.5. d-c-a-6- 7.b.d.b. a-----.."),
        "B": ("67116755", "c--ba-6- b--7b-d- c--ba-5- a-----.. c--ba-6- b--7b-d- e---d-b- 7-----.."),
        "C": ("41416425", "6-----4- 5-----3- 6---a--- 5-----.. 3---6--- 4---a--- 4---2--- 7-----..")},
        seq=[S("A", None, harp=1, bass="corre", perc="tambor"),
             S("A", "chip", harp=1, bass="corre", perc="tambor"),
             S("B", "chip", pad=1, harp=1, bass="corre", perc="cheio"),
             S("C", "ocarina", pad=1, counter=1, bass="longo", perc="tambor"),
             S("A", "chip", dobra=1, orn=1, pad=1, bass="corre", perc="cheio"),
             S("B", "chip", dobra=1, pad=1, harp=1, counter=1, bass="corre", perc="cheio"),
             S("C", "sino", pad=1, harp=1, bass="longo")]),
    "boss_tempestade": dict(titulo="Tempestade no Vale", key=62, scale=MINOR, bpm=132, lufs=-17, ph={
        "A": ("17651765", "5--35-a- 4--24-7- 3--13-6- 2--G2-5- 5--35-a- b--7b-d- c---a-6- 7-----.."),
        "B": ("41514125", "a-6-a-d- c-a-5--- b-7-b-d- c-----.. d-c-a-6- e-c-a--- 6-b-a-6- 7-----.."),
        "C": ("66334455", "3---a--- 6-----.. 5---b--- 7-----.. 6---d--- a-----.. 5---b--- 7-----..")},
        seq=[S("A", None, harp=1, pad=1, bass="longo"), S("A", "sino", harp=1, pad=1, bass="anda", perc="leve"),
             S("B", "chip", harp=1, pad=1, bass="anda", perc="marcha"),
             S("C", "ocarina", harp=1, pad=1, counter=1, bass="longo", perc="tambor"),
             S("A", "chip", orn=1, harp=1, pad=1, bass="anda", perc="marcha"),
             S("B", "chip", dobra=1, harp=1, pad=1, counter=1, bass="corre", perc="cheio"),
             S("C", "sino", harp=1, pad=1, bass="longo")]),
    "boss_desafio": dict(titulo="Desafio do Vale", key=64, scale=MINOR, bpm=134, lufs=-16.5, ph={
        "A": ("16371645", "1-3-5-3- 6--53--- 5-7-b-7- 4---2--- 1-3-5-a- c--ba--- d-c-a-6- 7---b---"),
        "B": ("37163745", "c--bc-e- d--cb--- c--ba-5- a---6--- c--bc-e- d--cd-f- f-d-c-a- b---7---"),
        "C": ("63416325", "a---3--- 7---5--- a---6--- 5-----.. a---c--- b---7--- 4---6--- 5---7---")},
        seq=[S("A", None, harp=1, bass="anda", perc="tambor"), S("A", "chip", harp=1, bass="anda", perc="marcha"),
             S("B", "chip", harp=1, pad=1, bass="corre", perc="cheio"),
             S("C", "ocarina", pad=1, counter=1, bass="longo", perc="tambor"),
             S("A", "chip", orn=1, harp=1, pad=1, counter=1, bass="anda", perc="marcha"),
             S("B", "chip", dobra=1, orn=1, harp=1, pad=1, counter=1, bass="corre", perc="cheio"),
             S("C", "sino", harp=1, pad=1, bass="longo")]),
    "boss_forja": dict(titulo="Forja e Fogueira", key=67, scale=MAJOR, bpm=112, swing=.2, lufs=-17, ph={
        "A": ("14151451", "1.3.5.3. 6.6.a-6- 5.3.1.3. 2--35--- 1.3.5.a. d.c.a-6- 7.b.7.5. a-----.."),
        "B": ("41254151", "a-a.6-4- 5-5.3-1- 4-4.6-a- 7--a7-5- a-a.d-a- c-b.a-5- 7.b.d.b. a-----.."),
        "C": ("64156425", "3---6--- a---6--- 5-----3- 2-----.. 3---a--- d---a--- 6---4--- 5---7---")},
        seq=[S("A", "kalimba", violao=1, perc="forja"), S("A", "ocarina", violao=1, bass="calmo", perc="forja"),
             S("B", "chip", violao=1, pad=1, bass="anda", perc="forja"),
             S("C", "sino", pad=1, counter=1, bass="longo", perc="leve"),
             S("A", "chip", orn=1, violao=1, counter=1, bass="anda", perc="forja"),
             S("B", "ocarina", dobra=1, violao=1, pad=1, bass="anda", perc="forja")]),
    "boss_legado": dict(titulo="Legado", key=60, scale=MINOR, bpm=76, lufs=-18, ph={
        "A": ("16371425", "5-----3- a-----6- 7---5--- 4---2--- 5-----a- d---c-a- 6---4--- 7-----.."),
        "B": ("63416345", "c---a--- b---7--- d-c-a--- c-----.. c---e--- b---7--- a---6--- 7-----..")},
        seq=[S("A", "sino", pad=1), S("A", "ocarina", harp=1, pad=1, bass="longo"),
             S("B", "ocarina", harp=1, pad=1, counter=1, bass="longo", perc="leve"),
             S("A", "chip", dobra=1, harp=1, pad=1, counter=1, bass="calmo", perc="leve"),
             S("B", "sino", pad=1, bass="longo")]),
}

# colcheias: baixo R raiz, F quinta, O oitava; percussao k bumbo, t tambor, s escova, h chocalho, w madeira, m metal
BASS = {"longo": "R-------", "calmo": "R--.F-..", "anda": "R.R.F.O.", "corre": "R.RRO.FR"}
PERC = {
    "leve": ["k.......", "..h.h.h."], "marcha": ["k...k...", "..s...s.", "h.h.h.hh"],
    "cheio": ["k..kk...", "..s...s.", "hhhhhhhh", "......tt"], "tambor": ["k.....k.", "..t.t..t"],
    "bossa": ["k..k....", "w..w..w.", "hhhhhhhh"], "gotas": ["k.......", ".....w..", "..w....."],
    "forja": ["k...k...", "..m...m.", "h.hhh.hh", "...w...."],
}

rng = np.random.default_rng(41)


# ---------------------------------------------------------------- instrumentos
def hz(m):
    return 440 * 2 ** ((m - 69) / 12)


def partials(f, secs, amps, decay=None, vib=0.0, detune=0.0):
    """Soma de harmonicos abaixo de 6 kHz: som 8-bit arredondado, sem serrilhado."""
    t = np.arange(int(secs * RATE)) / RATE
    ph = 2 * np.pi * f * (1 + detune) * t
    if vib:
        ph = ph + vib * f * np.clip((t - .25) / .4, 0, 1) * -np.cos(2 * np.pi * 5.1 * t) / 5.1
    out = np.zeros(len(t))
    for h, a in amps:
        if f * h < 6000:
            out += a * np.sin(h * ph) * (np.exp(-t * decay * h ** .7) if decay else 1)
    return out


def shape(x, att, rel, sustain=1.0, fall=.25):
    t = np.arange(len(x)) / RATE
    e = np.minimum(1, t / att) * (sustain + (1 - sustain) * np.exp(-t / fall))
    r = min(int(rel * RATE), len(x))
    e[-r:] *= .5 + .5 * np.cos(np.linspace(0, np.pi, r))
    return x * e


PULSE = [(h, np.sin(np.pi * h * .3) / h * np.exp(-h / 7)) for h in range(1, 16)]
SOFTSAW = [(h, 1 / h * np.exp(-h / 3)) for h in range(1, 9)]
TRI = [(1, 1), (3, .12), (5, .04), (2, .10)]


def voice(name, m, secs):
    f = hz(m)
    if name == "chip":
        return shape(partials(f, secs + .08, PULSE, vib=.006), .012, .08, .6) * .62
    if name == "ocarina":
        x = partials(f, secs + .12, [(1, 1), (2, .16), (3, .07)], vib=.007)
        air = np.convolve(rng.normal(0, 1, len(x)), np.ones(12) / 12, "same") * .03
        return shape(x + air, .045, .12, .85) * .52
    if name == "kalimba":
        return shape(partials(f, max(secs, .9) + .5, [(1, 1), (2, .25), (5.4, .10)], 3.2), .004, .2) * .72
    if name == "sino":
        return shape(partials(f, max(secs, 1.2) + 1, [(1, 1), (2.76, .16), (2, .18), (5.4, .03)], 1.9), .005, .4) * .55
    if name == "harpa":
        return shape(partials(f, 1.1, [(1, 1), (2, .4), (3, .16), (4, .07)], 3.8), .005, .2) * .30
    if name == "violao":
        return shape(partials(f, .9, [(1, 1), (2, .5), (3, .28), (4, .12), (5, .06)], 4.6), .006, .15) * .24
    if name == "pad":
        x = partials(f, secs + .7, SOFTSAW, detune=.0022) + partials(f, secs + .7, SOFTSAW, detune=-.0022)
        return shape(x, .55, .7) * .062
    if name == "contra":
        return shape(partials(f, secs + .25, SOFTSAW, vib=.005), .14, .25) * .17
    if name == "baixo":
        return shape(partials(f, secs + .06, TRI), .010, .06, .65, .3) * .50
    raise KeyError(name)


def noise(secs, lo, hi, decay):
    n = int(secs * RATE)
    s = np.fft.rfft(rng.normal(0, 1, n))
    fr = np.fft.rfftfreq(n, 1 / RATE)
    s *= np.exp(-(np.log((fr + 1) / np.sqrt(lo * hi)) / np.log(hi / lo) * 2) ** 2)
    x = np.fft.irfft(s, n)
    return shape(x / np.abs(x).max() * np.exp(-np.arange(n) / RATE * decay), .003, .02)


def drum(kind):
    t = np.arange(int(.4 * RATE)) / RATE
    if kind == "k":
        return shape(np.sin(2 * np.pi * (52 * t + 1.6 * (1 - np.exp(-t * 32)))) * np.exp(-t * 11), .004, .05) * .55
    if kind == "t":
        return shape(np.sin(2 * np.pi * (98 * t + 1.2 * (1 - np.exp(-t * 24)))) * np.exp(-t * 10), .004, .05) * .34
    if kind == "w":
        return shape((np.sin(2 * np.pi * 820 * t) + .4 * np.sin(2 * np.pi * 1310 * t)) * np.exp(-t * 48), .002, .05) * .13
    if kind == "m":
        return shape(sum(np.sin(2 * np.pi * f * t) * np.exp(-t * d) for f, d in ((1180, 13), (1890, 18), (2730, 26))),
                     .002, .05) * .055
    if kind == "s":
        return noise(.2, 900, 3800, 20) * .16
    return noise(.07, 4200, 8000, 60) * .05


# ---------------------------------------------------------------- composicao
def pitch(tr, idx, chord):
    o, i = divmod(idx, 7)
    m = tr["key"] + 12 * o + tr["scale"][i]
    # dominante do modo menor usa a sensivel (7o grau elevado)
    return m + (1 if tr["scale"] is MINOR and i == 6 and chord == 4 else 0)


def notes(row):
    i = 0
    while i < len(row):
        if row[i] in DEGREE:
            j = i + 1
            while j < len(row) and row[j] == "-":
                j += 1
            yield i, j - i, DEGREE[row[i]]
            i = j
        else:
            i += 1


def near(target, tr, chord, tones=(0, 2, 4)):
    options = [pitch(tr, chord + d, chord) + 12 * o for d in tones for o in range(-4, 3)]
    return min(options, key=lambda m: abs(m - target))


def render(name):
    tr = T[name]
    slot = 30 / tr["bpm"]
    swing = tr.get("swing", 0)
    n = int(round(len(tr["seq"]) * 64 * slot * RATE))
    bus = {k: np.zeros((2, n)) for k in ("seco", "sala", "eco")}

    def put(where, start, sig, pan=0.0, gain=1.0):
        whole = int(start)
        start = whole + (swing if whole % 2 and start == whole else 0) + (start - whole)
        idx = (int(start * slot * RATE) + np.arange(len(sig))) % n
        for ch, g in enumerate((np.sqrt((1 - pan) / 2), np.sqrt((1 + pan) / 2))):
            np.add.at(bus[where][ch], idx, sig * g * gain * 1.3)

    kit = {k: drum(k) for k in "ktwmsh"}
    counter = tr["key"] - 3
    for si, sec in enumerate(tr["seq"]):
        chords, mel = tr["ph"][sec["ph"]]
        for b, row in enumerate(mel.split()):
            at = (si * 8 + b) * 8
            chord = int(chords[b]) - 1
            swell = .88 + .12 * np.sin(np.pi * (b % 4 + .5) / 4)  # frases de 4 compassos respiram
            if sec["lead"]:
                for i, length, deg in notes(row):
                    m = pitch(tr, deg, chord)
                    if sec["lead"] in ("sino", "kalimba") and m < 67:
                        m += 12
                    while m > 86:
                        m -= 12
                    acc = swell * (1 if i % 4 == 0 else .86) * rng.uniform(.94, 1.04)
                    if sec.get("orn") and length >= 4 and i:
                        put("eco", at + i - .25, voice(sec["lead"], pitch(tr, deg + 1, chord), slot * .2), 0, acc * .4)
                    put("eco", at + i, voice(sec["lead"], m, length * slot * .92), -.06, acc)
                    if sec.get("dobra"):
                        put("sala", at + i, voice("ocarina", near(m - 5, tr, chord), length * slot * .9), .3, acc * .42)
            if sec.get("counter"):
                for h in (0, 4):
                    counter = near(counter + (2 if (b + h // 4) % 4 < 2 else -2), tr, chord)
                    counter = min(max(counter, 54), 69)
                    counter = near(counter, tr, chord)
                    put("sala", at + h, voice("contra", counter, slot * 3.8), .38, swell)
            if sec.get("pad"):
                for k, c in enumerate((55, 60, 64)):
                    put("sala", at, voice("pad", near(c, tr, chord, ((0, 4), (2,), (4, 6))[k]), slot * 8), (-.5, .5, 0)[k])
            if sec.get("harp"):
                order = ([0, 2, 4, 7, 9, 7, 4, 2], [0, 4, 7, 9, 11, 9, 7, 4])[b % 2]
                base = 0 if pitch(tr, chord, chord) < 67 else -7
                for s, d in enumerate(order):
                    if b % 8 == 7 and s > 5:
                        continue
                    put("sala", at + s, voice("harpa", pitch(tr, chord + d + base, chord), 0), -.42,
                        (1 if s % 4 == 0 else .72) * rng.uniform(.85, 1.05))
            if sec.get("violao"):
                for s in (0, 3, 4, 6) if b % 2 else (0, 2, 3, 6):
                    for k, c in enumerate((55, 60, 64)):
                        put("sala", at + s + k * .06, voice("violao", near(c, tr, chord), 0), -.35,
                            (1 if s == 0 else .7) * rng.uniform(.85, 1.05))
            if sec.get("bass"):
                pat = BASS[sec["bass"]]
                root = near(43, tr, chord, (0,))
                hits = [s for s in range(8) if pat[s] in "RFO"]
                for s in hits:
                    e = s + 1
                    while e < 8 and pat[e] == "-":
                        e += 1
                    m = {"R": root, "F": near(root + 7, tr, chord, (4,)), "O": root + 12}[pat[s]]
                    put("seco", at + s, voice("baixo", m, (e - s) * slot * .9), 0, .95 if s == 0 else .75)
            if sec.get("perc"):
                for line in PERC[sec["perc"]]:
                    for s, c in enumerate(line):
                        if c == "." or (c == "t" and sec["perc"] == "cheio" and b % 4 != 3):
                            continue
                        put("sala" if c in "wmts" else "seco", at + s, kit[c], {"h": .3, "w": -.3, "m": .25}.get(c, 0),
                            (1 if s % 4 == 0 else .75) * rng.uniform(.85, 1.05))

    # eco em colcheia pontuada + sala: convolucao circular, a cauda entra no comeco do laco
    d = int(slot * 1.5 * RATE)
    echo = sum(np.roll(bus["eco"] if k % 2 else bus["eco"][::-1], d * k, 1) * .26 * .42 ** (k - 1) for k in (1, 2, 3))
    size = 2.6 if name in ("caverna", "noite", "boss_legado") else 1.5
    t = np.arange(int(size * RATE)) / RATE
    fr = np.fft.rfftfreq(n, 1 / RATE)
    wet = bus["sala"] * .8 + bus["eco"] + echo
    room = np.zeros_like(wet)
    for ch in (0, 1):
        ir = np.zeros(n)
        ir[:len(t)] = rng.normal(0, 1, len(t)) * np.exp(-t * 6.9 / size) * np.minimum(1, t / .012)
        spec = np.fft.rfft(ir) / np.sqrt(np.sum(ir ** 2))
        spec *= 1 / (1 + (fr / 2600) ** 2) * (fr / (fr + 180))
        room[ch] = np.fft.irfft(np.fft.rfft(wet[ch]) * spec, n)
    x = bus["seco"] + bus["sala"] + bus["eco"] + echo + room * (.42 if size > 2 else .26)
    tone = (fr ** 2 / (fr ** 2 + 38 ** 2)) / np.sqrt(1 + (fr / 6500) ** 4)
    x = np.stack([np.fft.irfft(np.fft.rfft(c) * tone, n) for c in x], 1)
    meter = pyloudnorm.Meter(RATE)
    for _ in range(3):
        x *= 10 ** ((tr["lufs"] - meter.integrated_loudness(x)) / 20)
        hot = np.abs(x) > .6
        x[hot] = np.sign(x[hot]) * (.6 + .28 * np.tanh((np.abs(x[hot]) - .6) / .28))
    return x


def check():
    """Toda nota em tempo forte (1 e 3) deve pertencer ao acorde (triade, 7a ou 9a)."""
    bad = []
    for name, tr in T.items():
        for ph, (chords, mel) in tr["ph"].items():
            bars = mel.split()
            assert len(bars) == len(chords) == 8 and all(len(r) == 8 for r in bars), (name, ph)
            for b, row in enumerate(bars):
                for i, _, deg in notes(row):
                    if i % 4 == 0 and (deg - int(chords[b]) + 1) % 7 not in (0, 1, 2, 4, 6):
                        bad.append(f"{name}/{ph} compasso {b + 1}")
    assert not bad, bad


def save(name, x):
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "a.wav"
        with wave.open(str(wav), "wb") as w:
            w.setnchannels(2)
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes((x * 32767).astype("<i2").tobytes())
        subprocess.run([get_ffmpeg_exe(), "-y", "-loglevel", "error", "-i", str(wav), "-c:a", "libvorbis",
                        "-q:a", "3", "-metadata", "title=" + T[name]["titulo"], str(OUT / f"{name}.ogg")], check=True)


if __name__ == "__main__":
    check()
    for name in sys.argv[1:] or T:
        x = render(name)
        save(name, x)
        print(f"{name:16s} {T[name]['titulo']:20s} {T[name]['bpm']:3d} BPM {len(x) / RATE:6.1f}s "
              f"emenda={np.abs(x[0] - x[-1]).max():.3f} pico={np.abs(x).max():.2f} "
              f"{(OUT / f'{name}.ogg').stat().st_size // 1024} KB", flush=True)
