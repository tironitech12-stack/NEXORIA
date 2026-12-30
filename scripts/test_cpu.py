"""Sobe o servidor com um vale cheio de obras e mede CPU e demora das respostas.

Uso (Linux): python3 scripts/test_cpu.py target/release/world-server
Só biblioteca padrão. Falha se passar do teto de CPU.
"""

import json
import os
import sqlite3
import sys
import tempfile
import threading
import time
from pathlib import Path

from test_memoria import PORT, Socket, body, start, stop

WIDTH = 576
# % de um núcleo por número de conectados. Antes da correção: 7,5 parado e 28 com oito.
LIMITS = {0: 5.0, 1: 9.0, 8: 21.0}


def cpu_seconds(pid):
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")


def furnish(folder):
    """Como o vale publicado: 80 personagens, 394 obras, 89 construções, dia avançado."""
    save = json.loads(body(folder))
    land = save["rooms"]["LOCAL"]["land"]
    people = land["people"]
    letters = "abcdefghijklmnopqrstuvwxyz"
    model = dict(people[0])
    for n in range(len(people), 80):
        clone = json.loads(json.dumps(model))
        clone["name"] = "Z" + letters[n // 26] + letters[n % 26]
        clone["player"] = False
        people.append(clone)
    land["tick"] = 93794
    for n in range(394):
        owner = people[n % len(people)]
        design = {
            "name": f"Obra {n}",
            "description": "uma obra erguida pelo vale para quem passa por aqui",
            "shape": "blocks",
            "boards": 4,
            "logs": 2,
            "place": "terra",
            "effect": "oficina",
            "time": 20,
        }
        pos = (60 + n // 30 * 7) * WIDTH + 20 + (n % 30) * 9
        # Uma em cada oito é obra por peças: muros em volta de um quintal.
        if n % 8 == 0:
            design["material"] = "pedra"
            design["pieces"] = [
                {"kind": "parede", "x": 0, "y": 0, "w": 8, "h": 1},
                {"kind": "parede", "x": 0, "y": 7, "w": 8, "h": 1},
                {"kind": "parede", "x": 0, "y": 1, "w": 1, "h": 6},
                {"kind": "parede", "x": 7, "y": 1, "w": 1, "h": 6},
                {"kind": "porta", "x": 3, "y": 7, "w": 1, "h": 1},
            ]
            design["built"] = 28
            design["origin"] = pos
        creation = {
            "pos": pos,
            "builder": owner["name"],
            "design": design,
            "tick": 100,
            "logs": 2,
            "effect": "oficina",
        }
        owner.setdefault("business", {}).setdefault("creations", []).append(creation)
    for n in range(89):
        land["tiles"][(40 + n // 15 * 5) * WIDTH + 30 + (n % 15) * 6] = 6
    text = json.dumps(save, separators=(",", ":"), ensure_ascii=False)
    with sqlite3.connect(folder / "terra.sqlite", timeout=30) as db:
        db.execute("UPDATE saves SET body=? WHERE id=1", [text])
        db.execute("DELETE FROM backups")
    return len(text)


def player(times, stopping):
    link = Socket()
    began = time.time()
    rev = link.ask({"op": "Hello", "key": os.urandom(32).hex(), "demo": False, "room": ""})["rev"]
    times.append(("Hello", time.time() - began))
    while not stopping.is_set():
        began = time.time()
        rev = link.ask({"op": "Poll", "have": rev})["rev"]
        times.append(("Poll", time.time() - began))
        time.sleep(0.4)
    link.close()


def main():
    binary = str(Path(sys.argv[1]).resolve())
    sys.stdout.reconfigure(encoding="utf-8")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as temp:
        folder = Path(temp)
        server = start(binary, folder)
        time.sleep(20)
        stop(server)
        size = furnish(folder)
        print(f"partida: {size / 1e6:.1f} MB de JSON", flush=True)
        server = start(binary, folder)
        time.sleep(5)
        assert server.poll() is None
        over = []
        try:
            for count in (0, 1, 8):
                times, stopping = [], threading.Event()
                threads = [
                    threading.Thread(target=player, args=(times, stopping)) for _ in range(count)
                ]
                for thread in threads:
                    thread.start()
                time.sleep(3)
                del times[count:]
                before, began = cpu_seconds(server.pid), time.time()
                time.sleep(30)
                used = (cpu_seconds(server.pid) - before) / (time.time() - began)
                stopping.set()
                for thread in threads:
                    thread.join(timeout=60)
                polls = sorted(t for kind, t in times if kind == "Poll")
                line = f"{count} conectados: CPU {used * 100:5.1f}% de um núcleo"
                if polls:
                    line += (
                        f", Poll mediano {polls[len(polls) // 2] * 1000:.0f} ms,"
                        f" pior {polls[-1] * 1000:.0f} ms, {len(polls)} respostas"
                    )
                print(line, flush=True)
                if used * 100 > LIMITS[count]:
                    over.append(f"{count} conectados: {used * 100:.1f}% > {LIMITS[count]}%")
            before = json.loads(body(folder))["rooms"]["LOCAL"]["land"]["tick"]
            time.sleep(4)
            server.send_signal(2)
            code = server.wait(timeout=5)
            after = json.loads(body(folder))["rooms"]["LOCAL"]["land"]["tick"]
            print(f"SIGINT: saiu com {code}, tick gravado {before} -> {after}")
            assert code == 0 and after > before, "o aviso de desligamento não gravou"
        finally:
            stop(server)
        if over:
            sys.exit("FALHOU: " + "; ".join(over))


if __name__ == "__main__":
    main()
