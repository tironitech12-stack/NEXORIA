"""Som do trailer: a trilha montada por compasso e os efeitos, todos sintetizados aqui (nenhuma amostra de terceiros).
Saídas: com-musica.wav, sem-musica.wav, so-musica.wav e so-efeitos.wav, 48 kHz estéreo.
Trocar a trilha: --trilha arquivo.wav (faixa única já no tempo do vídeo) ou editar TRILHA em roteiro.py."""
import sys
from math import gcd
from pathlib import Path

import numpy as np
import pyloudnorm
import soundfile as sf
from scipy.signal import butter, resample_poly, sosfilt

import roteiro as R

SR = 48000
MUSIC = Path(__file__).resolve().parents[2] / "apps/client-godot/audio/music"
rng = np.random.default_rng(1912)
N = int(R.TOTAL / R.FPS * SR)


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


def build():
    fx = np.zeros((N, 2))

    def put(at, x, db=0, pan=0.0):
        """at em segundos do vídeo; pan de -1 a 1."""
        i = int(at * SR)
        if i < 0:
            x, i = x[-i:], 0
        x = x[:N - i] * 10 ** (db / 20)
        a = (pan + 1) * np.pi / 4
        fx[i:i + len(x), 0] += x * np.cos(a) * 1.3
        fx[i:i + len(x), 1] += x * np.sin(a) * 1.3

    def bed(at, x, db):
        """Ambiente largo: os dois lados com um pequeno atraso."""
        x = soft(x)
        put(at, x, db - 3, -.7)
        put(at + .013, x, db - 3, .7)

    S = {p["nome"]: (p["de"] / R.FPS, p["quadros"] / R.FPS) for p in R.planos()}

    # silêncio e mistério
    t, d = S["noite"]
    bed(t, wind(d + .6), -20); bed(t, crickets(d + .3), -19)
    put(t + 1.05, shimmer(1.8), -20, .5); put(t + 1.7, band(noise(.5), 300, 2500) * decay(.5, .12, .05), -20, -.3)
    t, d = S["caverna"]
    bed(t - .2, wind(d + .5, 240), -21); put(t, boom(2.2, 40), -13)
    for k, q in enumerate((.35, 1.3, 2.35)):
        put(t + q, drip(), -17, (-.6, .5, .1)[k])
    for k in range(7):
        put(t + .15 + k * .45, room(step(), .4, .9), -14, -.2 + k * .06)
    put(t + 1.2, shimmer(), -17, -.2); put(t + 2.4, shimmer(2), -18, .4)
    t, d = S["penhasco"]
    bed(t - .2, wind(d + .4), -13); put(t + 1.45, whoosh(1.2, 160, 1100), -11, -.2)
    put(t + d - 1.5, riser(1.5), -15)
    # vida
    t, d = S["amanhecer"]
    put(t, boom(2.6), -7); bed(t, birds(d + 2, 22), -13); bed(t, wind(d), -23)
    put(t + .25, whoosh(1.1, 500, 2600), -17, -.5); put(t + 1.3, step(), -17, -.5); put(t + 1.85, step(), -13, -.5)
    t, d = S["j_alto"]
    put(t - .15, whoosh(1.0), -12); bed(t, water(d + 2), -20); bed(t, birds(d + 5, 16), -18)
    t, d = S["j_pesca"]
    put(t + .5, room(water(.5) * decay(.5, .12, .01) * 3, .3), -13, .1)
    t, d = S["j_corte"]
    for q in (.12, .75, 1.38):
        put(t + q, chop(), -9, .05)
    t, d = S["j_memoria"]
    put(t, room(band(noise(.4), 1500, 7000) * np.hanning(n(.4)), .2), -21, .5); put(t + .1, shimmer(2), -20, .4); bed(t, water(d), -22)
    # perigo
    t, d = S["lobo"]
    put(t, boom(3, 36), -5); bed(t, wind(d + .4, 300), -15); put(t + .15, howl(), -12, -.5)
    for g in (.79, 1.19, 1.38, 1.58, 1.78):
        put(t + g, pop(190), -14, rng.uniform(-.6, .6))
    put(t + 1.75, growl(1.35), -11, -.1)
    t, d = S["j_fuga"]
    put(t, boom(1.6, 52), -8)
    for k in range(11):
        put(t + k * .14, step(), -13, rng.uniform(-.5, .5))
    t, d = S["j_chuva"]
    bed(t - .1, rain(d + R.em("boss_lobo", 6) - R.em("boss_lobo", 4) + .2), -17); put(t, thunder(), -9, .3)
    t, d = S["confronto"]
    put(t + .79, thunder(), -4, -.3); put(t + 1.1, growl(.5), -10, -.4); put(t + 1.55, growl(.7), -7, -.2)
    put(t + 1.6, whoosh(.5), -9, -.2); put(t + 1.86, whoosh(.3, 500, 5000), -7, .3)
    put(t + 2.10, boom(1.8, 58), -3); put(t + 2.10, fire(.6) * decay(.6, .2), -6); put(t + 2.72, step(), -6, -.3)
    t, d = S["j_caca"]
    put(t, boom(1.3, 52), -9); put(t + .3, bow(), -7, .1); put(t + 1.1, bow(), -9, .2)
    t, d = S["j_caverna"]
    put(t + .15, pick(), -13, 0); put(t + .85, pick(), -13, .1); put(t + .3, shimmer(1.6), -20, .3)
    put(t + d - 1.0, riser(1.0), -17)
    # comunidade
    t, d = S["fogueira"]
    put(t, boom(2.2, 44), -10); bed(t - .1, fire(d + .4), -14); bed(t, crickets(d + .3), -21)
    for q, f, p in ((.95, 520, -.3), (1.75, 620, .3), (2.75, 700, -.5)):
        put(t + q, pop(f), -13, p)
    put(t + 1.6, step(), -14, -.6); put(t + 2.15, step(), -14, .6)
    t, d = S["j_sussurro"]
    bed(t, water(d), -22)
    for k in range(7):
        put(t + .15 + k * 1.45 / 7, key(), -12, .5)
    put(t + 1.9, pop(760), -15, .5)
    t, d = S["j_decide"]
    put(t, boom(2), -7)
    for k in range(4):
        put(t + .13 + k * .5172, hammer(), -10, .1)
    t, d = S["vila"]
    put(t, whoosh(.6), -14)
    for g, p in ((q * .5172, x) for q, x in ((0, 0), (.5, .1), (1, .3), (1.5, -.3), (2, -.4), (2.5, .1), (3, .6), (3.5, -.7), (4, .4), (4.5, -.6), (5, .6), (5.5, .8), (6, -.8), (6.25, .5), (6.5, -.2))):
        put(t + g + .10, chop(), -13, p); put(t + g, hammer(), -16, p); put(t + g + .02, pop(330 + g * 60), -17, p)
    bed(t + 2.2, crickets(1.2), -22)
    for nome, som, db in (("j_fogo", lambda: fire(1.1), -11), ("j_abrigo", chop, -10), ("j_arco", bow, -8), ("j_mina", pick, -12),
                          ("j_lamina", hammer, -11), ("j_planta", lambda: step(2.0), -9), ("j_tora", chop, -9), ("j_lobo", lambda: growl(.6), -9)):
        put(S[nome][0], boom(.7, 56), -11); put(S[nome][0] + .05, som(), db)
    put(S["j_abrigo"][0] + .55, chop(), -11); put(S["j_mina"][0] + .55, pick(), -13)
    t, d = S["j_vale"]
    put(t, boom(1.8), -8); put(t + .2, whoosh(1.9, 200, 2400), -9)
    t, d = S["corrida"]
    for k in range(int(d / .13)):
        put(t + k * .13, step(), -11, rng.uniform(-.4, .2))
    put(t, riser(d), -9); bed(t, wind(d, 800), -15)
    # respiro e título
    t, d = S["titulo"]
    put(t, boom(3, 40), -9); bed(t, wind(d), -16); bed(t + .5, birds(5, 9), -20)
    put(t + 3.2, whoosh(1.1, 180, 2400), -9); put(t + 4.14, boom(3.4, 41), -2); put(t + 4.14, shimmer(3), -13)
    put(t + 6.05, shimmer(2.2), -20)
    return fx


def score(single=None):
    out = np.zeros((N + SR * 4, 2))

    def read(p):
        x, sr = sf.read(p, always_2d=True)
        x = np.repeat(x, 2, 1) if x.shape[1] == 1 else x[:, :2]
        if sr != SR:
            g = gcd(SR, sr)
            x = resample_poly(x, SR // g, sr // g, axis=0)
        return x
    if single:
        x = read(single)[:N]
        out[:len(x)] = x
        return out[:N]
    meter = pyloudnorm.Meter(SR)
    for k, (nome, bpm, first, bars) in enumerate(R.TRILHA):
        bar = 240 / bpm
        x = read(MUSIC / f"{nome}.ogg")
        last = k == len(R.TRILHA) - 1
        a, d = n(first * bar), bars * bar
        tail = R.CAUDA if last else .45
        x = x[a:a + n(d + tail)].copy()
        # cada faixa chega ao volume que a cena pede: sussurro, dia, perigo, festa
        x *= 10 ** (((-23, -17, -16, -16)[k] - meter.integrated_loudness(x)) / 20)
        f = n(.006)
        x[:f] *= np.linspace(0, 1, f)[:, None]
        b = min(n(tail), len(x))
        x[-b:] *= (np.linspace(1, 0, b) ** (1.2 if last else 2))[:, None]
        i = n(R.em(nome, 0))
        out[i:i + len(x)] += x[:len(out) - i]
    return out[:N]


def limit(x, ceiling=-1.6, ahead=.004, release=.09):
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
    single = sys.argv[sys.argv.index("--trilha") + 1] if "--trilha" in sys.argv else None
    fx, music = build(), score(single)
    # a música abaixa um pouco quando um efeito forte bate
    level = np.sqrt(np.convolve((fx ** 2).mean(1), np.ones(n(.05)) / n(.05), "same"))
    level = np.convolve(level, np.hanning(n(.2)) / n(.1), "same")
    duck = 10 ** (-np.clip(level / .22, 0, 1) * 3 / 20)
    for name, x, target in (("com-musica", music * duck[:, None] + fx * .8, -14), ("sem-musica", fx, -16)):
        print(name)
        sf.write(out / f"{name}.wav", master(x, target), SR, subtype="PCM_16")
    sf.write(out / "so-musica.wav", np.clip(music, -1, 1), SR, subtype="PCM_16")
    sf.write(out / "so-efeitos.wav", np.clip(fx * .8, -1, 1), SR, subtype="PCM_16")
