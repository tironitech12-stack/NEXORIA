"""Confere, em todos os planos dos dois formatos, se algo cobre outra coisa ou sai da área segura.
As áreas vêm do próprio desenho (palco.gd registra cada casa, árvore, pessoa, objeto, balão e legenda enquanto pinta).
Uso: python checagem.py roteiro.json animatic_areas.json"""
import json
import sys
from collections import defaultdict

MARGEM = {"h": (96, 54, 1920 - 96, 1080 - 54), "v": (50, 250, 1080 - 110, 1920 - 400)}
SOLIDOS = {"casa", "pessoa", "objeto", "tronco", "animal"}
TEXTO = {"legenda", "titulo"}
FOLGA = 4      # px de contorno que podem encostar
LEITURA = 1.6  # s com o texto completo


def cruza(a, b, folga=FOLGA):
    w = min(a[2] + a[4], b[2] + b[4]) - max(a[2], b[2]) - folga
    h = min(a[3] + a[5], b[3] + b[5]) - max(a[3], b[3]) - folga
    return w * h if w > 0 and h > 0 else 0


def proibido(a, b):
    ta, tb = a[0], b[0]
    if a[6] and a[6] == b[6]:          # interação declarada na cena: pessoa atrás do balcão, à mesa…
        return False
    if ta in SOLIDOS and tb in SOLIDOS:
        return True
    par = {ta, tb}
    if par & TEXTO:
        return bool(par & (SOLIDOS | {"painel", "balao"})) or par <= TEXTO
    if "copa" in par:
        return bool(par & {"casa", "copa"})
    if "balao" in par:
        return bool(par & {"casa", "pessoa"})
    return False


def main(rot, areas):
    R, A = json.load(open(rot, encoding="utf-8")), json.load(open(areas, encoding="utf-8"))
    f = R["formato"]
    x0, y0, x1, y1 = MARGEM[f]
    ache = defaultdict(list)
    n = 0
    for q, itens in A["quadros"].items():
        s = int(q) / R["fps"]
        plano = [p for p in R["planos"] if int(q) >= p["de"]][-1]
        W, H = (1920, 1080) if f == "h" else (1080, 1920)
        vis = [i for i in itens if i[2] < W and i[2] + i[4] > 0 and i[3] < H and i[3] + i[5] > 0]
        for k, a in enumerate(vis):
            for b in vis[k + 1:]:
                n += 1
                if proibido(a, b) and cruza(a, b):
                    ache[(plano["nome"], "cobre", f"{a[0]}:{a[1]}", f"{b[0]}:{b[1]}")].append(s)
            if a[0] in TEXTO and (a[2] < x0 or a[2] + a[4] > x1 or a[3] < y0 or a[3] + a[5] > y1):
                ache[(plano["nome"], "fora da área segura", a[0], a[1])].append(s)
            if a[0] == "pessoa" and not a[7] and (a[2] < 0 or a[2] + a[4] > W):
                ache[(plano["nome"], "cortada na borda", a[0], a[1])].append(s)
    for g in R["legendas"]:
        letras = sum(map(len, g["linhas"]))
        cheia = g["ate"] - g["de"] - .22 - .012 * letras - .1 * (len(g["linhas"]) - 1) - .15
        if cheia < LEITURA - .005:
            ache[("legenda", f"cheia só {cheia:.2f} s", " ".join(g["linhas"]), "")].append(g["de"])
    for k, v in ache.items():
        print(f"  {k[0]:10} {k[1]}: {k[2]} {k[3]}  {min(v):.1f}–{max(v):.1f} s ({len(v)} quadros)")
    print(f"{f}: {len(A['quadros'])} quadros, {n} pares, {len(ache)} problemas")
    return len(ache)


if __name__ == "__main__":
    sys.exit(1 if main(*sys.argv[1:3]) else 0)
