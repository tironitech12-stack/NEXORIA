"""Masters do Nexoria Album Soundtrack para distribuicao (Spotify e outros): WAV 44,1 kHz / 16 bits.
Uso (na raiz): PYTHONPATH=backups/album/lib python tools/music/album_master.py <pasta dos WAV do FL> <saida>
A pasta precisa ter menu_Insert N.wav (menu_midi.mid) e novas_Insert N.wav (novas.mid), exportados do FL
com 'Split mixer tracks'. Faixas em laco tocam inteiras, repetem o corpo uma vez e somem; as que
terminam (fim=) acabam no acorde final com a sala soando."""
import sys
import wave
from pathlib import Path

import numpy as np

import menu_midi
import mix
import novas_midi

ALBUM = [("menu", "Nexoria"), ("dia", "Um novo começo"), ("trilha", "Um bom lugar para descansar"),
         ("vila", "Retomando a vida parada"), ("riacho", "A suavidade e tranquilidade"), ("misterio", "O inesperado"),
         ("abismo", "Onde os morcegos cantam"), ("teia", "Armadilha"), ("boss_lobo", "Moinhos de vento")]
LIFT = 3.0  # o jogo fica abaixo do resto do som; o album sobe 3 dB, mantendo a diferenca entre as faixas
FADE = 10.0


def master(name, stems, job, ends):
    rate = mix.RATE
    if ends:
        x = mix.mix(name, stems, job["inicio"], job["dur"] + .5, job["laco"], album=True)
    else:
        x = mix.mix(name, stems, job["inicio"], job["dur"], job["laco"])
        body = x[int(job["laco"] * rate):]
        x = np.vstack([x, body[: int(min(len(body), max(30 * rate, len(body) * .6)))]])
    x = mix.finish(name, x, LIFT)
    if ends:  # corta o silencio que sobra depois do acorde final
        x = x[: np.flatnonzero(np.abs(x).max(1) > .0015)[-1] + int(.3 * rate)]
    k = int((1.0 if ends else FADE) * rate)
    x[-k:] *= np.cos(np.linspace(0, np.pi / 2, k))[:, None] ** 2
    lead = np.zeros((int(.4 * rate), 2))
    return np.vstack([lead, x, np.zeros((int(1.2 * rate), 2))])


def write(path, x):
    with wave.open(str(path), "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(mix.RATE)
        w.writeframes((np.clip(x, -1, 1) * 32767).astype("<i2").tobytes())


if __name__ == "__main__":
    folder, out, *only = sys.argv[1:]
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    bar = 4 * 60 / menu_midi.BPM_PULSE
    jobs = {"menu": dict(inicio=0, dur=48 * bar, laco=4 * bar)}
    stems = {"menu": {t: Path(folder) / f"menu_Insert {i + 1}.wav" for i, t in enumerate(menu_midi.TRACKS)}}
    novas = novas_midi.build()
    for name in novas:
        jobs[name] = novas[name]
        stems[name] = {t: Path(folder) / f"novas_Insert {i + 1}.wav" for i, t in enumerate(novas_midi.PROGRAM)}
    for n, (name, title) in enumerate(ALBUM, 1):
        if only and name not in only:
            continue
        ends = bool(novas_midi.A.SONGS.get(name, {}).get("fim"))
        x = master(name, stems[name], jobs[name], ends)
        path = out / f"{n:02d} - {title}.wav"
        write(path, x)
        print(f"{path.name}: {len(x) / mix.RATE:.1f}s pico={np.abs(x).max():.2f}", flush=True)
