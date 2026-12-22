"""Riacho: o dia a dia na beira do rio. Composicao original para o NEXORIA.
Paz de agua correndo e saudade boa. Caixinha de musica conduz, harpa e piano terno embaixo,
as cordas so chegam no meio, quando o coracao aperta. Termina (fim) e da lugar a proxima do dia.

Arco: amanhecer (caixinha e harpa sozinhas) -> o dia abre (piano terno, baixo) -> lembranca (piano canta)
-> o tema do vale vira cantiga de ninar (caixinha, harpa dedilhada, cordas entram) -> o coracao aperta
(cordas e flauta no alto, trompa, coro, batida de coracao) -> volta ao silencio do rio e repousa no tom."""
from album_midi import S, MAJOR, NJ

SONGS = {
    "riacho": dict(key=62, scale=MAJOR, bpm=72, swing=0, inicio=1, fim="harpa", ph={
        # A: o rio de manha. Sobe em arpejo como luz na agua; a segunda metade desce e repousa no 1.
        "A": ("13416251", "3-5-a--- 7-5---3- 4-6-a-c- b-a---.. 3-5-6-a- c-b-a-6- 7-5-2-4- 3-2-1---"),
        # B: lembranca. Notas longas no relativo menor, uma pergunta que fica no V.
        "B": ("63416245", "a---6-3- 5---7-5- 6-----4- 3---..56 a---c-b- a---6--- 4-6-a-6- 7---2---"),
        # C: o coracao aperta. A frase sobe duas vezes ate o alto e cai no V, que engana para o vi.
        "C": ("45634125", "6---a-c- b---7-5- a---c-d- e-d-c--- a---6-4- 5---a-c- b---a-6- 7---5---"),
        # N: o tema do vale, aqui como cantiga de ninar.
        "N": NJ},
        seq=[S("A", "caixinha:54", bars=4, arp="harpa"),
             S("A", "caixinha:66", comp="piano:terno", bass="longo", drums="riacho_brisa"),
             S("B", "piano:76", arp="harpa", low=50, pad="vibrafone", bass="longo"),
             S("N", "caixinha:64", "vibrafone:40", comp="harpa:dedilhado", strings=1, bass="longo"),
             S("C", "cordas:84", "flauta:56", arp="piano", contra="trompa", coro=1, bass="longo",
               drums="riacho_coracao", timp=1),
             S("A", "caixinha:56", bars=4, arp="harpa", pad="vibrafone")]),
}

DRUMS = {
    # brisa: chocalho bem baixinho, como folhas e agua; um triangulo aberto no comeco do compasso.
    "riacho_brisa": [(i, 70, 20 if i % 2 else 28) for i in range(8)] + [(0, 81, 22)],
    # coracao: tom grave em batida dupla (tum-tum), com o chocalho por cima.
    "riacho_coracao": [(0, 41, 46), (.5, 41, 32), (4, 41, 40), (4.5, 41, 28)] +
                      [(i, 70, 18 if i % 2 else 26) for i in range(8)],
}
