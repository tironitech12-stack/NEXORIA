"""Som do trailer: Moinhos de vento, Armadilha e Nexoria emendadas nos tempos fortes, e os efeitos, todos sintetizados aqui.
Uso: python som.py <pasta de saída>  -> som_h.wav e som_v.wav (mistura) e efeitos_h.wav e efeitos_v.wav (sem música), 48 kHz."""
import sys
from math import gcd
from pathlib import Path

from collections import defaultdict

import numpy as np
import pyloudnorm
import soundfile as sf
from scipy.signal import butter, resample_poly, sosfilt

import roteiro as R

SR = 48000
rng = np.random.default_rng(1912)


def n(d):
    return int(d * SR)


def ts(d):
    return np.arange(n(d)) / SR


def noise(d):
    return rng.standard_normal(n(d))


def band(x, lo, hi, order=2):
    if lo and hi:
        return sosfilt(butter(order, [lo, hi], "band", fs=SR, output="sos"), x)
    return sosfilt(butter(order, lo or hi, "high" if lo else "low", fs=SR, output="sos"), x)


def decay(d, tau, attack=.002):
    t = ts(d)
    return np.exp(-t / tau) * np.minimum(1, t / attack)


def soft(x, i=.3, o=.4):
    """Entra e sai sem estalo."""
    x = x.copy()
    a, b = min(n(i), len(x) // 2), min(n(o), len(x) // 2)
    x[:a] *= np.linspace(0, 1, a) ** 2
    x[len(x) - b:] *= np.linspace(1, 0, b) ** 2
    return x


def room(x, wet=.25, d=1.2, tone=3500):
    ir = band(noise(d), None, tone) * np.exp(-ts(d) / (d / 5))
    ir /= np.sqrt((ir ** 2).sum())
    size = len(x) + len(ir)
    y = np.fft.irfft(np.fft.rfft(x, size) * np.fft.rfft(ir, size), size)
    y[:len(x)] += x / max(wet, 1e-6)
    return y * wet


def slow(d, rate, lo=.4):
    k = rng.random(int(d * rate) + 4)
    return lo + (1 - lo) * np.interp(np.arange(n(d)) / SR * rate, np.arange(len(k)), k)


# --- ambientes ---
def wind(d, tone=420):
    return band(noise(d), 90, tone) * slow(d, 1.6) * 1.3 + band(noise(d), 600, 1400) * slow(d, 2.3, .1) * .12


def crickets(d):
    t, out = ts(d), np.zeros(n(d))
    for f, rate, ph in ((4300, 2.6, 0), (4750, 2.1, .4), (3900, 3.1, .8)):
        chirp = (((t * rate + ph) % 1) < .32) * (np.sin(2 * np.pi * 27 * t) > 0)
        out += np.sin(2 * np.pi * f * t) * np.convolve(chirp, np.hanning(200) / 100, "same") * rng.uniform(.5, 1)
    return out * .12


def birds(d, count):
    out = np.zeros(n(d) + SR)
    for _ in range(count):
        at, f = rng.uniform(0, d - .5), rng.uniform(2300, 4200)
        for k in range(rng.integers(2, 6)):
            t = ts(.09)
            tone = f * (1 + rng.uniform(-.25, .3) * t / .09 + .04 * np.sin(2 * np.pi * 38 * t))
            i = n(at + k * .115)
            out[i:i + len(t)] += np.sin(2 * np.pi * np.cumsum(tone) / SR) * np.hanning(len(t)) * rng.uniform(.3, 1)
    return room(out[:n(d)], .3)[:n(d)] * .28


def fire(d):
    out = band(noise(d), 60, 380) * slow(d, 7) * .8
    for _ in range(int(d * 16)):
        i, L = rng.integers(0, n(d) - 900), rng.integers(80, 700)
        out[i:i + L] += band(rng.standard_normal(L), 900, 6000) * np.exp(-np.arange(L) / (L / 5)) * rng.uniform(.2, 1.5)
    return out


def rain(d):
    return band(noise(d), 900, 9000) * .5 * slow(d, 3, .8) + band(noise(d), 200, 700) * .4


def water(d):
    return band(noise(d), 350, 1500) * slow(d, 9, .3) * .6


# --- efeitos ---
def whoosh(d=.7, lo=250, hi=3200):
    x, out, e = noise(d), np.zeros(n(d)), np.sin(np.linspace(0, np.pi, n(d))) ** 2
    u = np.linspace(0, 1, n(d))
    for k in range(6):
        f = lo * (hi / lo) ** (k / 5)
        out += band(x, f * .8, f * 1.25) * np.exp(-((u * 5 - k) / 1.1) ** 2)
    return out * e * 1.6


def boom(d=2.4, f=46):
    t = ts(d)
    return np.sin(2 * np.pi * np.cumsum(f * (1 + 2.2 * np.exp(-t / .045))) / SR) * decay(d, d / 4.5, .003) + band(noise(d), None, 260) * decay(d, .13) * 1.2


def thunder(d=3.2):
    return (band(noise(d), None, 170) * decay(d, .85, .01) * slow(d, 13, .15) * 5 + band(noise(d), 700, 5000) * decay(d, .10) * .9)


def chop():
    return room(band(noise(.25), 180, 1300) * decay(.25, .035) * 1.6 + np.sin(2 * np.pi * 145 * ts(.25)) * decay(.25, .05), .4, .6)


def hammer():
    t = ts(.22)
    return room((np.sin(2 * np.pi * 420 * t) + .5 * np.sin(2 * np.pi * 1130 * t)) * decay(.22, .03) + band(noise(.22), 500, 3000) * decay(.22, .012), .4, .5)


def pick():
    t = ts(.7)
    return room(sum(np.sin(2 * np.pi * f * t) * decay(.7, q) * a for f, q, a in ((2140, .16, .6), (3370, .11, .5), (5230, .07, .4))) + band(noise(.7), 300, 1800) * decay(.7, .025), .45, 1.4)


def step(soft_=1.0):
    return band(noise(.14), 120, 900 * soft_) * decay(.14, .028, .004)


def bow():
    t = ts(.5)
    return np.sin(2 * np.pi * 130 * t * (1 - .1 * t)) * decay(.5, .06) + np.pad(whoosh(.35, 900, 5200), (n(.03), n(.12)))[:n(.5)] * .8


def howl(d=2.3):
    t = ts(d)
    f = np.interp(t, [0, .35, .8, d * .75, d], [270, 440, 520, 500, 330]) * (1 + .009 * np.sin(2 * np.pi * 5.3 * t))
    ph = 2 * np.pi * np.cumsum(f) / SR
    x = sum(np.sin(k * ph) * a for k, a in ((1, 1), (2, .42), (3, .2), (4, .07))) + band(noise(d), 400, 1100) * .10
    return room(soft(x, .25, .8) * .5, .45, 2.6, 2500)


def growl(d=1.1):
    t = ts(d)
    saw = ((np.cumsum(62 + 12 * np.sin(2 * np.pi * 2.1 * t)) / SR) % 1) * 2 - 1
    return soft(np.tanh(band(saw + noise(d) * .5, 90, 900) * (1 + .7 * np.sin(2 * np.pi * 27 * t)) * 2.4), .08, .3)


def shimmer(d=2.6):
    t = ts(d)
    x = sum(np.sin(2 * np.pi * f * t + rng.uniform(0, 6)) * decay(d, rng.uniform(.4, 1), .03) * a for f, a in ((880, .5), (1318.5, .5), (1760, .35), (2637, .3), (3520, .16)))
    return room(x * .3, .5, 2.2, 7000)


def drip():
    t = ts(.12)
    return room(np.sin(2 * np.pi * np.cumsum(900 + 9000 * t) / SR) * decay(.12, .025), .5, 1.8, 5000)


def pop(f=520):
    t = ts(.13)
    return np.sin(2 * np.pi * np.cumsum(f * (1 + 4 * t)) / SR) * decay(.13, .03)


def key():
    return band(noise(.035), 1400, 6000) * decay(.035, .006)


def riser(d):
    u = np.linspace(0, 1, n(d))
    return sum(band(noise(d), f, f * 1.7) * np.clip(u * 5 - k, 0, 1) for k, f in enumerate((200, 420, 900, 1900, 3900))) * u ** 2 * .5


def moeda():
    t = ts(.6)
    return sum(np.sin(2 * np.pi * f * t) * decay(.6, q) * a for f, q, a in ((3150, .16, .5), (4720, .11, .4), (6890, .06, .25)))


def moedas():
    return sum(np.pad(moeda(), (k * 2200, (3 - k) * 2200)) for k in range(4))


def sussurro(d=.5):
    return band(noise(d), 1500, 5200) * slow(d, 14, .05) * np.hanning(n(d)) * .8


def vidro():
    """Lampião que se apaga: um toque metálico e o sopro."""
    return room(band(noise(.5), 300, 1600) * decay(.5, .12, .03) + sum(np.sin(2 * np.pi * f * ts(.5)) * decay(.5, .05) * .3 for f in (1870, 2930)), .4, 1.4)


def zumbido():
    t = ts(.5)
    return np.tanh(3 * np.sin(2 * np.pi * 120 * t)) * decay(.5, .12) * .4 + band(noise(.5), 3000, 9000) * decay(.5, .03)


def motor(d):
    return (band(noise(d), 30, 160) * 3.2 + band(noise(d), 160, 900) * 1.1 + band(noise(d), 900, 4000) * .25) * slow(d, 11, .7)


def build(f):
    r = R.montar(f)
    N = int(r["total"] / R.FPS * SR)
    fx = np.zeros((N, 2))
    V = f == "v"

    def put(at, x, db=0, pan=0.0):
        i = int(at * SR)
        if i < 0:
            x, i = x[-i:], 0
        x = x[:max(0, N - i)] * 10 ** (db / 20)
        a = (pan + 1) * np.pi / 4
        fx[i:i + len(x), 0] += x * np.cos(a) * 1.3
        fx[i:i + len(x), 1] += x * np.sin(a) * 1.3

    def bed(at, x, db):
        x = soft(x)
        put(at, x, db - 3, -.7)
        put(at + .013, x, db - 3, .7)

    def passos(at, d, db=-15, cada=.24, de=0.0, para=0.0):
        k = max(1, int(d / cada))
        for j in range(k):
            put(at + j * cada, step(rng.uniform(.8, 1.2)), db, de + (para - de) * j / k)

    # Cena fora do corte: o som dela cai depois do fim e não entra.
    P = defaultdict(lambda: (r["total"] / R.FPS + 10, 1.0, .5))
    P.update({p["nome"]: (p["inicio"], p["dura"], p["compasso"] / 4) for p in r["planos"]})
    # 1 a 4: fogo, machado, martelo, casas (os golpes usam a mesma conta das cenas)
    t, d, b = P["fogueira"]
    bed(t, fire(d + .5), -15); bed(t, crickets(d + .3), -23); bed(t, wind(d), -24)
    t, d, b = P["machado"]
    q = t + d
    while q > t:
        if q < t + d - .01:
            put(q, chop(), -8, .1)
        q -= 2 * b
    bed(t, birds(d + 3, 12), -20)
    t, d, b = P["estaca"]
    for k in range(int(d / (2 * b)) + 1):
        put(t + 2 * k * b, hammer(), -8, .1); put(t + 2 * k * b, chop(), -11, .1)
    passos(t, d * .9, -17, .22, .8, .3)
    t, d, b = P["lote"]
    m = b * .5 if V else b
    for k in range(int(d * .85 / m)):
        put(t + k * m, hammer(), -17, -.4); put(t + k * m, hammer(), -18, .4)
    for k in (1, 2, 3):
        put(t + k * d / 4, boom(1.1, 62), -11); put(t + k * d / 4 + .02, chop(), -9); put(t + k * d / 4 - .25, whoosh(.3), -17)
    bed(t + d * .7, crickets(d * .4), -23)
    # gameplay real: os instantes são os de recortes.py (digitação, resposta, moedas, troca de fase)
    t, d, b = P["j_conselho"]
    manda = .57 if V else 1.42
    for k in range(int((manda - .15) / .075)):
        put(t + .02 + k * .075 + rng.uniform(0, .02), key(), -17, .4)
    put(t + manda, pop(620), -13, .4); bed(t, rain(d), -27); bed(t, birds(d, 6), -24)
    t, d, b = P["j_trama"]
    put(t + .12, moedas(), -13, -.3); bed(t, rain(d), -26)
    t, d, b = P["j_cidade"]
    for k in range(4 if V else 6):
        put(t + k * 60 / 116, boom(1.0, 58), -10 + k * .4); put(t + k * 60 / 116 + .02, hammer(), -14)
    # 6 e 7: a moeda
    t, d, b = P["mercado"]
    put(t + d * .34, moeda(), -17, .2); put(t + d * .58, moeda(), -20, .1); put(t + d * .83, whoosh(.45, 300, 1800), -18, .1)
    bed(t, birds(d, 6), -23)
    t, d, b = P["cofre"]
    put(t, boom(2.4, 40), -6)
    put(t + .62, moeda(), -9, .3)
    for k in range(6):
        put(t + .66 + k * .05, moeda(), -18 - k, .3)
    bed(t, wind(d, 200), -26); put(t + d * .72, room(step(.6), .4, .8), -10, -.3)
    # 8, 10, 11
    t, d, b = P["tributo"]
    passos(t, d * .42, -13, .23, .8, .2); passos(t + .1, d * .44, -15, .23, .9, .4)
    put(t + d * .55, moedas(), -17, .1)
    put(t + d * .85, moedas(), -18, .2)
    t, d, b = P["boato"]
    k = 3 if V else 4
    for j in range(k):
        put(t + j * d / k, pop(420 - 60 * j), -14, -.6 + 1.2 * j / (k - 1)); put(t + j * d / k + .1, sussurro(min(.6, d / k - .1)), -17, -.6 + 1.2 * j / (k - 1))
    bed(t, crickets(d), -25)
    t, d, b = P["traicao"]
    put(t + d * .12, sussurro(d * .3), -14, .5); put(t + d * .66, moeda(), -19, .4); passos(t + .1, d - .2, -18, .27, -.9, -.4)
    bed(t, crickets(d), -24)
    # 12: o silêncio depois da luz
    t, d, b = P["lampiao"]
    apaga = t + d * (.75 if V else .8)
    passos(t, d * .40, -13, .27, -.3, 0); passos(t + d * .30, d * .38, -20, .34, -.95, -.6)
    bed(t, wind(d + .6, 260), -20); put(apaga - .55, riser(.55), -17)
    put(apaga, vidro(), -7); put(apaga, boom(2.0, 34), -9)
    # 13 e 14
    t, d, b = P["luto"]
    put(t, room(band(noise(.4), 1500, 6000) * decay(.4, .06, .02), .3), -20); bed(t, wind(d + .5), -20); bed(t, fire(d) * .4, -26)
    t, d, b = P["vinganca"]
    put(t + d * .05, fire(.9) * decay(.9, .4, .05), -12, -.1); bed(t, fire(d) * .5, -22)
    passos(t + .1, d * .4, -18, .25, .9, .5); passos(t + d * .6, d * .4, -13, .26, -.4, -.9)
    put(t + d - 1.3, riser(1.3), -12); bed(t + d * .5, birds(d * .6, 6), -22)
    # 15 a 18
    t, d, b = P["cidade"]
    put(t, boom(2.4, 44), -5)
    for u in (.22, .46, .70):
        put(t + d * u, boom(1.4, 52), -7); put(t + d * u + .02, chop(), -12); put(t + d * u - .28, whoosh(.4), -14); put(t + d * u + b * .5, hammer(), -16, .5)
    t, d, b = P["fabrica"]
    bed(t, band(noise(d), 50, 240) * slow(d, 6, .5) * 1.5, -18)
    for k in range(1 if V else 3):
        put(t + b * (k + 1), zumbido(), -13, .3 + .25 * k); put(t + b * (k + .5), band(noise(.2), 3000, 9000) * decay(.2, .05), -22, .2 + .2 * k)
    t, d, b = P["ideia"]
    put(t + .12, pop(700), -16, .2)
    for k in range(int(d * .55 / .085)):
        put(t + .2 + k * .085 + rng.uniform(0, .02), key(), -15, -.2)
    put(t + d * .3, shimmer(2), -21, .2); put(t + d - 1.1, riser(1.1), -11); put(t + d - .5, whoosh(.55), -13)
    # 19 a 21
    t, d, b = P["foguete"]
    ac = 4 * b * (.75 if V else 1.0)
    put(t, boom(1.6, 50), -9)
    for k in range(3):
        put(t + ac - (3 - k) * b, pop(880), -17)
    voo = d - ac + next((p["dura"] for p in r["planos"] if p["nome"] == "subida"), 0)
    x = motor(voo + 1.0)
    u = np.linspace(0, 1, len(x))
    put(t + ac, x * np.minimum(1, u * 22) * (1 - u) ** .8, -7); put(t + ac, boom(3, 36), -2)
    t, d, b = P["titulo"]
    bate = 4 * b * (.5 if V else 1.0)
    bed(t, wind(d, 300), -23); bed(t, crickets(d), -26); put(t, shimmer(2.4), -20, .5)
    put(t + bate - .5, whoosh(.55, 180, 2400), -10); put(t + bate, boom(3.2, 41), -3); put(t + bate, shimmer(3), -15)
    return fx, r


ALBUM = Path.home() / "Downloads/NEXORIA/NEXORIA-album-v1"
ALVO = {"M": -17, "A": -16.5, "L": -21.5, "N": -15, "F": -15}  # quanto cada trecho pede: dia, perigo, luto, salto, voo


def eco(x, d=1.8):
    """Cauda de sala do fim de um trecho: o som morre em vez de ser cortado."""
    ir = np.stack([band(noise(d), 120, 3200) * np.exp(-ts(d) / (d / 5.5)) for _ in range(2)], 1)
    ir /= np.sqrt((ir ** 2).sum(0))
    m = len(x) + len(ir)
    y = np.fft.irfft(np.fft.rfft(x, m, axis=0) * np.fft.rfft(ir, m, axis=0), m, axis=0)
    return y[len(x):] * .42


def score(f, r):
    N = int(r["total"] / R.FPS * SR)
    out = np.zeros((N + 6 * SR, 2))
    meter = pyloudnorm.Meter(SR)
    lampiao = next(p for p in r["planos"] if p["nome"] == "lampiao")
    for nome, faixa, trechos, _ in R.SECOES[f]:
        arq, bpm = R.FAIXAS[faixa]
        x, sr = sf.read(ALBUM / f"{arq}.wav", always_2d=True)
        g = gcd(SR, sr)
        x = resample_poly(x, SR // g, sr // g, axis=0)
        bar = 240 / bpm
        ini = r["secoes"][nome][0]
        partes = []
        for k, (b0, q) in enumerate(trechos):
            a, m = n(R.INICIO_FAIXA + b0 * bar), n(q * bar)
            partes.append(x[a:a + m].copy())
        y = np.concatenate(partes)
        pos = 0
        for p in partes[:-1]:                                   # emenda interna no tempo forte: 8 ms
            pos += len(p)
            k = n(.004)
            y[pos - k:pos] *= np.linspace(1, .2, k)[:, None]
            y[pos:pos + k] *= np.linspace(.2, 1, k)[:, None]
        ganho = 10 ** ((ALVO[nome] - meter.integrated_loudness(y)) / 20)
        i = n(ini)
        if nome == "F":
            b0, q = trechos[-1]
            a = n(R.INICIO_FAIXA + (b0 + q) * bar)
            y = np.concatenate([y, x[a:a + n(R.CAUDA[f])]])
            k = n(R.CAUDA[f] + bar)
            y[-k:] *= (np.cos(np.linspace(0, np.pi / 2, k)) ** 1.3)[:, None]
        elif nome == "A":                                       # para junto com a luz
            y = y[:n(lampiao["inicio"] + lampiao["dura"] * (.75 if f == "v" else .8) - ini)]
            k = n(.02)
            fim = eco(y[-n(1.0):])
            y[-k:] *= np.linspace(1, 0, k)[:, None]
            y = np.concatenate([y, fim])
        elif nome != "L":                                       # último tempo: fecha o filtro e deixa só o eco sob a faixa nova
            k = n(bar / 4)
            fim = eco(y[-n(1.0):], 1.2) * .45
            esc = np.stack([band(y[:, c], None, 500) for c in (0, 1)], 1)
            u = np.linspace(0, 1, k)[:, None]
            y[-k:] = (y[-k:] * (1 - u) + esc[-k:] * u) * (1 - .75 * u ** 2)
            z = n(.006)
            y[-z:] *= np.linspace(1, 0, z)[:, None]
            y = np.concatenate([y, fim])
        z = n(.004)
        y[:z] *= np.linspace(0, 1, z)[:, None]
        out[i:i + len(y)] += (y * ganho)[:len(out) - i]
    return out[:N]


def limit(x, ceiling=-2.0, ahead=.004, release=.09):
    top = 10 ** (ceiling / 20)
    need = np.minimum(1, top / np.maximum(np.abs(x).max(1), 1e-9))
    k = n(ahead)
    blocks = need[:len(need) // k * k].reshape(-1, k).min(1)
    g = np.minimum(np.minimum(blocks, np.roll(blocks, -1)), np.roll(blocks, 1))
    up = np.exp(-ahead / release)
    for i in range(1, len(g)):
        g[i] = min(g[i], 1 - (1 - g[i - 1]) * up)
    env = np.interp(np.arange(len(x)), np.arange(len(g)) * k + k / 2, g)
    return np.clip(x * env[:, None], -top, top)


def master(x, target):
    meter = pyloudnorm.Meter(SR)
    y = x
    for _ in range(4):
        y = limit(y * 10 ** ((target - meter.integrated_loudness(y)) / 20))
    end = n(.25)
    y[-end:] *= np.linspace(1, 0, end)[:, None]
    print(f"  {meter.integrated_loudness(y):.1f} LUFS · pico {20 * np.log10(np.abs(y).max()):.1f} dBFS")
    return y


if __name__ == "__main__":
    out = Path(sys.argv[1])
    for f in "hv":
        rng = np.random.default_rng(1912)
        fx, r = build(f)
        music = score(f, r)
        level = np.sqrt(np.convolve((fx ** 2).mean(1), np.ones(n(.05)) / n(.05), "same"))
        level = np.convolve(level, np.hanning(n(.2)) / n(.1), "same")
        duck = 10 ** (-np.clip(level / .22, 0, 1) * 3 / 20)     # a música cede um pouco aos golpes fortes
        for nome, x, alvo in ((f"som_{f}", music * duck[:, None] + fx * .8, -14), (f"efeitos_{f}", fx, -20)):
            print(nome, end="")
            sf.write(out / f"{nome}.wav", master(x, alvo), SR, subtype="PCM_16")
