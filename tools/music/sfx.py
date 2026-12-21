"""Efeitos sonoros curtos (chiptune) do NEXORIA, originais.
Uso (na raiz): PYTHONPATH=backups/album/lib python tools/music/sfx.py"""
import wave
from pathlib import Path
import numpy as np

RATE = 32000
OUT = Path(__file__).resolve().parents[2] / "apps/client-godot/audio/sfx"


def tone(freq, dur, kind="pulse", duty=.5, decay=18.0):
    t = np.arange(int(dur * RATE)) / RATE
    f = freq * np.ones_like(t) if np.isscalar(freq) else np.interp(t, np.linspace(0, dur, len(freq)), freq)
    ph = np.cumsum(f) / RATE
    w = (4 * np.abs(ph % 1 - .5) - 1) if kind == "tri" else np.where(ph % 1 < duty, 1.0, -1.0)
    return w * np.minimum(1, t / .002) * np.exp(-t * decay)


def seq(*parts):
    return np.concatenate(parts)


SOUNDS = {
    "click": tone([1200, 700], .06, "pulse", .25, 30) * .45,
    "hover": tone(660, .035, "tri", decay=40) * .35,
    "item": seq(tone(880, .06, "pulse", .25, 20), tone(1320, .12, "pulse", .25, 14)) * .4,
    "alert": seq(tone(740, .09, "pulse", .5, 10), np.zeros(int(.03 * RATE)), tone(740, .09, "pulse", .5, 10),
                 np.zeros(int(.03 * RATE)), tone(520, .16, "pulse", .5, 8)) * .4,
}

if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name, x in SOUNDS.items():
        x = x / max(1e-9, np.abs(x).max()) * .8
        with wave.open(str(OUT / f"{name}.wav"), "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
            w.writeframes((x * 32767).astype("<i2").tobytes())
        print(name, round(len(x) / RATE, 3), "s")
