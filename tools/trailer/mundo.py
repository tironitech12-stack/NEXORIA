"""Prepara os mundos do trailer a partir de uma CÓPIA do save (nunca do original).
A vila real vira o mundo de observação do servidor, sem o personagem do usuário e sem nenhuma conta."""
import json
import re
import sqlite3
import sys

KEY = "7a11e5c0de" * 6 + "0001"  # conta de mentira, a mesma de capturar.gd


def scrub(v, name, new):
    word = re.compile(rf"\b{re.escape(name)}\b", re.I)
    if isinstance(v, str):
        return word.sub(new, v)
    if isinstance(v, list):
        return [scrub(x, name, new) for x in v]
    if isinstance(v, dict):
        return {word.sub(new, k): scrub(x, name, new) for k, x in v.items()}
    return v


def village(source):
    db = sqlite3.connect(f"file:{source}?mode=ro", uri=True)
    save = json.loads(db.execute("SELECT body FROM saves WHERE id=1").fetchone()[0])
    db.close()
    land = save["rooms"]["LOCAL"]["land"]
    players = [p["name"] for p in land["people"] if p.get("player")]
    land["people"] = [p for p in land["people"] if not p.get("player")]
    for p in land["people"]:
        p["hail"], p["hail_who"], p["chat"], p["model"], p["prompt"] = "", None, [], "", ""
        if "player_chat" in p["life"]:
            p["life"]["player_chat"] = []
    for name in players:
        land = scrub(land, name, "Sol")
    return scrub(land, "Migrante 10", "Ravi")


def write(path, save):
    db = sqlite3.connect(path)
    db.execute("CREATE TABLE IF NOT EXISTS saves(id INTEGER PRIMARY KEY, body TEXT NOT NULL)")
    db.execute("PRAGMA user_version=1")
    db.execute("INSERT OR REPLACE INTO saves VALUES(1,?)", [json.dumps(save, ensure_ascii=False)])
    db.commit()
    db.close()


def build(source, watch, play, hunt):
    land = village(source)
    assert not re.search(r'"jp"|\bsk-', json.dumps(land))
    write(watch, {"rooms": {}, "demo": land})
    write(play, {"rooms": {"LOCAL": {"land": land, "accounts": {}}}})
    # O recorte de caça usa um morador que já tem arco, comandado como personagem do jogador.
    who = next(i for i, p in enumerate(land["people"]) if "Arco" in p["tools"])
    land["people"][who]["player"] = True
    write(hunt, {"rooms": {"LOCAL": {"land": land, "accounts": {KEY: who}}}})


if __name__ == "__main__":
    build(*sys.argv[1:5])
