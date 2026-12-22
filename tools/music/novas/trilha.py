"""Trilha: o tema de dia da superficie. Composicao original (so o clima de aventura folk serve de referencia).
Sair de casa (ocarina e violao) -> caminhar (flauta, pandeirola) -> descoberta (frase B mais aberta)
-> respiro (harpa, coro) -> o tema do vale do alto do morro, um tom acima (trompete, cordas, timpano)
-> a descoberta vista de cima -> volta pra casa -> o violao fecha no tom."""
from album_midi import S, MAJOR, NJ, K, R, SN, RD

# Violao em batida de folk: o pulso da caminhada.
COMP = {"trilha_batida": [(0, 1.6), (2, .8), (3, 1.6), (5, .8), (6, 1.8)]}
# Baixo de raiz e quinta, alternado como passo de bota.
BASS = {"trilha_folk": [(0, "R", 1.6), (2, "F", .9), (3, "R", .8), (4, "F", 1.6), (6, "O", .9), (7, "F", .9)]}
# 54 = pandeirola.
DRUMS = {
    "trilha_leve": [(0, K, 62), (4, K, 54), (2, R, 44), (6, R, 50)] + [(i, 54, 30 if i % 2 == 0 else 46) for i in range(8)],
    "trilha_folk": [(0, K, 80), (3, K, 52), (4, K, 72), (2, SN, 54), (6, SN, 60), (7.5, SN, 24)] +
                   [(i, 54, 38 if i % 2 == 0 else 58) for i in range(8)],
    "trilha_grande": [(0, K, 98), (3, K, 72), (4, K, 90), (5.5, K, 60), (2, SN, 86), (6, SN, 92), (7.5, SN, 42)] +
                     [(i / 2, 54, 40 if i % 2 else 60) for i in range(16)] + [(0, RD, 60), (4, RD, 52)],
}

SONGS = {
    "trilha": dict(key=62, scale=MAJOR, bpm=122, swing=.06, inicio=1, fim="violao", ph={
        # I: abrir a porta, um arco que sobe e volta; a segunda metade pousa no 1 (serve de desfecho).
        "I": ("14156451", "1--3-5-- 6--5-4-- 3-2-1-5- 2-3-5--- 6--5-6a- a--6-4-- 5--4-2-G 1-----.."),
        # A: caminhar, colcheias saltitantes.
        "A": ("15641545", "1.3.5-35 7-5-2-5- 6.a.c-a6 a-6-4--- 3.5.a-c- b-a-7-5- 6-a-c-a- b---7-5-"),
        # B: descoberta, notas longas e mais altas, o horizonte abre.
        "B": ("45364515", "a-----6- b---d-c- c-----7- a-----.. a---c-d- e---d-b- c---a-c- b-----.."),
        # C: respiro antes do topo do morro.
        "C": ("64156425", "3-----.. 4---6--- 5-----3- 2-----.. 1---3--- a---6--- 6---4--- 5-----7-"),
        "N": NJ},
        seq=[S("I", "ocarina:64", comp="violao:dedilhado", bass="longo"),
             S("A", "flauta", comp="violao:trilha_batida", bass="trilha_folk", drums="trilha_folk"),
             S("B", "flauta", "vibrafone:48", comp="violao:dedilhado", bass="anda", drums="trilha_leve", strings=1,
               contra="trompa"),
             S("A", "ocarina", "flauta:50", comp="violao:trilha_batida", arp="pizz", low=62, bass="trilha_folk",
               drums="trilha_folk", contra="trompa"),
             S("C", "ocarina:66", arp="harpa", bass="longo", coro=1),
             S("N", "trompete:92", "flauta:70", comp="violao:trilha_batida", arp="piano", bass="trilha_folk",
               drums="trilha_grande", strings=1, contra="trompa", tr=2, timp=1),
             S("B", "flauta:90", "trompete:82", "cordas:74", comp="violao:trilha_batida", bass="trilha_folk",
               drums="trilha_grande", strings=1, coro=1, tr=2, timp=1),
             S("A", "ocarina:72", comp="violao:dedilhado", arp="pizz", low=62, bass="trilha_folk", drums="trilha_leve"),
             S("I", "ocarina:62", bars=4, comp="violao:dedilhado", bass="longo", coro=1)]),
}
