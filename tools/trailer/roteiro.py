"""Roteiro do trailer: a tabela de planos que todos os outros scripts leem. Os tempos nascem dos compassos da música."""
FPS = 60
# trecho: (faixa, BPM, primeiro compasso usado, quantos compassos). Trocar a trilha é trocar esta tabela.
TRILHA = [("misterio", 56, 0, 3 * 4 / 4), ("trilha", 122, 8, 8), ("boss_lobo", 152, 0, 8), ("menu", 116, 32, 16)]
TRILHA[0] = ("misterio", 56, 0, 2.4)  # 2,4 compassos lentos: três planos de 3,43 s
CAUDA = 3.2  # depois do último compasso, só o título e o vento


def marcas():
    """Início (s) de cada trecho musical e duração do compasso."""
    out, t = {}, 0.0
    for nome, bpm, _, n in TRILHA:
        bar = 240 / bpm
        out[nome] = (t, bar)
        t += n * bar
    out["fim"] = (t, 0)
    return out


M = marcas()


def em(nome, compasso):
    t, bar = M[nome]
    return t + compasso * bar


def T(texto, y, cell, de, ate, **k):
    return {"text": texto, "y": y, "cell": cell, "from": de, "to": ate, **k}


# (nome, tipo, início em s, texto). O fim de um plano é o começo do próximo.
# tipo "cena" = animação 2D original (cenas.gd) · "jogo" = gameplay real (jogo.gd)
A, B, C, D = "misterio", "trilha", "boss_lobo", "menu"
PLANOS = [
    ("noite", "cena", 0.0),
    ("caverna", "cena", em(A, .8)),
    ("penhasco", "cena", em(A, 1.6)),
    ("amanhecer", "cena", em(B, 0)),
    ("j_alto", "jogo", em(B, 2)),
    ("j_pesca", "jogo", em(B, 4)),
    ("j_corte", "jogo", em(B, 5)),
    ("j_memoria", "jogo", em(B, 6)),
    ("lobo", "cena", em(C, 0)),
    ("j_fuga", "jogo", em(C, 2)),
    ("j_chuva", "jogo", em(C, 3)),
    ("confronto", "cena", em(C, 4)),
    ("j_caca", "jogo", em(C, 6)),
    ("j_caverna", "jogo", em(C, 7)),
    ("fogueira", "cena", em(D, 0)),
    ("j_sussurro", "jogo", em(D, 2)),
    ("j_decide", "jogo", em(D, 4)),
    ("vila", "cena", em(D, 5)),
    ("j_fogo", "jogo", em(D, 7)),
    ("j_abrigo", "jogo", em(D, 7.5)),
    ("j_arco", "jogo", em(D, 8)),
    ("j_mina", "jogo", em(D, 8.5)),
    ("j_lamina", "jogo", em(D, 9)),
    ("j_planta", "jogo", em(D, 9.25)),
    ("j_tora", "jogo", em(D, 9.5)),
    ("j_lobo", "jogo", em(D, 9.75)),
    ("j_vale", "jogo", em(D, 10)),
    ("corrida", "cena", em(D, 11)),
    ("titulo", "cena", em(D, 12)),
]
TOTAL = round((M["fim"][0] + CAUDA) * FPS)


def planos():
    ini = [round(p[2] * FPS) for p in PLANOS] + [TOTAL]
    return [dict(nome=p[0], tipo=p[1], de=ini[i], quadros=ini[i + 1] - ini[i]) for i, p in enumerate(PLANOS)]


# Recortes: captura, segundo da captura (ou (fala, folga): folga segundos antes dessa fala do jogador),
# eu=True: câmera relativa ao personagem do jogador; câmera [t, x, y, zoom] em ladrilhos (zoom = pixels do vídeo por pixel de arte).
JOGO = {
    "j_alto": dict(log="vila", s=60, camera=[[0, 31, 27, .9], [3.9, 24, 54.5, 2.3]], curva="suave"),
    "j_pesca": dict(log="vila", s=941.5, camera=[[0, 29.4, 22.2, 4.4], [2, 30.4, 22.2, 5.2]], curva="linear",
                    textos=[T("Eles sentem.", 830, 11, .12, 3.9)]),
    "j_corte": dict(log="cacador", modo="jogador", s=96.75, camera=[[0, -60.4, 12.9, 4.6], [2, -60.7, 12.7, 5.2]], curva="linear",
                    textos=[T("Eles sentem.", 830, 11, -2, 1.85)]),
    "j_memoria": dict(log="vila", s=44.0, pessoa=3, hud="painel", aba="Memórias", largura=960,
                      camera=[[0, 31, 57.6, 3.6], [4, 31.3, 57.4, 4.2]], curva="linear", textos=[T("Eles lembram.", 830, 11, .25, 3.8, x=690.0)]),
    "j_fuga": dict(log="vila", s=287.3, camera=[[0, 22, 23.6, 3.8], [1.6, 21.6, 23, 4.3]], curva="linear"),
    "j_chuva": dict(log="vila", s=244.5, camera=[[0, 26.5, 20, 2.4], [1.6, 28, 20, 2.7]], curva="linear", largura=1600,
                    textos=[T("Eles têm medo.", 830, 11, .05, 1.5)]),
    "j_caca": dict(log="cacador", modo="jogador", s=9.15, camera=[[0, 2.6, 30.6, 4.4], [1.6, 3.2, 30.5, 5]], curva="linear", largura=1600),
    "j_caverna": dict(log="vila", s=718.4, pessoa=14, dentro=True, camera=[[0, 0, 0, 5.4], [1.6, 0, 0, 6.4]], curva="linear"),
    "j_sussurro": dict(log="jogador", modo="jogador", s=("Siga-me", 1.9), hud="painel", aba="Conversa", largura=960,
                       eu=True, camera=[[0, 3.2, -.5, 4.2], [4.2, 3.4, -.6, 4.8]], curva="linear",
                       digita=[[.15, 1.6, "Siga-me"]], textos=[T("E você…", 760, 11, .15, 3.95, x=690.0), T("só sussurra.", 880, 11, 1.1, 3.95, x=690.0, band=False)]),
    "j_decide": dict(log="vila", s=893.3, pessoa=3, hud="balao", largura=1280, camera=[[0, 16.6, 56.6, 4.2], [2.1, 16.4, 56.6, 4.7]], curva="linear",
                     textos=[T("Eles decidem.", 850, 11, .08, 1.95)]),
    "j_fogo": dict(log="vila", s=1017.2, camera=[[0, 24.6, 55.6, 5], [1.1, 24.6, 55.5, 5.8]], curva="linear"),
    "j_abrigo": dict(log="origens", s=32.4, camera=[[0, 18.5, 29.6, 4.6], [1.1, 18.5, 29.6, 5.2]], curva="linear"),
    "j_arco": dict(log="cacador", modo="jogador", s=5.6, camera=[[0, 2.6, 32.6, 5], [1.1, 2.9, 32.5, 5.6]], curva="linear", largura=1600),
    "j_mina": dict(log="vila", s=1072.9, pessoa=3, dentro=True, camera=[[0, 0, 0, 5], [1.1, 0, 0, 5.6]], curva="linear"),
    "j_lamina": dict(log="vila", s=105.5, camera=[[0, -12.2, 41.6, 5.4], [.6, -12.3, 41.6, 5.8]], curva="linear"),
    "j_planta": dict(log="vila", s=1148.4, camera=[[0, 27.6, 50.4, 5.4], [.6, 27.5, 50.4, 5.8]], curva="linear"),
    "j_tora": dict(log="vila", s=1238.3, camera=[[0, 26.8, 36.4, 5.4], [.6, 26.7, 36.4, 5.8]], curva="linear"),
    "j_lobo": dict(log="vila", s=1220.7, camera=[[0, 22, 23.6, 4], [.6, 21.8, 23.5, 4.6]], curva="linear", largura=1600),
    "j_vale": dict(log="vila", s=1302.5, camera=[[0, 25, 46, 3.6], [2.1, 29, 32, .95]], curva="acelera"),
}

if __name__ == "__main__":
    for p in planos():
        print(f"{p['de'] / FPS:6.2f} – {(p['de'] + p['quadros']) / FPS:6.2f}  {p['quadros'] / FPS:5.2f} s  {p['tipo']:4}  {p['nome']}")
    print("total", TOTAL / FPS)
