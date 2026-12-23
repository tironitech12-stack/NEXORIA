"""Pixel icons and workshop sprites for Terra Viva."""
from pathlib import Path
from PIL import Image, ImageDraw

out = Path("apps/client-godot/art")
out.mkdir(exist_ok=True)


def canvas(w, h):
    im = Image.new("RGBA", (w, h))
    return im, ImageDraw.Draw(im)


def save(im, name):
    im.save(out / f"{name}.png")


def icon(name, paint):
    im, d = canvas(16, 16)
    paint(d)
    save(im, name)


def fruit(d):
    d.ellipse((3, 5, 12, 14), fill="#d23a32")
    d.ellipse((5, 6, 9, 10), fill="#f07060")
    d.rectangle((7, 2, 9, 6), fill="#3d7a32")
    d.polygon([(9, 3), (13, 2), (11, 6)], fill="#6fbf4a")


def log(d):
    d.rectangle((2, 6, 14, 11), fill="#8a4e28")
    d.rectangle((2, 6, 14, 8), fill="#c48448")
    d.ellipse((1, 5, 5, 12), fill="#e0b070")
    d.ellipse((2, 6, 4, 11), fill="#a86838")
    d.ellipse((11, 5, 15, 12), fill="#6a3818")


def fiber(d):
    d.line((4, 13, 6, 3), fill="#6aa84a", width=2)
    d.line((8, 14, 8, 2), fill="#8bc85a", width=2)
    d.line((11, 13, 10, 4), fill="#4e8a38", width=2)


def stone(d):
    d.polygon([(3, 10), (5, 4), (11, 3), (14, 8), (12, 13), (5, 13)], fill="#8a9094")
    d.polygon([(6, 6), (10, 5), (11, 8), (7, 9)], fill="#c5ccd0")


def board(d):
    d.rectangle((2, 4, 14, 7), fill="#d0924a")
    d.rectangle((2, 8, 14, 11), fill="#a86830")
    d.line((3, 5, 13, 5), fill="#f0c070")


def handle(d):
    d.rectangle((7, 2, 9, 14), fill="#c48448")
    d.rectangle((6, 2, 10, 4), fill="#e0b070")


def meat(d):
    d.ellipse((2, 5, 13, 13), fill="#c45a48")
    d.ellipse((4, 6, 9, 10), fill="#e88870")
    d.rectangle((11, 3, 14, 7), fill="#f0e0c8")


def fish(d):
    d.ellipse((3, 5, 12, 12), fill="#4aa0c8")
    d.ellipse((5, 6, 10, 10), fill="#7ec8e0")
    d.polygon([(11, 8), (15, 5), (15, 12)], fill="#2f7aa0")
    d.point((6, 8), fill="#102622")
    d.polygon([(7, 5), (9, 3), (10, 6)], fill="#3d88b0")


def leather(d):
    d.polygon([(3, 4), (13, 3), (14, 12), (4, 13)], fill="#a86a38")
    d.polygon([(5, 6), (11, 5), (12, 10), (6, 11)], fill="#c88850")


def chip(d):
    d.polygon([(3, 11), (6, 4), (9, 8), (13, 5), (12, 12)], fill="#e0b070")
    d.polygon([(6, 8), (8, 6), (9, 9)], fill="#f0d090")


def firewood(d):
    d.rectangle((3, 8, 13, 12), fill="#7a4220")
    d.rectangle((4, 5, 12, 9), fill="#a06030")
    d.line((5, 6, 11, 6), fill="#d09050")


def metal(d):
    d.polygon([(3, 10), (5, 5), (12, 4), (14, 9), (11, 13), (4, 13)], fill="#8a949c")
    d.polygon([(6, 7), (10, 6), (11, 9), (7, 10)], fill="#d8e0e4")


def ore(d):
    d.polygon([(2, 11), (4, 5), (9, 3), (14, 7), (13, 13), (5, 14)], fill="#6a5a52")
    d.rectangle((6, 6, 9, 9), fill="#d08040")
    d.rectangle((9, 8, 12, 11), fill="#c06030")


def bone(d):
    d.rectangle((6, 3, 10, 13), fill="#efe6d0")
    d.ellipse((3, 2, 8, 7), fill="#f4eedc")
    d.ellipse((8, 2, 13, 7), fill="#f4eedc")
    d.ellipse((3, 9, 8, 14), fill="#f4eedc")
    d.ellipse((8, 9, 13, 14), fill="#f4eedc")


def knife(d):
    d.polygon([(3, 12), (11, 3), (13, 5), (6, 13)], fill="#d0d6d8")
    d.rectangle((2, 11, 6, 14), fill="#8a4e28")


def axe(d):
    d.rectangle((7, 3, 9, 14), fill="#8a4e28")
    d.polygon([(8, 3), (14, 5), (13, 9), (8, 8)], fill="#c5ccd0")


def pick(d):
    d.rectangle((7, 4, 9, 14), fill="#8a4e28")
    d.polygon([(2, 6), (8, 3), (14, 6), (12, 8), (8, 6), (4, 8)], fill="#9aa2a8")


def spear(d):
    d.line((3, 13, 12, 3), fill="#c48448", width=2)
    d.polygon([(11, 2), (14, 2), (13, 6)], fill="#d0d6d8")


def bow(d):
    d.arc((3, 2, 13, 14), 200, 340, fill="#c48448", width=2)
    d.line((5, 4, 5, 12), fill="#f0e0c0")


def hammer(d):
    d.rectangle((7, 6, 9, 14), fill="#8a4e28")
    d.rectangle((3, 3, 13, 7), fill="#8a949c")
    d.rectangle((4, 4, 12, 6), fill="#d0d6da")


def needle(d):
    d.line((4, 13, 12, 3), fill="#efe6d0", width=2)
    d.ellipse((10, 2, 14, 6), outline="#c8b890")


def coin(d):
    d.ellipse((2, 2, 13, 13), fill="#b8860b")
    d.ellipse((3, 3, 12, 12), fill="#f0d56a")
    d.ellipse((5, 5, 10, 10), fill="#e0b83a")
    d.rectangle((7, 5, 8, 10), fill="#8a6410")
    d.point((6, 6), fill="#fff3b0")


def clothes(d):
    d.polygon([(4, 4), (12, 4), (14, 8), (12, 14), (4, 14), (2, 8)], fill="#a86a38")
    d.rectangle((7, 4, 9, 8), fill="#6a3a1c")


def flame(d, x, y, s=1):
    d.polygon([(x, y + 6 * s), (x + 2 * s, y), (x + 4 * s, y + 6 * s)], fill="#ffb040")
    d.polygon([(x + 1 * s, y + 6 * s), (x + 2 * s, y + 2 * s), (x + 3 * s, y + 6 * s)], fill="#ffe080")


for name, paint in {
    "ico_fruta": fruit,
    "ico_tora": log,
    "ico_fibra": fiber,
    "ico_pedra": stone,
    "ico_tabua": board,
    "ico_cabo": handle,
    "ico_carne": meat,
    "ico_peixe": fish,
    "ico_couro": leather,
    "ico_lasca": chip,
    "ico_lenha": firewood,
    "ico_metal": metal,
    "ico_minerio": ore,
    "ico_osso": bone,
    "ico_faca": knife,
    "ico_machado": axe,
    "ico_picareta": pick,
    "ico_lanca": spear,
    "ico_arco": bow,
    "ico_martelo": hammer,
    "ico_agulha": needle,
    "ico_roupa": clothes,
    "ico_moeda": coin,
}.items():
    icon(name, paint)

im, d = canvas(28, 22)
for x, y in ((4, 16), (10, 18), (16, 17), (21, 16), (8, 14), (18, 14)):
    d.ellipse((x, y, x + 6, y + 4), fill="#7a8084")
d.rectangle((11, 14, 17, 18), fill="#5a3018")
flame(d, 10, 4, 2)
save(im, "campfire")

im, d = canvas(22, 28)
d.rectangle((2, 10, 20, 26), fill="#6a6258")
d.rectangle((4, 12, 18, 26), fill="#3a342c")
d.rectangle((5, 16, 17, 26), fill="#1a1410")
d.rectangle((1, 8, 21, 12), fill="#8a8074")
flame(d, 7, 12, 2)
save(im, "fireplace")

im, d = canvas(36, 40)
d.polygon([(4, 36), (8, 14), (28, 14), (32, 36)], fill="#6a6258")
d.polygon([(8, 34), (11, 18), (25, 18), (28, 34)], fill="#4a443c")
d.rectangle((12, 22, 24, 34), fill="#1a100c")
d.rectangle((14, 8, 22, 16), fill="#5a544c")
flame(d, 14, 18, 2)
d.rectangle((2, 34, 34, 38), fill="#3a342c")
save(im, "furnace")

print("craft art written")
