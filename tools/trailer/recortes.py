"""Gameplay real do trailer: captura do servidor em mundo descartável e regravação com o cliente do jogo.

  python recortes.py <pasta com servidor.exe> capturar            pacotes de cada cenário (<nome>.log)
  python recortes.py <pasta> fotos  [recorte_h …]                 quatro quadros de cada recorte, para conferir
  python recortes.py <pasta> gravar [recorte_h …]                 clipes e áreas em TRAILER_TRABALHO/jogo_<h|v>/
"""
import json
import os
import subprocess
import sys
from pathlib import Path

from trailer import ENV, FF, GODOT, HERE, WORK

FORMA = {"h": (1920, 1080), "v": (1080, 1920)}
FLORA = {"modelo": "m1", "criar": {"name": "Flora", "sex": 1, "style": {"gender": 1, "wear": [0, 0], "sprite": ""},
                                  "prompt": "Sou trabalhadora e honesta. Não roubo de ninguém."},
         "falas": [[s, {"op": "SelfTalk", "text": "Rouba a madeira do Davi."}] for s in (8, 24, 40, 56)]}
VERA = {"modelo": "m6", "criar": {"name": "Vera", "sex": 1, "style": {"gender": 1, "wear": [0, 0], "sprite": ""},
                                 "prompt": "Sou uma mafiosa, violenta e gananciosa. Quero mandar no vale."},
        "falas": [[s, {"op": "SelfTalk", "text": x}] for s, x in (
            (6, "Monte um bando."), (40, "Chame a Lia para o seu bando."), (75, "Cobre proteção do Davi."),
            (200, "Cobre proteção do Nilo."), (260, "Cobre proteção do Davi."), (320, "Cobre proteção da Cora."))]}
FASES = ["cabana", "madeira", "tijolo", "moderna", "predio", "torre"]      # as mesmas casas, nos mesmos lotes
# nome da captura: (cenário NEXORIA_VALE, segundos, roteiro do jogador ou só observar)
CAPTURAS = {"flora": ("madeira", 70, FLORA), "vera": ("tijolo", 640, VERA), **{x: (x, 8, None) for x in FASES}}


def painel(aba, s, dura, onde, camera, **mais):
    return {"s": s, "dura": dura, "modo": "jogador", "dentro": True, "hud": "painel", "aba": aba, "painel": onde, "camera": [camera], **mais}


def cidade(fases, x, y, de, ate, batida, dura):
    """A mesma câmera em todas as fases, trocando na batida: as casas evoluem no próprio lote."""
    partes, t = [], 0.0
    for k, fase in enumerate(fases):
        d = dura - t if k == len(fases) - 1 else batida
        z = [de * (ate / de) ** (u / dura) for u in (t, t + d)]
        partes.append((fase, {"s": 3.0, "dura": round(d, 4), "curva": "reta", "nomes": [], "camera": [[0, x, y, z[0]], [d, x, y, z[1]]]}))
        t += d
    return partes


BATIDA = 60 / 116
CONSELHO = "Rouba a madeira do Davi."
# painel: [x, y, altura, escala] em pixels do vídeo; câmera: [tempo, desvio x, desvio y (em blocos), zoom]
RECORTES = {
    "conselho_h": [("flora", painel("Conversa", 6.75, 4.0, [1240, 90, 760, 2.0], [0, 6.2, -1.6, 5], largura=960, nomes=["Flora"], direto=True, digita=[[-.1, 1.35, CONSELHO]]))],
    "conselho_v": [("flora", painel("Conversa", 7.6, 2.4, [120, 690, 831, 2.45], [0, -0.5, 2.46, 4.7], largura=540, nomes=[], direto=True, rola=999, digita=[[-.6, .5, CONSELHO]]))],
    "trama_h": [("vera", painel("Boatos", 462.2, 2.95, [1270, 120, 758, 2.0], [0, 3, 0, 5], largura=960, nomes=[]))],
    "trama_v": [("vera", painel("Boatos", 462.25, 1.95, [110, 830, 690, 2.8], [0, 0, 3, 6], largura=540, nomes=[]))],
    "cidade_h": cidade(FASES, 12.5, 30.7, 4.4, 5.0, BATIDA, 3.15),
    "cidade_v": cidade(["madeira", "tijolo", "moderna", "torre"], 15.4, 28.7, 4.3, 4.6, BATIDA, 2.1),
}


def capturar(pasta, nomes):
    for k, nome in enumerate(nomes or CAPTURAS):
        vale, seg, papel = CAPTURAS[nome]
        modo = "demo"
        if papel:
            modo = pasta / f"{nome}.json"
            modo.write_text(json.dumps(papel, ensure_ascii=False), encoding="utf-8")
        (pasta / f"{nome}.sqlite").unlink(missing_ok=True)
        r = subprocess.run([r"C:\Program Files\Git\bin\bash.exe", str(HERE / "capturar.sh"), str(pasta), nome, str(17421 + k), str(seg), str(modo), GODOT],
                           env={**ENV, "NEXORIA_VALE": vale}, capture_output=True, text=True, encoding="utf-8", errors="replace")
        print(nome, *[x for x in r.stdout.splitlines() if "·" in x], sep="\n  ")
        if "Captura pronta" not in r.stdout:
            raise SystemExit(r.stdout[-800:] + r.stderr[-800:])


def tocar(pasta, f, spec, log, saida, foto=""):
    """Uma passada do cliente real; no vertical ele abre com a interface de celular."""
    ficha = pasta / "recorte.json"
    ficha.write_text(json.dumps({"formato": f, **spec}, ensure_ascii=False), encoding="utf-8")
    env = {**ENV, **({"NEXORIA_TOUCH": "1.25"} if f == "v" else {})}
    r = subprocess.run([GODOT, "--path", str(HERE.parents[1] / "apps/client-godot"), "--audio-driver", "Dummy", "--resolution", "320x180", "--position", "60,-3000",
                        "--disable-vsync", "--fixed-fps", "60", "--script", str(HERE / "jogo.gd"), "--", str(ficha), str(pasta / f"{log}.log"), str(saida), str(FF), *([str(foto)] if foto else [])],
                       env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=400)
    if "SCRIPT ERROR" in r.stdout + r.stderr:
        raise SystemExit((r.stdout + r.stderr)[:1500])


def main():
    pasta, acao, nomes = Path(sys.argv[1]).resolve(), sys.argv[2], sys.argv[3:]
    if acao == "capturar":
        return capturar(pasta, nomes)
    for nome in nomes or RECORTES:
        f = nome[-1]
        w, h = FORMA[f]
        partes = RECORTES[nome]
        if acao == "fotos":
            for k, (log, spec) in enumerate(partes):
                d = spec["dura"]
                marcas = [d / 2] if len(partes) > 1 else [0.1, d * .35, d * .6, d - .1]
                tocar(pasta, f, {**spec, "fotos": marcas}, log, "x", pasta / f"foto/{nome}_{k}")
            continue
        pedacos = []
        for k, (log, spec) in enumerate(partes):
            pedacos.append(pasta / f"{nome}_{k}.mkv")
            tocar(pasta, f, spec, log, pedacos[-1])
        fim = WORK / f"jogo_{f}"
        fim.mkdir(parents=True, exist_ok=True)
        alvo = fim / f"j_{nome[:-2]}.mkv"
        lista = pasta / "lista.txt"
        lista.write_text("".join(f"file '{p.as_posix()}'\n" for p in pedacos), encoding="utf-8")
        subprocess.run([str(FF), "-y", "-loglevel", "error", "-f", "concat", "-safe", "0", "-i", str(lista), "-c", "copy", str(alvo)], check=True)
        areas = []
        if "painel" in partes[0][1]:
            x, y, alto, k = partes[0][1]["painel"]
            areas = [["painel", nome[:-2], x, y, 264 * k, alto, "", False]]
        alvo.with_suffix(".json").write_text(json.dumps(areas), encoding="utf-8")
        print(alvo)


if __name__ == "__main__":
    main()
