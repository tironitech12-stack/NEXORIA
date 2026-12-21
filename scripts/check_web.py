"""Run against the built world-server with a disposable world and no credentials."""
import json
import os
from pathlib import Path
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
