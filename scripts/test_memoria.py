"""Sobe o servidor com uma partida grande, conecta jogadores e mede a memória.

Uso: python3 scripts/test_memoria.py target/release/world-server [limite em MB]
Só biblioteca padrão. No Linux lê /proc; no Windows mostra a memória privada.
"""

import base64
import json
import os
import socket
import sqlite3
import struct
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

PORT = int(os.environ.get("TESTE_PORTA", "18830"))
PEOPLE = 96


def memory(pid):
    """(agora, pico) em MB da memória que o kernel não consegue descartar."""
    if sys.platform == "win32":
        import ctypes
        from ctypes import wintypes

        class Counters(ctypes.Structure):
            _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
                (name, ctypes.c_size_t)
                for name in ("peak_ws", "ws", "a", "b", "c", "d", "pf", "peak_pf", "private")
            ]

        api = ctypes.WinDLL("psapi")
        api.GetProcessMemoryInfo.argtypes = [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD]
        kernel = ctypes.WinDLL("kernel32")
        kernel.OpenProcess.restype = wintypes.HANDLE
        handle = kernel.OpenProcess(0x0410, False, pid)
        data = Counters()
        data.cb = ctypes.sizeof(data)
        api.GetProcessMemoryInfo(handle, ctypes.byref(data), data.cb)
        kernel.CloseHandle(wintypes.HANDLE(handle))
        return data.private / 1e6, data.peak_pf / 1e6
    fields = dict(
        line.split(":", 1) for line in Path(f"/proc/{pid}/status").read_text().splitlines()
    )
    mb = lambda name: int(fields[name].split()[0]) / 1024
    return mb("RssAnon"), mb("VmHWM")


class Socket:
    def __init__(self):
        self.socket = socket.create_connection(("127.0.0.1", PORT), timeout=60)
        key = base64.b64encode(os.urandom(16)).decode()
        self.socket.sendall(
            f"GET / HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\nUpgrade: websocket\r\n"
            f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n".encode()
        )
        self.input = self.socket.makefile("rb")
        line = self.input.readline()
        assert b"101" in line, line
        while self.input.readline() not in (b"\r\n", b""):
            pass

    def ask(self, request):
        data = json.dumps(request).encode()
        mask = os.urandom(4)
        size = bytes([0x80 | len(data)]) if len(data) < 126 else b"\xfe" + struct.pack(">H", len(data))
        self.socket.sendall(
            b"\x81" + size + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(data))
        )
        parts = []
        while True:
            first, size = self.input.read(2)
            size &= 127
            if size == 126:
                size = struct.unpack(">H", self.input.read(2))[0]
            elif size == 127:
                size = struct.unpack(">Q", self.input.read(8))[0]
            parts.append(self.input.read(size))
            if first & 0x80:
                return json.loads(b"".join(parts))

    def close(self):
        self.socket.close()


def start(binary, folder, **extra):
    env = {
        k: v
        for k, v in os.environ.items()
        if not k.startswith(("NEXORIA", "OPENAI", "TYPESAFE")) and k != "PORT"
    }
    env.update(
        NEXORIA_DB=str(folder / "terra.sqlite"),
        NEXORIA_BIND="127.0.0.1",
        NEXORIA_PUBLIC="1",
        NEXORIA_SETTLERS="1",
        NEXORIA_MAX_PER_IP="200",
        NEXORIA_MAX_PLAYERS_PER_IP="200",
        PORT=str(PORT),
        **extra,
    )
    server = subprocess.Popen([binary], env=env, cwd=folder)
    for _ in range(600):
        assert server.poll() is None, "o servidor morreu ao subir"
        try:
            socket.create_connection(("127.0.0.1", PORT), timeout=1).close()
            return server
        except OSError:
            time.sleep(0.2)
    raise AssertionError("o servidor não abriu a porta")


def stop(server):
    server.kill()
    server.wait()


def body(folder):
    with sqlite3.connect(folder / "terra.sqlite", timeout=30) as db:
        return db.execute("SELECT body FROM saves WHERE id=1").fetchone()[0]


def inflate(folder):
    """Enche o vale com moradores que já viveram muito, como numa partida antiga."""
    save = json.loads(body(folder))
    land = save["rooms"]["LOCAL"]["land"]
    people = land["people"]
    model = max(people, key=lambda p: len(json.dumps(p)))
    # Um quarto do mapa conhecido: perto do dobro do que uma partida de uma semana guarda.
    known = {"visits": 2, "seen": True, "wood": 3, "stone": 1, "last": land["tick"]}
    cells = len(model["atlas"])
    model["atlas"] = [known if n < cells // 4 else {} for n in range(cells)]
    model["visits"] = {str(n * 7): 3 for n in range(1000)}
    old = len(people)
    letters = "abcdefghijklmnopqrstuvwxyz"
    for person in people:
        for key in ("atlas", "visits", "log", "chat", "life"):
            person[key] = model[key]
    for n in range(old, PEOPLE):
        clone = dict(model)
        clone["name"] = "Z" + letters[n // 26] + letters[n % 26]
        clone["player"] = False
        people.append(clone)
    text = json.dumps(save, separators=(",", ":"), ensure_ascii=False)
    with sqlite3.connect(folder / "terra.sqlite", timeout=30) as db:
        db.execute("UPDATE saves SET body=? WHERE id=1", [text])
        # Banco como o de produção: as seis cópias cheias.
        db.execute("DELETE FROM backups")
        for n in range(6):
            db.execute("INSERT INTO backups(at,body) VALUES(?,?)", [n, text + " " * (6 - n)])
    return len(text)


def player(sockets, errors, seconds):
    try:
        key = os.urandom(32).hex()
        link = Socket()
        sockets.append(link)
        rev = link.ask({"op": "Hello", "key": key, "demo": False, "room": ""})["rev"]
        end = time.time() + seconds
        while time.time() < end:
            rev = link.ask({"op": "Poll", "have": rev})["rev"]
            time.sleep(0.4)
    except Exception as error:  # noqa: BLE001 - o relatório mostra o que houve
        errors.append(repr(error))


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    binary = str(Path(sys.argv[1]).resolve())
    limit = float(sys.argv[2]) if len(sys.argv) > 2 else None
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as temp:
        folder = Path(temp)
        server = start(binary, folder)
        time.sleep(20)
        stop(server)
        size = inflate(folder)
        print(f"partida inflada: {size / 1e6:.1f} MB de JSON", flush=True)

        server = start(binary, folder)
        worst = 0.0

        def watch(phase, seconds):
            nonlocal worst
            top = 0.0
            for _ in range(int(seconds * 10)):
                assert server.poll() is None, f"o servidor morreu em: {phase}"
                top = max(top, memory(server.pid)[0])
                time.sleep(0.1)
            worst = max(worst, top)
            now, peak = memory(server.pid)
            print(f"{phase:28} agora {now:6.1f}  maior {top:6.1f}  pico RSS {peak:6.1f} MB", flush=True)

        try:
            watch("carregada, sem ninguém", 30)
            errors = []
            for count in (1, 4, 10, 20, 40):
                sockets = []
                threads = [
                    threading.Thread(target=player, args=(sockets, errors, 25))
                    for _ in range(count)
                ]
                for thread in threads:
                    thread.start()
                watch(f"{count} conectados", 30)
                for thread in threads:
                    thread.join()
                for link in sockets:
                    link.close()
                watch("todos saíram", 5)
            # Reinício do site: todos voltam e pedem o estado inteiro várias vezes.
            for _ in range(5):
                sockets = []
                threads = [
                    threading.Thread(target=player, args=(sockets, errors, 1)) for _ in range(8)
                ]
                for thread in threads:
                    thread.start()
                for thread in threads:
                    thread.join()
                for link in sockets:
                    link.close()
            watch("40 reconexões", 10)
            print(f"erros de cliente: {len(errors)} {errors[:3]}")
            print(f"maior memória anônima: {worst:.1f} MB")
        finally:
            stop(server)
        if limit is not None and worst > limit:
            sys.exit(f"FALHOU: {worst:.1f} MB passa do limite de {limit:.0f} MB")


if __name__ == "__main__":
    main()
