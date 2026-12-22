"""Misterio: lugares raros e estranhos (embaixo d'agua, grutas escondidas). Composicao original para o NEXORIA.
Mi bemol lidio (a 4a aumentada da o brilho estranho), quase sem pulso. Vibrafone e caixinha distantes,
coro em pad, harpa em arpejos lentos, gotas e bolhas em blocos de madeira e triangulo, bem baixo.
Laco continuo: sem fim; a ultima secao termina no II, que cai de volta no I do comeco do laco.

Arco: a agua fecha sobre a cabeca (harpa e coro) -> algo brilha no fundo (vibrafone, I e II se alternando)
-> o tema do vale reconhecido, mas torto pelo lidio (caixinha longe) -> descida para o mais fundo
(flauta e cordas, relativo menor, caixinha pingando) -> o brilho volta e se dissolve no comeco."""
from album_midi import S

LIDIO = [0, 2, 4, 6, 7, 9, 11]
# NJ com os acordes trocados: o compasso 6 vai para o II maior (a cor lidia) em vez do IV.
NJ_LIDIO = ("16252265", "1-5--43- 3-1-F-1- 2-4--32- G---2--- 1-5--45- a-7-6-5- 6-5-3-1- 2---5---")

SONGS = {
    "misterio": dict(key=63, scale=LIDIO, flat9=(3, 6), bpm=56, swing=0, inicio=1, ph={
        # A: I e II se alternando, a melodia pousa na 7a maior e na 4a aumentada e fica suspensa.
        "A": ("12126572", "7-----5- 4-----6- 3-----2- 4---6-a- c------- b---7--- 6---7--- 4-----.."),
        # B: o fundo. vi e iii, notas longas que descem e voltam a olhar para cima no II.
        "B": ("63632152", "a-----6- 7-----5- 3---6--- 5-----.. 4-----6- c---b--- 7---5--- 6-------"),
        "N": NJ_LIDIO},
        seq=[S("A", bars=4, arp="harpa", low=55, coro=1, drums="misterio_gotas"),
             S("A", "vibrafone:62", arp="harpa", low=55, coro=1, bass="longo", drums="misterio_gotas"),
             S("N", "caixinha:46", "flauta:34", comp="harpa:terno", coro=1, bass="longo", drums="misterio_gotas"),
             S("B", "flauta:60", arp="caixinha", strings=1, bass="longo", drums="misterio_bolhas"),
             S("A", "vibrafone:54", bars=4, arp="harpa", low=55, coro=1, drums="misterio_gotas")]),
}

DRUMS = {
    # gotas: um pingo agudo, outro grave mais longe, um brilho de triangulo quase inaudivel.
    "misterio_gotas": [(1.5, 76, 24), (5, 77, 18), (6.5, 81, 14)],
    # bolhas: pequenas rajadas que sobem (grave -> agudo), espaçadas.
    "misterio_bolhas": [(.5, 77, 14), (.75, 77, 16), (1, 76, 18), (4.5, 77, 12), (4.75, 76, 15), (7, 81, 12)],
}
