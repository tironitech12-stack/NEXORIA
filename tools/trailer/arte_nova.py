"""Pinta o que o trailer novo precisa e o jogo não tem em tamanho de cena: sobrado, casa moderna, prédios, fábrica,
foguete, torre, cofre, túmulo, laboratório, moinho. Mesma paleta e mesmo contorno da arte do jogo.
Quando a evolução das casas do jogo estiver pronta, ponha `casa_<etapa>.png` na pasta de arte: ela tem preferência.
Uso: PYTHONPATH=<numpy> python arte_nova.py <pasta de saída> <ffmpeg>"""
import sys
from pathlib import Path

import numpy as np

import arte as A

INK = "2a1a22"


class Tela:
    def __init__(self, w, h):
        self.a = np.zeros((h, w, 4), np.float32)
        self.w, self.h = w, h

    def r(self, x, y, w, h, cor, sombra=None):
        """Retângulo; sombra = cor pontilhada na metade direita."""
        x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + w, self.w), min(y + h, self.h)
        if x1 <= x0 or y1 <= y0:
            return self
        self.a[y0:y1, x0:x1, :3] = A.rgb(cor)
        self.a[y0:y1, x0:x1, 3] = 1
        if sombra:
            Y, X = np.mgrid[y0:y1, x0:x1]
            q = (X - x) / max(w, 1) > .62 + .3 * (((X + Y) % 2) - .5)
            self.a[y0:y1, x0:x1, :3][q] = A.rgb(sombra)
        return self

    def c(self, x, y, w, h, cor, sombra=None, luz=None):
        """Caixa com contorno."""
        self.r(x, y, w, h, INK).r(x + 1, y + 1, w - 2, h - 2, cor, sombra)
        if luz:
            self.r(x + 1, y + 1, w - 2, 1, luz)
        return self

    def janela(self, x, y, w=9, h=9, vidro="79c7d6", moldura="4a2c22"):
        self.r(x, y, w, h, moldura).r(x + 1, y + 1, w - 2, h - 2, vidro)
        self.r(x + 1, y + 1, w - 2, 1, "c5edf0")
        self.r(x + w // 2, y + 1, 1, h - 2, moldura)
        self.r(x + 1, y + h // 2, w - 2, 1, moldura)
        return self

    def poli(self, pts, cor, listra=None):
        Y, X = np.mgrid[:self.h, :self.w]
        dentro = np.zeros((self.h, self.w), bool)
        for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
            if y0 != y1:
                dentro ^= ((Y + .5 > y0) != (Y + .5 > y1)) & (X + .5 < (x1 - x0) * (Y + .5 - y0) / (y1 - y0) + x0)
        self.a[dentro, :3] = A.rgb(cor)
        self.a[dentro, 3] = 1
        if listra:
            self.a[dentro & (Y % 4 == 0), :3] = A.rgb(listra)
        return self

    def contorno(self):
        s = self.a[..., 3] > .5
        v = np.zeros_like(s)
        v[1:] |= s[:-1]
        v[:-1] |= s[1:]
        v[:, 1:] |= s[:, :-1]
        v[:, :-1] |= s[:, 1:]
        b = v & ~s
        self.a[b, :3] = A.rgb(INK)
        self.a[b, 3] = 1
        return self

    def salva(self, nome):
        A.write(nome, self.a)


def sobrado():
    """O térreo e o telhado são os da casa de madeira do jogo, com um andar caiado entre eles."""
    casa = A.read("house")
    t = Tela(72, 82)
    t.a[22:] = casa
    t.a[22:22 + 30] = 0
    t.c(10, 27, 52, 27, "e8d3a8", "cdb083", "f7e8c6")
    for x in (10, 34, 60):
        t.r(x, 27, 2, 27, "6b3f28")
    t.r(10, 39, 52, 1, "6b3f28")
    t.janela(17, 30, 11, 11).janela(44, 30, 11, 11)
    t.r(8, 50, 56, 4, INK).r(9, 51, 54, 2, "9a6238")          # sacada
    for x in range(10, 63, 4):
        t.r(x, 45, 1, 6, "9a6238")
    t.r(9, 44, 54, 1, "c98a4c")
    topo = casa[:32].copy()
    m = topo[..., 3] > .5
    t.a[0:32][m] = topo[m]
    t.salva("casa_sobrado")


def moderna():
    t = Tela(84, 66)
    t.c(6, 26, 74, 36, "e9e6dd", "cfccc6", "ffffff")           # térreo
    t.c(24, 6, 48, 24, "f6f3ea", "dcd8d0", "ffffff")           # andar de cima
    t.c(20, 3, 56, 5, "5b6470", "474f5a", "8a94a0")
    t.c(2, 24, 80, 5, "5b6470", "474f5a", "8a94a0")
    t.r(28, 12, 24, 14, INK).r(29, 13, 22, 12, "78c6dc").r(29, 13, 22, 2, "c9f0f4").r(40, 13, 1, 12, INK)
    t.r(56, 12, 12, 14, "a8653b").r(56, 15, 12, 1, "8a4e2e").r(56, 19, 12, 1, "8a4e2e").r(56, 23, 12, 1, "8a4e2e")
    t.r(10, 34, 28, 20, INK).r(11, 35, 26, 18, "78c6dc").r(11, 35, 26, 2, "c9f0f4").r(24, 35, 1, 18, INK)
    t.r(43, 34, 13, 28, INK).r(44, 35, 11, 26, "a8653b", "8a4e2e").r(53, 48, 1, 3, "f6d36b")
    t.r(61, 34, 15, 12, INK).r(62, 35, 13, 10, "78c6dc").r(62, 35, 13, 1, "c9f0f4")
    t.r(0, 62, 84, 4, INK).r(1, 63, 82, 2, "8f9298")
    for x, c in ((8, "4f9a52"), (15, "68b257"), (22, "4f9a52"), (62, "68b257"), (69, "4f9a52")):
        t.r(x, 57, 7, 5, c).r(x + 2, 55, 3, 2, c)
    t.salva("casa_moderna")


def predio(nome, w, andares, parede, sombra, faixa, colunas):
    h = andares * 13 + 24
    t = Tela(w, h)
    t.c(2, 8, w - 4, h - 11, parede, sombra, faixa)
    t.c(0, 5, w, 5, faixa, sombra)
    t.c(w // 2 - 6, 0, 12, 6, "7d8791", "616a74")
    passo = (w - 10) // colunas
    x0 = (w - passo * colunas) // 2
    for a in range(andares):
        y = 13 + a * 13
        t.r(3, y + 10, w - 6, 1, sombra)
        for k in range(colunas):
            x = x0 + k * passo + (passo - 8) // 2
            t.r(x, y, 8, 9, INK).r(x + 1, y + 1, 6, 7, "78c6dc").r(x + 1, y + 1, 6, 2, "c9f0f4")
    y = h - 14
    t.r(3, y, w - 6, 11, sombra)
    t.r(w // 2 - 7, y, 14, 11, INK).r(w // 2 - 6, y + 1, 5, 10, "78c6dc").r(w // 2 + 1, y + 1, 5, 10, "78c6dc")
    t.r(w // 2 - 10, y - 2, 20, 3, INK).r(w // 2 - 9, y - 1, 18, 1, "d8543f")
    t.r(0, h - 3, w, 3, INK).r(1, h - 2, w - 2, 1, "8f9298")
    t.salva(nome)
    return [[x0 + k * passo + (passo - 8) // 2 + 1, 14 + a * 13] for a in range(andares) for k in range(colunas)]


def fabrica():
    t = Tela(112, 78)
    for x in (74, 90):                                          # chaminés
        t.c(x, 4, 11, 44, "a5503c", "843c31").c(x - 1, 2, 13, 5, "c7694c", "843c31")
        t.r(x + 1, 14, 9, 2, "f0e2c4")
    for k in range(3):                                          # telhado em serra, vidro voltado à esquerda
        x = 4 + k * 22
        t.poli([(x, 38), (x, 22), (x + 22, 38)], "6d7681", "5a626d")
        t.r(x, 22, 3, 16, INK).r(x + 1, 24, 1, 14, "c9f0f4")
    t.c(2, 37, 108, 38, "b65b43", "96463a", "d67a58")
    for y in range(42, 74, 5):
        for x in range(4 + (y // 5 % 2) * 5, 106, 10):
            t.r(x, y, 4, 1, "96463a")
    for x in (8, 26, 78, 94):
        t.r(x, 45, 13, 12, INK).r(x + 1, 46, 11, 10, "ffd98a").r(x + 6, 46, 1, 10, INK).r(x + 1, 51, 11, 1, INK)
    t.r(45, 46, 26, 29, INK).r(46, 47, 24, 28, "5b6470")
    for y in range(49, 74, 4):
        t.r(46, y, 24, 1, "474f5a")
    t.r(0, 75, 112, 3, INK).r(1, 76, 110, 1, "8f9298")
    t.salva("fabrica")


def foguete():
    t = Tela(36, 92)
    t.poli([(18, 1), (25, 13), (28, 26), (28, 74), (8, 74), (8, 26), (11, 13)], "f2eee2")
    t.poli([(18, 1), (25, 13), (26, 20), (10, 20), (11, 13)], "d8543f")
    t.poli([(21, 20), (28, 26), (28, 74), (22, 74)], "cfcabf")
    t.r(8, 31, 20, 2, "d8543f").r(8, 62, 20, 4, "3c5a78")
    t.r(13, 37, 10, 10, INK).r(14, 38, 8, 8, "78c6dc").r(15, 38, 5, 2, "dff7f7")
    t.poli([(8, 54), (0, 72), (0, 82), (8, 74)], "d8543f").poli([(28, 54), (36, 72), (36, 82), (28, 74)], "a83c33")
    t.r(12, 74, 12, 5, "5b6470").r(10, 79, 16, 4, "3b424c")
    t.contorno().salva("foguete")


def torre():
    t = Tela(26, 104)
    for y in range(4, 100, 12):
        for k in range(12):
            t.r(5 + k, y + k, 2, 1, "8e4a3a").r(17 - k, y + k, 2, 1, "8e4a3a")
        t.r(4, y, 16, 2, "b65b43")
    t.r(3, 2, 3, 100, "d67a58").r(18, 2, 3, 100, "96463a").r(3, 0, 18, 3, "d67a58")
    t.contorno().salva("torre")
    t = Tela(96, 12)
    t.c(0, 0, 96, 12, "8f9298", "747981", "b9bdc2")
    for x in range(4, 92, 11):
        t.r(x, 5, 6, 3, "f0c04c").r(x + 6, 5, 5, 3, "3b424c")
    t.salva("plataforma")


def objetos():
    t = Tela(20, 20)                                            # moeda grande
    Y, X = np.mgrid[:20, :20]
    d = np.hypot(X - 9.5, Y - 9.5)
    for raio, cor in ((9.6, INK), (8.6, "c8832e"), (7.6, "ffce5c"), (5.6, "e0a03c"), (4.8, "ffdc7e")):
        t.a[d < raio, :3] = A.rgb(cor)
        t.a[d < raio, 3] = 1
    t.r(9, 6, 2, 8, "b87327").r(7, 8, 6, 1, "b87327").r(7, 11, 6, 1, "b87327").r(5, 4, 3, 1, "fffbe0")
    t.salva("moeda")
    t = Tela(56, 34)                                            # cofre aberto: tampa atrás, frente separada
    t.c(2, 0, 52, 18, "5a3524", "472818", "7a4a30").r(5, 4, 46, 11, "2a1a22")
    for x in (10, 42):
        t.r(x, 0, 4, 18, "c99a3c")
    t.salva("cofre_tampa")
    t = Tela(60, 26)
    t.c(0, 0, 60, 26, "7a4a30", "5f3824", "a56a42")
    for y in (8, 16):
        t.r(1, y, 58, 1, "5a3524")
    for x in (8, 47):
        t.r(x, 0, 5, 26, "c99a3c").r(x, 0, 1, 26, "f0cf72")
    t.c(25, 3, 10, 11, "c99a3c", "9c7328", "f0cf72").r(29, 7, 2, 4, INK)
    t.salva("cofre_frente")
    t = Tela(74, 30)                                            # mesa do chefe
    t.c(0, 0, 74, 7, "8a4e2e", "6b3a22", "b5713f").c(4, 7, 66, 23, "6b3a22", "532b1a")
    t.r(8, 11, 26, 15, "532b1a").r(40, 11, 26, 15, "472416")
    t.salva("mesa")
    t = Tela(26, 26)                                            # lápide simples de pedra, sem nome legível
    t.c(5, 0, 16, 24, "9aa0a4", "7b8186", "c4c9cb").r(5, 0, 2, 2, "000000").r(19, 0, 2, 2, "000000")
    t.a[0:2, 5:7] = 0
    t.a[0:2, 19:21] = 0
    t.r(9, 7, 8, 1, "6a7075").r(9, 10, 8, 1, "6a7075").r(10, 13, 6, 1, "6a7075")
    t.r(0, 21, 26, 5, "4a3527").r(2, 20, 22, 2, "5f4532").r(4, 19, 4, 2, "4f7a44").r(18, 19, 5, 2, "4f7a44")
    t.salva("lapide")
    t = Tela(9, 14)                                             # flor
    t.r(4, 6, 1, 8, "3f7a40").r(5, 9, 2, 1, "3f7a40").r(2, 11, 2, 1, "3f7a40")
    t.r(3, 1, 3, 2, "ffb03c").r(1, 3, 2, 3, "ffb03c").r(6, 3, 2, 3, "ffb03c").r(3, 5, 3, 2, "f08c2c").r(3, 3, 3, 2, "fff0b0")
    t.salva("flor")
    t = Tela(30, 44)                                            # torre do moinho; as pás giram na cena
    t.poli([(9, 12), (21, 12), (27, 44), (3, 44)], "e6d3ae", "d0ba90")
    t.poli([(16, 12), (21, 12), (27, 44), (19, 44)], "c4ab80")
    t.poli([(6, 13), (15, 2), (24, 13)], "a5503c", "843c31")
    t.r(12, 32, 7, 12, "5a3524").r(13, 20, 5, 5, "3a2a3a")
    t.contorno().salva("moinho_torre")
    t = Tela(10, 46)                                            # poste: apagado; a luz é da cena
    t.r(4, 10, 2, 34, "3b424c").r(2, 43, 6, 3, "2f353d").r(1, 0, 8, 2, "3b424c").r(2, 2, 6, 7, "cfd8d8").r(1, 9, 8, 1, "3b424c")
    t.contorno().salva("poste")
    t = Tela(70, 48)                                            # banca do mercado, sem os produtos
    t.r(4, 10, 3, 38, "6b3f28").r(63, 10, 3, 38, "6b3f28")
    for k in range(10):
        t.r(k * 7, 2, 7, 11, "d8543f" if k % 2 else "fff1d0").r(k * 7 + 1, 13, 5, 2, "a83c33" if k % 2 else "e0cda4")
    t.r(0, 0, 70, 2, "8a4e2e")
    t.c(1, 30, 68, 6, "b5713f", "8a4e2e", "d9995c").c(4, 36, 62, 12, "8a4e2e", "6b3a22")
    t.contorno().salva("banca")
    t = Tela(66, 52)                                            # computador de mesa, tela vazia
    t.c(0, 0, 66, 42, "aab2b8", "8b949b", "d5dadd").r(5, 4, 56, 32, INK).r(6, 5, 54, 30, "10202c")
    t.r(27, 42, 12, 5, "8b949b").c(16, 46, 34, 6, "aab2b8", "8b949b", "d5dadd").r(56, 38, 3, 2, "68d26a")
    t.salva("computador")


if __name__ == "__main__":
    A.OUT, A.FFMPEG = Path(sys.argv[1]), sys.argv[2]
    sobrado()
    moderna()
    import json
    V = {"casa_predio": predio("casa_predio", 58, 6, "d9b48a", "b98f68", "f0d6ae", 4),
         "predio_b": predio("predio_b", 46, 8, "8fa3b4", "718496", "b9c9d4", 3),
         "predio_c": predio("predio_c", 52, 5, "c47a5c", "a05c46", "e0a080", 3)}
    (A.OUT / "janelas.json").write_text(json.dumps(V))
    fabrica()
    foguete()
    torre()
    objetos()
