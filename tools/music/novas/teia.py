"""Teia: a musica da caca (rastrear e emboscar a presa). Composicao original para o NEXORIA.
Balanco travesso e ameacador: cravo e pizzicato na ponta dos pes, baixo em "tum" nos tempos e
acordes no contratempo, shuffle com palmas.

Sol menor, 124 BPM, swing .3. Graus: 1=Sol 2=La 3=Sib 4=Do 5=Re 6=Mib 7=Fa (Fa# sobre o acorde 5).
O '.' corta cada nota: quase tudo e staccato, como passos leves.

Arco: espreitar (pizz e chimbal, quase nada) -> a danca comeca (cravo) -> perseguicao (B: pizz corre
em colcheias, cordas e trompa empurram) -> o tema do vale virado de lado, brincalhao (pizz e palmas)
-> a danca volta mais cheia -> apice com metais e cordas (B e depois o tema, no trompete) ->
volta a espreitar, terminando no Re com Fa# que puxa o laco de volta ao Sol."""
from album_midi import S, MAJOR, MINOR, NJ, NM, K, R, SN, H, O, CR, RD  # noqa: F401

# O tema do vale (NM) virado de lado: as notas e acordes de NM, mas cada nota cortada, com saltos de
# oitava que a fazem pular (compassos 2, 4, 7 e 8) e o final subindo para a sensivel em vez de cair.
N_TEIA = (NM[0], "1.5..43. 3.a.F.1. 2.4..32. G.b.2.G. 1.5..45. a.7.6.5. 6.5.3.a. 2.b.G.7.")

SONGS = {
    "teia": dict(key=55, scale=MINOR, bpm=124, swing=.3, inicio=1, ph={
        # A danca: duas notas repetidas e um salto que fica no ar; no 4o compasso a bordadura Mib-Re-Fa#.
        "A": ("17651425", "1.1.5-3. 7.7.4-2. 6.6.3-1. 5.6.5.G- a.a.c-b. c.b.a-6. 6.5.4-2. G.2.5.4."),
        # Perseguicao: colcheias corridas, nota repetida sincopada no meio, e a descida que cai no Fa#.
        "B": ("45164255", "4565a654 5G25b5G2 a.aa.a-c c-a-6-3- 4565c-a- b-a-6-4- 5G25b5G2 7-5-2-G-"),
        "N": N_TEIA},
        seq=[S("A", bars=4, comp="pizz:teia_salto", bass="teia_passo", drums="teia_espreita"),
             S("A", "cravo", comp="pizz:teia_salto", bass="teia_anda", drums="teia_shuffle"),
             S("B", "pizz:88", "cravo:58", strings=1, contra="trompa", bass="teia_galope", drums="teia_caca"),
             S("N", "pizz:82", comp="cravo:teia_salto", bass="teia_passo", drums="teia_palmas"),
             S("A", "cravo:86", "pizz:62", comp="piano:teia_salto", bass="teia_anda", drums="teia_shuffle",
               contra="trompa"),
             S("B", "trompete:92", "cordas:80", arp="cravo", low=60, strings=1, bass="teia_galope",
               drums="teia_caca", timp=1),
             S("N", "trompete:96", "cravo:64", arp="pizz", low=55, strings=1, contra="trompa", bass="teia_galope",
               drums="teia_caca", timp=1),
             S("A", "cravo:70", bars=4, comp="pizz:teia_salto", bass="teia_passo", drums="teia_espreita")]),
}

# 39 = palmas. O swing do motor empurra as colcheias impares, entao tudo aqui cai no grid inteiro.
DRUMS = {
    "teia_espreita": [(0, K, 60), (4, K, 48), (6, 39, 40)] + [(i, H, 26 if i % 2 else 36) for i in range(8)],
    "teia_shuffle": [(0, K, 88), (3, K, 58), (4, K, 80), (2, 39, 76), (6, 39, 82), (2, SN, 48), (6, SN, 52),
                     (7, SN, 28)] + [(i, H, 40 if i % 2 else 58) for i in range(8)],
    "teia_palmas": [(0, K, 72), (4, K, 64), (2, 39, 70), (3, 39, 38), (6, 39, 76), (7, 39, 44)] +
                   [(i, RD, 32 if i % 2 else 46) for i in range(8)],
    "teia_caca": [(0, K, 100), (3, K, 74), (4, K, 92), (5, K, 60), (2, SN, 90), (6, SN, 96), (2, 39, 78), (6, 39, 82),
                  (7, SN, 40)] + [(i, O if i == 7 else H, 46 if i % 2 else 64) for i in range(8)],
}
BASS = {
    "teia_passo": [(0, "R", .6), (4, "F", .6)],
    "teia_anda": [(0, "R", .8), (2, "O", .5), (3, "F", .5), (4, "R", .8), (6, "T", .5), (7, "F", .5)],
    "teia_galope": [(0, "R", .5), (1, "R", .4), (2, "O", .5), (3, "R", .4), (4, "F", .5), (5, "F", .4), (6, "O", .5),
                    (7, "T", .4)],
}
COMP = {"teia_salto": [(1, .4), (3, .4), (5, .4), (7, .4)]}
