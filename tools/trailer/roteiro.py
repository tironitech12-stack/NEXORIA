"""Roteiro do trailer 2: a única tabela de tempos. Todo corte cai num compasso, na metade ou num tempo da música.
Dois formatos: "h" (1920x1080) e "v" (1080x1920, reenquadrado plano a plano no palco)."""
import json
import os
import sys

FPS = int(os.environ.get("TRAILER_FPS", 30))  # fase 1: 30; final: 60
# faixa: (arquivo, BPM). Todas começam em 0,400 s no arquivo (medido).
FAIXAS = {"moinhos": ("09 - Moinhos de vento", 152), "nexoria": ("01 - Nexoria", 116), "armadilha": ("08 - Armadilha", 124)}
INICIO_FAIXA = .400

# Seções: (nome, faixa, [(primeiro compasso, quantos)], ganho relativo em dB)
SECOES = {
    "h": [("M", "moinhos", [(0, 7)], 0), ("A", "armadilha", [(2, 6.5)], 0), ("L", "nexoria", [(0, 1.5)], 0),
          ("N", "nexoria", [(36, 1.5)], 0), ("F", "moinhos", [(39.5, 4.5)], 0)],
    "v": [("M", "moinhos", [(0, 5.5)], 0), ("A", "armadilha", [(3, 5)], 0), ("L", "nexoria", [(0, 1.5)], 0),
          ("N", "nexoria", [(36, 1)], 0), ("F", "moinhos", [(40, 4)], 0)],
}
CAUDA = {"h": 2.4, "v": 2.3}

# (cena, seção, compasso, compasso no vertical; None = fora deste corte). O fim de um plano é o começo do próximo.
# Nome com "j_": gameplay real, gravado por recortes.py.
PLANOS = [
    ("fogueira", "M", 0, 0),
    ("machado", "M", 1.5, 1.5),
    ("estaca", "M", None, None),
    ("lote", "M", 2.5, 2.5),
    ("j_conselho", "M", 4.5, 4),
    ("mercado", "M", None, None),
    ("cofre", "A", 0, 0),
    ("tributo", "A", 1.5, 1),
    ("j_trama", "A", None, None),
    ("boato", "A", None, None),
    ("traicao", "A", 3, 2.25),
    ("lampiao", "A", 4.5, 3.5),
    ("luto", "L", 0, 0),
    ("vinganca", "L", None, None),
    ("cidade", "N", None, None),
    ("j_cidade", "N", 0, 0),
    ("fabrica", "N", None, None),
    ("ideia", "N", None, None),
    ("foguete", "F", 0, 0),
    ("subida", "F", None, None),
    ("titulo", "F", 2.5, 2),
]

# Legendas: (texto, seção, compasso de entrada, seção, compasso de saída) no h e no v; None = fora daquele corte.
# "|" quebra a linha no vertical; no horizontal só quando a frase não cabe numa linha. Um par dá textos (h, v).
LEGENDAS = [
    ("Nexoria: o primeiro jogo|em que você aconselha a IA.", ("M", .35, "M", 2.45), ("M", .3, "M", 2.4)),
    ("Ela decide.|Você ajuda a pensar.", ("M", 2.5, "M", 4.45), ("M", 2.45, "M", 3.95)),
    ("Como jogar?|Escreva um conselho.", ("M", 4.55, "M", 6.95), ("M", 4.02, "M", 5.5)),
    ("Eles acham|que são pessoas.", ("A", .15, "A", 1.75), ("A", .15, "A", 1.5)),
    ("Produtores influenciam.|Gente vai atrás.", ("A", 1.8, "A", 3.25), ("A", 1.55, "A", 2.9)),
    ("Facções, acordos|e traições.", ("A", 3.3, "A", 4.75), ("A", 3.0, "A", 4.9)),
    ("Aqui, a morte|é para sempre.", ("L", .1, "L", 1.45), ("L", .1, "L", 1.45)),
    ("Leis, prefeito, polícia|e redes sociais.", ("N", .05, "N", 1.45), None),
    (("Tudo do mundo real,|amanhã em Nexoria.", "Leis, polícia, redes:|amanhã em Nexoria."), ("F", .15, "F", 2.4), ("F", .1, "F", 1.9)),
    (("Vai ficar de fora da maior|experiência tecnológica?", "Vai ficar de fora|da maior experiência|tecnológica?"), ("F", 2.9, "FIM", 0), ("F", 2.15, "FIM", 0)),
]


def montar(f):
    ini, t = {}, 0.0
    for nome, faixa, trechos, _ in SECOES[f]:
        bar = 240 / FAIXAS[faixa][1]
        ini[nome] = (t, bar)
        t += sum(n for _, n in trechos) * bar
    ini["FIM"] = (t + CAUDA[f], 0)
    em = lambda s, c: ini[s][0] + ini[s][1] * c
    col = 2 if f == "h" else 3
    P = [(p[0], em(p[1], p[col]), ini[p[1]][1]) for p in PLANOS if p[col] is not None]
    total = round(ini["FIM"][0] * FPS)
    q = [round(x * FPS) for _, x, _ in P] + [total]
    planos = [dict(nome=n, de=q[i], quadros=q[i + 1] - q[i], inicio=q[i] / FPS, dura=(q[i + 1] - q[i]) / FPS, compasso=b) for i, (n, _, b) in enumerate(P)]
    leg = []
    for texto, *lim in LEGENDAS:
        a = lim[0 if f == "h" else 1]
        if a:
            if not isinstance(texto, str):
                linhas = texto[0 if f == "h" else 1].split("|")
            else:
                linhas = texto.split("|")
            if f == "h" and len(" ".join(linhas)) <= 40:
                linhas = [" ".join(linhas)]
            leg.append(dict(linhas=linhas, de=em(a[0], a[1]), ate=em(a[2], a[3])))
    return dict(formato=f, fps=FPS, total=total, planos=planos, legendas=leg, secoes={k: list(v) for k, v in ini.items()})


if __name__ == "__main__":
    for f in "hv":
        r = montar(f)
        if len(sys.argv) > 1:
            open(f"{sys.argv[1]}/roteiro_{f}.json", "w", encoding="utf-8").write(json.dumps(r, ensure_ascii=False))
        print(f, "total", r["total"] / FPS)
        for p in r["planos"]:
            print(f"  {p['inicio']:6.2f} {p['dura']:5.2f}  {p['nome']}")
        for x in r["legendas"]:
            n = sum(map(len, x["linhas"]))
            cheia = x["ate"] - x["de"] - (.22 + .012 * n) - .15
            print(f"    {x['de']:6.2f}-{x['ate']:6.2f} cheia {cheia:4.2f}s {'CURTA' if cheia < 1.6 else ''} {' / '.join(x['linhas'])}")
