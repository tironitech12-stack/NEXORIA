extends RefCounted
# Os dois extremos do vale: a neve a oeste e o deserto a leste. O servidor manda os mesmos
# blocos de sempre (mato, árvore, pedra); é o lugar que diz como eles aparecem.
# Toda a arte daqui é desenhada em código.

const SNOW_END := -128   # colunas menores que esta são neve
const SAND_START := 192  # a partir desta é deserto

const FADE := 48.0       # colunas de passagem entre o mato e a neve (ou a areia)

static func far(col: int) -> bool:
	return col < SNOW_END or col >= SAND_START

# Quanto de neve (col < 64) ou de areia há no bloco, de 0 a 1. Começa ainda no vale.
static func amount(col: int, row: int) -> float:
	var depth := float(-104 - col) if col < 32 else float(col - 168)
	if depth < -8.0:
		return 0.0
	# Manchas irregulares, para a passagem não formar uma linha reta.
	var ripple := sin(row * 0.23 + col * 0.11) * 0.16 + sin(row * 0.071 - col * 0.19) * 0.12
	return clampf(depth / FADE + ripple + (dice(col * 7919 + row) % 100 - 50) * 0.0015, 0.0, 1.0)

# Letras -> cor. Cada linha do desenho tem a largura do sprite.
const INK := {
	"k": "1d2733", "w": "f4f8fc", "s": "c9dbea", "b": "8fb3d1", "g": "3f7a5e", "G": "2c5c49",
	"t": "7a5234", "T": "573a26", "c": "5f9a4a", "C": "3f7236", "p": "d6569a", "y": "f0c45a",
	"o": "d98a3a", "r": "c0492f", "n": "c79a62", "N": "9c7347", "e": "e9d3a4", "d": "5b4636", "a": "9aa6b2",
}
const ART := {
	"pinho_neve": [
		".......w.......", "......wgw......", ".....wgggw.....", "....wsgggsw....", "......ggg......",
		".....wgggw.....", "....wgggggw....", "...wsgggggsw...", "..wssGGGGGssw..", "......gGg......",
		".....wgggw.....", "...wwgggggww...", "..wsgggggggsw..", ".wssGGGGGGGssw.", "......ttT......",
		"......ttT......", ".....wwwww....."],
	"moita_neve": ["....ww....", "..wwggww..", ".wggrgggw.", "wsgggggrsw", ".ssGGGGss."],
	"gelo_tufo": [".w...w.", ".b.w.b.", "bsb.bs.", ".sbsbs.", "wwwwwww"],
	"cacto": [
		"....cC....", "....cC....", ".c..cC....", ".cC.cC..c.", ".cC.cC.cC.", ".cccCC.cC.", "..CCcC.cC.",
		"....cCccC.", "....cCCC..", "....cC....", "....cC....", "....cC....", "...NcCN..."],
	"palma": ["...pp.....", "..cccC..p.", "..cCcC.cc.", "..cccCcCcC", ".p.cCc.ccC", "cccCcCcCC.", "cCcC.cC...", ".cCC.cC...", "...NNN...."],
	"moita_seca": ["n..N...n", ".n.n..N.", "N.nNn.n.", ".NnnNnN.", "..NNNN.."],
	"palmeira": [
		"..cc.....cc..", ".cCCc...cCCc.", "cC..ccccc..Cc", "c...cCyCc...c", "...cCytyCc...", "..cC.ttT.Cc..",
		"..c..ttT..c..", ".....tT......", ".....tT......", "....ttT......", "....ttT......", "....ttT......", "...NNNNN....."],
	"iglu": [
		"........wwwwww..........", ".....wwwsssbsswww.......", "...wwsssbsssbsssbww.....", "..wsbsssbsssbsssbssw....",
		".wssbbbbbbbbbbbbbbbsw...", ".wsssbsssbsssbsssbssww..", "wsbsssbsssbsssbsssbssww.", "wbbbbbbbbbbbbbbkkkkbbbw.",
		"wsssbsssbsssbsskkkkkssw.", "wsssbsssbsssbsskkkkkssw.", "bbbbbbbbbbbbbbbkkkkkbbbb"],
	"osso": ["w......w", "ww.ww.ww", ".wwwwww.", "ww.ww.ww"],
	"camelo": [
		"........................", "................nn......", "...............nnkn.....", ".......nn......nnnnn....",
		"......nnnn.nn..nn.......", ".....nnnnnnnnn.nn.......", "..nnnnnnnnnnnnnnn.......", ".nnnnnnnnnnnnnnn........",
		".N.nnnnnnnnnnnnn........", "...NNNNNNNNNNNN.........", "...nN.nN...nN.nN........", "...nN.nN...nN.nN........",
		"...nN.nN...nN.nN........", "...dd.dd...dd.dd........"],
	"escorpiao": ["..oo........", ".o..o.......", ".o..........", ".oo.....oo..", "..ooooooo.o.", "..oookooo...", "..o.o.o.ooo.", ".o.o.o....o."],
	"urso": [
		"....................", "..............ww.ww.", ".....wwwwww...wwwww.", "...wwwwwwwwwwwwkwwk.", "..wwwwwwwwwwwwwwwwww",
		".wwwwwwwwwwwwwwssss.", ".wwwwwwwwwwwwwss....", ".swwwwwwwwwwwws.....", ".swww.ssss.wwws.....", ".sww..ss...sww......", ".ddd.......ddd......"],
	"pinguim": ["...kkk..", "..kkkkk.", "..kwkwk.", "..kkkyyy", ".kkwwk..", "kkwwwwk.", "kkwwwwkk", "k.wwwwk.", ".kwwwwk.", "..kkkk..", ".yy..yy."],
	"yeti": [
		"........wwwwww........", "......wwwwwwwwww......", ".....wwbbbbbbbbww.....", ".....wbbkbbbbkbbw.....", ".....wbbbbbbbbbbw.....",
		"...wwwwbbkkkkbbwwww...", "..wwwwwwbwwwwbwwwwww..", ".wwwwwwwwwwwwwwwwwwww.", "wwwsswwwwwwwwwwwwsswww", "wwws.swwwwwwwwwws.swww",
		"www..wwwwwwwwwwww..www", "wws..wwwwwwwwwwww..sww", "bb...swwwwssswwww...bb", ".....wwwws..swwww.....", ".....wwww....wwww.....",
		"....swwww....wwwws....", "....bbbbb....bbbbb...."],
}

static func load_art(art: Dictionary):
	for name in ART:
		var rows: Array = ART[name]
		var img := Image.create(rows[0].length(), rows.size(), false, Image.FORMAT_RGBA8)
		for y in rows.size():
			for x in mini(rows[y].length(), img.get_width()):
				if INK.has(rows[y][x]):
					img.set_pixel(x, y, Color(INK[rows[y][x]]))
		art[name] = ImageTexture.create_from_image(img)

static func dice(i: int) -> int:
	return absi(hash(i)) % 1000

# Chão de um bloco dos extremos.
static func ground(c: CanvasItem, i: int, k: int, p: Vector2, col: int, row: int):
	var rect := Rect2(p - Vector2(12, 12), Vector2(24, 24))
	var snow := col < SNOW_END
	var n := dice(i)
	if k == 1 or k == 23:
		c.draw_rect(rect, Color("bfe3f2") if snow and k == 1 else (Color("2a6f9c") if snow else Color("1f8fa8")))
		if n < 180:
			c.draw_line(p + Vector2(-7, n % 9 - 4), p + Vector2(5, n % 7 - 3), Color(1, 1, 1, 0.7), 1)
		return
	var full := amount(col, row)
	var base := Color("e9f1f8") if snow else Color("e3bf7a")
	var grass := Color("477f3f") if snow else Color("7f9a47")
	base = grass.lerp(base, full)
	c.draw_rect(rect, base.darkened((n % 7) * 0.006))
	if full < 0.9 and n % 3 == 0:
		c.draw_rect(Rect2(p + Vector2(n % 13 - 8, n % 11 - 6), Vector2(9, 5)), grass.lerp(Color("e9f1f8") if snow else Color("e3bf7a"), minf(full + 0.45, 1.0)))
	# Montes de neve e dunas seguem o terreno, sem costura entre blocos.
	if posmod(row * 3 + int(sin(col * 0.35) * 5), 11) < 2:
		c.draw_rect(Rect2(p + Vector2(-12, n % 5 - 2), Vector2(24, 2)), base.darkened(0.07))
	if n < 260:
		c.draw_rect(Rect2(p + Vector2(n % 19 - 9, (n / 19) % 19 - 9), Vector2(2, 1)), Color("b9cfe3") if snow else Color("b98f55"))
	if k == 24:
		var rock := Color("7d8a9c") if snow else Color("a9603a")
		c.draw_rect(rect, rock.darkened(0.22 + (n % 5) * 0.03))
		c.draw_rect(Rect2(p + Vector2(n % 13 - 9, n % 11 - 7), Vector2(8, 5)), rock.darkened(0.05))

# Picos grandes e espaçados sobre a base de rocha, pintados depois de todo o chão do pedaço.
static func peak(c: CanvasItem, i: int, p: Vector2, col: int, row: int):
	if posmod(col * 2 + row * 5, 7) > 1:
		return
	var snow := col < SNOW_END
	var n := dice(i)
	var rock := Color("8794a8") if snow else Color("b86a40")
	var high := 40.0 + n % 34
	var wide := 26.0 + n % 14
	var base := p + Vector2(n % 11 - 5, 12)
	var top := base + Vector2(n % 17 - 8, -high)
	var left := base + Vector2(-wide, 0)
	var right := base + Vector2(wide, 0)
	c.draw_colored_polygon(PackedVector2Array([left, top, right]), rock)
	c.draw_colored_polygon(PackedVector2Array([top, right, base + Vector2(5, 0)]), rock.darkened(0.3))
	c.draw_polyline(PackedVector2Array([left, top, right]), rock.darkened(0.45), 1.0)
	if snow:
		c.draw_colored_polygon(PackedVector2Array([top.lerp(left, 0.38), top, top.lerp(right, 0.38), top + Vector2(0, high * 0.25)]), Color("f4f8fc"))
	else:
		for band in [0.35, 0.62]:
			c.draw_line(top.lerp(left, band), top.lerp(right, band), rock.lightened(0.16), 2.0)

# Neve ou areia que vai tomando o chão do vale antes da serra.
static func creep(c: CanvasItem, p: Vector2, col: int, row: int):
	var full := amount(col, row)
	if full <= 0.02:
		return
	var color := Color("e9f1f8") if col < 32 else Color("e3bf7a")
	var n := dice(col * 31 + row * 977)
	c.draw_rect(Rect2(p - Vector2(12, 12), Vector2(24, 24)), Color(color, full * 0.55))
	for j in int(full * 4.0):
		var at := p + Vector2((n * (j + 3)) % 17 - 11, (n * (j + 7)) % 19 - 10)
		c.draw_rect(Rect2(at, Vector2(7 + j % 2 * 3, 4)), Color(color, 0.85))

# Neve caindo: flocos presos ao mundo, cada um no seu ritmo.
static func snowfall(c: CanvasItem, view: Rect2, clock: float, calm: bool):
	var step := 96.0 if calm else 52.0
	if view.position.x > -104 * 24:
		return
	for gy in range(floori(view.position.y / step), floori(view.end.y / step) + 1):
		for gx in range(floori(view.position.x / step), mini(floori(view.end.x / step), floori(-104 * 24 / step)) + 1):
			var h := absi(hash(Vector2i(gx, gy)))
			var full := amount(floori(gx * step / 24.0), floori(gy * step / 24.0))
			if (h % 100) / 100.0 > full:
				continue
			var fall := fposmod(clock * (16.0 + h % 17) + h % 211, step)
			var at := Vector2(gx * step + (h / 7) % int(step) + sin(clock * 1.3 + h % 31) * 7.0, gy * step + fall)
			c.draw_rect(Rect2(at.round(), Vector2.ONE * (2.0 + h % 2)), Color(1, 1, 1, 0.9))

# Que planta, pedra ou enfeite nasce no bloco. Vazio: nada.
static func scenery(i: int, k: int, col: int, row: int, oasis: bool) -> String:
	var snow := col < SNOW_END
	# Na passagem as plantas do vale ainda se misturam às de lá.
	if (dice(i * 3 + 1) % 100) / 100.0 > amount(col, row):
		if k == 3:
			return "tree%d" % (dice(i) % 2)
		if k in [0, 5]:
			return "fern" if dice(i) % 9 == 0 else ""
		if k == 2:
			return "bush"
	if k == 3:
		return "pinho_neve" if snow else ("palmeira" if oasis else "cacto")
	if k == 2:
		return "moita_neve" if snow else "palma"
	if k == 5:
		return "gelo_tufo" if snow else "moita_seca"
	if k == 4:
		return "stone"
	if k == 0:
		# Aldeias de iglus em clareiras espaçadas; no deserto, ossos perdidos.
		if snow:
			var block := Vector2i(floori(col / 12.0), floori(row / 14.0))
			if absi(hash(block)) % 5 == 0 and posmod(col, 12) in [3, 8] and posmod(row, 14) == 6:
				return "iglu"
		elif dice(i) < 4:
			return "osso"
	return ""
