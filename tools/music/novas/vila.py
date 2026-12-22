"""Vila: o dia a dia no vale. Composicao original (so o clima de jazz aconchegante de inverno serve de referencia).
Abrir a porta da manha (sino e rhodes) -> a vila acordando (vibrafone, baixo caminhando, vassourinha)
-> conversa no mercado (trompete e pizz saltitantes) -> respiro, neve caindo (sino, coro)
-> o tema do vale tocado como num bar (trompete suave, piano) -> o mercado no apice -> final aconchegante."""
from album_midi import S, MAJOR, NJ, K, SN, H, O, RD

# Rhodes em "charleston": tempo 1, contratempo do 2, tempo 4.
COMP = {"vila_comp": [(0, 1.6), (3, .9), (6, 1.8)]}
# Baixo saltitante (dois tempos, curto) para a conversa no mercado.
BASS = {"vila_salto": [(0, "R", .8), (2, "F", .8), (4, "R", .8), (6, "F", .8), (7, "T", .5)]}
# 44 = chimbal no pe.
_RIDE = ((0, 50), (2, 56), (3, 34), (4, 50), (6, 58), (7, 36))
DRUMS = {
    "vila_vassoura": [(i, RD, v - 8) for i, v in _RIDE] + [(2, 44, 44), (6, 44, 48), (0, K, 40), (4, K, 34), (5, SN, 20)],
    "vila_salto": [(0, K, 70), (4, K, 64), (2, SN, 50), (6, SN, 56), (7, O, 36)] +
                  [(i, H, 32 if i % 2 else 46) for i in range(7)],
    "vila_jazz": [(i, RD, v) for i, v in _RIDE] + [(2, 44, 50), (6, 44, 54), (0, K, 50), (4, K, 44), (3, SN, 30), (7, SN, 26)],
    "vila_jazz_cheio": [(i, RD, v + 10) for i, v in _RIDE] + [(2, 44, 56), (6, 44, 60), (0, K, 72), (3, K, 46),
                                                              (4, K, 66), (2, SN, 58), (6, SN, 64), (7, SN, 32)],
}

SONGS = {
    "vila": dict(key=63, scale=MAJOR, bpm=98, swing=.30, inicio=1, fim="rhodes", ph={
        # I: a porta abre, sinos de inverno.
        "I": ("16251425", "a-5-3-5- 6---3-.. 4-6-a-6- 7-----.. 3-5-a-c- c---a-6- 6-----4- 5-----.."),
        # A: a vila acordando; a segunda metade fecha no 1 (serve de desfecho).
        "A": ("16254251", "3.4.5-a- 6-5-3-.. 2.3.4-6- 5-4-2--. 6.a.c-a- b-a-6-4- 5.6.7-2- 1-----.."),
        # B: conversa no mercado, pergunta e resposta em notas curtas.
        "B": ("45362515", "4.6.a.6. 7.5.2-5- 7.5.3.5. 6-a-c--- 4.6.a.6. 7-6-5-4- 3.5.a.5. 2---7-5-"),
        # C: respiro, neve caindo.
        "C": ("43214365", "6-----.. 5-----3- 4-----2- 3-----.. a-----6- 7-----5- 6---1--- 2-----.."),
        "N": NJ},
        seq=[S("I", "sino:62", "vibrafone:42", comp="rhodes:longo"),
             S("A", "vibrafone", comp="rhodes:vila_comp", bass="anda", drums="vila_vassoura"),
             S("B", "trompete:72", "pizz:64", comp="piano:batida", bass="vila_salto", drums="vila_salto"),
             S("C", "sino:58", arp="harpa", comp="rhodes:longo", bass="longo", coro=1),
             S("N", "trompete:76", comp="piano:vila_comp", pad="rhodes", bass="anda", drums="vila_jazz"),
             S("B", "trompete:90", "vibrafone:62", "pizz:56", comp="piano:batida", bass="anda",
               drums="vila_jazz_cheio", strings=1, contra="trompa"),
             S("A", "vibrafone:64", "sino:48", bars=4, comp="rhodes:longo", bass="longo", coro=1)]),
}
