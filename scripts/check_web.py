"""Run against the built world-server with a disposable world and no credentials."""
import json
import os
from pathlib import Path
import room_check
import socket
import subprocess
import sys
import tempfile
import time
from urllib.request import urlopen, Request

root = Path(__file__).resolve().parents[1]
web = root / "web"
binary = Path(sys.argv[1]).resolve()
html = (web / "index.html").read_text(encoding="utf8")
config, _ = json.JSONDecoder().raw_decode(html.split("const GODOT_CONFIG = ", 1)[1])
for name in ("index.pck", "index.wasm"):
    assert config["fileSizes"][name] == (web / name).stat().st_size, name
assert 'src="config.js"' in html
with tempfile.TemporaryDirectory() as tmp:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = str(sock.getsockname()[1])
    base = "http://127.0.0.1:" + port
    env = dict(os.environ, PORT=port, NEXORIA_PORT=port, NEXORIA_HOST="127.0.0.1",
               NEXORIA_BIND="127.0.0.1", NEXORIA_WEB=str(web), NEXORIA_PUBLIC="1",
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
                         "index.png", "index.audio.worklet.js", "index.audio.position.worklet.js"]:
                path = web / name
                url = base + ("/" if name == "index.html" else "/" + name)
                with urlopen(Request(url, method="HEAD"), timeout=5) as r:
                    assert int(r.headers["Content-Length"]) == path.stat().st_size > 0, name
                    if name.endswith(".wasm"):
                        assert r.headers.get_content_type() == "application/wasm"
                with urlopen(url, timeout=10) as r:
                    assert r.read() == path.read_bytes(), name
            subprocess.run([sys.executable, "-X", "utf8", str(root / "scripts/room_check.py")],
                           env=env, check=True, timeout=30)
            print("HTTP + WebSocket OK")
        finally:
            server.terminate()

# Exercise the same messages sent by the model picker, with no external calls.
for public in ("0", "1"):
    env.pop("NEXORIA_AI_CODE", None)
    if public == "1":
        env.update(NEXORIA_AI_CODE="private-test-access-code-123", OPENAI_API_KEY="fake-a")
    with tempfile.TemporaryDirectory() as tmp:
        mock = Path(tmp) / "scripts"
        mock.mkdir()
        (mock / "advisor.py").write_text(
            "import os,json,sys\njson.load(sys.stdin)\n"
            "print(json.dumps(['gpt-mock-' + os.environ['OPENAI_API_KEY'][-1]]))\n",
            encoding="utf8")
        env.update(NEXORIA_PUBLIC=public, NEXORIA_DB=str(Path(tmp) / "test.sqlite"))
        room_check.HOST, room_check.PORT = "127.0.0.1", port
        with subprocess.Popen([binary], env=env, cwd=tmp) as server:
            try:
                for _ in range(60):
                    try:
                        with urlopen(base + "/health", timeout=1):
                            break
                    except OSError:
                        time.sleep(.1)
                for user in ("ab" if public == "1" else "aba"):
                    with room_check.ws_connect() as sock:
                        state = room_check.rpc(sock, dict(op="Hello", key=user*64, demo=False, room="LOCAL"))
                        if not state.get("models"):
                            state = room_check.rpc(sock, dict(op="Connect", token="fake-session-" + user))
                        if public == "1":
                            assert not state.get("models") and state["error"]
                            assert state["ai_unlock"]
                            denied = room_check.rpc(sock, dict(op="Unlock", token="wrong"))
                            assert denied["ai_denied"] and not denied.get("models")
                            if user == "b":
                                continue
                            state = room_check.rpc(sock, dict(op="Unlock", token=env["NEXORIA_AI_CODE"]))
                        for _ in range(40):
                            if state.get("models"):
                                break
                            time.sleep(.1)
                            state = room_check.rpc(sock, dict(op="Poll"))
                        assert state.get("models") == ["gpt-mock-" + user], state.get("ai_status")
                        if public == "1":
                            made = room_check.rpc(sock, dict(op="Create", name="Lia", profile=0,
                                look=0, traits=[0]*6, model="gpt-mock-a", prompt="",
                                identity=dict(points=[2]*12, goal=0, value=0, belief="")))
                            assert made["me"]["model"] == "gpt-mock-a", made["error"]
            finally:
                server.terminate()
print("Separate model catalogs + public mode OK")
