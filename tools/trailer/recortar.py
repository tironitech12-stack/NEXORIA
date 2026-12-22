"""Corta das capturas só os pacotes de cada recorte: o primeiro vira um estado completo, o resto segue em remendos."""
import json
from pathlib import Path


def apply(old, patch):
    if isinstance(patch, list):
        return patch[0]
    if not patch:
        return old
    if isinstance(old, list):
        out = old[:]
        for key, change in patch.items():
            i = int(key)
            out.extend([None] * (i + 1 - len(out)))
            out[i] = apply(out[i], change)
        return out
    out = dict(old or {})
    for key, change in patch.items():
        if isinstance(change, list) and not change:
            out.pop(key, None)
        else:
            out[key] = apply(out.get(key), change)
    return out


def moment(log, words):
    """Segundo em que a fala do jogador aparece na conversa e o ladrilho onde ele está."""
    state = {}
    for line in open(log, encoding="utf-8"):
        ms, text = line.split("\t", 1)
        raw = json.loads(text)
        old = len((state.get("me") or {}).get("chat", []))
        state = apply(state, raw["delta"]) if "delta" in raw else raw
        me = state.get("me")
        if me and old and len(me["chat"]) > old and words in me["chat"][0]:
            p = me["pos"]
            return int(ms) / 1000, (((p // 40960 + 2) % 5 - 2) * 64 + p % 64, p % 40960 // 64)
    raise SystemExit(f"fala não encontrada em {log}: {words}")


def cut(log, clips, folder, preroll=2.0):
    """clips: [(nome, início em s, duração em s de captura)]. Uma passada só pela captura."""
    jobs = [dict(name=n, a=s - preroll - .5, b=s + d + 1.5, zero=s, file=None) for n, s, d in clips]
    state = {}
    end = max(j["b"] for j in jobs)
    for line in open(log, encoding="utf-8"):
        if not line.endswith("\n"):
            break
        ms, text = line.split("\t", 1)
        t = int(ms) / 1000
        if t > end:
            break
        raw = json.loads(text)
        state = apply(state, raw["delta"]) if "delta" in raw else raw
        for j in jobs:
            if j["a"] <= t <= j["b"]:
                if j["file"] is None:
                    j["file"] = open(Path(folder) / f"{j['name']}.pacotes", "w", encoding="utf-8", newline="\n")
                    text = json.dumps({**state, "rev": raw["rev"]}, ensure_ascii=False) + "\n"
                j["file"].write(f"{round((t - j['zero']) * 1000)}\t{text}")
    for j in jobs:
        assert j["file"], f"{j['name']}: fora da captura"
        j["file"].close()
