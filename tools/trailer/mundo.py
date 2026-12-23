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


def names_of_users(people):
    """Todo nome sob o qual o usuário já falou com alguém, inclusive o que ele disse ter na conversa."""
    found = [p["name"] for p in people if p.get("player")]
    for p in people:
        found += [p["life"].get("visitor_name"), p["life"].get("player_name")]
    return sorted({f.strip() for f in found if f and f.strip()}, key=len, reverse=True)


def private(entry, names):
    """Fala ou lembrança em que o usuário aparece: sai inteira, não basta trocar o nome."""
    text = json.dumps(entry, ensure_ascii=False)
    return "Você" in text or any(re.search(rf"\b{re.escape(n)}\b", text, re.I) for n in names)


def village(source):
    db = sqlite3.connect(source)  # sempre a cópia; assim um -wal copiado junto também vale
    save = json.loads(db.execute("SELECT body FROM saves WHERE id=1").fetchone()[0])
    db.close()
    land = save["rooms"]["LOCAL"]["land"]
    names = names_of_users(land["people"])
    land["people"] = [p for p in land["people"] if not p.get("player")]
    for p in land["people"]:
        p["hail"], p["hail_who"], p["chat"], p["model"], p["prompt"] = "", None, [], "", ""
        life = p["life"]
        life.update(archive=[], player_chat=[], visitor_name=None, player_name=None, last_line="", dialogue=None, ai_goal="", decisions=[])
        p["log"] = [x for x in p["log"] if not private(x, names)]
        life["milestones"] = [x for x in life["milestones"] if not private(x, names)]
    for name in names:
        land = scrub(land, name, "Sol")
    check(land, names)
    return scrub(land, "Migrante 10", "Ravi")


def check(land, names):
    """Para tudo se sobrar conversa, nome ou chave do usuário."""
    text = json.dumps(land, ensure_ascii=False)
    for name in names:
        assert not re.search(rf"\b{re.escape(name)}\b", text, re.I), "sobrou o nome do usuário"
    assert not re.search(r"\bsk-|Você  ·", text), "sobrou chave ou fala do usuário"
    for p in land["people"]:
        life = p["life"]
        assert not p["chat"] and not p["prompt"] and not p["model"] and not p["hail"]
        assert not any(life[k] for k in ("archive", "player_chat", "visitor_name", "player_name", "last_line", "dialogue", "ai_goal", "decisions")), p["name"]


def write(path, save):
    db = sqlite3.connect(path)
    db.execute("CREATE TABLE IF NOT EXISTS saves(id INTEGER PRIMARY KEY, body TEXT NOT NULL)")
    db.execute("PRAGMA user_version=1")
    db.execute("INSERT OR REPLACE INTO saves VALUES(1,?)", [json.dumps(save, ensure_ascii=False)])
    db.commit()
    db.close()


def build(source, watch, play, hunt):
    land = village(source)
    write(watch, {"rooms": {}, "demo": land})
    write(play, {"rooms": {"LOCAL": {"land": land, "accounts": {}}}})
    # O recorte de caça usa um morador que já tem arco, comandado como personagem do jogador.
    who = next(i for i, p in enumerate(land["people"]) if "Arco" in p["tools"])
    land["people"][who]["player"] = True
    write(hunt, {"rooms": {"LOCAL": {"land": land, "accounts": {KEY: who}}}})


if __name__ == "__main__":
    build(*sys.argv[1:5])
