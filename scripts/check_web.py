"""Run against the built world-server with a disposable world and no credentials."""
import json
import gzip
import os
import re
import shutil
from pathlib import Path
import room_check
import socket
import subprocess
import sys
import tempfile
import time
from urllib.error import HTTPError
from urllib.request import urlopen, Request

root = Path(__file__).resolve().parents[1]
web = root / "web"
binary = Path(sys.argv[1]).resolve()
html = (web / "index.html").read_text(encoding="utf8")
config, _ = json.JSONDecoder().raw_decode(html.split("const GODOT_CONFIG = ", 1)[1])
for name in ("index.pck", "index.wasm"):
    assert config["fileSizes"][name] == (web / name).stat().st_size, name
assert 'src="config.js"' in html
# The web pack leaves the music out; every track the client asks for must be next to it.
client = root / "apps/client-godot"
tracks = re.findall(r'"(\w+)"', re.search(r"const TRACKS = \[(.*?)\]", (client / "music.gd").read_text(encoding="utf8")).group(1))
songs = [f"index.musica-{track}.ogg" for track in tracks]
for track, name in zip(tracks, songs):
    assert (web / name).read_bytes() == (client / f"audio/music/{track}.ogg").read_bytes(), name
manifest = json.loads((web / "index.manifest.json").read_text(encoding="utf8"))
icons = [icon["src"] for icon in manifest["icons"]]
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = str(sock.getsockname()[1])
    base = "http://127.0.0.1:" + port
    served = Path(tmp) / "web"
    shutil.copytree(web, served)
    (served / "index.js.gz").write_bytes(gzip.compress((web / "index.js").read_bytes()))
    env = dict(os.environ, PORT=port, NEXORIA_PORT=port, NEXORIA_HOST="127.0.0.1",
               NEXORIA_BIND="127.0.0.1", NEXORIA_WEB=str(served), NEXORIA_PUBLIC="1",
               NEXORIA_DB=str(Path(tmp) / "world.sqlite"))
    for key in ("OPENAI_API_KEY", "NEXORIA_OWNER", "NEXORIA_TEST"):
        env.pop(key, None)
    with subprocess.Popen([binary], env=env, cwd=tmp) as server:
        try:
            for _ in range(60):
                if server.poll() is not None:
                    raise RuntimeError("server stopped")
                try:
                    with urlopen(base + "/health", timeout=1) as response:
                        assert response.read() == b"ok"
                    break
                except OSError:
                    time.sleep(0.1)
            else:
                raise TimeoutError(base)
            for name in ["index.html", "config.js", "index.js", "index.wasm", "index.pck",
                         "index.png", "index.audio.worklet.js", "index.audio.position.worklet.js", "index.manifest.json", *icons, *songs]:
                path = web / name
                url = base + ("/" if name == "index.html" else "/" + name)
                with urlopen(Request(url, method="HEAD"), timeout=5) as r:
                    assert int(r.headers["Content-Length"]) == path.stat().st_size > 0, name
                    if name.endswith(".wasm"):
                        assert r.headers.get_content_type() == "application/wasm"
                with urlopen(url, timeout=10) as r:
                    assert r.read() == path.read_bytes(), name
                    assert "Content-Encoding" not in r.headers, name
            ask = {"Accept-Encoding": "gzip, br"}
            with urlopen(Request(base + "/index.js", headers=ask), timeout=10) as r:
                assert r.headers["Content-Encoding"] == "gzip"
                assert gzip.decompress(r.read()) == (web / "index.js").read_bytes()
                ask["If-None-Match"] = "W/" + r.headers["ETag"]
            try:
                urlopen(Request(base + "/index.js", headers=ask), timeout=10)
                raise AssertionError("cached file was sent again")
            except HTTPError as err:
                assert err.code == 304
            print("GZIP + CACHE OK")
            subprocess.run([sys.executable, "-X", "utf8", str(root / "scripts/room_check.py")],
                           env=env, check=True, timeout=30)
            print("HTTP + WebSocket OK")
        finally:
            server.terminate()
            server.wait(timeout=5)

# Exercise the same messages sent by the model picker, with no external calls.
CODE = "codigo-de-teste-com-32-letras-aa"


def poll(sock, state, tries=40):
    for _ in range(tries):
        if state.get("models"):
            break
        time.sleep(.1)
        state = room_check.rpc(sock, dict(op="Poll"))
    return state


def create(sock, user):
    return room_check.rpc(sock, dict(op="Create", name="Lia"+user, profile=0,
        look=0, traits=[0]*6, model="gpt-mock-a", prompt="",
        identity=dict(points=[2]*12, goal=0, value=0, belief="")))


# local: personal key per session. closed/code/open: public server holding its own key.
for mode in ("local", "closed", "code", "open"):
    for key in ("NEXORIA_AI_CODE", "NEXORIA_AI_OPEN", "OPENAI_API_KEY"):
        env.pop(key, None)
    if mode != "local":
        env.update(OPENAI_API_KEY="fake-a")
    if mode == "code":
        env.update(NEXORIA_AI_CODE=CODE)
    if mode == "open":
        env.update(NEXORIA_AI_OPEN="1")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        mock = Path(tmp) / "scripts"
        mock.mkdir()
        (mock / "advisor.py").write_text(
            "import os,json,sys\njson.load(sys.stdin)\n"
            "print(json.dumps(['gpt-mock-' + os.environ['OPENAI_API_KEY'][-1]]))\n",
            encoding="utf8")
        env.update(NEXORIA_PUBLIC="0" if mode == "local" else "1",
                   NEXORIA_DB=str(Path(tmp) / "test.sqlite"))
        room_check.HOST, room_check.PORT = "127.0.0.1", port
        with subprocess.Popen([binary], env=env, cwd=tmp) as server:
            try:
                for _ in range(60):
                    try:
                        with urlopen(base + "/health", timeout=1):
                            break
                    except OSError:
                        time.sleep(.1)
                for user in {"local": "aba", "closed": "a", "code": "abc", "open": "ab"}[mode]:
                    with room_check.ws_connect() as sock:
                        state = room_check.rpc(sock, dict(op="Hello", key=user*64, demo=False, room="LOCAL"))
                        if mode == "local":
                            if not state.get("models"):
                                state = room_check.rpc(sock, dict(op="Connect", token="fake-session-" + user))
                        elif mode == "closed":
                            for op in ("Connect", "Unlock"):
                                state = room_check.rpc(sock, dict(op=op, token=CODE))
                                assert state.get("ai_denied"), mode
                            state = poll(sock, state, 15)
                            assert not state.get("models"), "public server leaked GPT without a code"
                            assert create(sock, user)["me"]["model"] == ""
                            continue
                        elif mode == "code":
                            state = poll(sock, state, 5)
                            assert not state.get("models") and state.get("ai_unlock"), "GPT open without code"
                            state = room_check.rpc(sock, dict(op="Unlock", token="x"*32))
                            assert state.get("ai_denied") and not state.get("models"), "wrong code accepted"
                            state = room_check.rpc(sock, dict(op="Unlock", token=CODE))
                            if user == "c":  # only two profiles per server run
                                assert state.get("ai_denied") and not poll(sock, state, 10).get("models")
                                continue
                        state = poll(sock, state)
                        expect = "gpt-mock-" + (user if mode == "local" else "a")
                        assert state.get("models") == [expect], (mode, state.get("ai_status"))
                        if mode != "local":
                            made = create(sock, user)
                            assert made["me"]["model"] == "gpt-mock-a", made["error"]
            finally:
                server.terminate()
                server.wait(timeout=5)
    print("GPT access OK:", mode)
