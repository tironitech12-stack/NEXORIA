"""Pixel arts for every valley invention, each with its own size and details."""
from pathlib import Path
import json
import unicodedata
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "apps/client-godot/art"
GD = ROOT / "apps/client-godot/inventions.gd"

INK = "#301c1b"
DARK = "#633526"
WOOD = "#a85e31"
LIGHT = "#e19750"
GOLD = "#ffda83"
CREAM = "#fff1bf"
BLUE = "#55c3cd"
GREEN = "#87b541"
STONE = "#8a9094"
IRON = "#6d757c"
STEEL = "#c5ccd0"
BRICK = "#b5523a"
CLAY = "#c47848"
RED = "#c84432"
WHITE = "#f4efe4"
NIGHT = "#1b2438"
GLASS = "#9ad7e6"

# name, kind, width, height, detail
BOOK = [
    ("Tábua", "bem", 16, 16, "1 tora vira 3 tábuas e 1 lasca"),
    ("Metal", "bem", 16, 16, "2 minérios e 1 carvão na fornalha"),
    ("Celeiro", "obra", 64, 52, "6 tábuas e 2 fibras · guarda semente e trigo"),
    ("Semente", "bem", 16, 16, "1 fruta no celeiro rende 3 sementes"),
    ("Trigo", "bem", 16, 16, "semente e água no celeiro · 6 por safra"),
    ("Moinho", "obra", 56, 72, "2 pedras e 4 tábuas · mói trigo em farinha"),
    ("Farinha", "bem", 16, 16, "2 trigos no moinho rendem 4 farinhas"),
    ("Forno", "obra", 48, 44, "3 argilas e 1 lenha · assa o pão"),
    ("Pão", "bem", 16, 16, "2 farinhas, água e lenha no forno"),
    ("Curral", "obra", 64, 40, "6 tábuas e 2 fibras · abriga o rebanho"),
    ("Rebanho", "bem", 24, 20, "2 animais e 2 trigos no curral"),
    ("Carvão", "bem", 16, 16, "1 tora no forno rende 3 carvões"),
    ("Ferro", "bem", 16, 16, "2 minérios e 1 carvão na fornalha"),
    ("Enxada", "bem", 16, 16, "1 ferro e 1 tábua na fornalha"),
    ("Tijolo", "bem", 16, 16, "2 argilas e 1 carvão no forno"),
    ("Mercado", "obra", 72, 56, "4 tijolos e 4 tábuas · troca e tesouro"),
    ("Carroça", "bem", 28, 20, "1 ferro e 3 tábuas no mercado"),
    ("Conselho", "obra", 72, 60, "4 tijolos e 2 pães no mercado"),
    ("Ponte", "obra", 72, 36, "6 tábuas e 1 ferro · atravessa o rio"),
    ("Biblioteca", "obra", 72, 60, "6 tijolos e 3 tábuas no conselho"),
    ("Aço", "bem", 16, 16, "2 ferros e 1 carvão na fornalha"),
    ("Engrenagem", "bem", 16, 16, "1 aço na fornalha rende 3 peças"),
    ("Caldeira", "obra", 56, 52, "2 aços e 1 engrenagem · ferve vapor"),
    ("Vapor", "bem", 16, 16, "água e carvão na caldeira"),
    ("Motor", "obra", 56, 48, "vapor, 2 engrenagens e 1 aço"),
    ("Fio", "bem", 16, 16, "1 cobre na fornalha rende 6 fios"),
    ("Gerador", "obra", 56, 52, "2 fios e 2 aços no motor"),
    ("Energia", "bem", 16, 16, "1 vapor no gerador rende 16 de energia"),
    ("Fábrica", "obra", 80, 64, "2 aços, 2 energias e 5 tijolos"),
    ("Ferrovia", "obra", 80, 40, "3 aços, 2 energias e 2 engrenagens"),
    ("Vidro", "bem", 16, 16, "2 areias e 1 carvão no forno"),
    ("Laboratório", "obra", 72, 60, "2 vidros, 2 energias e 4 tijolos"),
    ("Silício", "bem", 16, 16, "1 quartzo, 1 carvão e 3 energias"),
    ("Circuito", "bem", 16, 16, "2 silícios, 2 fios e 2 energias"),
    ("Computador", "obra", 48, 40, "2 circuitos e 1 vidro no laboratório"),
    ("Bateria", "bem", 16, 16, "1 metal, 1 fio e 2 energias"),
    ("Sensor", "bem", 16, 16, "1 circuito e 1 vidro no laboratório"),
    ("Irrigação", "obra", 64, 40, "1 sensor, 1 bateria e 1 fio"),
    ("Medicamento", "bem", 16, 16, "2 ervas, 1 energia e 1 água"),
    ("Hospital", "obra", 80, 64, "1 medicamento, 6 tijolos e 2 energias"),
    ("Alumínio", "bem", 16, 16, "2 bauxitas, 1 carvão e 3 energias"),
    ("Liga", "bem", 16, 16, "3 alumínios, 1 cobre e 2 energias"),
    ("Propelente", "bem", 16, 16, "virou hidrogênio e oxigênio líquidos"),
    ("Navegação", "bem", 20, 20, "2 circuitos, 1 sensor e 1 bateria"),
    ("Plataforma", "obra", 80, 56, "8 concretos e 4 aços · base de lançamento"),
    ("Foguete", "obra", 40, 80, "liga, motor, tanques, navegação, hidrogênio e oxigênio"),
    ("Módulo", "obra", 48, 40, "ligas, baterias, painéis solares, oxigênio, sementes e água"),
    ("Em órbita", "obra", 56, 48, "foguete, módulo e 4 pães"),
    ("Base lunar", "obra", 72, 56, "em órbita, combustível de pouso e energia · colônia na Lua"),
]


# Itens novos usam uma arte parecida até ganharem a sua. name, art of, detail
BORROWED = [
    ("Cimento", "Farinha", "2 calcários, 1 argila e 1 carvão no forno"),
    ("Concreto", "Tijolo", "cimento, 2 areias, pedra e água"),
    ("Papel", "Tábua", "2 fibras e 1 água no moinho"),
    ("Tecido", "Fio", "3 fibras"),
    ("Borracha", "Carvão", "2 látex e 1 enxofre no forno"),
    ("Lente", "Vidro", "1 vidro polido com 1 areia"),
    ("Combustível", "Propelente", "2 petróleos e 1 energia no laboratório"),
    ("Motor elétrico", "Engrenagem", "3 fios, 1 aço e 1 borracha"),
    ("Motor a combustão", "Engrenagem", "2 aços, 2 engrenagens e 1 fio"),
    ("Rádio", "Circuito", "1 circuito, 2 fios e 1 bateria"),
    ("Painel solar", "Silício", "2 silícios, 1 vidro e 1 fio"),
    ("Hidrogênio líquido", "Propelente", "4 águas e 5 energias · sobra oxigênio"),
    ("Oxigênio líquido", "Propelente", "3 energias, separado do ar"),
    ("Tanque criogênico", "Liga", "2 ligas e 1 tecido isolante"),
    ("Motor de foguete", "Engrenagem", "aços, liga, cobre, engrenagem e sensor"),
]


def slug(name):
    n = unicodedata.normalize("NFD", name.lower()).encode("ascii", "ignore").decode()
    return n.replace(" ", "_")


def canvas(w, h):
    im = Image.new("RGBA", (w, h))
    return im, ImageDraw.Draw(im)


def box(d, x, y, w, h, c, edge=None):
    d.rectangle((x, y, x + w - 1, y + h - 1), fill=c, outline=edge)


def paint(name, d, w, h):
    n = slug(name)
    if n == "tabua":
        box(d, 1, 4, 14, 4, LIGHT, INK)
        box(d, 1, 9, 14, 4, WOOD, INK)
        d.line((2, 5, 13, 5), fill=GOLD)
    elif n == "metal":
        d.polygon([(3, 12), (5, 5), (12, 4), (14, 10), (11, 14), (4, 13)], fill=IRON, outline=INK)
        box(d, 6, 6, 4, 2, STEEL)
    elif n == "celeiro":
        box(d, 8, 22, 48, 28, WOOD, INK)
        d.polygon([(4, 24), (32, 4), (60, 24)], fill=BRICK, outline=INK)
        box(d, 26, 30, 12, 20, DARK, INK)
        box(d, 12, 28, 8, 8, CREAM, INK)
        box(d, 44, 28, 8, 8, CREAM, INK)
        box(d, 10, 46, 44, 4, GOLD)
        for x in (14, 22, 40, 48):
            box(d, x, 18, 3, 6, LIGHT)
    elif n == "semente":
        d.ellipse((4, 6, 12, 13), fill=WOOD, outline=INK)
        box(d, 7, 3, 2, 4, GREEN)
    elif n == "trigo":
        for x in (4, 8, 12):
            d.line((x, 14, x, 4), fill=GOLD, width=1)
            box(d, x - 1, 3, 3, 3, LIGHT)
    elif n == "moinho":
        box(d, 18, 28, 20, 42, STONE, INK)
        box(d, 22, 48, 12, 22, DARK, INK)
        box(d, 24, 34, 8, 8, CREAM, INK)
        d.polygon([(16, 30), (28, 16), (40, 30)], fill=BRICK, outline=INK)
        cx, cy = 28, 28
        for dx, dy in ((0, -18), (18, 0), (0, 18), (-18, 0)):
            d.polygon([(cx, cy), (cx + dx - dy // 3, cy + dy + dx // 3), (cx + dx + dy // 3, cy + dy - dx // 3)], fill=CREAM, outline=INK)
        box(d, 26, 26, 5, 5, GOLD, INK)
    elif n == "farinha":
        d.polygon([(3, 13), (5, 5), (11, 5), (13, 13)], fill=CREAM, outline=INK)
        box(d, 6, 3, 4, 3, WOOD)
    elif n == "forno":
        box(d, 6, 16, 36, 26, BRICK, INK)
        d.polygon([(4, 18), (24, 4), (44, 18)], fill=CLAY, outline=INK)
        box(d, 16, 24, 16, 14, INK)
        box(d, 18, 28, 12, 8, "#e08932")
        box(d, 34, 6, 6, 12, STONE, INK)
        box(d, 35, 4, 4, 3, "#d0d0d0")
    elif n == "pao":
        d.ellipse((2, 5, 14, 13), fill=LIGHT, outline=INK)
        d.arc((4, 6, 12, 11), 200, 340, fill=GOLD)
    elif n == "curral":
        for x in range(4, 60, 10):
            box(d, x, 10, 3, 26, WOOD, INK)
        box(d, 4, 14, 56, 3, LIGHT, INK)
        box(d, 4, 26, 56, 3, LIGHT, INK)
        d.ellipse((18, 22, 30, 34), fill=CREAM, outline=INK)
        d.ellipse((34, 20, 48, 34), fill="#e8d2a0", outline=INK)
        box(d, 22, 18, 3, 4, CREAM)
        box(d, 40, 16, 3, 4, CREAM)
    elif n == "rebanho":
        d.ellipse((2, 8, 12, 17), fill=CREAM, outline=INK)
        d.ellipse((11, 6, 22, 17), fill="#e8d2a0", outline=INK)
        box(d, 4, 5, 2, 3, CREAM)
        box(d, 16, 3, 2, 3, CREAM)
    elif n == "carvao":
        d.polygon([(3, 11), (6, 4), (12, 5), (14, 12), (8, 14)], fill="#2a2420", outline=INK)
        box(d, 7, 7, 3, 2, "#4a4038")
    elif n == "ferro":
        box(d, 2, 6, 12, 6, IRON, INK)
        box(d, 3, 7, 10, 2, STEEL)
    elif n == "enxada":
        box(d, 7, 2, 2, 12, WOOD)
        box(d, 3, 11, 10, 3, IRON, INK)
    elif n == "tijolo":
        box(d, 2, 4, 12, 4, BRICK, INK)
        box(d, 2, 9, 12, 4, CLAY, INK)
    elif n == "mercado":
        box(d, 8, 24, 56, 30, BRICK, INK)
        for j in range(8):
            box(d, 6 + j * 8, 16, 8, 10, CREAM if j % 2 else RED, INK)
        box(d, 4, 14, 64, 4, DARK, INK)
        box(d, 28, 34, 16, 20, DARK, INK)
        box(d, 14, 30, 8, 8, GOLD, INK)
        box(d, 50, 30, 8, 8, GOLD, INK)
        box(d, 18, 46, 8, 6, GREEN)
        box(d, 46, 46, 8, 6, LIGHT)
    elif n == "carroca":
        box(d, 4, 6, 18, 8, WOOD, INK)
        d.ellipse((5, 12, 12, 19), fill=INK)
        d.ellipse((16, 12, 23, 19), fill=INK)
        d.ellipse((7, 14, 10, 17), fill=GOLD)
        d.ellipse((18, 14, 21, 17), fill=GOLD)
        box(d, 22, 8, 5, 2, WOOD)
    elif n == "conselho":
        box(d, 8, 24, 56, 34, BRICK, INK)
        d.polygon([(6, 26), (36, 6), (66, 26)], fill=DARK, outline=INK)
        for x in (14, 28, 42, 56):
            box(d, x, 28, 4, 26, CREAM, INK)
        box(d, 30, 36, 12, 22, DARK, INK)
        box(d, 32, 16, 8, 6, GOLD, INK)
    elif n == "ponte":
        for x in range(4, 68, 8):
            box(d, x, 18, 7, 14, WOOD, INK)
        box(d, 2, 14, 68, 5, LIGHT, INK)
        box(d, 2, 30, 68, 4, DARK, INK)
        for x in (6, 62):
            box(d, x, 8, 4, 24, WOOD, INK)
        d.line((8, 10, 36, 16, 64, 10), fill=GOLD, width=2)
    elif n == "biblioteca":
        box(d, 8, 22, 56, 36, BRICK, INK)
        d.polygon([(6, 24), (36, 6), (66, 24)], fill="#3d4a78", outline=INK)
        for x in (14, 26, 38, 50):
            box(d, x, 28, 8, 12, CREAM, INK)
            box(d, x + 1, 30, 6, 2, BLUE)
        box(d, 30, 42, 12, 16, DARK, INK)
        box(d, 16, 44, 10, 12, WOOD, INK)
        box(d, 46, 44, 10, 12, WOOD, INK)
    elif n == "aco":
        box(d, 2, 5, 12, 7, STEEL, INK)
        box(d, 3, 6, 10, 2, WHITE)
    elif n == "engrenagem":
        d.ellipse((3, 3, 13, 13), fill=IRON, outline=INK)
        d.ellipse((6, 6, 10, 10), fill=GOLD)
        for x, y in ((7, 1), (7, 13), (1, 7), (13, 7)):
            box(d, x, y, 2, 2, IRON)
    elif n == "caldeira":
        box(d, 10, 16, 36, 32, IRON, INK)
        d.ellipse((10, 8, 46, 24), fill=STEEL, outline=INK)
        box(d, 24, 4, 8, 8, IRON, INK)
        box(d, 18, 28, 20, 10, INK)
        box(d, 20, 30, 16, 6, "#e08932")
        box(d, 40, 20, 10, 4, STEEL, INK)
    elif n == "vapor":
        d.ellipse((3, 8, 8, 13), fill=STEEL)
        d.ellipse((7, 4, 13, 11), fill=WHITE)
        d.ellipse((9, 8, 14, 14), fill=STEEL)
    elif n == "motor":
        box(d, 8, 16, 40, 28, IRON, INK)
        d.ellipse((14, 10, 34, 30), fill=STEEL, outline=INK)
        d.ellipse((20, 16, 28, 24), fill=GOLD)
        box(d, 36, 20, 14, 8, DARK, INK)
        box(d, 12, 40, 32, 4, INK)
    elif n == "fio":
        d.arc((2, 3, 14, 13), 20, 300, fill="#d08a32", width=2)
        d.arc((4, 5, 12, 12), 40, 280, fill=GOLD, width=1)
    elif n == "gerador":
        box(d, 8, 18, 40, 30, IRON, INK)
        d.ellipse((16, 8, 40, 32), fill=STEEL, outline=INK)
        box(d, 26, 16, 4, 10, GOLD)
        box(d, 22, 20, 12, 3, GOLD)
        box(d, 12, 42, 32, 6, DARK, INK)
    elif n == "energia":
        d.polygon([(9, 1), (4, 8), (8, 8), (6, 15), (13, 6), (9, 6)], fill=GOLD, outline=INK)
    elif n == "fabrica":
        box(d, 6, 24, 68, 38, BRICK, INK)
        box(d, 10, 8, 10, 18, STONE, INK)
        box(d, 26, 4, 10, 22, STONE, INK)
        box(d, 12, 4, 6, 5, "#c8c8c8")
        box(d, 28, 1, 6, 4, "#c8c8c8")
        for x in (14, 30, 46, 60):
            box(d, x, 30, 10, 10, GLASS, INK)
        box(d, 34, 44, 14, 18, DARK, INK)
        box(d, 8, 58, 64, 4, IRON)
    elif n == "ferrovia":
        box(d, 2, 22, 76, 4, IRON, INK)
        box(d, 2, 32, 76, 4, IRON, INK)
        for x in range(6, 76, 8):
            box(d, x, 18, 4, 20, WOOD, INK)
        box(d, 18, 8, 28, 14, RED, INK)
        box(d, 22, 10, 8, 6, GLASS)
        box(d, 48, 10, 20, 12, WOOD, INK)
        d.ellipse((22, 20, 30, 28), fill=INK)
        d.ellipse((36, 20, 44, 28), fill=INK)
    elif n == "vidro":
        box(d, 4, 3, 8, 11, GLASS, INK)
        box(d, 5, 4, 3, 4, WHITE)
    elif n == "laboratorio":
        box(d, 8, 24, 56, 34, WHITE, INK)
        d.polygon([(6, 26), (36, 8), (66, 26)], fill="#3d6a78", outline=INK)
        box(d, 16, 30, 12, 12, GLASS, INK)
        box(d, 44, 30, 12, 12, GLASS, INK)
        box(d, 30, 40, 12, 18, DARK, INK)
        box(d, 32, 14, 8, 8, BLUE, INK)
        box(d, 20, 46, 6, 8, GREEN)
        box(d, 46, 46, 6, 8, GOLD)
    elif n == "silicio":
        d.polygon([(8, 2), (14, 8), (8, 14), (2, 8)], fill="#7a8cff", outline=INK)
        box(d, 7, 6, 3, 3, WHITE)
    elif n == "circuito":
        box(d, 2, 3, 12, 10, "#2f6b3a", INK)
        box(d, 4, 5, 3, 3, GOLD)
        box(d, 9, 8, 3, 3, GOLD)
        d.line((7, 6, 9, 9), fill=STEEL)
    elif n == "computador":
        box(d, 6, 6, 36, 24, IRON, INK)
        box(d, 9, 9, 30, 16, NIGHT, INK)
        box(d, 12, 12, 10, 3, BLUE)
        box(d, 12, 17, 18, 2, GREEN)
        box(d, 18, 30, 12, 6, IRON, INK)
        box(d, 10, 36, 28, 3, STEEL, INK)
    elif n == "bateria":
        box(d, 3, 4, 10, 10, GREEN, INK)
        box(d, 6, 2, 4, 3, IRON)
        box(d, 5, 7, 6, 2, GOLD)
    elif n == "sensor":
        d.ellipse((3, 3, 13, 13), fill=IRON, outline=INK)
        d.ellipse((6, 6, 10, 10), fill=BLUE)
        box(d, 7, 12, 2, 3, IRON)
    elif n == "irrigacao":
        box(d, 4, 22, 56, 6, BLUE, INK)
        box(d, 28, 8, 8, 16, IRON, INK)
        d.ellipse((24, 4, 40, 16), fill=STEEL, outline=INK)
        for x in (10, 22, 40, 52):
            d.line((x, 28, x, 36), fill=BLUE, width=2)
            box(d, x - 2, 34, 5, 3, GREEN)
    elif n == "medicamento":
        box(d, 5, 3, 6, 11, WHITE, INK)
        box(d, 6, 2, 4, 2, RED)
        box(d, 6, 7, 4, 3, RED)
    elif n == "hospital":
        box(d, 8, 20, 64, 42, WHITE, INK)
        box(d, 6, 16, 68, 6, RED, INK)
        box(d, 34, 4, 12, 12, RED, INK)
        box(d, 38, 6, 4, 8, WHITE)
        box(d, 36, 8, 8, 4, WHITE)
        for x in (16, 32, 48, 60):
            box(d, x, 28, 8, 10, GLASS, INK)
        box(d, 34, 42, 12, 20, DARK, INK)
    elif n == "aluminio":
        box(d, 2, 5, 12, 7, STEEL, INK)
        box(d, 3, 6, 10, 2, WHITE)
        box(d, 4, 9, 8, 1, BLUE)
    elif n == "liga":
        d.polygon([(3, 12), (5, 4), (12, 3), (14, 10), (10, 14)], fill="#b8c4a8", outline=INK)
        box(d, 6, 6, 4, 2, WHITE)
    elif n == "propelente":
        box(d, 5, 4, 6, 10, IRON, INK)
        box(d, 6, 2, 4, 3, RED)
        box(d, 6, 7, 4, 4, GOLD)
    elif n == "navegacao":
        d.ellipse((2, 2, 18, 18), fill=NIGHT, outline=INK)
        d.polygon([(10, 4), (12, 10), (10, 16), (8, 10)], fill=GOLD)
        d.polygon([(4, 10), (10, 8), (16, 10), (10, 12)], fill=CREAM)
    elif n == "plataforma":
        box(d, 6, 36, 68, 16, IRON, INK)
        box(d, 10, 28, 60, 10, STEEL, INK)
        box(d, 34, 8, 12, 28, WHITE, INK)
        d.polygon([(34, 10), (40, 2), (46, 10)], fill=RED, outline=INK)
        box(d, 36, 16, 8, 6, BLUE)
        box(d, 14, 40, 8, 8, GOLD, INK)
        box(d, 58, 40, 8, 8, GOLD, INK)
    elif n == "foguete":
        d.polygon([(20, 8), (28, 8), (32, 28), (32, 58), (8, 58), (8, 28)], fill=WHITE, outline=INK)
        d.polygon([(20, 2), (28, 2), (32, 12), (8, 12)], fill=RED, outline=INK)
        box(d, 16, 20, 8, 8, BLUE, INK)
        d.polygon([(8, 48), (2, 62), (8, 58)], fill=RED, outline=INK)
        d.polygon([(32, 48), (38, 62), (32, 58)], fill=RED, outline=INK)
        d.polygon([(14, 58), (20, 76), (26, 58)], fill=GOLD, outline=INK)
        box(d, 17, 60, 6, 8, "#e08932")
    elif n == "modulo":
        box(d, 8, 12, 32, 22, STEEL, INK)
        d.ellipse((16, 6, 32, 20), fill=WHITE, outline=INK)
        box(d, 20, 10, 8, 6, BLUE)
        box(d, 4, 18, 6, 10, IRON, INK)
        box(d, 38, 18, 6, 10, IRON, INK)
        box(d, 14, 34, 20, 4, DARK)
    elif n == "em_orbita":
        d.ellipse((4, 8, 52, 40), outline=BLUE)
        d.ellipse((18, 16, 38, 32), fill=BLUE, outline=INK)
        d.ellipse((22, 18, 30, 24), fill=GREEN)
        box(d, 36, 10, 12, 8, WHITE, INK)
        box(d, 38, 12, 4, 3, BLUE)
    elif n == "base_lunar":
        d.ellipse((4, 28, 68, 54), fill="#c8c0b0", outline=INK)
        d.ellipse((14, 34, 24, 42), fill="#a09888")
        d.ellipse((46, 36, 58, 46), fill="#a09888")
        d.pieslice((16, 10, 56, 46), 180, 360, fill=WHITE, outline=INK)
        box(d, 30, 28, 12, 14, DARK, INK)
        box(d, 22, 22, 8, 8, GLASS, INK)
        box(d, 42, 22, 8, 8, GLASS, INK)
        box(d, 54, 8, 3, 22, IRON)
        d.polygon([(57, 8), (68, 12), (57, 16)], fill=RED)
    else:
        box(d, 2, 2, w - 4, h - 4, WOOD, INK)


def main():
    OUT.mkdir(exist_ok=True)
    rows = []
    for name, kind, w, h, detail in BOOK:
        im, d = canvas(w, h)
        paint(name, d, w, h)
        if im.getbbox() is None:
            raise SystemExit(f"empty art: {name}")
        key = "inv_" + slug(name)
        im.save(OUT / f"{key}.png")
        rows.append(
            {
                "name": name,
                "key": key,
                "kind": kind,
                "w": w,
                "h": h,
                "detail": detail,
            }
        )
    sizes = {row["name"]: row for row in rows}
    for name, art, detail in BORROWED:
        rows.append({**sizes[art], "name": name, "detail": detail})
    lines = [
        "extends RefCounted",
        "# Generated by scripts/inventions.py",
        "const ITEMS = " + json.dumps(rows, ensure_ascii=False, indent=1),
        "",
        "static func find(name):",
        "\tfor item in ITEMS:",
        "\t\tif item.name == name:",
        "\t\t\treturn item",
        "\treturn {}",
        "",
        "static func key(name):",
        "\tvar item = find(name)",
        '\treturn item.get("key", "")',
        "",
    ]
    GD.write_text("\n".join(lines), encoding="utf8")
    print(f"wrote {len(rows)} invention arts")


if __name__ == "__main__":
    main()
