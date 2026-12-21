"""Tema do menu, "Coracao do Vale": composicao original em MIDI, para produzir no FL Studio.
Uso (na raiz): python tools/music/menu_midi.py   -> tools/music/midi/menu.mid
12/8 a 116 BPM (a seminima pontuada e o pulso). Forma:
  1-4 inicio (piano so) | 5-12 tema A | 13-20 A cheio | 21-28 B desafio | 29-36 C ternura
  37-44 A final, meio tom e meio acima | 45-48 desfecho que devolve ao tom, para o laco voltar ao compasso 5
Cada compasso tem 12 colcheias; cada nota e (altura, duracao em colcheias); None e pausa."""
import random
import struct
from pathlib import Path

PPQ = 480
EIGHTH = PPQ // 2
BPM_PULSE = 116
NAMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def n(name):
    step = NAMES[name[0]] + name.count("#") - name[1:].count("b")
    return 12 * (int(name[-1]) + 1) + step


def line(text):
    """'D5:3 A5:2 -:1' -> notas; valida 12 colcheias por compasso (separados por |)."""
    bars = []
    for bar in text.split("|"):
        notes = [(None if p == "-" else n(p), float(d)) for p, d in (x.split(":") for x in bar.split())]
        assert abs(sum(d for _, d in notes) - 12) < 1e-6, bar
        bars.append(notes)
    return bars


CH = {"Dm": (2, (0, 3, 7)), "Bb": (10, (0, 4, 7)), "C": (0, (0, 4, 7)), "A": (9, (0, 4, 7)), "Gm": (7, (0, 3, 7)),
      "F": (5, (0, 4, 7)), "Am": (9, (0, 3, 7)), "A7": (9, (0, 4, 7, 10)), "D7": (2, (0, 4, 7, 10)),
      "BbM": (10, (0, 4, 7, 11)), "Gm9": (7, (0, 3, 10, 14)), "C7": (0, (0, 4, 7, 10)), "FM": (5, (0, 4, 7, 11)),
      "C#o": (1, (0, 3, 6, 9)), "Cm": (0, (0, 3, 7))}

PROG_A = "Dm Bb C A7 Dm Gm Bb A7".split()
PROG_B = "Gm C F Bb Gm C#o Dm D7".split()
PROG_C = "BbM C Am Dm Gm9 C7 FM A7".split()

# Motivo central: salto de quinta que cai por grau, como quem hesita e segue em frente.
MEL_A = line("D5:3 A5:4 G5:1 F5:2 E5:2 | F5:3 D5:3 Bb4:3 D5:3 | E5:3 G5:4 F5:1 E5:2 D5:2 | C#5:6 E5:3 A4:3 |"
             "D5:3 A5:4 G5:1 A5:2 C6:2 | Bb5:4 A5:2 G5:3 D5:3 | F5:2 G5:1 F5:3 D5:3 F5:3 | E5:3 C#5:3 A4:6")
MEL_B = line("G5:2 A5:1 Bb5:3 D6:3 Bb5:3 | C6:4 G5:2 E5:3 G5:3 | A5:2 Bb5:1 C6:3 F6:3 C6:3 | D6:4 Bb5:2 F5:6 |"
             "Bb5:2 A5:1 G5:3 D6:3 Bb5:3 | C#6:3 Bb5:3 G5:3 E5:3 | F5:2 G5:1 A5:3 D6:6 | C6:3 A5:3 F#5:3 D5:3")
MEL_C = line("D5:6 F5:3 A5:3 | G5:6 E5:3 C5:3 | C5:6 E5:3 G5:3 | F5:9 -:3 | Bb4:6 D5:3 F5:3 | E5:6 G5:3 Bb5:3 |"
             "A5:6 E5:3 C5:3 | C#5:6 E5:3 G5:3")
COUNTER_A = line("F4:6 A4:6 | Bb4:6 F4:6 | G4:6 C5:6 | A4:6 G4:6 | A4:6 F4:6 | G4:6 Bb4:6 | Bb4:6 A4:6 | A4:6 G4:6")
COUNTER_B = line("D5:6 G4:6 | E5:6 C5:6 | F5:6 A4:6 | F5:6 D5:6 | D5:6 G4:6 | E5:6 Bb4:6 | F5:6 A4:6 | F#4:6 A4:6")

TRACKS = ["piano", "baixo", "cordas", "trompete", "flauta", "chip", "contra", "harpa", "timpano", "bateria"]
ev = {t: [] for t in TRACKS}
rng = random.Random(29)


def play(track, bar, at, pitch, dur, vel, human=5):
    start = int((bar * 12 + at) * EIGHTH) + rng.randint(0, human)
    ev[track].append((start, int(dur * EIGHTH * .94), pitch, max(1, min(127, int(vel + rng.randint(-4, 4))))))


def melody(track, bars, start, vel, tr=0, legato=1.0):
    for b, notes in enumerate(bars):
        at = 0
        arc = (-6, 0, 4, 2, -2, 3, 6, 0)[b % 8]  # a frase cresce e respira
        for pitch, d in notes:
            if pitch is not None:
                play(track, start + b, at, pitch + tr, d * legato, vel + arc + (6 if at == 0 else 0))
            at += d


def tones(chord, low, tr=0):
    root, shape = CH[chord]
    out = [root + tr + s + 12 * o for o in range(9) for s in shape]
    return sorted(p for p in out if p >= low)


def piano(start, prog, vel, tr=0, style="onda"):
    for b, c in enumerate(prog):
        t = tones(c, 57 + tr, tr)
        order = {"onda": [0, 1, 2, 3, 2, 1, 0, 2, 3, 4, 3, 2], "corrida": [0, 2, 1, 3, 2, 4, 3, 5, 4, 3, 2, 1],
                 "terno": [0, None, 2, None, 3, None, 4, None, 3, None, 2, None]}[style]
        for i, k in enumerate(order):
            if k is not None:
                play("piano", start + b, i, t[k], 1.3 if style != "terno" else 2.2,
                     vel + (10 if i % 6 == 0 else 3 if i % 3 == 0 else -6))
        if style == "corrida" and b % 4 == 3:  # subida rapida que empurra para a frase seguinte
            for i in range(6):
                play("piano", start + b, 9 + i * .5, tones(c, 72 + tr, tr)[i], .6, vel + i * 3)


def bass(start, prog, vel, tr=0, style="pulso"):
    for b, c in enumerate(prog):
        r = min((tones(c, p, tr)[0] for p in (36,)), default=38)
        r = next(p for p in range(36, 48) if p % 12 == (CH[c][0] + tr) % 12)
        fifth = r + (6 if c == "C#o" else 7)
        pat = {"longo": [(0, r, 11.5)], "pulso": [(0, r, 2.6), (3, r, 1.6), (5, fifth, 1), (6, r + 12, 2.6), (9, fifth, 2.6)],
               "galope": [(0, r, 1.8), (2, r, 1), (3, r + 12, 1.8), (5, r, 1), (6, fifth, 1.8), (8, r, 1), (9, r + 12, 1.8),
                          (11, fifth, 1)]}[style]
        for at, p, d in pat:
            play("baixo", start + b, at, p, d, vel + (8 if at == 0 else 0))


def strings(start, prog, vel, tr=0):
    last = [58, 62, 65]
    for b, c in enumerate(prog):
        pool = tones(c, 50 + tr, tr)[:12]
        chosen = []
        for v in last:  # condução de vozes: cada voz vai para a nota livre mais próxima
            p = min((x for x in pool if x not in chosen), key=lambda x: abs(x - v))
            chosen.append(p)
        last = [min(max(p, 53), 74) for p in chosen]
        for p in chosen:
            play("cordas", start + b, 0, p, 12.4, vel + (b % 4) * 3, 15)


def drums(start, count, style, fill=True):
    K, S, H, O, C, T1, T2, T3, R = 36, 38, 42, 46, 49, 50, 47, 43, 51
    for b in range(count):
        bar = start + b
        last = fill and b == count - 1
        if style == "leve":
            hits = [(0, K, 78), (6, K, 62)] + [(i, R, 46 if i % 3 else 60) for i in (0, 2, 3, 5, 6, 8, 9, 11)] + [(9, 37, 58)]
        elif style == "marcha":
            hits = [(0, K, 98), (5, K, 72), (6, K, 90), (3, S, 84), (9, S, 90), (11, S, 40)] + \
                   [(i, H, 62 if i % 3 == 0 else 42) for i in range(12)]
        else:
            hits = [(0, K, 108), (2, K, 80), (5, K, 82), (6, K, 100), (8, K, 76), (3, S, 100), (9, S, 104), (8, S, 38),
                    (11, S, 46)] + [(i, H, 70 if i % 3 == 0 else 48) for i in range(11)] + [(11, O, 60)]
        for at, p, v in hits:
            if not (last and at >= 6 and p != K):
                play("bateria", bar, at, p, .5, v, 3)
        if last:
            for i, p in enumerate([S, S, T1, T1, T2, T2, T3, T3, T3]):
                play("bateria", bar, 6 + i * 6 / 9, p, .5, 72 + i * 5, 3)
        if b == 0 and style != "leve":
            play("bateria", bar, 0, C, 6, 92)


def timpani(bar, roll=False, tr=0, root=38):
    if roll:
        for i in range(24):
            play("timpano", bar, i * .5, 45 + tr, .5, 42 + i * 2.6)
    else:
        play("timpano", bar, 0, root + tr, 4, 92)


def harp(start, prog, vel, tr=0):
    for b, c in enumerate(prog):
        t = tones(c, 60 + tr, tr)
        for i in range(6):
            play("harpa", start + b, i * 2, t[(i if b % 2 == 0 else 5 - i)], 3, vel + (6 if i == 0 else 0))


# ---------------------------------------------------------------- forma
# inicio: o motivo sozinho, em duvida
piano(0, ["Dm", "Bb", "Gm", "A7"], 58, style="terno")
melody("flauta", line("D5:3 A5:7 -:2 | F5:3 D5:7 -:2 | Bb4:3 D5:3 G5:4 -:2 | E5:6 C#5:6"), 0, 62)
bass(2, ["Gm", "A7"], 56, style="longo")
timpani(3, roll=True)
# A: o tema se apresenta
piano(4, PROG_A, 66)
bass(4, PROG_A, 76)
melody("trompete", MEL_A, 4, 84)
strings(8, PROG_A[4:], 48)
drums(4, 8, "leve")
timpani(4)
# A cheio: vira desafio
piano(12, PROG_A, 72, style="corrida")
bass(12, PROG_A, 88, style="galope")
strings(12, PROG_A, 62)
melody("trompete", MEL_A, 12, 96)
melody("chip", MEL_A, 12, 62)
melody("contra", COUNTER_A, 12, 74)
drums(12, 8, "marcha")
timpani(12)
# B: aventura, sobe e olha longe
piano(20, PROG_B, 70)
bass(20, PROG_B, 90, style="galope")
strings(20, PROG_B, 70)
melody("trompete", MEL_B, 20, 98)
melody("flauta", MEL_B, 24, 72, tr=0)
melody("contra", COUNTER_B, 20, 76)
drums(20, 8, "cheio")
timpani(20, root=43)
# C: ternura, a casa que se deixou
piano(28, PROG_C, 56, style="terno")
harp(28, PROG_C, 52)
strings(28, PROG_C, 50)
bass(28, PROG_C, 62, style="longo")
melody("flauta", MEL_C, 28, 78, legato=1.03)
melody("chip", MEL_C[4:], 32, 40)
timpani(35, roll=True, tr=3)
# A final: tres semitons acima, tudo junto
piano(36, PROG_A, 76, tr=3, style="corrida")
bass(36, PROG_A, 96, tr=3, style="galope")
strings(36, PROG_A, 76, tr=3)
melody("trompete", MEL_A, 36, 104, tr=3)
melody("chip", MEL_A, 36, 66, tr=3)
melody("flauta", COUNTER_A, 36, 78, tr=15)
melody("contra", COUNTER_A, 36, 82, tr=3)
drums(36, 8, "cheio")
timpani(36, tr=3)
# desfecho: volta ao tom e se recolhe, deixando a pergunta no ar
END = ["Gm", "Bb", "Dm", "A7"]
piano(44, END, 62)
bass(44, END, 70, style="longo")
strings(44, END, 58)
melody("trompete", line("Bb5:4 A5:2 G5:6 | F5:3 D5:3 Bb4:6"), 44, 82)
melody("flauta", line("D5:3 A5:4 G5:1 F5:2 E5:2 | C#5:6 E5:3 A4:3"), 46, 70)
drums(44, 2, "leve", fill=False)
timpani(47, roll=True)


# ---------------------------------------------------------------- arquivo MIDI
def vlq(v):
    out = [v & 127]
    while v := v >> 7:
        out.append((v & 127) | 128)
    return bytes(reversed(out))


def chunk(tag, data):
    return tag + struct.pack(">I", len(data)) + data


PROGRAM = {"piano": 0, "baixo": 33, "cordas": 48, "trompete": 56, "flauta": 73, "chip": 80, "contra": 60, "harpa": 46,
           "timpano": 47, "bateria": 0}


def track(name, idx):
    ch = 9 if name == "bateria" else idx if idx < 9 else idx + 1
    msgs = []
    for start, dur, p, v in ev[name]:
        msgs += [(start, 1, bytes([0x90 | ch, p, v])), (start + dur, 0, bytes([0x80 | ch, p, 0]))]
    msgs.sort(key=lambda m: (m[0], m[1]))
    body = b"\0\xff\x03" + vlq(len(name)) + name.encode() + b"\0" + bytes([0xC0 | ch, PROGRAM[name]])
    now = 0
    for t, _, m in msgs:
        body += vlq(t - now) + m
        now = t
    return chunk(b"MTrk", body + b"\0\xff\x2f\0")


def head():
    us = round(60e6 / (BPM_PULSE * 1.5))  # MIDI conta em seminimas
    return chunk(b"MTrk", b"\0\xff\x51\x03" + us.to_bytes(3, "big") + b"\0\xff\x58\x04\x0c\x03\x24\x08" + b"\0\xff\x2f\0")


if __name__ == "__main__":
    # tempo forte: a melodia precisa pertencer ao acorde
    for bars, prog in ((MEL_A, PROG_A), (MEL_B, PROG_B), (MEL_C, PROG_C), (COUNTER_A, PROG_A), (COUNTER_B, PROG_B)):
        for b, (notes, c) in enumerate(zip(bars, prog)):
            ok = {(CH[c][0] + s) % 12 for s in CH[c][1]}
            at = 0
            for p, d in notes:
                if at in (0, 6) and p is not None and p % 12 not in ok:
                    print("fora do acorde:", c, "compasso", b + 1, "tempo", at, p)
                at += d
    out = Path(__file__).parent / "midi"
    out.mkdir(exist_ok=True)
    used = [t for t in TRACKS if ev[t]]
    tracks = [head()] + [track(t, i) for i, t in enumerate(used)]
    (out / "menu.mid").write_bytes(chunk(b"MThd", struct.pack(">HHH", 1, len(tracks), PPQ)) + b"".join(tracks))
    secs = 12 / 3 * 60 / BPM_PULSE
    print(f"48 compassos, {48 * secs:.1f}s; laco volta em {4 * secs:.3f}s;", {t: len(ev[t]) for t in used})
