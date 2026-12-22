"""Abismo: a musica da caverna funda. Composicao original para o NEXORIA.
Descer no escuro, pedra fria, o coracao batendo, algo antigo la embaixo.

Mi frigio (mi fa sol la si do re): o acorde 2 (Fa, a segunda abaixada) e a cor da pedra e do perigo;
a cadencia 2 -> 1 (Fa -> Mi m) e o que segura o laco. O acorde 5 aqui e diminuto (Si-Re-Fa), sem
sensivel: por isso o tema do vale (NM) volta "torto", lembrado la do fundo.
66 BPM. Graus: 1=Mi 2=Fa 3=Sol 4=La 5=Si 6=Do 7=Re.

Arco: entrar (piano grave e coro) -> o eco (sino) -> a ameaca se aproxima (trompa, ostinato grave,
coracao acelera) -> o tema do vale distorcido (cordas graves, um brilho de chip que some) ->
apice pesado (meio tom acima, trompa e cordas em unissono, blocos de piano, timpano) ->
volta ao silencio do eco, que cai de Fa para Mi e reabre o laco."""
from album_midi import S, MAJOR, MINOR, NJ, NM, K, R, SN, H, O, CR, RD  # noqa: F401

FRIGIO = [0, 1, 3, 5, 7, 8, 10]

SONGS = {
    "abismo": dict(key=52, scale=FRIGIO, flat9=(0, 4), bpm=66, swing=0, inicio=1, ph={
        # O eco: um motivo que cai (Si -> Mi) e responde meio tom acima (Fa -> Mi), como gota e resposta.
        "A": ("12164752", "5---1-.. 2---1-.3 5---7-6- 5-----.. a---6-5- 4---2--- 7---2-1- 2-----.."),
        # A ameaca: passos repetidos que sobem um grau a cada compasso, ate o grito e a queda no diminuto.
        "B": ("12324625", "1.1.3-2- 2.2.4-3- 3.3.5-4- 4.4.6-5- 5.5.a-7- 6.6.c-b- c-b-a-6- 7---2-.."),
        # O tema do vale (o motivo do menu), aqui em frigio: a 2a abaixada e o 5 diminuto o entortam.
        "N": NM,
        # Apice: notas longas, o suspiro Fa -> Mi agigantado, sobe ate o La agudo e desaba no Mi.
        "C": ("12126721", "5---a--- b---a--- c-b-a--- 6---4-.. a---c--- d-c-b--- b---d-c- a-------")},
        seq=[S("A", bars=4, comp="piano:terno", coro=1, bass="longo", drums="abismo_eco"),
             S("A", "sino:72", comp="piano:terno", coro=1, bass="longo", drums="abismo_eco"),
             S("B", "trompa:80", arp="piano", low=40, strings=1, bass="abismo_coracao", drums="abismo_coracao",
               timp=1),
             S("N", "cordas:72", "chip:38", comp="piano:terno", coro=1, bass="longo", drums="abismo_coracao"),
             S("C", "trompa:96", "cordas:86", comp="piano:abismo_dobre", arp="piano", low=40, coro=1,
               bass="abismo_peso", drums="abismo_peso", timp=1, tr=1),
             S("A", "sino:54", bars=4, coro=1, bass="longo", drums="abismo_eco")]),
}

# Coracao: surdo grave (41) em "tum-tum"; 43 e o eco da pedra. So no apice entra bumbo.
DRUMS = {
    "abismo_eco": [(0, 41, 42), (.6, 41, 28), (5, 43, 20)],
    "abismo_coracao": [(0, 41, 78), (.6, 41, 56), (4, 41, 72), (4.6, 41, 50), (6.5, 43, 30)],
    "abismo_peso": [(0, K, 98), (0, 41, 92), (.6, 41, 66), (2, 43, 56), (4, K, 90), (4, 41, 86), (4.6, 41, 62),
                    (6, 43, 64), (7, 43, 58), (7.5, 41, 62)],
}
BASS = {
    "abismo_coracao": [(0, "R", .5), (.6, "R", .5), (4, "R", .5), (4.6, "R", .5)],
    "abismo_peso": [(0, "R", 2.6), (3, "R", .8), (4, "R", 2.6), (7, "F", .8)],
}
COMP = {"abismo_dobre": [(0, 3.6), (4, 3.6)]}
