"""Um comando para o trailer inteiro.

  python tools/trailer/trailer.py                    regrava gameplay e animação com o jogo atual, refaz o som e monta
                                                     (usa os pacotes de trabalho/pacotes; sem eles, comece por --capturar)
  python tools/trailer/trailer.py --capturar         antes disso, joga o mundo de novo no servidor (uns 50 min)
  python tools/trailer/trailer.py --so jogo          só os recortes de gameplay (ou: cenas, som, nome,de,plano) e monta
  python tools/trailer/trailer.py --so montar        só remonta o vídeo com o que já está gravado
  --trilha musica.wav   troca toda a música por outra faixa · --copiar arquivo.sqlite   save de origem (é copiado)

Caminhos (variáveis): TRAILER_SAIDA, TRAILER_GODOT, TRAILER_FFMPEG, TRAILER_SERVIDOR, TRAILER_SAVE."""
import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import roteiro as R  # noqa: E402

REPO = HERE.parents[1]
HOME = Path.home() / "Downloads/NEXORIA"
LIBS = HOME / "NEXORIA/backups/album/lib"  # numpy, scipy, soundfile e pyloudnorm já instalados aqui
OUT = Path(os.environ.get("TRAILER_SAIDA", HOME / "NEXORIA-trailer"))
GODOT = os.environ.get("TRAILER_GODOT", str(Path.home() / "Downloads/Godot_v4.8-stable_win64.exe/Godot_v4.8-stable_win64.exe"))
FFMPEG = os.environ.get("TRAILER_FFMPEG", str(LIBS / "imageio_ffmpeg/binaries/ffmpeg-win-x86_64-v9.0.2.exe"))
SERVER = os.environ.get("TRAILER_SERVIDOR", str(HOME / "NEXORIA/terra-viva-server.exe"))
SAVE = os.environ.get("TRAILER_SAVE", str(HOME / "NEXORIA/terra.sqlite"))
WORK = OUT / "trabalho"
SHOTS = WORK / "planos"
CAPTURES = {"vila": (17421, 1500, "demo"), "origens": (17422, 1200, "demo"), "cacador": (17423, 175, "cacador"), "jogador": (17424, 45, "jogador")}
ENV = {**os.environ, "PYTHONPATH": str(LIBS), "PYTHONUTF8": "1", "APPDATA": str(WORK / "appdata")}
PROJECT = str(REPO / "apps/client-godot")


def run(cmd, tries=1, **k):
    for i in range(tries):
        try:
            r = subprocess.run([str(c) for c in cmd], env=ENV, capture_output=True, text=True, encoding="utf-8", errors="replace", **k)
            if r.returncode == 0 and "SCRIPT ERROR" not in r.stderr:
                return r
            why = (r.stdout + r.stderr)[-1500:]
        except subprocess.TimeoutExpired:
            why = "tempo esgotado"
        print(f"  falhou ({i + 1}/{tries}): {why}")
    raise SystemExit(1)


def godot(script, args, headless=False, **k):
    view = ["--headless"] if headless else ["--audio-driver", "Dummy", "--resolution", "320x180", "--position", "60,-3000", "--fixed-fps", "60", "--disable-vsync"]
    return run([GODOT, "--path", PROJECT, *view, "--script", HERE / script, "--", *args], **k)


def prepare():
    for p in (SHOTS, WORK / "appdata"):
        p.mkdir(parents=True, exist_ok=True)
    if not (REPO / "apps/client-godot/.godot/imported").exists():
        subprocess.run([GODOT, "--headless", "--path", PROJECT, "--import"], env=ENV, capture_output=True, timeout=900)
    if not (WORK / "arte/vale.png").exists() or (HERE / "arte.py").stat().st_mtime > (WORK / "arte/vale.png").stat().st_mtime:
        print("pintando as camadas da animação")
        run([sys.executable, HERE / "arte.py", WORK / "arte", FFMPEG])


def discard(path):
    """O Windows segura o arquivo por um instante depois que o servidor fecha."""
    for _ in range(60):
        try:
            return path.unlink(missing_ok=True)
        except PermissionError:
            time.sleep(.5)
    raise SystemExit(f"não consegui apagar {path}")


def capture(source):
    """Joga o mundo de novo. O save nunca é aberto: copia-se o arquivo, e da cópia saem nomes, conversas e chaves do usuário."""
    shutil.copy(SERVER, WORK / "servidor.exe")
    for tail in ("", "-wal", "-journal"):
        if Path(source + tail).exists():
            shutil.copy(source + tail, WORK / f"origem.sqlite{tail}")
    run([sys.executable, HERE / "mundo.py", *(WORK / f"{n}.sqlite" for n in ("origem", "vila", "jogador", "cacador"))])
    for f in WORK.glob("origem.sqlite*"):
        f.unlink()
    (WORK / "origens.sqlite").unlink(missing_ok=True)
    bash = shutil.which("bash", path=r"C:\Program Files\Git\bin;" + os.environ["PATH"])
    for name, (port, seconds, mode) in CAPTURES.items():
        print(f"capturando {name} ({seconds} s)", flush=True)
        run([bash, HERE / "capturar.sh", WORK, name, port, seconds, mode, GODOT], timeout=seconds + 300)
    for f in WORK.glob("*.sqlite*"):
        discard(f)
    slice_all(True)


def slice_all(force=False):
    """Guarda só os pacotes dos recortes em trabalho/pacotes; as capturas inteiras podem ser apagadas depois."""
    import recortar
    folder = WORK / "pacotes"
    folder.mkdir(exist_ok=True)
    size = {p["nome"]: p["quadros"] / R.FPS for p in R.planos()}
    todo = {}
    for name, clip in R.JOGO.items():
        stamp = json.dumps([clip["log"], clip["s"], size[name]])
        mark = folder / f"{name}.json"
        if not force and mark.exists() and json.loads(mark.read_text("utf-8"))["corte"] == stamp:
            continue
        log = WORK / f"{clip['log']}.log"
        if not log.exists():
            raise SystemExit(f"{name}: o corte mudou e a captura {log} não existe mais; rode com --capturar")
        start, tile = clip["s"], (0, 0)
        if isinstance(start, tuple):
            at, tile = recortar.moment(log, start[0])
            start = at - start[1]
        todo.setdefault(log, []).append((name, start, size[name]))
        mark.write_text(json.dumps({"corte": stamp, "eu": tile}), "utf-8")
    for log, clips in todo.items():
        print(f"cortando {log.name}: {len(clips)} recortes", flush=True)
        recortar.cut(log, clips, folder)


def frames(path):
    r = subprocess.run([FFMPEG, "-i", str(path), "-map", "0:v", "-c", "copy", "-f", "null", "-"], capture_output=True, text=True, errors="replace")
    return int(r.stderr.rsplit("frame=", 1)[1].split()[0]) if "frame=" in r.stderr else 0


def shoot(plan, k):
    name, count = plan["nome"], plan["quadros"]
    target = SHOTS / f"{name}.mkv"
    began = time.time()
    if plan["tipo"] == "cena":
        godot("cenas.gd", [name, count, (WORK / "arte").as_posix(), target.as_posix(), FFMPEG], tries=2, timeout=900)
    else:
        clip = dict(R.JOGO[name])
        ex, ey = json.loads((WORK / f"pacotes/{name}.json").read_text("utf-8"))["eu"] if clip.pop("eu", False) else (0, 0)
        clip.pop("log"), clip.pop("s")
        clip["camera"] = [[t, x + ex, y + ey, z] for t, x, y, z in clip["camera"]]
        spec = WORK / f"pacotes/{name}.recorte.json"
        for attempt in range(3):
            spec.write_text(json.dumps({"textos": [], **clip, "dura": count / R.FPS, "porta": 17440 + (os.getpid() + k * 7 + attempt * 31) % 90}), "utf-8")
            try:
                godot("jogo.gd", [spec.as_posix(), (WORK / f"pacotes/{name}.pacotes").as_posix(), target.as_posix(), FFMPEG], timeout=600)
                break
            except SystemExit:
                if attempt == 2:
                    raise
    got = frames(target)
    print(f"{name:11} {got} quadros em {time.time() - began:.0f} s", flush=True)
    if got != count:
        raise SystemExit(f"{name}: esperava {count} quadros")


def assemble():
    listing = SHOTS / "lista.txt"
    listing.write_text("".join(f"file '{p['nome']}.mkv'\n" for p in R.planos()), "utf-8")
    silent = WORK / "imagem.mp4"
    print("juntando os planos", flush=True)
    run([FFMPEG, "-y", "-loglevel", "error", "-f", "concat", "-i", listing, "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
         "-r", R.FPS, "-c:v", "libx264", "-preset", "medium", "-crf", "17", "-profile:v", "high", "-maxrate", "40M", "-bufsize", "60M", "-g", "60",
         "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", silent])
    for sound, name in (("com-musica", "NEXORIA-trailer"), ("sem-musica", "NEXORIA-trailer-sem-musica")):
        run([FFMPEG, "-y", "-loglevel", "error", "-i", silent, "-i", WORK / f"som/{sound}.wav", "-map", "0:v", "-map", "1:a", "-c:v", "copy",
             "-c:a", "aac", "-b:a", "320k", "-movflags", "+faststart", OUT / f"{name}.mp4"])
        print(OUT / f"{name}.mp4")
    run([FFMPEG, "-y", "-loglevel", "error", "-i", silent, "-vf", "fps=1/2,scale=480:-1:flags=area,tile=5x8", "-frames:v", "1", OUT / "folha-de-contato.png"])


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--capturar", action="store_true")
    ap.add_argument("--so", default="tudo")
    ap.add_argument("--trilha")
    ap.add_argument("--copiar", default=SAVE)
    a = ap.parse_args()
    if shutil.disk_usage(OUT.anchor).free < 20e9:
        raise SystemExit("menos de 20 GB livres")
    prepare()
    if a.capturar:
        capture(a.copiar)
    want = a.so.split(",")
    plans = [p for p in R.planos() if a.so == "tudo" or p["nome"] in want or (p["tipo"] == "jogo" and "jogo" in want) or (p["tipo"] == "cena" and "cenas" in want)]
    if any(p["tipo"] == "jogo" for p in plans):
        slice_all()
    for k, p in enumerate(plans):
        shoot(p, k)
    if a.so == "tudo" or "som" in want or a.trilha:
        (WORK / "som").mkdir(exist_ok=True)
        print(run([sys.executable, HERE / "som.py", WORK / "som", *(["--trilha", a.trilha] if a.trilha else [])]).stdout)
    assemble()


if __name__ == "__main__":
    main()
