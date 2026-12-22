"""Album NEXORIA vol. 1: as 6 faixas novas e as 2 do primeiro album que entram de novo no FL Studio.
Uso (na raiz): python tools/music/novas_midi.py            -> tools/music/midi/novas.mid
              python tools/music/novas_midi.py teia abismo -> confere so essas (nao grava)

Cada faixa nova fica em tools/music/novas/<nome>.py, com SONGS (mesmo formato de album_midi.py) e,
se quiser, DRUMS/BASS/COMP extras. Instrumentos novos aqui: cravo, pizz e sino."""
import importlib
import sys
from pathlib import Path

import album_midi as A

ORDEM = ["dia", "boss_lobo", "trilha", "vila", "riacho", "abismo", "teia", "misterio"]
NOVAS = ORDEM[2:]
EXTRA = {"cravo": 6, "pizz": 45, "sino": 14}
A.PROGRAM.update(EXTRA)
A.TOP.update({"cravo": 88, "pizz": 84, "sino": 79})
for name in EXTRA:
    A.ev[name] = []
PROGRAM = A.PROGRAM
spans = A.spans
ev = A.ev


def songs(only=None):
    antigas = {k: A.SONGS[k] for k in ("dia", "boss_lobo")}
    found = {}
    for name in NOVAS:
        if only and name not in only:
            continue
        path = Path(__file__).parent / "novas" / f"{name}.py"
        if not path.exists():
            continue
        mod = importlib.import_module(f"novas.{name}")
        for table in ("DRUMS", "BASS", "COMP"):
            getattr(A, table).update(getattr(mod, table, {}))
        found.update(mod.SONGS)
    chosen = {k: v for k, v in antigas.items() if not only or k in only}
    chosen.update(found)
    return {k: chosen[k] for k in ORDEM if k in chosen}


def build(only=None):
    chosen = songs(only)
    A.SONGS.clear()
    A.SONGS.update(chosen)
    return A.build()


def report():
    """Resumo para quem compoe: duracao, laco, extensao de cada instrumento e quantas notas."""
    for name, s in spans.items():
        a, z = s["inicio"], s["inicio"] + s["dur"]
        print(f"\n{name}: {s['dur']:.1f}s, laco em {s['laco']:.2f}s")
        for inst, notes in ev.items():
            mine = [n for n in notes if a <= n[0] < z]
            if mine:
                lo, hi = min(n[2] for n in mine), max(n[2] for n in mine)
                print(f"   {inst:10s} {len(mine):4d} notas  MIDI {lo}-{hi}")


if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).parent))
    only = sys.argv[1:] or None
    build(only)
    report()
    if not only:
        A.save(Path(__file__).parent / "midi" / "novas.mid")
