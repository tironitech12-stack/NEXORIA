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

# Legendas: (texto, seção, compasso de entrada, seção, compasso de saída) no h e no v. "|" quebra a linha no vertical.
LEGENDAS = [
    ("Tudo começa com|uma fogueira.", ("M", .6, "M", 2.2), ("M", .6, "M", 2.2)),
    ("Eles constroem|com as próprias mãos.", ("M", 2.25, "M", 4.45), ("M", 2.25, "M", 3.98)),
    ("Você aconselha.|Eles decidem.", ("M", 4.6, "M", 6.9), ("M", 4.02, "M", 5.55)),
    ("Mas toda riqueza atrai|quem quer tudo.", ("A", .4, "A", 1.85), ("A", .35, "A", 1.65)),
    ("O bando cobra.|A vila paga.", ("A", 1.9, "A", 3.2), ("A", 1.7, "A", 2.96)),
    ("Uma amiga|vende um segredo.", ("A", 3.25, "A", 4.55), ("A", 2.99, "A", 4.23)),
    ("Aqui, a morte|é para sempre.", ("L", .15, "L", 1.45), ("L", .2, "L", 1.36)),
    ("Da madeira|ao concreto.", ("N", .05, "N", 1.45), ("L", 1.36, "F", 0)),
    ("Até onde eles vão?", ("F", .23, "F", 1.71), ("F", .2, "F", 1.72)),
    ("A história é deles.|O conselho é seu.", ("F", 3.6, "FIM", 0), ("F", 3.1, "FIM", 0)),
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
