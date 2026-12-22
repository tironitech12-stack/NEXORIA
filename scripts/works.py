"""Generate the map furniture and workshop atlas from the Rust catalog."""
import re, json, unicodedata
from pathlib import Path
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parents[1] / "apps"
out = root / "client-godot"
catalog = (root / "world-server/src/sim/catalog.rs").read_text(encoding="utf8")
names = re.findall(r'work\(\s*"([^"]+)"', catalog)
names += ["Outro", "Outra torre", "Outra cerca", "Piso de ponte", "Borda norte", "Borda sul"]
sheet = Image.new("RGBA", (512, 32*((len(names)+15)//16)))
ink, dark, wood, light, gold = "#301c1b","#633526","#a85e31","#e19750","#ffda83"
blue, green, cream = "#55c3cd","#87b541","#fff1bf"
colors = ["#bb4633","#39777b","#aa6534","#53628c","#697c39","#98445b"]

def box(x,y,w,h,c,edge=None):
    d.rectangle((x,y,x+w-1,y+h-1),c,edge)

def beam(x,y,w,h):
    box(x,y,w,h,dark,ink)
    box(x+1,y+1,w-2,h-2,wood)
    box(x+1,y+1,w-2,1,light)

def roof(y):
    for j in range(10):
        x=10-j
        box(x,y+j,32-2*x,1,ink)
        box(x+2,y+j,28-2*x,1,accent if j%3 else dark)
        if j%3==1: box(x+2,y+j,28-2*x,1,light)
    beam(1,y+10,30,4)

def window(x,y):
    box(x,y,7,8,blue,ink)
    box(x+1,y+1,5,2,cream)
    box(x+3,y,1,8,dark)
    box(x,y+4,7,1,dark)
    box(x-1,y+7,9,1,light)

def post(x,y):
    beam(x,y,4,31-y)
    box(x,y,4,2,gold,ink)

def draw():
    if n=="piso de ponte":
        for y in range(0,24,6):
            beam(0,y,24,6)
            box(5,y+3,8,1,dark)
            for x in (2,21): box(x,y+2,1,2,ink)
    elif n.startswith("borda "):
        y=0 if n.endswith("norte") else 18
        beam(0,y+1,24,4)
        for x in (1,19): beam(x,y,4,6)
    elif has("jangada","balsa","barco","canoa","pinguela","ponte"):
        for x in range(4,28,4): beam(x,18,5,12)
        for y in (20,26): box(4,y,25,1,gold)
        if has("jangada","barco","canoa"):
            beam(13,4,4,21)
            d.polygon([(17,4),(28,17),(17,17)],cream,ink)
            box(17,5,4,2,accent)
        else:
            for x in (3,25): post(x,12)
            d.line([(5,13),(15,16),(26,13)],gold if has("corda") else dark,2)
    elif has("cerca","muro","muralha","curral","portao","tapume"):
        for y in (17,24): beam(0,y,32,5)
        for x in (2,25): post(x,12)
    elif has("horta","pomar","viveiro","canteiro","jardim","plantacao"):
        for y in (16,23,30):
            beam(2,y-4,28,5)
            for x in (6,13,21):
                box(x,y-8,2,5,"#39612d")
                box(x-2,y-8,3,3,green)
                box(x+2,y-10,3,4,"#bdcf54")
                box(x,y-6,2,2,"#ef6441")
    elif has("apiario","palheiro","fenil","lenha"):
        for y in range(26,10,-5):
            x=(26-y)//2+3
            beam(x,y,32-2*x,6)
            for a in range(x+1,30-x,4):
                box(a,y+1,3,3,light if has("lenha") else gold)
                box(a+1,y+2,1,1,dark)
        if has("apiario"):
            roof(3)
            box(12,24,8,3,ink)
        elif has("fenil"): box(14,11,3,20,dark)
    elif has("cacimba","poco","fonte","bica","bebedouro","calha","canal","cisterna"):
        beam(3,20,26,11)
        box(5,21,22,5,"#216386",ink)
        box(7,22,15,2,blue)
        box(9,22,5,1,cream)
        if has("cacimba","poco","fonte"):
            for x in (5,23): beam(x,10,4,12)
            roof(2)
            box(15,15,1,6,gold)
        elif not has("canal"):
            beam(6,10,5,12)
            beam(6,10,12,4)
            box(15,14,2,10,blue)
    elif has("mesa","bancada","escritorio","leme") or n=="banco":
        for x in (5,23): post(x,21)
        beam(2,17,28,7)
        if has("escritorio"): box(7,15,11,5,cream,ink)
        if has("leme"):
            d.ellipse((8,4,23,19),dark,gold)
            for a,b in [(0,9),(9,0),(6,6),(-6,6)]: d.line((16-a,12-b,16+a,12+b),light,2)
    elif has("estante","armario","comoda","bau","despensa"):
        top=17 if n=="bau" else 12 if n=="comoda" else 5
        beam(5,top,22,31-top)
        for y in range(top+3,28,7):
            box(7,y,18,6,dark,ink)
            if has("estante","despensa"):
                for j in range(5): box(8+j*3,y+1,2,4,colors[j] if j%2 else gold)
            else: box(14,y+2,4,2,gold)
        if n=="armario": box(15,6,1,24,ink)
    else:
        tower=has("torre","farol","guarita","observatorio","sobrado")
        market=has("loja","quiosque","quitanda","acougue","mercearia","peixaria","mercado","tecidos","feira")
        x=8 if tower else 4
        y=11 if tower else 16
        beam(x,y,32-2*x,31-y)
        for j in range(y+2,30,3): box(x+1,j,30-2*x,1,dark)
        roof(y-12 if not tower else 0)
        if market:
            for j in range(7):
                box(2+j*4,14,4,6,cream if j%2 else accent)
                box(2+j*4,20,4,1,dark)
            box(6,21,20,6,ink)
            for j in range(5): box(7+j*4,23+j%2,3,3,[green,gold,blue,"#ef6042"][seed%4])
            beam(3,26,26,5)
        else:
            window(x+2,y+2)
            beam(16,y+1,9,30-y)
            box(18,y+3,5,28-y,ink)
            box(21,25,1,1,gold)
            if has("galinheiro"):
                box(9,24,6,4,cream)
                box(13,22,3,4,cream)
                box(14,21,2,2,"#f25338")
            else:
                box(12,10,8,6,dark,ink)
                box(14,11,4,3,cream if has("mapas") else gold)
                box(15,11+seed%3,2,1,accent)

for idx,name in enumerate(names):
    n=unicodedata.normalize("NFD",name.lower()).encode("ascii","ignore").decode()
    def has(*keys): return any(k in n for k in keys)
    seed=sum((i+1)*ord(c) for i,c in enumerate(n))
    accent=colors[seed%len(colors)]
    tile=Image.new("RGBA",(32,32))
    d=ImageDraw.Draw(tile)
    draw()
    if n=="bebedouro":
        box(4,9,15,11,(0,0,0,0))
        for x in (5,23): beam(x,25,4,7)
    elif n=="calha":
        d.line((2,6,29,15),ink,5)
        d.line((2,5,29,14),light,3)
        d.line((2,5,29,14),blue)
        box(27,16,1,8,blue)
    elif n=="despensa":
        for x,y in [(8,10),(14,17),(8,24)]:
            box(x,y,6,5,"#af4732",ink)
            box(x+1,y-1,4,2,gold)
    elif n=="quitanda":
        for x in (7,13,19):
            box(x,22,5,4,"#df4535",ink)
            box(x+2,21,2,2,green)
    elif n=="casa de arreios":
        d.arc((10,6,21,16),0,180,cream,2)
        for x in (10,20): box(x,9,2,3,cream)
    elif n=="casa de cambio":
        d.ellipse((11,6,20,15),gold,ink)
        box(15,8,2,6,wood)
    elif n=="seguradora":
        d.polygon([(11,7),(20,7),(19,13),(15,16),(12,13)],blue,ink)
        box(15,8,1,6,cream)
    elif n=="peixaria":
        d.ellipse((9,7,19,12),blue,ink)
        d.polygon([(18,10),(22,7),(22,13)],blue,ink)
        box(11,9,1,1,ink)
    elif n=="acougue":
        d.ellipse((11,6,20,13),"#de5140",cream)
        box(13,8,3,3,cream)
    elif n=="loja de tecidos":
        for j in range(4): box(6+5*j,22,4,6,colors[j])
    assert tile.getbbox(), name
    sheet.paste(tile,(idx%16*32,idx//16*32))
sheet.save(out/"art/works.png")
(out/"works.gd").write_text("extends RefCounted\n# Generated by scripts/works.py\nconst NAMES = "+json.dumps(names,ensure_ascii=False,indent=1)+"\n",encoding="utf8")
