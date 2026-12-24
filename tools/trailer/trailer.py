"""Um comando para o trailer inteiro, nos dois formatos.

  python tools/trailer/trailer.py                animatic: 30 fps, metade da resolução, gameplay só se já gravado
  python tools/trailer/trailer.py --final        resolução cheia (e FPS de roteiro.py)
  --so arte,filme,som,montar,folha   só alguns passos      --formato h|v   só um formato

Gameplay: recortes.py captura e grava os recortes; cada um entra como <trabalho>/jogo_<h|v>/<nome do plano>.mkv, já no tamanho do formato e com
as áreas dos painéis em <nome>.json ([["painel","nome",x,y,largura,altura,"",false],…]); a gravação o coloca no lugar marcado, por baixo das legendas.
Caminhos (variáveis): TRAILER_SAIDA, TRAILER_TRABALHO, TRAILER_GODOT, TRAILER_LIBS."""
import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
HOME = Path.home() / "Downloads/NEXORIA"
LIBS = Path(os.environ.get("TRAILER_LIBS", HOME / "NEXORIA/backups/album/lib"))  # numpy, scipy, soundfile, pyloudnorm, ffmpeg
FF = next((LIBS / "imageio_ffmpeg/binaries").glob("ffmpeg*.exe"))
GODOT = os.environ.get("TRAILER_GODOT", str(Path.home() / "Downloads/Godot_v4.8-stable_win64.exe/Godot_v4.8-stable_win64_console.exe"))
OUT = Path(os.environ.get("TRAILER_SAIDA", HOME / "NEXORIA-trailer-2"))
WORK = Path(os.environ.get("TRAILER_TRABALHO", OUT / "trabalho"))
ENV = {**{k: v for k, v in os.environ.items() if k != "OPENAI_API_KEY"}, "PYTHONPATH": str(LIBS), "PYTHONUTF8": "1", "PYTHONDONTWRITEBYTECODE": "1", "APPDATA": str(WORK / "appdata")}
NOME = {"h": "horizontal", "v": "vertical"}


def run(*cmd, ok=(0,)):
    r = subprocess.run([str(c) for c in cmd], env=ENV, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode not in ok or "SCRIPT ERROR" in r.stdout + r.stderr:
        raise SystemExit((r.stdout + r.stderr)[-2500:])
    return r.stdout


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--final", action="store_true")
    p.add_argument("--so", default="arte,filme,som,montar,folha")
    p.add_argument("--formato", default="hv")
    a = p.parse_args()
    passos = a.so.split(",")
    tipo = "trailer" if a.final else "animatic"
    OUT.mkdir(parents=True, exist_ok=True)
    (WORK / "arte").mkdir(parents=True, exist_ok=True)
    (WORK / "appdata").mkdir(exist_ok=True)
    print(run(sys.executable, HERE / "roteiro.py", WORK) if passos else "")
    if "arte" in passos:
        run(sys.executable, HERE / "arte.py", WORK / "arte", FF)
        run(sys.executable, HERE / "arte_nova.py", WORK / "arte", FF)
    if "som" in passos:
        print(run(sys.executable, HERE / "som.py", WORK))
    for f in a.formato:
        rot, mudo = WORK / f"roteiro_{f}.json", WORK / f"{tipo}_{f}.mkv"
        fim = OUT / f"NEXORIA-{tipo}-{NOME[f]}.mp4"
        if "filme" in passos:
            for clipe in (WORK / f"jogo_{f}").glob("*.mkv"):
                quadros = clipe.with_suffix("")
                shutil.rmtree(quadros, ignore_errors=True)
                quadros.mkdir()
                run(FF, "-loglevel", "error", "-i", clipe, "-q:v", "2", quadros / "%05d.jpg")
            run(GODOT, "--path", HERE.parents[1] / "apps/client-godot", "--audio-driver", "Dummy", "--resolution", "320x180", "--position", "60,-3000",
                "--disable-vsync", "--script", HERE / "filme.gd", "--", rot, WORK / "arte", mudo, FF, "1" if a.final else "0.5")
            print(run(sys.executable, HERE / "checagem.py", rot, WORK / f"{tipo}_{f}_areas.json", ok=(0, 1)))
        if "montar" in passos:
            # O vídeo é codificado uma vez; a versão sem música leva só os sons das cenas.
            run(FF, "-y", "-loglevel", "error", "-i", mudo, "-i", WORK / f"som_{f}.wav", "-map", "0:v", "-map", "1:a", "-c:v", "libx264", "-preset", "slow",
                "-crf", "17" if a.final else "22", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart", fim)
            if a.final:
                run(FF, "-y", "-loglevel", "error", "-i", fim, "-i", WORK / f"efeitos_{f}.wav", "-map", "0:v", "-map", "1:a", "-c:v", "copy",
                    "-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart", fim.with_stem(fim.stem + "-sem-musica"))
        if "folha" in passos:
            w, h, c = (320, 180, 8) if f == "h" else (162, 288, 12)
            import json
            R = json.load(open(rot, encoding="utf-8"))
            seg = 1.0 if f == "v" else 1.4
            n = int(R["total"] / R["fps"] / seg)
            run(FF, "-y", "-loglevel", "error", "-i", fim, "-vf", f"fps=1/{seg}:start_time={seg / 2},scale={w}:{h}:flags=area,tile={c}x{-(-n // c)}:padding=2", "-frames:v", "1", OUT / f"folha-{tipo}-{NOME[f]}.png")


if __name__ == "__main__":
    main()
