"""Original pixel sprites and ground. Run from the workspace root with Pillow."""
from PIL import Image, ImageDraw
from random import Random
from math import sin, cos
from pathlib import Path

out = Path("apps/client-godot/art")
out.mkdir(exist_ok=True)
r = Random(31)


def hud_icons():
    """16 px cells in dock order, then quill, wax, warning, sun and moon."""
    sheet = Image.new("RGBA", (16*11,16))
    for i in range(11):
        tile = Image.new("RGBA",(16,16))
        draw = ImageDraw.Draw(tile)
        ink, gold, paper = "#351d16", "#ffcf79", "#fff1d0"
        def box(x,y,w,h,color):
            draw.rectangle((x,y,x+w-1,y+h-1),color)
        if i == 0:
            box(1,3,14,10,paper)
            draw.line([(1,4),(8,9),(14,4)],"#b2723b")
            box(7,8,3,3,"#c84432")
        elif i == 1:
            box(2,1,12,14,"#af5432")
            box(3,2,2,12,gold)
            box(5,12,9,2,paper)
            box(7,4,5,3,gold)
            box(10,11,2,5,"#e4473b")
        elif i in (2,4):
            for x,color in ([(5,gold)] if i==2 else [(1,"#95d6b3"),(9,gold)]):
                box(x,2,6,6,color)
                box(x-1,3,8,2,"#cc7737")
                box(x+1,5,1,1,ink)
                box(x+4,5,1,1,ink)
                box(x-1,9,8,5,color)
                box(x+2,9,2,3,"#965331")
        elif i == 3:
            box(5,1,6,2,paper)
            box(6,3,4,5,paper)
            for n in range(6):
                box(6-n//2*2,7+n,4+n//2*4,2,"#70d4bd")
            box(3,13,10,2,paper)
            box(6,9,2,2,paper)
            box(12,3,2,2,gold)
        elif i == 5:
            for y in [3,7,11]:
                box(1,y,14,2,gold)
        elif i == 6:
            draw.polygon([(3,12),(6,4),(14,1),(12,8)],"#753e26")
            draw.line((1,15,12,4),ink)
            box(8,8,4,1,"#ffcf79")
        elif i == 7:
            draw.ellipse((1,1,14,14),"#ab3027",ink)
            draw.ellipse((3,3,12,12),"#cf4734","#f08d5b")
            draw.polygon([(5,5),(11,8),(5,10)],paper)
        elif i == 8:
            draw.polygon([(7,1),(15,14),(0,14)],gold)
            box(7,6,2,4,ink)
            box(7,11,2,2,ink)
        elif i == 9:
            for x,y in [(7,0),(7,14),(0,7),(14,7),(2,2),(12,2),(2,12),(12,12)]:
                box(x,y,2,2,gold)
            draw.ellipse((4,4,11,11),gold)
        else:
            draw.ellipse((1,1,14,14),paper)
            draw.ellipse((6,0,16,10),(0,0,0,0))
        sheet.paste(tile,(16*i,0))
    sheet.save(out/"hud.png")


if __name__ == "__main__":
    import sys
    if "--hud" in sys.argv:
        hud_icons()
        raise SystemExit


def canvas(w, h):
    global im, d
    im = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(im)


def save(name):
    im.save(out / (name + ".png"))


def poly(points, c):
    d.polygon(points, "#" + c)


def oval(x, y, w, h, c):
    w, h = max(1, w), max(1, h)
    d.ellipse((x - w, y - h, x + w, y + h), "#" + c)


def line(x, y, u, v, c, w=1):
    d.line((x, y, u, v), "#" + c, w)


def stamp(rows, pal, ox=0, oy=0):
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch in pal:
                d.point((x + ox, y + oy), "#" + pal[ch])


def outline_stamp(rows, pal, ox=0, oy=0, ink="1a1418"):
    h, w = len(rows), max(len(row) for row in rows)
    solid = {(x, y) for y, row in enumerate(rows) for x, ch in enumerate(row) if ch in pal}
    for y in range(-1, h + 1):
        for x in range(-1, w + 1):
            if (x, y) in solid:
                continue
            if any((x + dx, y + dy) in solid for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                d.point((x + ox, y + oy), "#" + ink)
    stamp(rows, pal, ox, oy)


# --- vale ---
canvas(1536, 1536)
for y in range(1536):
    v = y / 24 - 0.5
    center = (35 + 6 * sin(v / 6) + 2 * cos(v / 3.7) + 0.5) * 24
    for x in range(1536):
        dist = abs(x - center) + 2 * sin(y * 0.17) + sin(y * 0.53)
        z = (
            sin(x * 0.017 + sin(y * 0.03))
            + cos(y * 0.024)
            + 0.55 * sin((x + y) * 0.044)
            + 0.24 * sin(x * 0.12 + cos(y * 0.08))
            + r.random() * 0.14
        )
        color = ["#256045", "#2b6945", "#307347", "#357948", "#3d824a", "#488b4c", "#549651"][
            max(0, min(6, int(z * 1.55 + 3)))
        ]
        if dist < 76:
            color = (
                "#997048"
                if dist > 73
                else "#d7ac68"
                if dist > 68
                else "#ffe39b"
                if dist > 64
                else "#b5f4dc"
                if dist > 62
                else "#44cecb"
                if dist > 54
                else "#2cbfc8"
                if dist > 44 + z * 5
                else "#22aec0"
                if dist > 26 + z * 7
                else "#1d9bb2"
            )
        hx, hy = x / 24.0, y / 24.0
        hill = ((hx - 12.0) / 7.4) ** 2 + ((hy - 9.2) / 6.4) ** 2
        if hill < 1.05 and dist >= 76:
            rock = ["#3a3d42", "#4a4e54", "#5b6168", "#6d7378", "#2c3036"][max(0, min(4, int(z * 1.4 + 2)))]
            if hill > 0.82:
                rock = "#4d5a48" if z > 0 else "#3f4c3c"
            color = rock
        d.point((x, y), color)
for _ in range(32000):
    x, y = r.randrange(1536), r.randrange(1536)
    a, b, c, _ = im.getpixel((x, y))
    if c > b or a > b:
        continue
    k = r.choice([-15, 15, 8, -9])
    d.line((x, y, x + r.randrange(1, 5), y), (a + k, b + k, c + k))
    if r.random() < 0.08:
        for j in [-2, 0, 2]:
            line(x, y, x + j, y - r.randint(2, 4), "215e40")
        line(x, y, x - 1, y - 2, "8dbd58")
        if r.random() < 0.24:
            for i in range(3):
                u = x + r.randint(-4, 4)
                v = y + r.randint(-5, 1)
                oval(u, v, 1, 1, r.choice(["ffce47", "fff0b5", "ef9757"]))
save("vale")


def trunk():
    for dx in [-9, -6, 6, 10]:
        line(29, 63, 29 + dx, 79 - abs(dx) // 2, "38252a", 4)
        line(29, 63, 29 + dx, 78 - abs(dx) // 2, "945439", 2)
    line(29, 28, 29, 76, "38252a", 8)
    line(28, 32, 28, 76, "864632", 5)
    line(27, 56, 27, 74, "c17948", 2)


def pine_canopy(pal):
    trunk()
    for tier in range(5):
        base = 59 - tier * 10
        width = 26 - tier * 4
        top = max(2, base - 24)
        for side in (1, -1):
            for branch in range(5):
                span = width * (5 - branch) // 5
                tip = 29 + side * span
                y = base + branch * 2 + r.randint(-2, 1)
                for layer in range(4):
                    height = y - layer * 2
                    edge = tip - side * layer
                    shade = min(5, layer + int(side < 0) + int(tier == 4))
                    poly([(29, top), (edge - side * 4, height - 6),
                          (edge + side, height - 2), (edge - side * 3, height - 3),
                          (edge, height), (edge - side * 5, height - 2),
                          (29, height - 7)], pal[shade])
                for t in range(2, 6):
                    x = 29 + side * span * t // 7
                    v = top + (y - 6 - top) * t // 7
                    line(x, v, x + side * 2, v + 3, pal[r.choice([3, 4, 5])])
    for x, y in [(18, 44), (41, 51), (33, 30)]:
        oval(x, y, 1, 2, "643b2c")
        line(x - 1, y - 1, x, y, "dc9151")


def round_canopy(pal):
    trunk()
    round_canopy_only(pal)


def birch():
    line(29, 28, 29, 78, "3a3330", 6)
    line(29, 28, 29, 78, "efe8d8", 4)
    line(28, 30, 28, 76, "fffaf0", 1)
    for y in range(34, 74, 6):
        line(27, y, 31, y + 1, "2c2824", 1)
        d.point((30, y + 2), "#6a6058")
    pal = ["1e3c24", "2f5c30", "4a7c38", "6ea046", "9ccc5c", "c8e080"]
    round_canopy_only(pal)


def round_canopy_only(pal):
    # Clusters overlap from the shaded lower boughs toward the sunlit crown.
    for x, y, radius in [(29, 48, 13), (42, 42, 12), (15, 41, 12),
                         (30, 34, 15), (44, 27, 11), (14, 26, 11),
                         (33, 19, 14), (23, 16, 11)]:
        lobes = [(r.randint(-6, 6), r.randint(-5, 5)) for _ in range(10)]
        for k, color in enumerate(pal):
            size = radius - k - 3
            for dx, dy in lobes:
                oval(x + dx - k // 2, y + dy - k, size, size - 1, color)
        for _ in range(35):
            u, v = x + r.randint(-9, 8), y + r.randint(-9, 4)
            shade = r.choice([2, 3, 4]) if v > y - 4 else r.choice([4, 5])
            line(u, v, u + 2, v - 1, pal[shade])
            d.point((u, v + 1), "#" + pal[shade - 1])


def willow():
    line(29, 30, 29, 78, "2c221c", 7)
    line(28, 32, 28, 78, "6e4a30", 4)
    pal = ["163828", "245838", "347848", "4e9a52", "78c060"]
    for x in range(6, 54, 2):
        start = 23 + abs(x - 30) // 3
        end = r.randint(43, 65) - (8 if 21 < x < 37 else 0)
        bend = r.randint(-4, 4)
        for y in range(start, end):
            u = x + int(bend * (y - start) / (end - start) + 1.5 * sin(y / 6))
            shade = 1 + (x // 2 % 3)
            line(u, y, u + 1, y, pal[shade - 1])
            if (y + x) % 4 < 2:
                line(u, y, u - 2, y + 3, pal[shade])
                d.point((u - 2, y + 2), "#" + pal[shade + 1])
    for x, y in [(15, 30), (42, 30), (26, 26), (39, 21), (21, 17), (32, 14)]:
        for k, color in enumerate(pal):
            oval(x - k, y - k, 13 - k, 11 - k, color)
        for _ in range(26):
            u, v = x + r.randint(-9, 7), y + r.randint(-7, 5)
            line(u, v, u - 1, v + 2, pal[r.randint(2, 4)])


def fruit_tree():
    round_canopy(["143820", "1f542c", "2f7438", "459448", "68b454", "96d066"])
    for x, y in [(18, 28), (26, 22), (36, 26), (22, 36), (34, 38), (16, 40), (42, 34), (30, 32), (40, 42)]:
        oval(x, y, 2, 2, "b8322c")
        d.point((x - 1, y - 1), "#f07858")
        d.point((x, y - 2), "#3d7a34")


r = Random(519)
canvas(58, 82)
pine_canopy(["102e30", "124132", "19553a", "277046", "3e9251", "69b55e"])
save("tree0")
canvas(58, 82)
pine_canopy(["0c2220", "12362c", "1a4c34", "276640", "3a8a4a", "62b058"])
save("tree1")
canvas(58, 82)
round_canopy(["102830", "143d37", "195145", "22674b", "338158", "589c60"])
save("tree2")
canvas(58, 82)
birch()
save("tree3")
canvas(58, 82)
willow()
save("tree4")
canvas(58, 82)
fruit_tree()
save("tree5")
canvas(28, 18)
line(14, 4, 14, 16, "5a3420", 4)
line(13, 6, 13, 16, "8a5430", 2)
oval(14, 6, 10, 4, "6a4428")
oval(14, 5, 7, 3, "c49258")
save("stump")

for i in range(4):
    canvas(20, 29)
    rows = [
        "......ooooo",
        "....oohhhhoo",
        "...ohhlllhhho",
        "..ohhllhhhhho",
        "..ohhhhhhhhhho",
        "..ohhhhhhsshho",
        "..ohhssshsssho",
        "..ohssssssssho",
        "..ohsossssosho",
        "..ossossssohso",
        "...otsssssssto",
        "....ottssstto",
        ".....oottt oo",
        "....ocwwwwco",
        "...owccwwccwo",
        "...oscwccwcso",
        "..ostcwccwctso",
        "..ostcccccc tso",
        "..otsooooootso",
        "...oobbbbbboo",
        "....obbbbbb o",
        "....obboobbo",
        "....otsootso",
        "....otsootso",
        "....ooo.ooo",
    ]
    colors = dict(
        o="271e2a",
        h=["422737", "542f21", "272235", "843d29"][i],
        l=["7e4541", "ad6741", "50415b", "d96b37"][i],
        s=["f4b477", "b76d46", "ffd09a", "d98956"][i],
        t=["b36a48", "7c4236", "d08a5b", "954b39"][i],
        c=["dc5c33", "2e8c97", "905591", "508547"][i],
        w="ffdf96",
        b="603736",
    )
    for y, row in enumerate(rows):
        for x, ch in enumerate(row.replace(" ", "")):
            if ch in colors:
                d.point((x + 2, y + 3), "#" + colors[ch])
    line(5, 9, 14, 9, "ffbb49")
    line(5, 8, 12, 8, "e06136")
    save("person" + str(i))

canvas(28, 20)
for x, y in [(8, 12), (18, 11), (13, 8)]:
    for j, c in enumerate(["163c30", "286637", "489235", "85bb40"]):
        oval(x, y - j * 2, 7 - j, 5 - j, c)
for x, y in [(7, 9), (12, 6), (19, 10), (15, 12), (10, 13), (16, 8)]:
    oval(x, y, 1, 1, "a22d3a")
    line(x - 1, y - 1, x, y - 1, "ff7950")
save("fruit")

canvas(26, 18)
for x, y in [(8, 12), (17, 11), (13, 8)]:
    for j, c in enumerate(["1a3a28", "2d5c34", "4a8440", "78b04c"]):
        oval(x, y - j * 2, 6 - j, 5 - j, c)
for x, y in [(7, 9), (12, 6), (18, 10), (14, 12), (10, 13)]:
    oval(x, y, 1, 1, "6a2a78")
    d.point((x, y - 1), "#d070e0")
save("berry")

canvas(27, 18)
for x, y in [(9, 14), (17, 15)]:
    for j, c in enumerate(["273539", "526263", "89938a", "c6c4a7"]):
        poly([(x - 8 + j, y - j), (x - 5 + j, y - 9), (x + 1, y - 12), (x + 7 - j, y - 6 - j), (x + 7 - j, y - j * 3)], c)
save("stone")

canvas(22, 20)
for x in range(2, 20, 2):
    y = r.randint(3, 11)
    line(11, 18, x, y, "1c4c34", 3)
    line(11, 16, x, y, "a5c84c")
    line(x, y, x, y - 2, "f1bf62")
save("reed")

canvas(26, 22)
for x, lean in [(7, -1), (12, 0), (18, 1)]:
    line(x, 20, x + lean, 6, "1d4e30", 2)
    for k in range(6):
        y = 18 - k * 2
        line(x, y, x - 5, y - 2, "3f8a44")
        line(x, y, x + 5, y - 1, "6cbc58")
        d.point((x - 5, y - 2), "#8ed46a")
        d.point((x + 5, y - 1), "#a8e07a")
save("fern")

canvas(20, 16)
for x, y, c in [(5, 10, "f0d24a"), (10, 7, "f4f0d8"), (15, 11, "e87890"), (8, 12, "f0d24a")]:
    line(x, 15, x, y + 2, "2f6a34")
    oval(x, y, 2, 2, c)
    d.point((x, y), "#fff6c8")
save("flower")

canvas(22, 16)
for x, y, c in [(6, 10, "d4543a"), (12, 8, "e8c45a"), (17, 11, "d4543a")]:
    line(x, 15, x, y + 3, "efe6c8", 2)
    oval(x, y, 4, 3, c)
    oval(x, y - 1, 3, 2, "f0a070" if c == "d4543a" else "f4e08a")
    d.point((x - 1, y - 1), "#fff4d0")
save("mushroom")

canvas(24, 16)
for x, y in [(7, 11), (15, 10), (12, 8)]:
    for j, c in enumerate(["1c4030", "2f6840", "4a8c48"]):
        oval(x, y - j, 6 - j, 4 - j, c)
save("bush")

canvas(48, 38)
poly([(0, 33), (17, 4), (31, 4), (47, 35), (12, 37)], "482e25")
for x in range(16, 33, 2):
    line(x, 5, x + 14, 33, r.choice(["dab05a", "b68040", "925030"]), 3)
line(17, 3, 2, 35, "dd9b55", 3)
line(17, 3, 30, 35, "ffce77", 3)
save("hut")

def shade_oval(x, y, w, h, dark, mid, light):
    oval(x, y, w, h, dark)
    oval(x, y - 1, max(1, w - 1), max(1, h - 1), mid)
    oval(x - 1, y - 2, max(1, w - 3), max(1, h - 3), light)


def legs(xs, y, color, h=7):
    for x in xs:
        line(x, y, x, y + h, "1a1410", 2)
        line(x, y, x, y + h - 1, color, 1)


def rabbit():
    canvas(32, 28)
    legs([10, 15, 20, 24], 20, "d8c8a4", 6)
    shade_oval(16, 16, 10, 7, "b89a68", "e8d4a8", "f6ecd4")
    oval(8, 18, 3, 3, "f4ead8")
    shade_oval(23, 12, 6, 5, "c4a878", "ead8b4", "f8f0dc")
    line(20, 4, 19, 12, "c4a878", 3)
    line(24, 3, 24, 12, "c4a878", 3)
    line(20, 5, 19, 11, "f0c8c0", 1)
    line(24, 4, 24, 11, "f0c8c0", 1)
    d.point((25, 11), "#2a2018")
    d.point((28, 13), "#d08078")
    oval(27, 14, 2, 1, "f4ead8")
    save("animal0")


def wolf():
    canvas(44, 30)
    line(6, 16, 1, 10, "4a5058", 4)
    line(6, 16, 2, 11, "8a9098", 2)
    legs([14, 20, 28, 34], 20, "6a7078", 8)
    shade_oval(22, 16, 14, 8, "3e444c", "6a7078", "9aa0a6")
    oval(16, 18, 6, 4, "d0ccc4")
    shade_oval(34, 12, 7, 6, "4a5058", "7a8088", "b0b4b8")
    poly([(30, 8), (32, 1), (35, 8)], "4a5058")
    poly([(35, 8), (38, 2), (40, 9)], "4a5058")
    poly([(31, 7), (32, 3), (34, 7)], "c8b0a8")
    poly([(36, 7), (38, 4), (39, 8)], "c8b0a8")
    oval(40, 14, 4, 2, "8a9098")
    d.point((36, 11), "#1a1410")
    d.point((43, 14), "#1a1410")
    line(12, 14, 18, 12, "c8c4bc")
    save("animal1")


def deer():
    canvas(44, 40)
    line(28, 8, 24, 1, "c4a070", 2)
    line(24, 1, 21, 4, "c4a070", 1)
    line(24, 1, 27, 3, "c4a070", 1)
    line(32, 8, 36, 1, "c4a070", 2)
    line(36, 1, 39, 4, "c4a070", 1)
    line(36, 1, 33, 3, "c4a070", 1)
    legs([14, 20, 28, 34], 26, "8a5a32", 12)
    shade_oval(22, 22, 14, 8, "7a4e28", "b07840", "d4a060")
    for x, y in [(16, 20), (22, 18), (28, 21), (18, 24)]:
        d.point((x, y), "#f0d8a8")
    line(30, 20, 34, 12, "8a5a32", 4)
    shade_oval(36, 11, 6, 5, "8a5a32", "c08848", "e0b070")
    oval(32, 8, 2, 3, "a06838")
    oval(40, 8, 2, 3, "a06838")
    d.point((38, 10), "#241810")
    d.point((41, 13), "#3a2418")
    oval(10, 22, 2, 2, "f0e0c0")
    save("animal2")


def fox():
    canvas(42, 28)
    line(8, 16, 1, 12, "d06028", 5)
    line(7, 16, 2, 13, "f0a050", 3)
    oval(3, 12, 3, 2, "f4e6c8")
    legs([14, 19, 26, 31], 19, "c45a22", 7)
    shade_oval(20, 15, 12, 7, "b04c1c", "e07030", "f0a050")
    oval(16, 17, 5, 3, "f4e6c8")
    shade_oval(32, 11, 6, 5, "c45a22", "e88840", "f4b868")
    poly([(28, 8), (29, 1), (33, 8)], "c45a22")
    poly([(33, 8), (36, 2), (38, 9)], "c45a22")
    poly([(29, 7), (30, 3), (32, 7)], "f0c8b0")
    poly([(34, 7), (36, 4), (37, 8)], "f0c8b0")
    oval(38, 13, 4, 2, "f0a050")
    d.point((34, 10), "#241810")
    d.point((41, 13), "#2a1810")
    save("animal3")


def bird():
    canvas(30, 24)
    line(12, 18, 11, 22, "c48830", 1)
    line(16, 18, 17, 22, "c48830", 1)
    shade_oval(14, 13, 8, 6, "2e4a68", "4a78a0", "7aabd0")
    poly([(8, 12), (2, 8), (10, 14)], "3a5a78")
    poly([(8, 14), (3, 16), (11, 16)], "5a88b0")
    shade_oval(21, 9, 4, 4, "3a5a78", "6a98c0", "9cc4e0")
    poly([(24, 9), (29, 10), (24, 12)], "e0a040")
    d.point((22, 8), "#1a1410")
    line(6, 14, 2, 18, "2e4a68", 2)
    save("animal4")


def boar():
    canvas(40, 26)
    legs([12, 18, 26, 32], 18, "5a4030", 6)
    shade_oval(20, 14, 13, 8, "3a281c", "6a4a34", "8a6848")
    shade_oval(32, 13, 6, 5, "4a3428", "7a543c", "9a7050")
    oval(28, 8, 2, 2, "4a3428")
    line(36, 15, 39, 13, "efe6c8", 2)
    line(36, 16, 39, 17, "efe6c8", 2)
    d.point((34, 12), "#1c1410")
    d.point((37, 14), "#2a2018")
    line(8, 12, 5, 8, "4a3428", 2)
    for x in range(12, 28, 3):
        d.point((x, 9), "#3a281c")
    save("animal5")


rabbit()
wolf()
deer()
fox()
bird()
boar()

# cave pieces
canvas(64, 52)
poly([(2, 50), (6, 28), (14, 12), (28, 4), (42, 6), (54, 16), (62, 32), (62, 50)], "2e3238")
poly([(6, 50), (10, 30), (18, 16), (30, 10), (44, 12), (54, 22), (58, 50)], "4a5058")
poly([(12, 50), (16, 32), (24, 22), (34, 18), (44, 24), (50, 50)], "1a1c22")
poly([(20, 50), (24, 36), (32, 28), (40, 36), (44, 50)], "07080c")
for x, y, w, h in [(10, 22, 5, 3), (22, 12, 6, 3), (40, 14, 5, 3), (52, 26, 4, 3), (14, 38, 4, 2), (50, 40, 5, 3)]:
    oval(x, y, w, h, "6a7078")
    oval(x - 1, y - 1, max(1, w - 2), max(1, h - 1), "8a9096")
line(18, 18, 24, 28, "9aa0a6")
for x, y in [(8, 46), (16, 48), (48, 47), (56, 44)]:
    oval(x, y, 3, 2, "3d5a38")
save("cave")

canvas(28, 22)
poly([(2, 20), (6, 8), (14, 3), (22, 8), (26, 20)], "4a4e56")
poly([(6, 20), (10, 10), (14, 7), (20, 11), (22, 20)], "2c3038")
line(8, 12, 16, 8, "7a8088")
save("rock")

canvas(24, 18)
poly([(3, 16), (6, 6), (12, 3), (19, 7), (21, 16)], "4a4038")
for x, y in [(8, 9), (13, 7), (16, 11)]:
    oval(x, y, 2, 2, "c4a060")
    d.point((x, y - 1), "#f0d890")
save("ore")

canvas(30, 16)
oval(15, 9, 13, 6, "1a4a62")
oval(15, 8, 10, 4, "2a7a96")
oval(12, 7, 4, 2, "7ad0e0")
save("pool")

canvas(18, 16)
line(9, 15, 9, 9, "d8d0b8", 2)
oval(9, 7, 6, 4, "6a8ad0")
oval(9, 6, 4, 2, "b0c8f0")
d.point((7, 6), "#f4f8ff")
save("glowshroom")

canvas(16, 18)
poly([(8, 1), (13, 8), (8, 17), (3, 8)], "4ad0d8")
poly([(8, 4), (11, 8), (8, 14), (5, 8)], "b8f4f0")
save("crystal")


def plank_wall(x0, y0, x1, y1, dark="6a3a1c", mid="b56a32", light="e0a05a"):
    d.rectangle((x0, y0, x1, y1), "#" + mid)
    for y in range(y0 + 1, y1, 3):
        line(x0, y, x1, y, dark)
        line(x0, y + 1, x1, y + 1, light)
    line(x0, y0, x0, y1, "3a2010", 2)
    line(x1, y0, x1, y1, "3a2010", 2)


def shingle_roof(left, peak, right, base, dark="3a2218", mid="6a3a22", light="c4783a"):
    poly([left, peak, right], dark)
    span = right[0] - left[0]
    for i, y in enumerate(range(peak[1] + 3, base, 3)):
        t = (y - peak[1]) / max(1, base - peak[1])
        x0 = int(peak[0] - (peak[0] - left[0]) * t) + 1
        x1 = int(peak[0] + (right[0] - peak[0]) * t) - 1
        line(x0, y, x1, y, mid if i % 2 == 0 else light)
        if span > 20 and i % 2 == 0:
            for x in range(x0 + 3, x1 - 2, 6):
                d.point((x, y + 1), "#" + dark)


def window(x, y, glow=True):
    d.rectangle((x, y, x + 8, y + 8), "#2a1a10")
    d.rectangle((x + 1, y + 1, x + 7, y + 7), "#7ec8d8" if glow else "#3a5a68")
    line(x + 4, y + 1, x + 4, y + 7, "2a1a10")
    line(x + 1, y + 4, x + 7, y + 4, "2a1a10")
    d.point((x + 2, y + 2), "#e8f8ff")


def house():
    canvas(72, 60)
    poly([(6, 54), (66, 54), (68, 58), (4, 58)], "4a463e")
    poly([(8, 52), (64, 52), (66, 55), (6, 55)], "7a7468")
    plank_wall(12, 28, 60, 52)
    shingle_roof((3, 30), (36, 5), (69, 30), 30)
    poly([(4, 30), (36, 8), (68, 30), (60, 30), (36, 14), (12, 30)], "2a1810")
    line(4, 30, 36, 6, "e0a05a", 2)
    line(36, 6, 68, 30, "8a4a24", 2)
    d.rectangle((50, 8, 57, 22), "#5a3428")
    d.rectangle((51, 9, 56, 21), "#8a5840")
    d.rectangle((49, 7, 58, 10), "#3a2418")
    d.rectangle((31, 36, 43, 52), "#2a160c")
    d.rectangle((32, 37, 42, 52), "#6a3418")
    line(37, 37, 37, 52, "3a2010")
    d.point((40, 45), "#e0c070")
    window(16, 34)
    window(48, 34)
    line(12, 52, 60, 52, "3a2010")
    save("house")


def bench():
    canvas(52, 36)
    for x in (8, 40):
        line(x, 18, x, 33, "3a2010", 3)
        line(x + 1, 18, x + 1, 33, "8a5428", 2)
    d.rectangle((4, 14, 48, 20), "#6a3a1c")
    d.rectangle((5, 15, 47, 18), "#d0924a")
    line(6, 16, 46, 16, "f0c070")
    d.rectangle((10, 8, 22, 14), "#c4a060")
    d.rectangle((11, 9, 21, 13), "#e8d090")
    line(26, 6, 34, 14, "8a9098", 2)
    line(34, 6, 26, 14, "c8d0d4", 2)
    d.rectangle((36, 9, 44, 14), "#7a4a28")
    save("bench")


def depot():
    canvas(64, 50)
    poly([(6, 44), (58, 44), (60, 48), (4, 48)], "4a463e")
    plank_wall(10, 22, 54, 44, "5a3018", "9a5a2c", "c88848")
    shingle_roof((4, 24), (32, 6), (60, 24), 24, "2c241c", "5a4030", "8a6840")
    line(4, 24, 32, 7, "c8a060", 2)
    d.rectangle((26, 28, 40, 44), "#2a1810")
    d.rectangle((27, 29, 39, 44), "#5a3018")
    line(33, 29, 33, 44, "3a2010")
    d.rectangle((12, 32, 22, 42), "#c4a060")
    d.rectangle((13, 33, 21, 41), "#e0c080")
    d.rectangle((42, 32, 52, 42), "#b89050")
    d.rectangle((43, 33, 51, 41), "#d8b870")
    save("depot")


def sawmill():
    canvas(68, 52)
    poly([(6, 46), (62, 46), (64, 50), (4, 50)], "4a463e")
    for x in (10, 56):
        line(x, 16, x, 46, "3a2010", 3)
        line(x + 1, 16, x + 1, 46, "8a5428", 2)
    shingle_roof((4, 20), (34, 4), (64, 20), 20, "2a2218", "5a3a24", "a07038")
    d.rectangle((14, 34, 54, 40), "#6a3a1c")
    d.rectangle((15, 35, 53, 38), "#d0924a")
    oval(34, 28, 8, 8, "8a9098")
    oval(34, 28, 5, 5, "d0d4d8")
    oval(34, 28, 2, 2, "3a4048")
    line(34, 20, 34, 36, "c8d0d4")
    line(26, 28, 42, 28, "c8d0d4")
    d.rectangle((16, 40, 28, 46), "#8a5a30")
    d.rectangle((40, 40, 52, 46), "#7a4a28")
    save("sawmill")


def shop():
    canvas(70, 56)
    poly([(6, 50), (64, 50), (66, 54), (4, 54)], "4a463e")
    plank_wall(12, 26, 58, 50, "5a3018", "a06030", "d09048")
    shingle_roof((4, 28), (35, 6), (66, 28), 28, "3a2018", "7a3a22", "d07038")
    line(4, 28, 35, 7, "f0b060", 2)
    poly([(10, 28), (60, 28), (62, 36), (8, 36)], "c43a2a")
    for x in range(12, 58, 6):
        poly([(x, 28), (x + 3, 28), (x + 4, 36), (x + 1, 36)], "f0d8a0")
    d.rectangle((30, 36, 42, 50), "#2a160c")
    d.rectangle((31, 37, 41, 50), "#6a3418")
    window(16, 38, True)
    window(48, 38, True)
    d.rectangle((22, 18, 48, 25), "#2a1810")
    d.rectangle((23, 19, 47, 24), "#e8c070")
    save("shop")


house()
bench()
depot()
sawmill()
shop()
print("art written to", out)
