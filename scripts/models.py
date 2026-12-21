"""Bonecos 20x29 do NEXORIA: bases, roupas, acessórios e modelos prontos.

Só usa a biblioteca padrão. Rode da raiz: python scripts/models.py [folha.png]
Cada camada é uma lista de linhas de 20 letras; espaço mantém o que está embaixo,
ponto apaga e as demais letras são cores.
"""
import struct
import sys
import zlib
from pathlib import Path

W, H = 20, 29
OUT = Path("apps/client-godot/art/models")

# As cores de h, l, s e t das bases são as que custom.gd troca por pele e cabelo.
BASE = dict(o="271e2a", h="422737", l="7e4541", s="f4b477", t="b36a48",
            c="dc5c33", d="a63d2b", w="ffdf96", b="603736", k="43252b",
            n="8a5a2b", m="5d3a1f", f="d9c3a0", F="a98d6b", g="ffbb49", r="e06136",
            q="6fc7b8", e="f4efe0")

MAN = (3, """
.......ooooo........
......oohhhhoo......
.....ohhlllhhho.....
....ohhllhhhhhho....
....ohhhhhhhhhho....
....ohhhhhhhhhho....
....ohhshsshshho....
....ohssssssssho....
....ohsossssosho....
....ossossssosso....
.....otssssssto.....
......ottssstto.....
.......ootttoo......
......ocwwwwco......
.....owccwwccwo.....
.....oscwccwcso.....
....ostcwccwctso....
....ostcccccctso....
....otsooooootso....
.....oobbbbbboo.....
......obbbbbbo......
......obboobbo......
......otsootso......
......otsootso......
......ooo.ooo.......
""")
WOMAN = (3, """
.......oooooo.......
.....oohhhhhhoo.....
....ohhllhhhhhho....
...ohhllhhhhhhhho...
...ohhlhhhhhhhhho...
...ohhhhhhhhhhhho...
...ohhshhsshsshho...
...ohhsssssssshho...
...ohhsossssoshho...
...ohhsossssoshho...
...ohhtssssssthho...
....ohotsssstoho....
....oooottttoooo....
.....oocwwwwcoo.....
.....oscwccwcso.....
.....osccccccso.....
....otsoccccosto....
....otsoggggosto....
.....ooccccccoo.....
.....occcwwccco.....
.....odccccccdo.....
......otsootso......
......otsootso......
......otsootso......
......ooo..ooo......
""")

HAIR_M = {
    "short": None,
    "long": (9, """
...ohh        hho...
...ohh        hho...
...ohl        lho...
...ohh        hho...
...ohh        hho...
....ohh      hho....
....oho      oho....
.....o        o.....
"""),
    "bald": (3, """
....................
......oooooooo......
.....osssssssso.....
....osssssssssso....
....ossssssssssso...
....osssssssssso....
....ohsssssssshho...
"""),
    "spiky": (1, """
.......o..o..o......
......oho.oho.oo....
.....ohhohhhohho....
.....ohhhhhhhhhoo...
....ohhlllhhhhho....
....ohhlhhhhhhho....
"""),
    "bun": (0, """
........oooo........
.......ohllho.......
.......ohhhho.......
......oohhhhoo......
"""),
}
HAIR_W = {
    "bob": None,
    "long": (12, """
...ohh        hho...
...ohh        hho...
...ohhh      hhho...
...ohh        hho...
...ohl        lho...
...ohh        hho...
...ohh        hho...
....oo        oo....
"""),
    "bun": (0, """
........oooo........
.......ohllho.......
.......ohhhho.......
.......ohhhho.......
"""),
    "braid": (12, """
              hho...
             ohho...
              ollo..
              ohho..
              ollo..
              ohho..
              ogo...
               o....
"""),
    "tail": (4, """
              hhoo..
               hhho.
                hhho
                ohho
                ohho
                ohho
                oho.
                 o..
"""),
}
BEARD = (11, """
                    
     hs      sh     
     ohhhsshhho     
     oohhhhhhoo     
      oohhhhoo      
        ohho        
""")

# Torsos: (homem, mulher). Os números 1 a 3 viram também as roupas da criação.
VEST_M = (16, """
      onwwwwno      
     onnwwwwnno     
     osnmwwmnso     
    ostnnwwnntso    
    ostnmnnmntso    
    otsoggggosto    
""")
VEST_W = (16, """
     oonwwwwnoo     
     osnnwwnnso     
     osnmnnmnso     
    otsonnnnosto    
    otsoggggosto    
     oonnmmnnoo     
     onnnnnnnno     
     ommnmmnmmo     
""")
ROBE_M = (16, """
      oewwwweo      
     oeeewweeeo     
     oeqewweqeo     
    oeeeewweeeeo    
    oseqewweqeso    
    otsoggggosto    
     ooeewweeoo     
      oeewweeo      
      oqqqqqqo      
      oeeeeeeo      
""")
ROBE_W = (16, """
     ooewwwweoo     
     oeeewweeeo     
     oeqewweqeo     
    oeseeeeeeseo    
    osooggggooso    
     ooeeeeeeoo     
     oeeeeeeeeo     
     oqqqqqqqqo     
    oeeeeeeeeeeo    
    oooooooooooo    
""")
FUR_M = (15, """
     ooottttooo     
    offfFffFfffo    
    ofFffFfFffFo    
    offFfnnfFffo    
    osoFfffffoso    
    ostfFfffFtso    
    otsommmmosto    
     ooFffffFoo     
      oFFooFFo      
""")
FUR_W = (15, """
    oooottttoooo    
    offfFffFfffo    
    ofFffFfFffFo    
     osfFnnFfso     
    otsoffffosto    
    otsommmmosto    
     ooffFfFfoo     
     ofFffFffFo     
     oFoFFoFFFo     
""")
APRON_M = (16, """
      osnssnso      
     ossnnnnsso     
     ossnnnnsso     
    ossonmmnosso    
    ostonnnnotso    
    otsoggggosto    
     obnnnnnnbo     
      onnmmnno      
      onnnnnno      
""")
APRON_W = (16, """
     oocnwwncoo     
     osonnnnoso     
     osonnnnoso     
    otsonmmnosto    
    otsoggggosto    
     oonnnnnnoo     
     ocnnmmnnco     
     odnnnnnndo     
""")
SASH_M = (16, """
      ossssgso      
     ossssgdsso     
     osssgdssso     
    ossogdssosso    
    ostogdssotso    
    otsoccccosto    
     oobbccbboo     
      obbccbbo      
""")
SASH_W = (16, """
     ooccccgcoo     
     osccccgcso     
     osoccgcoso     
    otsocgccosto    
    otsonnnnosto    
     oonnmmnnoo     
     onmnmmnmno     
     omomoomomo     
""")
PONCHO_M = (15, """
     ooottttooo     
    occcccccccco    
   occwcwccwcwcco   
   odccccccccccdo   
   oqqqqqqqqqqqqo   
   odccccccccccdo   
    odddddddddddo   
    otobbbbbboto    
""")
PONCHO_W = (15, """
    oooottttoooo    
    occcccccccco    
   occwcwccwcwcco   
   oqqqqqqqqqqqqo   
   odccccccccccdo   
    oddddddddddo    
    otoccccccoto    
     occcwwccco     
     odccccccdo     
""")

HEAD = {
    "band": (9, """
    orrrrrrrrrro    
"""),
    "gold": (8, """
    orrrrrrrrrro    
    oggggggggggo    
"""),
    "feather": (0, """
                o   
               oeo  
              oeqo  
              oeqo  
             oero   
             oro    
"""),
    "flower": (5, """
    ogo             
   ogrgo            
    ogo             
"""),
    "hat": (1, """
      oooooooo      
     onnnnnnnno     
     onnmmmmnno     
     onnnnnnnno     
     orrrrrrrro     
  oonnnnnnnnnnnnoo  
 omnnnnnnnnnnnnnnmo 
  oooooooooooooooo  
"""),
    "hood": (2, """
      oooooooo      
     occcccccco     
    occcccccccco    
   occddddddddcco   
   ocddddddddddco   
   ocdhhhhhhhhdco   
   ocdhhhsshhhdco   
   ocdssssssssdco   
   ocdsossssosdco   
   ocdsossssosdco   
   ocdtsssssstdco   
    ocdottttodco    
"""),
    "horns": (1, """
   oo          oo   
  oeo          oeo  
  oeeo        oeeo  
   oeennnnnnnneeo   
    oonnmnnmnnoo    
    onnnnnnnnnno    
    ommmmmmmmmmo    
"""),
    "paint": (12, """
      r      r      
      rr    rr      
"""),
    "scarf": (4, """
      rrrrrrrr      
     rrwrrwrrwr     
    orrrrrrrrrro    
    orwrrwrrwrro    
    orrrrrrrrrrro   
"""),
}
NECKLACE = (15, """
       g    g       
       qg  gq       
         rr         
""")
BAG = {0: (16, """
           mm       
          mm        
         mm         
        mm          
       mm           
    onnnno          
    onmgno          
    onnnno          
     oooo           
"""), 1: (16, """
           mm       
          mm        
         mm         
        mm          
       mm           
   onnnno           
   onmgno           
   onnnno           
    oooo            
""")}
BOOTS = (25, """
      ommoommo      
      ommoommo      
""")


def layer(grid, patch):
    if patch is None:
        return
    top, text = patch
    for y, row in enumerate(text.strip("\n").split("\n"), top):
        assert y < H and len(row) <= W, (y, row)
        for x, ch in enumerate(row[:W].ljust(W)):
            if ch != " ":
                grid[y][x] = ch


def blank():
    return [["."] * W for _ in range(H)]


def body(woman, *patches):
    grid = blank()
    for patch in ((WOMAN if woman else MAN), *patches):
        layer(grid, patch)
    return grid


def pixels(grid, colors):
    pal = {**BASE, **colors}
    return [[(0, 0, 0, 0) if ch in ". " else (*bytes.fromhex(pal[ch]), 255) for ch in row] for row in grid]


def png(rows):
    raw = b"".join(b"\0" + bytes(v for px in row for v in px) for row in rows)
    chunk = lambda tag, data: struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))
    size = struct.pack(">IIBBBBB", len(rows[0]), len(rows), 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", size) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")


SKIN = [dict(s="f4b477", t="b36a48"), dict(s="b76d46", t="7c4236"), dict(s="ffd09a", t="d08a5b"), dict(s="814335", t="5a2c26")]
HAIR = dict(brown=dict(h="59302a", l="8a5340"), black=dict(h="242131", l="50415b"), red=dict(h="a34322", l="d96b37"),
            blond=dict(h="c98a35", l="f0c264"), grey=dict(h="8f959c", l="d5dade"))


def look(skin, hair, **cloth):
    return {**SKIN[skin], **HAIR[hair], **cloth}


# nome do arquivo: (mulher?, camadas, cores)
MODELS = {
    "h1": (0, [VEST_M, HEAD["feather"], BOOTS], look(1, "black", w="7fa05a")),
    "h2": (0, [BEARD, APRON_M, HEAD["band"], BOOTS], look(0, "red", r="c8412f", b="3f5a6b")),
    "h3": (0, [HAIR_M["long"], BEARD, ROBE_M], look(2, "grey", e="d9d2c2", q="5a7fae", w="f4efe0")),
    "h4": (0, [PONCHO_M, HEAD["hat"]], look(1, "brown", c="5c8a4a", d="3d6338", q="e9b64d")),
    "h5": (0, [HAIR_M["bald"], BEARD, APRON_M, BOOTS], look(3, "grey", n="6a4a3a", m="432c24", b="3a3448")),
    "h6": (0, [VEST_M, BAG[0], HEAD["scarf"], BOOTS], look(2, "blond", w="e8dcc0", n="4f6f8f", m="35506d", r="3d8a80")),
    "h7": (0, [ROBE_M, HEAD["hood"], NECKLACE], look(3, "black", c="7b5597", d="523a6e", e="cdb7dc", q="8f62b0", w="f1e3ff")),
    "h8": (0, [HAIR_M["spiky"], SASH_M, HEAD["paint"], BOOTS], look(1, "black", c="b83a2e", d="7c261f", r="e8e0d0")),
    "m1": (1, [HAIR_W["long"], APRON_W, HEAD["flower"]], look(0, "brown", c="6f9a4e", d="4c7038")),
    "m2": (1, [HAIR_W["tail"], VEST_W, HEAD["band"], BOOTS], look(1, "black", w="6e8f4a", r="d9a441")),
    "m3": (1, [HAIR_W["braid"], PONCHO_W], look(2, "red", c="b5476a", d="82304c", q="f1c85b")),
    "m4": (1, [ROBE_W, HEAD["hood"], NECKLACE], look(2, "brown", c="4c8f8a", d="2f6562", e="d8ebe0", q="4c8f8a")),
    "m5": (1, [HAIR_W["bun"], ROBE_W, NECKLACE], look(3, "grey", e="b98a5e", q="7c4a33", w="f1d9a8")),
    "m6": (1, [VEST_W, BAG[1], HEAD["hat"], BOOTS], look(0, "blond", w="efe3c6", n="9a6b3c", m="6b4527", r="3f7fa6")),
    "m7": (1, [HAIR_W["long"], APRON_W, HEAD["scarf"]], look(3, "black", c="e0a04a", d="ab6f2c", r="c2553a", n="d8c4a4", m="a58b68")),
    "m8": (1, [HAIR_W["braid"], SASH_W, HEAD["horns"], BOOTS], look(2, "blond", c="8c3438", d="5d2126", e="efe6d0")),
}
TUNIC = [("dc5c33", "a63d2b"), ("2e8c97", "1f636e"), ("905591", "663a69"), ("508547", "386132")]


def sheet(path, sprites, scale=10, columns=8):
    rows = -(-len(sprites) // columns)
    canvas = [[(92, 140, 78, 255)] * (columns * W * scale) for _ in range(rows * H * scale)]
    for i, sprite in enumerate(sprites):
        for y in range(H * scale):
            for x in range(W * scale):
                px = sprite[y // scale][x // scale]
                if px[3]:
                    canvas[i // columns * H * scale + y][i % columns * W * scale + x] = px
    Path(path).write_bytes(png(canvas))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    made = {}
    for i, (c, d) in enumerate(TUNIC):
        made[f"mulher{i}"] = pixels(body(1, HEAD["gold"]), dict(c=c, d=d))
    for woman, sets in ((0, (VEST_M, ROBE_M, FUR_M)), (1, (VEST_W, ROBE_W, FUR_W))):
        for i, patch in enumerate(sets, 1):
            grid = blank()
            layer(grid, patch)
            made[f"roupa{woman}{i}"] = pixels(grid, {})
        for i, patch in enumerate((NECKLACE, HEAD["feather"], BAG[woman]), 1):
            grid = blank()
            layer(grid, patch)
            made[f"acessorio{woman}{i}"] = pixels(grid, {})
    for name, (woman, patches, colors) in MODELS.items():
        made[name] = pixels(body(woman, *patches), colors)
        used = {px for row in made[name] for px in row if px[3]}
        assert len(used) <= 15, (name, len(used))
    for name, rows in made.items():
        (OUT / f"{name}.png").write_bytes(png(rows))
    if len(sys.argv) > 1:
        sheet(sys.argv[1], [made[n] for n in MODELS] + [r for n, r in made.items() if n not in MODELS])


main()
