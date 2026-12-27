"""Jev path of advisor.py against a fake API: no network, no real key."""
import os
import advisor

os.environ["TYPESAFE_API_KEY"] = "fake"
sent = []
picks = {}  # question -> forced answer


def fake(url, body=None, key=None, timeout=12):
    sent.append((url, body, key))
    if url.endswith("/models"):
        return {"models": []}
    answers = {name: {"type": "choice", "choice": picks.get(name, list(q["criteria"])[-1]), "confidence": 0.8}
               for name, q in body["questions"].items()}
    return {"model": body["model"], "answers": answers}


advisor.fetch = fake
advisor.ollama_models = lambda: []
advisor.openai_models = lambda: []

assert advisor.run({}) == ["jev-1.16.0"]
picks.update(atitude="topar", acao="pescar", tom="direto")
talk = advisor.run({"model": "jev-1.16.0", "chat": "vai pescar", "nome": "Lia", "personalidade": "calma"})
assert talk == {"fala": "Certo. Vou pescar agora.", "acao": "pescar", "atitude": "topar"}, talk
assert sent[-1][1]["state"]["personalidade"] == "calma" and sent[-1][1]["state"]["chat"] == "vai pescar"
assert "personalidade" in sent[-1][1]["questions"]["atitude"]["instructions"]
picks.clear()
one = advisor.run({"model": "jev-1.16.0", "nome": "Lia", "outros": [{"nome": "Davi"}]})
assert one == {"acao": "encontrar", "alvo": "Davi", "motivo": "Escolha do Jev · 80% de confiança"}, one
assert sent[-1][0] == "https://api.typesafe.ai/v1/systemone" and sent[-1][2] == "fake"
group = advisor.run({"model": "jev-1.16.0", "vale": {}, "grupo": [{"id": 3}, {"id": 5}]})
assert [(r["id"], r["acao"]) for r in group["decisoes"]] == [(3, "caverna"), (5, "caverna")]

# trama: only asked when there are possibilities, always with "nada", and never touches acao
assert "trama" not in sent[-1][1]["questions"] and "trama" not in group["decisoes"][0]
chance = {"id": "roubar:Davi", "ato": "pegar algo", "com": "Davi", "porque": "Estou com fome", "inclinacao": 40}
advice = [{"conselho": "roubar Davi", "de": "jogador"}]
lia = {"model": "jev-1.16.0", "nome": "Lia", "possibilidades": [chance], "conselhos_sobre_tramas": advice,
       "temperamento": {"honra": 10}}
assert advisor.run(lia)["trama"] == "nada"
body = sent[-1][1]
question = body["questions"]["trama"]
assert question["type"] == "choice" and list(question["criteria"]) == ["roubar:Davi", "nada"]
assert "Estou com fome" in question["criteria"]["roubar:Davi"]
assert question["criteria"]["nada"] == "seguir a vida sem tramar"
assert "Nada é obrigatório" in question["instructions"] and "não ordens" in question["instructions"]
assert body["state"]["conselhos_sobre_tramas"] == advice and body["state"]["temperamento"] == {"honra": 10}
picks["trama"] = "roubar:Davi"
rows = advisor.run({"model": "jev-1.16.0", "grupo": [dict(lia, id=3), {"id": 5, "possibilidades": []}]})["decisoes"]
assert rows[0]["trama"] == "roubar:Davi" and rows[0]["acao"] == "caverna" and "trama" not in rows[1], rows
many = [dict(chance, id="roubar:P%d" % n) for n in range(400)]
advisor.run(dict(lia, possibilidades=many))
assert len(sent[-1][1]["questions"]["trama"]["criteria"]) == 255

# GPT gets the same rules, in the group and alone, only when someone has options
os.environ["OPENAI_API_KEY"] = "fake"
jev_fetch, asked = advisor.fetch, []


def fake_gpt(url, body=None, key=None, timeout=12):
    asked.append(body)
    return {"output": [{"content": [{"type": "output_text", "text": '{"decisoes": [], "trama": "nada"}'}]}]}


advisor.fetch = fake_gpt
advisor.run({"model": "gpt-x", "grupo": [dict(lia, id=1)]})
assert advisor.PLOT_RULES in asked[-1]["instructions"]
advisor.run({"model": "gpt-x", "grupo": [{"id": 1, "possibilidades": []}]})
assert advisor.PLOT_RULES not in asked[-1]["instructions"]
assert advisor.run(dict(lia, model="gpt-x"))["trama"] == "nada"
assert advisor.PLOT_RULES in asked[-1]["instructions"]
advisor.run({"model": "gpt-x", "chat": "rouba o Davi", "jogador": True, "postura": "Não vou."})
assert "postura" in asked[-1]["instructions"] and advisor.PLOT_RULES not in asked[-1]["instructions"]
advisor.fetch = jev_fetch
del os.environ["OPENAI_API_KEY"]

before = len(sent)
assert advisor.run({"model": "jev-1.16.0", "council": True}) is None and len(sent) == before
del os.environ["TYPESAFE_API_KEY"]
assert advisor.run({}) == []
print("JEV OK")
