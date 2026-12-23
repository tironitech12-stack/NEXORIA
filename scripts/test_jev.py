"""Jev path of advisor.py against a fake API: no network, no real key."""
import os
import advisor

os.environ["TYPESAFE_API_KEY"] = "fake"
sent = []


def fake(url, body=None, key=None, timeout=12):
    sent.append((url, body, key))
    if url.endswith("/models"):
        return {"models": []}
    answers = {name: {"type": "choice", "choice": list(q["criteria"])[-1], "confidence": 0.8}
               for name, q in body["questions"].items()}
    return {"model": body["model"], "answers": answers}


advisor.fetch = fake
advisor.ollama_models = lambda: []
advisor.openai_models = lambda: []

assert advisor.run({}) == ["jev-1.16.0"]
one = advisor.run({"model": "jev-1.16.0", "nome": "Lia", "outros": [{"nome": "Davi"}]})
assert one == {"acao": "encontrar", "alvo": "Davi", "motivo": "Escolha do Jev · 80% de confiança"}, one
assert sent[-1][0] == "https://api.typesafe.ai/v1/systemone" and sent[-1][2] == "fake"
group = advisor.run({"model": "jev-1.16.0", "vale": {}, "grupo": [{"id": 3}, {"id": 5}]})
assert [(r["id"], r["acao"]) for r in group["decisoes"]] == [(3, "caverna"), (5, "caverna")]
before = len(sent)
assert advisor.run({"model": "jev-1.16.0", "chat": "oi"}) is None and len(sent) == before
del os.environ["TYPESAFE_API_KEY"]
assert advisor.run({}) == []
print("JEV OK")
