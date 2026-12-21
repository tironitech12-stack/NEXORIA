"""Integration check with a separate test database and real Godot client."""
import json, os, sqlite3, subprocess, tempfile, time
from pathlib import Path
root = Path(__file__).resolve().parents[1]
exe = root / "terra-viva-server.exe" if os.name=="nt" else Path(os.environ.get("CARGO_TARGET_DIR","target"))/"debug/world-server"
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder)/"check.sqlite"
    env = dict(os.environ, NEXORIA_DB=str(path), NEXORIA_TEST="1")
    env.pop("OPENAI_API_KEY",None)
    def state():
        db=sqlite3.connect(path)
        try:
            return json.loads(db.execute("SELECT body FROM saves WHERE id=1").fetchone()[0])["worlds"][0]
        finally:
            db.close()
    def start():
        p=subprocess.Popen([str(exe)],cwd=root,env=env)
        time.sleep(.6)
        assert p.poll() is None
        return p
    def stop(p):
        p.terminate()
        p.wait(timeout=5)
    p=start()
    try:
        result=subprocess.run([env.get("GODOT","godot4"),"--headless","--path","apps/client-godot","--script","res://test_flow.gd","--quit-after","1050"],env=env,cwd=root,capture_output=True,timeout=25)
        assert b"FLOW OK" in result.stdout and b"SCRIPT ERROR" not in result.stderr, result.stderr
        before=state()
        time.sleep(2)
        after=state()
        assert after["tick"]>before["tick"]
        assert after["people"][0]["life"]["identity"]["points"][0]==4
    finally:
        stop(p)
    saved=state()
    time.sleep(1)
    assert saved==state()
    p=start()
    try:
        current=state()
        assert 0<current["tick"]-saved["tick"]<5
        assert current["people"][0]["chat"]==saved["people"][0]["chat"]
        print("offline ticks",before["tick"],after["tick"],"restart",saved["tick"],current["tick"])
    finally:
        stop(p)
