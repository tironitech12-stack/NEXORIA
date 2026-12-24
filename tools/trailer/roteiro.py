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
    "h": [("M", "moinhos", [(0, 14)], 0), ("A", "armadilha", [(2, 12)], 0), ("L", "nexoria", [(0, 4)], 0),
          ("N", "nexoria", [(36, 8)], 0), ("F", "moinhos", [(36, 8)], 0)],
    "v": [("M", "moinhos", [(0, 9)], 0), ("A", "armadilha", [(3, 9)], 0), ("L", "nexoria", [(0, 3)], 0),
          ("N", "nexoria", [(36, 1), (40, 4)], 0), ("F", "moinhos", [(38, 6)], 0)],
}
CAUDA = {"h": 3.2, "v": 2.3}

# (cena, seção, compasso, compasso no vertical ou None). O fim de um plano é o começo do próximo.
# Nome com "j_": gameplay real, gravado na fase 2; por ora aparece um quadro com o lugar marcado.
PLANOS = [
    ("fogueira", "M", 0, 0),
    ("machado", "M", 2, 1.5),
    ("estaca", "M", 3.5, 2.5),
    ("lote", "M", 5, 3.5),
    ("j_conselho", "M", 9, 6),
    ("mercado", "M", 11.5, 7.5),
    ("cofre", "A", 0, 0),
    ("tributo", "A", 2, 1.5),
    ("j_trama", "A", 4, 3),
    ("boato", "A", 5.5, 4),
    ("traicao", "A", 7.5, 5.5),
    ("lampiao", "A", 9.5, 7),
    ("luto", "L", 0, 0),
    ("vinganca", "L", 2, 1.5),
    ("cidade", "N", 0, 0),
    ("j_cidade", "N", 3, 2),
    ("fabrica", "N", 4.5, 3),
    ("ideia", "N", 6, 4),
    ("foguete", "F", 0, 0),
    ("subida", "F", 3, 2.5),
    ("titulo", "F", 5, 4),
]

# Legendas: (texto, seção, compasso de entrada, seção, compasso de saída) no h e no v. "|" quebra a linha no vertical.
LEGENDAS = [
    ("Tudo começa com|uma fogueira.", ("M", .88, "M", 2.5), ("M", .04, "M", 1.6)),
    ("Eles constroem|com as próprias mãos.", ("M", 2.62, "M", 4.9), ("M", 1.68, "M", 3.45)),
    ("No mesmo chão,|uma vida inteira.", ("M", 5.3, "M", 8.8), ("M", 3.7, "M", 5.88)),
    ("Você aconselha.|Eles decidem.", ("M", 9.1, "M", 11.4), ("M", 5.98, "M", 7.55)),
    ("Mas toda riqueza atrai|quem quer tudo.", ("A", .52, "A", 1.97), ("A", .16, "A", 1.48)),
    ("O bando cobra.|A vila paga.", ("A", 2.2, "A", 3.9), ("A", 1.6, "A", 2.95)),
    ("Um boato|corre a vila.", ("A", 5.7, "A", 7.4), ("A", 4.1, "A", 5.45)),
    ("Uma amiga|vende um segredo.", ("A", 7.7, "A", 9.4), ("A", 5.6, "A", 6.95)),
    ("Aqui, a morte|é para sempre.", ("L", .35, "L", 1.95), ("L", .25, "L", 1.45)),
    ("Vingança|ou recomeço?", ("L", 2.2, "L", 3.9), ("L", 1.6, "L", 2.95)),
    ("Da madeira|ao concreto.", ("N", .3, "N", 2.9), ("N", .1, "N", 1.35)),
    ("Do fogo|à eletricidade.", ("N", 4.6, "N", 5.95), ("N", 2.4, "N", 3.55)),
    ("E de uma ideia…", ("N", 6.05, "N", 7.25), ("N", 3.6, "N", 4.72)),
    ("Até onde eles vão?", ("F", .35, "F", 1.75), ("F", .27, "F", 1.72)),
    ("A história é deles.|O conselho é seu.", ("F", 6.6, "FIM", 0), ("F", 5.3, "FIM", 0)),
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
            linhas = texto.split("|")
            leg.append(dict(linhas=linhas if f == "v" else [" ".join(linhas)], de=em(a[0], a[1]), ate=em(a[2], a[3])))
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
