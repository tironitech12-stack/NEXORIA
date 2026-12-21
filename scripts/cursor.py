"""Original 32x32 hand cursors. Run from the workspace root with Pillow."""
from pathlib import Path
from sys import argv
from PIL import Image, ImageDraw

OUT = Path("apps/client-godot/art")
INK, SKIN, LIGHT, SHADE = "#24120e", "#f2b880", "#ffe0b0", "#c47a48"
CUFF, CUFF_LIGHT, GOLD = "#7a4526", "#a3643a", "#ffcf79"


def part(img, box, radius=2):
    """One rounded piece: ink rim, skin, light on the left, shade on the right."""
    x0, y0, x1, y1 = box
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(box, radius + 1, fill=INK)
    d.rounded_rectangle((x0+1, y0+1, x1-1, y1-1), radius, fill=SKIN)
    d.line((x0+2, y0+2, x0+2, y1-2), fill=LIGHT)
    d.line((x1-1, y0+3, x1-1, y1-2), fill=SHADE)


def cuff(img, x0, x1, y=25):
    d = ImageDraw.Draw(img)
    d.rectangle((x0, y, x1, 31), fill=INK)
    d.rectangle((x0+1, y+1, x1-1, 30), fill=CUFF)
    d.line((x0+1, y+1, x1-1, y+1), fill=CUFF_LIGHT)
    d.line((x0+1, y+4, x1-1, y+4), fill=GOLD)


def palm(img, box):
    """Skin block that joins the pieces, inked on every side but the top."""
    x0, y0, x1, y1 = box
    d = ImageDraw.Draw(img)
    d.polygon([(x0, y0), (x1, y0), (x1, y1-4), (x1-3, y1), (x0+4, y1), (x0, y1-4)], fill=SKIN, outline=INK)
    d.line((x0+1, y0, x1-1, y0), fill=SKIN)
    d.line((x1-1, y0, x1-1, y1-4), fill=SHADE)


def thumb(img, points):
    """Slanted thumb: a thick ink stroke with skin inside."""
    d = ImageDraw.Draw(img)
    for r, color in ((3, INK), (2, SKIN)):
        d.line(points, fill=color, width=r*2+1)
        for x, y in points:
            d.ellipse((x-r, y-r, x+r, y+r), fill=color)


def point():
    img = Image.new("RGBA", (32, 32))
    thumb(img, [(6, 16), (11, 22)])
    for x, y in ((14, 11), (18, 12), (22, 13)):
        part(img, (x, y, x+5, 21))
    part(img, (9, 0, 15, 21))
    palm(img, (9, 19, 27, 26))
    ImageDraw.Draw(img).line([(9, 19), (12, 23)], fill=SKIN, width=4)
    cuff(img, 10, 25)
    return img


def opened():
    img = Image.new("RGBA", (32, 32))
    thumb(img, [(4, 15), (10, 22)])
    for x, y in ((8, 3), (13, 1), (18, 2), (23, 6)):
        part(img, (x, y, x+5, 20))
    palm(img, (8, 17, 28, 26))
    ImageDraw.Draw(img).line([(8, 18), (12, 23)], fill=SKIN, width=4)
    cuff(img, 10, 24)
    return img


def closed():
    img = Image.new("RGBA", (32, 32))
    palm(img, (7, 14, 28, 26))
    for x, y in ((8, 9), (13, 8), (18, 8), (23, 10)):
        part(img, (x, y, x+5, 19))
    part(img, (5, 16, 18, 22))
    cuff(img, 10, 24)
    return img


def main():
    hands = {"cursor_point": point(), "cursor_open": opened(), "cursor_closed": closed()}
    for name, img in hands.items():
        img.save(OUT / f"{name}.png")
    if len(argv) > 1:
        sheet = Image.new("RGB", (32*8*3, 32*8*2 + 48))
        for row, color in enumerate(("#5c9440", "#3a2016")):
            sheet.paste(color, (0, row*256, 768, row*256+256))
            sheet.paste(color, (row*384, 512, row*384+384, 560))
            for col, img in enumerate(hands.values()):
                big = img.resize((256, 256), 0)
                sheet.paste(big, (col*256, row*256), big)
                sheet.paste(img, (row*384 + 40 + col*90, 520), img)
        sheet.save(argv[1])


if __name__ == "__main__":
    main()
