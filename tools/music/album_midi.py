"""Nove faixas do NEXORIA em um unico MIDI, para produzir de uma vez no FL Studio. Composicao original.
Uso (na raiz): python tools/music/album_midi.py -> tools/music/midi/album.mid (120 BPM fixos; cada faixa
tem o seu andamento escrito nos tempos). A faixa do menu fica em menu_midi.py; a mixagem, em mix.py.

Melodia: 8 colcheias por compasso; 1-7 graus, a-g oitava acima, A-G abaixo, '-' segura, '.' pausa.
A frase N e o tema do vale (o motivo do menu): aparece em quase todas, com outra roupa em cada lugar."""
import random
import struct
from pathlib import Path

MAJOR, MINOR = [0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10]
DEGREE = {**{str(i + 1): i for i in range(7)}, **{c: 7 + i for i, c in enumerate("abcdefg")},
          **{c: i - 7 for i, c in enumerate("ABCDEFG")}}
PROGRAM = {"piano": 0, "rhodes": 4, "caixinha": 10, "vibrafone": 11, "violao": 24, "baixo": 33, "cordas": 48, "coro": 52,
           "trompete": 56, "trompa": 60, "flauta": 73, "ocarina": 79, "chip": 80, "harpa": 46, "timpano": 47, "bateria": 0}
TOP = {"piano": 88, "rhodes": 84, "caixinha": 96, "vibrafone": 86, "violao": 79, "trompete": 81, "trompa": 71, "flauta": 88,
       "ocarina": 86, "chip": 84, "cordas": 81, "harpa": 90}
GAP = 5.0
NM = ("16751465", "1-5--43- 3-1-F-1- 2-4--32- G---2--- 1-5--45- a-7-6-5- 6-5-3-1- 2---G---")
NJ = ("16251465", "1-5--43- 3-1-F-1- 2-4--32- G---2--- 1-5--45- a-7-6-5- 6-5-3-1- 2---5---")


def S(ph, *lead, bars=8, tr=0, **layers):
    """Secao. lead: 'instrumento' ou 'instrumento:intensidade'. bars=4 usa so meia frase."""
    return dict(ph=ph, lead=lead, bars=bars, tr=tr, **layers)


SONGS = {
    # Manha: sair de casa sem pressa, curiosidade. Rhodes e vibrafone sobre bateria leve.
    "dia": dict(key=65, scale=MAJOR, bpm=88, swing=.18, inicio=1, ph={
        "A": ("15641345", "3--.5.6- 5--.2--- 1--.3.6- 6--.4--- 3--.5.a- 7--.5--- 6-a-6-4- 5-----.."),
        "B": ("41264151", "a--6a-c- c.a.5--- 4--66-a- a.6.3--- a--6a-d- c.b.a-5- 7--67-b- a-----.."),
        "N": NJ},
        seq=[S("A", bars=4, comp="rhodes:lofi", coro=1),
             S("A", "vibrafone", comp="rhodes:lofi", bass="lofi", drums="lofi"),
             S("B", "flauta", comp="rhodes:lofi", bass="lofi", drums="lofi", strings=1),
             S("N", "ocarina", comp="violao:dedilhado", bass="longo", strings=1),
             S("A", "vibrafone", "flauta:46", comp="rhodes:lofi", bass="anda", drums="lofi2", contra="trompa"),
             S("B", "flauta", "vibrafone:50", comp="rhodes:lofi", arp="harpa", bass="anda", drums="lofi2", strings=1),
             S("A", "rhodes", bars=4, comp="violao:dedilhado", bass="longo", coro=1)]),
    # Tarde: calor, casa, descanso. Bossa de violao.
    "tarde_calor": dict(key=62, scale=MAJOR, bpm=76, swing=.12, inicio=1, ph={
        "A": ("16253645", "..3-5-6- 5---3--- ..4-6-a- 7--65--- ..5-7-b- a---6--- ..6-4-6- 5-----.."),
        "B": ("44362511", "a---6-a- c---a--- b---7-5- a-----.. 6-4-6-a- b---7--- a-5-3-5- 1-----.."),
        "N": NJ},
        seq=[S("A", bars=4, comp="violao:bossa"),
             S("A", "flauta", comp="violao:bossa", bass="bossa", drums="bossa"),
             S("B", "vibrafone", comp="violao:bossa", bass="bossa", drums="bossa", strings=1),
             S("N", "piano", comp="rhodes:longo", bass="longo", coro=1),
             S("A", "flauta", "vibrafone:44", comp="violao:bossa", pad="rhodes", bass="bossa", drums="bossa", strings=1),
             S("B", "flauta", bars=8, comp="violao:bossa", bass="bossa", drums="bossa", contra="trompa"),
             S("A", "violao", bars=4, comp="rhodes:longo", bass="longo")]),
    # Noite: medo do escuro e paz do escuro ao mesmo tempo.
    "noite": dict(key=64, scale=MINOR, bpm=62, swing=0, inicio=1, ph={
        "A": ("16451625", "5-----3- 1-----.. 4-----6- 5-----.. 5-----a- 6---3--- 4---2--- 7-----.."),
        "B": ("67114155", "3-----1- 2-----.. 3---5--- 1-----.. a---6--- 5---3--- 2---4--- 7-----.."),
        "N": NM},
        seq=[S("A", bars=4, comp="rhodes:longo", coro=1),
             S("N", "caixinha", comp="rhodes:longo", coro=1, bass="longo"),
             S("A", "piano", comp="rhodes:longo", bass="longo", strings=1),
             S("B", "ocarina", comp="piano:terno", coro=1, bass="longo", contra="trompa"),
             S("N", "caixinha", "vibrafone:40", comp="rhodes:longo", strings=1, coro=1, bass="longo"),
             S("B", "caixinha", bars=4, coro=1)]),
    # Caverna: eco, pedra, maravilha escondida.
    "caverna": dict(key=61, scale=MINOR, bpm=70, swing=0, inicio=1, ph={
        "A": ("11671425", "1...5... ..3-2-1- 6...3... 2-----.. 1...5... 6---4--- ..4-2--- 7-----.."),
        "B": ("44116655", "a---..6- 4-----.. 5---..3- 1-----.. a---..6- 3-----.. 5---..4- 7-----.."),
        "N": NM},
        seq=[S("A", bars=4, arp="caixinha", coro=1),
             S("A", "vibrafone", arp="caixinha", coro=1, bass="longo"),
             S("B", "ocarina", comp="piano:terno", coro=1, bass="longo", drums="caverna"),
             S("N", "vibrafone", arp="harpa", coro=1, strings=1, bass="longo", drums="caverna"),
             S("A", "chip:48", "vibrafone:56", arp="harpa", coro=1, bass="lofi", drums="caverna"),
             S("B", "caixinha", bars=4, coro=1)]),
    # Lobo: correr. Piano em galope, metais, sem folego.
    "boss_lobo": dict(key=57, scale=MINOR, bpm=152, swing=0, inicio=1, ph={
        "A": ("11651451", "1.1.3.5. a-..5-3- 6.6.a.c. 7-..5--- 1.1.3.5. d-c-a-6- 7.b.d.b. a-----.."),
        "B": ("67116755", "c--ba-6- b--7b-d- c--ba-5- a-----.. c--ba-6- b--7b-d- e---d-b- 7-----.."),
        "C": ("41416425", "6-----4- 5-----3- 6---a--- 5-----.. 3---6--- 4---a--- 4---2--- 7-----..")},
        seq=[S("A", bars=4, arp="piano", bass="galope", drums="tambor", timp=1),
             S("A", "trompete", arp="piano", bass="galope", drums="rock", timp=1),
             S("B", "trompete", "chip:60", arp="piano", bass="galope", drums="rapida", strings=1, timp=1),
             S("C", "trompa:88", comp="piano:terno", bass="longo", strings=1, coro=1, drums="tambor"),
             S("A", "chip:74", "piano:70", arp="harpa", bass="galope", drums="rock", strings=1),
             S("B", "trompete", "flauta:66", arp="piano", bass="galope", drums="rapida", strings=1, contra="trompa", tr=2, timp=1),
             S("C", "piano", bars=4, bass="longo", strings=1, coro=1, timp=1)]),
    # Tempestade: agua no telhado, grandeza, respeito.
    "boss_tempestade": dict(key=62, scale=MINOR, bpm=126, swing=0, inicio=1, ph={
        "A": ("17651765", "5--35-a- 4--24-7- 3--13-6- 2--G2-5- 5--35-a- b--7b-d- c---a-6- 7-----.."),
        "B": ("41514125", "a-6-a-d- c-a-5--- b-7-b-d- c-----.. d-c-a-6- e-c-a--- 6-b-a-6- 7-----.."),
        "N": NM},
        seq=[S("A", bars=4, arp="piano", coro=1),
             S("A", "piano", arp="harpa", bass="longo", strings=1, drums="tambor"),
             S("B", "flauta", arp="piano", bass="anda", drums="marcha", strings=1),
             S("N", "trompa:84", arp="harpa", bass="longo", coro=1, strings=1, drums="tambor", timp=1),
             S("A", "trompete:84", arp="piano", bass="anda", drums="marcha", strings=1, contra="trompa"),
             S("B", "trompete", "flauta:64", arp="piano", bass="galope", drums="rock", strings=1, timp=1),
             S("A", "piano", bars=4, bass="longo", coro=1)]),
    # Desafio: fome, caca, "hoje nao". O tema do vale vira grito.
    "boss_desafio": dict(key=59, scale=MINOR, bpm=144, swing=0, inicio=1, ph={
        "A": ("16371645", "1-3-5-3- 6--53--- 5-7-b-7- 4---2--- 1-3-5-a- c--ba--- d-c-a-6- 7---b---"),
        "B": ("37163745", "c--bc-e- d--cb--- c--ba-5- a---6--- c--bc-e- d--cd-f- f-d-c-a- b---7---"),
        "N": NM},
        seq=[S("N", "piano", bars=4, bass="longo", timp=1),
             S("A", "chip:78", comp="piano:batida", bass="galope", drums="rock"),
             S("B", "trompete", arp="piano", bass="galope", drums="rock", strings=1, timp=1),
             S("N", "flauta", comp="piano:terno", bass="longo", strings=1, contra="trompa", drums="tambor"),
             S("A", "trompete", "chip:62", comp="piano:batida", bass="galope", drums="rapida", strings=1),
             S("N", "trompete", "chip:58", arp="piano", bass="galope", drums="rapida", strings=1, coro=1, tr=3, timp=1),
             S("B", "piano", bars=4, bass="longo", strings=1, drums="tambor")]),
    # Forja: trabalho com alegria, balanco e bom humor.
    "boss_forja": dict(key=60, scale=MAJOR, bpm=108, swing=.26, inicio=1, ph={
        "A": ("14151451", "1.3.5.3. 6.6.a-6- 5.3.1.3. 2--35--- 1.3.5.a. d.c.a-6- 7.b.7.5. a-----.."),
        "B": ("41254151", "a-a.6-4- 5-5.3-1- 4-4.6-a- 7--a7-5- a-a.d-a- c-b.a-5- 7.b.d.b. a-----.."),
        "N": NJ},
        seq=[S("A", bars=4, comp="piano:batida", bass="anda", drums="forja"),
             S("A", "ocarina", comp="violao:dedilhado", bass="anda", drums="forja"),
             S("B", "trompete:80", comp="piano:batida", bass="anda", drums="forja"),
             S("N", "vibrafone", comp="rhodes:lofi", bass="lofi", drums="lofi", strings=1),
             S("A", "chip:72", "flauta:64", comp="piano:batida", bass="anda", drums="forja", contra="trompa"),
             S("B", "trompete:86", "ocarina:60", comp="piano:batida", bass="anda", drums="forja", strings=1),
             S("A", "violao", bars=4, comp="rhodes:lofi", bass="lofi")]),
    # Legado: a vida que acabou. O tema volta sozinho, depois com todos.
    "boss_legado": dict(key=58, scale=MINOR, bpm=66, swing=0, inicio=1, ph={
        "A": ("16371425", "5-----3- a-----6- 7---5--- 4---2--- 5-----a- d---c-a- 6---4--- 7-----.."),
        "B": ("63416345", "c---a--- b---7--- d-c-a--- c-----.. c---e--- b---7--- a---6--- 7-----.."),
        "N": NM},
        seq=[S("N", "caixinha", bars=4),
             S("N", "piano", comp="piano:terno", bass="longo", coro=1),
             S("A", "flauta", comp="piano:terno", bass="longo", strings=1),
             S("B", "cordas:82", arp="harpa", bass="longo", contra="trompa", coro=1, timp=1),
             S("N", "trompa:84", "flauta:66", arp="harpa", bass="longo", strings=1, coro=1, drums="tambor", timp=1),
             S("A", "caixinha", bars=4, comp="piano:terno", strings=1)]),
}

# (posicao em colcheias, nota GM, intensidade)
K, R, SN, H, O, CR, RD = 36, 37, 38, 42, 46, 49, 51
DRUMS = {
    "lofi": [(0, K, 74), (3.5, K, 48), (5, K, 58), (2, R, 60), (6, R, 64)] + [(i, H, 34 if i % 2 else 46) for i in range(8)],
    "lofi2": [(0, K, 82), (3.5, K, 54), (5, K, 64), (2, SN, 58), (6, SN, 62), (7.5, SN, 26)] +
             [(i, RD, 40 if i % 2 else 54) for i in range(8)],
    "bossa": [(0, K, 62), (3, K, 48), (4, K, 58), (7, K, 46), (0, R, 50), (3, R, 46), (6, R, 52)] +
             [(i, 70, 30 if i % 2 else 40) for i in range(8)],
    "caverna": [(0, 41, 52), (5, 76, 36), (6.5, 77, 30)],
    "tambor": [(0, 41, 84), (3, 41, 56), (4, 43, 70), (6, 45, 62), (7, 45, 54)],
    "rock": [(0, K, 104), (3, K, 78), (4, K, 92), (2, SN, 94), (6, SN, 98), (7, SN, 34)] +
            [(i, H, 48 if i % 2 else 64) for i in range(8)],
    "rapida": [(0, K, 106), (1.5, K, 74), (3, K, 84), (4, K, 100), (5.5, K, 76), (2, SN, 98), (6, SN, 102), (7.5, SN, 44)] +
              [(i / 2, H, 36 if i % 2 else 58) for i in range(16)],
    "marcha": [(0, K, 88), (4, K, 82), (2, SN, 74), (6, SN, 78), (3, SN, 34), (7, SN, 40), (7.5, SN, 46)] +
              [(i, H, 34 if i % 2 else 48) for i in range(8)],
    "forja": [(0, K, 92), (3, K, 62), (4, K, 84), (2, SN, 66), (6, SN, 72), (2, 76, 58), (3, 77, 40), (6, 76, 60)] +
             [(i, H, 34 if i % 2 else 52) for i in range(8)],
}
BASS = {"longo": [(0, "R", 7.6)], "lofi": [(0, "R", 2.6), (3, "R", .8), (4, "F", 1.8), (6.5, "O", 1.2)],
        "bossa": [(0, "R", 2.8), (3, "F", .9), (4, "F", 2.8), (7, "R", .9)],
        "anda": [(0, "R", 1.8), (2, "T", 1.8), (4, "F", 1.8), (6, "O", 1.8)],
        "galope": [(0, "R", 1), (1, "R", .5), (1.5, "R", .5), (2, "O", 1), (3, "R", 1), (4, "R", 1), (5, "R", .5),
                   (5.5, "R", .5), (6, "F", 1), (7, "O", 1)]}
COMP = {"lofi": [(0, 2.6), (3, .8), (4.5, 2.8)], "longo": [(0, 7.6)], "batida": [(1, .7), (3, .7), (5, .7), (7, .7)],
        "bossa": [(0, 1.6), (2, .8), (3, 1.8), (5, .8), (6, 1.6)]}

ev = {t: [] for t in PROGRAM}
rng = random.Random(41)
spans = {}


def pitch(song, deg, chord):
    o, i = divmod(deg, 7)
    lead_tone = song["scale"] is MINOR and i == 6 and chord == 4
    return song["key"] + 12 * o + song["scale"][i] + lead_tone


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


def near(target, song, chord, tones, tr):
    return min((pitch(song, chord + d, chord) + tr + 12 * o for d in tones for o in range(-4, 4)), key=lambda m: abs(m - target))


def colour(song, chord):
    """Setima sempre; nona onde ela nao e menor (evita choque)."""
    flat9 = song.get("flat9") or ((2, 6) if song["scale"] is MAJOR else (1, 4))
    return (2, 4, 6) if chord in flat9 else (2, 4, 6, 8)


def write(name, song, t0):
    slot = 30 / song["bpm"]
    pos = 0

    def put(track, at, p, dur, vel, late=.006):
        whole = int(at)
        swung = at + (song["swing"] if at == whole and whole % 2 else 0)
        ev[track].append((t0 + swung * slot + rng.uniform(0, late), max(.05, dur * slot * .95), int(p),
                          max(1, min(127, int(vel + rng.randint(-4, 4))))))

    voices = [55, 59, 62, 67]
    contra = 58
    for si, sec in enumerate(song["seq"]):
        chords, mel = song["ph"][sec["ph"]]
        rows = mel.split()
        tr = sec["tr"]
        half = 4 if sec["bars"] == 4 and si else 0  # o desfecho usa a segunda metade, que prepara a volta
        for b in range(sec["bars"]):
            row, chord = rows[b + half], int(chords[b + half]) - 1
            at = pos + b * 8
            arc = (-5, 0, 4, 1, -2, 3, 6, 0)[(b + half) % 8]
            for k, lead in enumerate(sec["lead"]):
                inst, _, v = lead.partition(":")
                vel = int(v or 82)
                degs = [pitch(song, d, int(chords[i + half]) - 1) for i, r in enumerate(rows[half:half + sec["bars"]])
                        for _, _, d in notes(r)]
                shift = max(o for o in range(-36, 25, 12) if max(degs) + tr + o <= TOP[inst])
                for i, length, deg in notes(row):
                    p = pitch(song, deg, chord) + tr + shift
                    put(inst, at + i, p, length, vel + arc + (5 if i % 4 == 0 else 0))
                    if inst == "cordas":
                        put(inst, at + i, p - 12, length, vel + arc - 14)
            if "comp" in sec:
                inst, style = sec["comp"].split(":")
                if style in COMP:
                    cent = 60 if inst != "violao" else 57
                    chosen = []
                    for v, d in zip((cent - 5, cent, cent + 4, cent + 9), colour(song, chord)):
                        p = near(v, song, chord, colour(song, chord), tr)
                        if p not in chosen:
                            chosen.append(p)
                    for h, (o, d) in enumerate(COMP[style]):
                        for k, p in enumerate(chosen):
                            put(inst, at + o + k * (.05 if inst == "violao" else .015), p, d, (58 if h == 0 else 48) + arc // 2)
                else:
                    order = {"dedilhado": (0, 4, 7, 9, 11, 9, 7, 4), "terno": (0, None, 4, None, 7, None, 9, None)}[style]
                    root = near(48, song, chord, (0,), tr)
                    base = chord
                    lift = root - (pitch(song, base, chord) + tr)
                    for i, d in enumerate(order):
                        if d is not None:
                            put(inst, at + i, pitch(song, base + d, chord) + tr + lift, 2.5 if style == "terno" else 1.6,
                                58 + (8 if i == 0 else -4 if i % 2 else 0) + arc // 2)
            if "arp" in sec:
                order = ((0, 2, 4, 7, 4, 2, 4, 7), (0, 4, 7, 9, 7, 4, 2, 4))[b % 2]
                low = sec.get("low") or {"piano": 60, "harpa": 60, "caixinha": 72}[sec["arp"]]
                lift = near(low, song, chord, (0,), tr) - (pitch(song, chord, chord) + tr)
                dense = sec["arp"] == "piano" and song["bpm"] > 100
                for i, d in enumerate(order):
                    if sec["arp"] == "caixinha" and i % 2 and b % 2:
                        continue
                    put(sec["arp"], at + i, pitch(song, chord + d, chord) + tr + lift, .9 if dense else 2,
                        58 + (10 if i % 4 == 0 else -4 if i % 2 else 0) + arc)
                    if dense and i % 4 == 3:
                        put("piano", at + i + .5, pitch(song, chord + d + 2, chord) + tr + lift, .5, 50 + arc)
            for layer, inst, vel in (("strings", "cordas", 56), ("coro", "coro", 52), ("pad", sec.get("pad"), 40)):
                if sec.get(layer):
                    voices = [near(v, song, chord, t, tr) for v, t in zip((53, 58, 62, 67), ((0, 4), (2,), (4, 0), (0, 2)))]
                    for p in sorted(set(voices)):
                        put(inst, at, p, 8.2, vel + arc, .02)
            if sec.get("contra"):
                for h in (0, 4):
                    contra = near(contra + (2 if (b + h // 4) % 4 < 2 else -2), song, chord, (0, 2, 4), tr)
                    contra = near(min(max(contra, 53), 68), song, chord, (0, 2, 4), tr)
                    put(sec["contra"], at + h, contra, 3.9, 62 + arc)
            if sec.get("bass"):
                root = near(38, song, chord, (0,), tr)
                for o, kind, d in BASS[sec["bass"]]:
                    p = {"R": root, "O": root + 12, "F": near(root + 6, song, chord, (4,), tr),
                         "T": near(root + 4, song, chord, (2,), tr)}[kind]
                    put("baixo", at + o, p, d, 78 + (8 if o == 0 else 0) + arc // 2)
            if sec.get("drums"):
                last = b == sec["bars"] - 1 and sec["drums"] in ("rock", "rapida", "marcha", "forja", "lofi2")
                for o, p, v in DRUMS[sec["drums"]]:
                    if not (last and o >= 6 and p != K):
                        put("bateria", at + o, p, .4, v, .004)
                if last:
                    for i, p in enumerate((SN, 48, 45, 43)):
                        put("bateria", at + 6 + i * .5, p, .4, 62 + i * 9 - (18 if "lofi" in sec["drums"] else 0), .004)
                if b == 0 and sec["drums"] in ("rock", "rapida", "marcha"):
                    put("bateria", at, CR, 6, 84)
            if sec.get("timp"):
                if b == 0:
                    put("timpano", at, near(40, song, chord, (0,), tr), 3, 88)
                if b == sec["bars"] - 1:
                    for i in range(16):
                        put("timpano", at + 4 + i * .25, near(43, song, chord, (0,), tr), .3, 40 + i * 3)
        pos += sec["bars"] * 8
        if si == 0:
            loop = pos * slot
    if song.get("fim"):
        # Faixas que terminam (rodizio do dia, album): um compasso de repouso no acorde do tom.
        inst = song["fim"]
        for v in (48, 55, 60, 64, 67, 72):
            put(inst, pos + .02 * (v % 5), near(v, song, 0, (0, 2, 4), 0), 14, 54)
        put("baixo", pos, near(38, song, 0, (0,), 0), 14, 72)
        pos += 16
    spans[name] = dict(inicio=round(t0, 4), dur=pos * slot, laco=loop)
    return t0 + pos * slot + GAP


def check():
    """Notas de tempo forte precisam pertencer ao acorde (triade, 7a ou 9a)."""
    for name, song in SONGS.items():
        for ph, (chords, mel) in song["ph"].items():
            rows = mel.split()
            assert len(rows) == len(chords) == 8 and all(len(r) == 8 for r in rows), (name, ph)
            for b, row in enumerate(rows):
                for i, _, deg in notes(row):
                    assert i % 4 or (deg - int(chords[b]) + 1) % 7 in (0, 1, 2, 4, 6), (name, ph, b + 1, i)


def build():
    check()
    t = 0.5
    for name, song in SONGS.items():
        t = write(name, song, t)
    return spans


def vlq(v):
    out = [v & 127]
    while v := v >> 7:
        out.append((v & 127) | 128)
    return bytes(reversed(out))


def chunk(tag, data):
    return tag + struct.pack(">I", len(data)) + data


def save(path):
    tick = 1920  # 960 PPQ a 120 BPM
    tracks = [chunk(b"MTrk", b"\0\xff\x51\x03" + (500000).to_bytes(3, "big") + b"\0\xff\x2f\0")]
    for i, (name, prog) in enumerate(PROGRAM.items()):
        # MIDI so tem 16 canais (o 10 e da bateria); a partir do 16o instrumento os canais se repetem,
        # cada um na sua trilha (o FL importa uma trilha por canal do rack).
        ch = 9 if name == "bateria" else [c for c in range(16) if c != 9][i % 15]
        msgs = []
        ends = {}
        for start, dur, p, v in sorted(ev[name]):
            a, z = int(start * tick), int((start + dur) * tick)
            if ends.get(p, 0) >= a:  # nao deixa a mesma tecla se atropelar
                old = ends[p]
                msgs = [m for m in msgs if m != (old, 0, bytes([0x80 | ch, p, 0]))] + [(a - 1, 0, bytes([0x80 | ch, p, 0]))]
            msgs += [(a, 1, bytes([0x90 | ch, p, v])), (z, 0, bytes([0x80 | ch, p, 0]))]
            ends[p] = z
        msgs.sort(key=lambda m: (m[0], m[1]))
        body = b"\0\xff\x03" + vlq(len(name)) + name.encode() + b"\0" + bytes([0xC0 | ch, prog])
        now = 0
        for t, _, m in msgs:
            body += vlq(t - now) + m
            now = t
        tracks.append(chunk(b"MTrk", body + b"\0\xff\x2f\0"))
    path.parent.mkdir(exist_ok=True)
    path.write_bytes(chunk(b"MThd", struct.pack(">HHH", 1, len(tracks), 960)) + b"".join(tracks))
    for name, s in spans.items():
        print(f"{name:16s} inicio={s['inicio']:7.2f}s dur={s['dur']:6.1f}s laco={s['laco']:.2f}s")
    print({k: len(v) for k, v in ev.items()})


if __name__ == "__main__":
    build()
    save(Path(__file__).parent / "midi" / "album.mid")

