"""Mixa as faixas separadas exportadas do FL Studio e grava os OGG do jogo.
Uso (na raiz): PYTHONPATH=backups/album/lib python tools/music/mix.py <pasta dos WAV> menu|album [faixa ...]
No FL: importar o MIDI com 'Create one channel per track' e 'Set mixer tracks', exportar WAV com 'Split mixer tracks'.
Equilibra os instrumentos, poe sala e grava o OGG. O ponto de retorno impresso vai em LOOPS, no music.gd."""
import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np
import pyloudnorm
from imageio_ffmpeg import get_ffmpeg_exe

import album_midi
import menu_midi

RATE = 44100
OUT = Path(__file__).resolve().parents[2] / "apps/client-godot/audio/music"
# nivel (dB, medido so onde o instrumento toca), lado (-1 a 1), quanto vai para a sala
MIX = {"piano": (-23, -.15, .22), "rhodes": (-23, .15, .25), "caixinha": (-23, .2, .5), "vibrafone": (-21.5, .1, .4),
       "violao": (-23, -.25, .22), "baixo": (-21.5, 0, .03), "cordas": (-26, .1, .45), "coro": (-29, 0, .6),
       "trompete": (-21, .05, .30), "trompa": (-25.5, -.3, .45), "contra": (-25.5, -.3, .45), "flauta": (-21.5, -.1, .4),
       "ocarina": (-21.5, .05, .4), "chip": (-27, .25, .2), "harpa": (-26, -.35, .45), "timpano": (-25, .1, .4),
       "bateria": (-22.5, 0, .10), "cravo": (-23, .2, .25), "pizz": (-24, -.2, .3), "sino": (-25, .25, .5)}
LUFS = {"menu": -16.5, "dia": -18, "tarde_calor": -18, "noite": -19.5, "caverna": -19, "boss_lobo": -16.5,
        "boss_tempestade": -17, "boss_desafio": -16.5, "boss_forja": -17.5, "boss_legado": -18.5,
        "trilha": -17.5, "vila": -18, "riacho": -19, "abismo": -19, "teia": -16.5, "misterio": -20}
BIG = {"noite", "caverna", "boss_legado", "abismo", "misterio"}


def read(path, start, secs):
    with wave.open(str(path)) as w:
        assert w.getframerate() == RATE and w.getsampwidth() == 2
        w.setpos(min(int(start * RATE), w.getnframes()))
        x = np.frombuffer(w.readframes(int(secs * RATE)), "<i2").reshape(-1, w.getnchannels()).astype(np.float32) / 32768
    x = np.repeat(x, 2, 1) if x.shape[1] == 1 else x
    return np.vstack([x, np.zeros((int(secs * RATE) - len(x), 2), np.float32)])


def active_rms(x):
    k = len(x) // 4410
    e = (x[:k * 4410].reshape(k, -1) ** 2).mean(1)
    return np.sqrt(e[e > max(e.max() * 1e-3, 1e-9)].mean()) if e.max() > 1e-9 else 0


def mix(name, stems, start, dur, loop, album=False):
    total = dur + 4
    n = int(total * RATE)
    dry, send = np.zeros((n, 2)), np.zeros((n, 2))
    for inst, path in stems.items():
        x = read(path, start, total)[:n]
        level = active_rms(x)
        if level < 1e-5:
            continue
        db, pan, wet = MIX[inst]
        x = x * (10 ** (db / 20) / level) * [np.sqrt(1 - pan), np.sqrt(1 + pan)]
        dry += x
        send += x * wet
    size = 2.8 if name in BIG else 1.7
    t = np.arange(int(size * RATE)) / RATE
    rng = np.random.default_rng(8)
    m = 1 << (n + len(t)).bit_length()
    fr = np.fft.rfftfreq(m, 1 / RATE)
    shape = 1 / (1 + (fr / 4200) ** 2) * (fr / (fr + 220))
    out = np.zeros_like(dry)
    for ch in (0, 1):
        ir = rng.normal(0, 1, len(t)) * np.exp(-6.9 * t / size) * np.minimum(1, t / .015)
        ir /= np.sqrt((ir ** 2).sum())
        body = np.fft.rfft(dry[:, ch], m) + np.fft.rfft(send[:, ch], m) * np.fft.rfft(ir, m) * shape * .9
        # limpa subgrave e doma o brilho aspero sem abafar
        body *= fr ** 2 / (fr ** 2 + 34 ** 2) / (1 + .35 * np.exp(-(np.log2((fr + 1) / 3400) / .8) ** 2))
        out[:, ch] = np.fft.irfft(body, m)[:n]
    end, back = int(dur * RATE), int(loop * RATE)
    if album:
        return finish(name, out)
    tail = out[end:]
    out = out[:end].copy()
    out[back:back + len(tail)] += tail[:max(0, end - back)]  # a sala do desfecho continua quando o laco volta
    # emenda: 6 ms do que vinha antes do ponto de retorno
    k = int(.006 * RATE)
    fade = np.linspace(0, 1, k)[:, None]
    out[-k:] = out[-k:] * (1 - fade) + out[back - k:back] * fade
    return finish(name, out)


def finish(name, out, lift=0.0):
    meter = pyloudnorm.Meter(RATE)
    for _ in range(3):
        out *= 10 ** ((LUFS[name] + lift - meter.integrated_loudness(out)) / 20)
        hot = np.abs(out) > .62
        out[hot] = np.sign(out[hot]) * (.62 + .27 * np.tanh((np.abs(out[hot]) - .62) / .27))
    return out


def save(name, x):
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "a.wav"
        with wave.open(str(wav), "wb") as w:
            w.setnchannels(2)
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes((x * 32767).astype("<i2").tobytes())
        subprocess.run([get_ffmpeg_exe(), "-y", "-loglevel", "error", "-i", str(wav), "-c:a", "libvorbis", "-q:a", "4",
                        str(OUT / f"{name}.ogg")], check=True)


if __name__ == "__main__":
    folder, which, *only = sys.argv[1:]
    if which == "novas":
        import novas_midi
        jobs, order = novas_midi.build(), list(novas_midi.PROGRAM)
    elif which == "menu":
        bar = 4 * 60 / menu_midi.BPM_PULSE
        jobs = {"menu": dict(inicio=0, dur=48 * bar, laco=4 * bar)}
        order = menu_midi.TRACKS
    else:
        jobs, order = album_midi.build(), list(album_midi.PROGRAM)
    stems = {t: Path(folder) / f"{which}_Insert {i + 1}.wav" for i, t in enumerate(order)}
    for name in only or jobs:
        j = jobs[name]
        x = mix(name, stems, j["inicio"], j["dur"], j["laco"])
        save(name, x)
        quarters = [20 * np.log10(np.sqrt((q ** 2).mean()) + 1e-9) for q in np.array_split(x, 6)]
        print(f'"{name}": {j["laco"]:.4f},  # {len(x) / RATE:.1f}s pico={np.abs(x).max():.2f} '
              f'energia por sexto: {" ".join(f"{q:.0f}" for q in quarters)}', flush=True)
