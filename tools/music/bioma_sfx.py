"""Sons dos bichos do cenário, sintetizados e originais. Só biblioteca padrão.
Uso (na raiz): python tools/music/bioma_sfx.py"""
import math
import random
import wave
from array import array
from pathlib import Path

RATE = 22050
OUT = Path(__file__).resolve().parents[2] / "apps/client-godot/audio/sfx"
rnd = random.Random(7)


def make(dur, fn):
    """fn(t) devolve (frequência, volume, brilho)."""
    out, ph = [], 0.0
    for n in range(int(dur * RATE)):
        t = n / RATE
        f, a, b = fn(t)
        ph += f / RATE
        s = math.sin(math.tau * ph)
        out.append(a * (s * (1 - b) + b * math.sin(2 * math.tau * ph + s)))
    return out


def mix(*parts):
    """parts: (início em segundos, amostras)."""
    out = [0.0] * max(int(at * RATE) + len(x) for at, x in parts)
    for at, x in parts:
        k = int(at * RATE)
        for i, v in enumerate(x):
            out[k + i] += v
    return out


def hill(t, dur, rise=.15):
    u = t / dur
    return max(0.0, min(1.0, u / rise) * min(1.0, (1 - u) / .4))


def croak(low, high, dur, rate):
    """Coaxo: tom grave em pulsos rápidos, que sobe um pouco."""
    def fn(t):
        pulse = max(0.0, math.sin(math.tau * rate * t)) ** 1.6
        return low + (high - low) * t / dur, hill(t, dur) * pulse, .45
    return make(dur, fn)


def cricket(freq, chirps):
    def fn(t):
        part = t % .11
        on = t < chirps * .11 and part < .065
        return freq + 40 * math.sin(t * 90), (math.sin(math.pi * part / .065) if on else 0) * (.6 + .4 * math.sin(math.tau * 62 * t)), .1
    return make(chirps * .11 + .05, fn)


def note(a, b, dur, trill=0.0):
    return make(dur, lambda t: (a + (b - a) * t / dur + trill * math.sin(math.tau * 34 * t), hill(t, dur, .2), .08))


def noise(dur, shape, soft):
    out, y = [], 0.0
    for n in range(int(dur * RATE)):
        t = n / RATE
        y += soft(t) * (rnd.uniform(-1, 1) - y)
        out.append(y * shape(t))
    return out


SOUNDS = {
    "sapo1": mix((0, croak(310, 420, .16, 46)), (.2, croak(300, 440, .2, 46))),
    "sapo2": croak(150, 175, .52, 26),
    "sapo3": mix(*((i * .13, croak(620, 760, .07, 70)) for i in range(4))),
    "grilo1": cricket(4100, 4),
    "grilo2": cricket(4650, 3),
    "passaro1": mix((0, note(2300, 2900, .13)), (.17, note(2700, 2100, .16)), (.38, note(2500, 3000, .1, 90)), (.52, note(2900, 2300, .2))),
    "passaro2": mix((0, note(3300, 3500, .09)), (.13, note(3300, 3500, .09)), (.27, note(3900, 2900, .22, 160))),
    "passaro3": mix(*((i * .085, note(3000 + 220 * (i % 3), 3500 - 90 * i, .07, 60)) for i in range(7))),
    "mergulho": mix((0, noise(.3, lambda t: math.exp(-t * 13), lambda t: .35 * math.exp(-t * 6) + .03)), (.03, make(.12, lambda t: (260 + 900 * t / .12, hill(t, .12) * .35, 0)))),
    "asas": mix(*((i * .062, noise(.05, lambda t: math.sin(math.pi * t / .05), lambda t: .16)) for i in range(7))),
}

if __name__ == "__main__":
    for name, x in SOUNDS.items():
        top = max(1e-9, max(abs(v) for v in x))
        with wave.open(str(OUT / f"bioma_{name}.wav"), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes(array("h", (int(v / top * .8 * 32767) for v in x)).tobytes())
        print(name, round(len(x) / RATE, 2), "s")
