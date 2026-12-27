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
	"m": "7b5238", "M": "573724", "f": "f28cb1", "F": "d4587f", "l": "c3cbd5", "x": "e8843a", "h": "f1e8d2",
	"q": "8fbf5a", "Q": "5f8a36", "u": "58c7d8", "U": "9a78d8", "v": "7ff0c0",
}
const ART := {
	"pedra_neve": ["....wwww....", "..wwwwwwww..", ".wwasssaaww.", ".aaaaaaaaaa.", "addaaaaadda.", ".dddddddddd."],
	"pedra_areia": ["............", "....eeee....", "..eennnnee..", ".ennnnnnNNe.", ".nnnnNNNNNN.", "..NNNNNNNN.."],
	"pedra_vermelha": ["....oooo....", "...orrrro...", "..orrrrrro..", ".rrrrrrMMrr.", ".rrMMMMMMMM.", "..MMMMMMMM.."],
	"morsa": ["................", "...........MMM..", "..........MmmmM.", ".....MMMMMmzmmM.", "...MMmmmmmmmmddd", "..MmmmmmmmmmmhMh",
		".MmmmmmmmmmmMh.h", "MmmmmmmmmmmMMh.h", "MMMMMMMMMMMMM..."],
	"foca": ["..............", "........llll..", ".......llzllz.", "......llllllll", "..llllllllll..", ".lllllllllll..", "aaaaaaaaaaa...", "a.a....aa....."],
	"alce": [
		".........T..T..T..", "........TtT.tTTtT.", ".........ttttttt..", "...........tt.....", "..........MmmM....", ".MMMMMMMMMmzmmM...",
		"MmmmmmmmmmmmmmMM..", "MmmmmmmmmmmmM.....", "Mmmmmmmmmmmm......", ".MmmMMMMmmM.......", ".MM.MM..MM.MM.....", ".MM.MM..MM.MM.....", ".kk.kk..kk.kk....."],
	"lobo": [".............a.a", ".............aaa", "aa..........aaza", ".aa..aaaaaaaaaak", "..aaaaaaaaaaallk", "...aaaaaaaaall..", "...alllllllal...",
		"...a.a.....a.a..", "...a.a.....a.a.."],
	"raposa": ["...........w.w..", "...........www..", "ww........wwwzw.", "wwww.....wwwwwwk", ".wwwwwwwwwwwww..", "..wwwwwwwwwwl...", "....w.w...w.w...", "....l.l...l.l..."],
	"coruja": [".w....w.", ".wwwwww.", "wwywwyww", "wwkwwkww", "awwoowwa", "awwwwwwa", ".awwawa.", "..awwa..", "..o..o.."],
	"mamute": [
		"......................", "........MMMMMM........", ".....MMMmmmmmmMMM.....", "...MMmmmmmmmmmmmmMM...", "..MmmmmmmmmmmmmmzmmM..",
		".MmmmmmmmmmmmmMmmmmmM.", "MmmmmmmmmmmmmMMmmmmmmm", "MmmmmmmmmmmmmMMmmhhmmm", "MmmmmmmmmmmmmmmmhhMmmm", ".MmmmmmmmmmmmmmhhM.mm.",
		".MMmmmMMMMmmmMMhh..mm.", ".MMM.MMM..MMM.MMhhhmm.", ".MMM.MMM..MMM.MMM.mm..", ".ddd.ddd..ddd.ddd....."],
	"cobra": ["..........qq..", ".........qqzqr", ".........qq..r", "..qqq....qq...", ".qQ.qq..qQq...", "qQ...qqqqQ....", "q.....qQQ....."],
	"feneco": ["........n....n", "........nn..nn", "........nennen", "nn.......nnnn.", "nnn.....nnzznk", ".nnnnnnnnnnnn.", "...nnnnnnnnee.", "...n.n...n.n.."],
	"lagarto": ["............QQ..", "...Q...Q...QqzQ.", "....Q..Q...Qqqqo", "Q...qqqqqqqqqq..", ".QQQqoqqoqqqq...", "....Q..Q...Q....", "...Q...Q....Q..."],
	"abutre": [".............rr.", "............rrzr", "............rroo", "..ddddd....ww...", ".ddddddddddww...", "ddddddddddddd...", "d.dddddddddd....",
		"...ddddddd......", ".....n..n.......", "....nn.nn......."],
	"flamingo": ["........ff.", ".......ffzf", ".......ff.k", ".......ff..", "........ff.", "...FFFFFff.", ".FffffffF..", "FFfffffF...",
		"..FFFFF....", "....F.F....", "....F..F...", "....F......", "...FF......"],
	"crocodilo": ["..................QQ....", "......Q.Q.Q.Q....QzqQ...", "....QQqQqQqQqQQQQqqqqqqQ", "..QqqqqqqqqqqqqqqqqwwwwQ",
		"QQqqqqqqqqqqqqqqQQQQQQQ.", "Q...QQ.QQ....QQ.QQ......"],
	"gazela": ["...........d.d..", "...........d.d..", "............dd..", "...........nnn..", "..........nnzn..", "w.........nnnnk.", "wnnnnnnnnnnn....",
		"wnnnnnnnnnn.....", ".wwwwwwwwww.....", "..n.n...n.n.....", "..n.n...n.n.....", "..k.k...k.k....."],
	"suricato": ["..nnn.", ".nzNzn", ".nnnnk", "..eee.", ".neeen", ".neeen", "..eee.", "..nnn.", "..n.n.", "n.n.n.", ".nn..."],
	"avestruz": [".........pp..", "........ezeo.", "........eee..", ".........e...", ".........e...", "..kkkkk..e...", "wkkkkkkkee...",
		"wwkkkkkkk....", ".wkkkkkk.....", "...e...e.....", "...e...e.....", "...e...e.....", "..ee..ee....."],
	"iceberg": [".......w........", "......wws.......", ".....wwssb......", "..w..wsssb..w...", ".wwswwssbbwwsb..", "wwsssssssbbssbb.",
		"wsssssssssbbbbbb", "ssbbbsssbbbbbbbb", ".uuuuuuuuuuuuuu.", "..uu..uuuu..uu.."],
	"cristal_gelo": ["....w.....", "...wsb....", "...wsb..w.", ".w.wsb.wsb", "wsbwsb.wsb", "wsbwsbwsbb", "wsbwsbwsb.", ".bbbbbbbb."],
	"cristal_aurora": [".....v....", "....vvu...", "....vuu..U", "..U.vuu.UU", ".UU.vuu.UU", ".UUUvuuUU.", "..UUvuuU..", "..aaaaaa..", ".aaaaaaaa."],
	"tronco_neve": ["..wwwwwwwwwwww..", ".wwwwwwwwwwwwTe.", "tttttttttttttTee", "TTTTTTTTTTTTTTee", ".TTTTTTTTTTTTTe.", "..ww......www..."],
	"termal": ["....w.....w.....", ".....w...w...w..", "....w.....w.w...", "..aaaaaaaaaaaa..", ".aauuuuuuuuuuaa.", "aauuuvvuuuuuuuaa",
		"auuuuuuuuvvuuuua", "aauuuuuuuuuuuuaa", ".aaauuuuuuuuaaa.", "...aaaaaaaaaa..."],
	"totem": ["..tttt..", ".tyttyt.", ".ttrrtt.", "..tttt..", "TtwttwtT", "TTttttTT", "..trrt..", ".tkttkt.", ".ttyytt.", "..tttt..", "..tttt..", "..TTTT..", ".wwwwww."],
	"treno": ["t...............", "tt..rrrrrr......", ".t.rrrrrrrr..yy.", ".tttttttttttttt.", "..T.T....T.T....", "tTTTTTTTTTTTTTT.", "..............T."],
	"boneco": ["...kkk...", "..kkkkk..", "...www...", "..wkwkw..", "...woo...", "...rrr...", "..wwrww..", "dwwwkwwwd", ".wwwwwww.", "..wwkww..", ".wwwwwww.", "wwwwwwwww", ".sssssss."],
	"buraco_pesca": ["....T........", ".....T.......", "......T......", "...ssssTss...", "..sbbbbbbbs..", "..sbuuuuubs..", "...sbbbbbs...", ".....sss....."],
	"rola": ["..N.nn..", ".nNnNNn.", "nNnn.nNn", "Nn.NNnnN", "nNNn.nNn", ".nnNNNn.", "..nn.n.."],
	"mesa": ["...oooooooo...", "..orrrrrrrro..", "..rrrrrrrrrr..", "...oooooooo...", "...rrrrrrrr...", "....rrrrrr....", "....oooooo....",
		"....rrrrrr....", "...rrrrrrrr...", "...oooooooo...", "..rrrrrrrrrr..", ".rrrrrrrrrrrr.", "NNNNNNNNNNNNNN"],
	"arco": ["......oooooooo......", "....oorrrrrrrroo....", "...orrrrrrrrrrrro...", "..orrrrooooorrrrro..", "..rrrro.....orrrrr..", ".orrro.......orrrro.",
		".rrrr.........rrrrr.", ".oooo.........ooooo.", ".rrrr.........rrrrr.", "rrrrr.........rrrrrr", "NNNNNN.......NNNNNNN"],
	"coluna": ["hhhhhhhh", ".eeeeee.", "..ehee..", "..ehee..", "..ehee..", "..ehee..", "..ehee..", "..ehee..", "..ehee..", "..ehee..", ".eeeeee.", "NNNNNNNN"],
	"coluna_quebrada": ["..e.....", "..eee.e.", "..eheee.", "..ehee..", "..ehee..", "..ehee..", ".eeeeee.", "NNNNNNNN..ehe.", "..........NNN."],
	"obelisco": ["...y...", "..yhe..", "..ehe..", "..ehe..", "..eye..", "..ehe..", "..eye..", "..ehe..", "..ehe..", ".eehee.", ".NNNNN.", "NNNNNNN"],
	"piramide": ["...........y............", "..........yyN...........", ".........eeeNN..........", "........eeeeNNN.........", ".......NNNNNNNNN........",
		"......eeeeeeeNNNN.......", ".....eeeeeeeeNNNNN......", "....NNNNNNNNNNNNNNN.....", "...eeeeeeeeeeeNNNNNN....", "..eeeeeeeeeeeeNNNNNNN...",
		".NNNNNNNNNNNNNNNNNNNNN..", "eeeeeeeeeddeeeeeNNNNNNN.", "eeeeeeeeeddeeeeeNNNNNNNN"],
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
		"............wwwwwwww............",
		"..........wwwwwwwwwwww..........",
		".........wwwkkwwwwkkwww.........",
		".........wwbbbkkkkbbbww.........",
		"........wwbbrkbbbbkrbbww........",
		"........wwbbbbbbbbbbbbww........",
		"......wwwwbbkkkkkkkkbbwwww......",
		"....wwwwwwwbkhwhhwhkbwwwwwww....",
		"..wwwwwwwwwwbkkkkkkbwwwwwwwwww..",
		".wwwwwwwwwwwwwbbbbwwwwwwwwwwwww.",
		"wwwwwwwwwwwwwwwwwwwwwwwwwwwwwwww",
		"wwwwwwwsswwwwwwwwwwwwwwsswwwwwww",
		"wwwwwwss.wssssswwssssssw.sswwwww",
		"wwwwwss..wwsssswwsssswww..sswwww",
		"wwwwws...wwwwwwsswwwwwww...swwww",
		"wwwww....wwwssssssssswww....wwww",
		"wwwww....wwwwwwsswwwwwww....wwww",
		"swwwws...wwssssssssssww...swwwws",
		"bbbbbb...wwwwwwsswwwwww...bbbbbb",
		"bbbbbbb..swwwwwwwwwwwws..bbbbbbb",
		"bbkbkbb..wwwwwwsswwwwww..bbkbkbb",
		".........wwwwww..wwwwww.........",
		"........swwwwww..wwwwwws........",
		"........wwwwwws..swwwwww........",
		"........swwwww....wwwwws........",
		".......bbbbbbbb..bbbbbbbb.......",
		".......bkbbkbbk..kbbkbbkb.......",
	],
}

static func load_art(art: Dictionary):
	for name in ART:
		var rows: Array = ART[name]
		var img := Image.create(rows[0].length(), rows.size(), false, Image.FORMAT_RGBA8)
		for y in rows.size():
			for x in mini(rows[y].length(), img.get_width()):
				if INK.has(rows[y][x]):
					img.set_pixel(x, y, Color(INK[rows[y][x]]))
		if name == "yeti": # contorno: branco sobre neve sumiria
			img = outline(img, Color("4d6a8c"))
		art[name] = ImageTexture.create_from_image(img)
	blot = FastNoiseLite.new()
	blot.seed = 4127
	blot.frequency = 0.07
	for v in VARIANTS:
		hills["neve%d" % v] = mountain(101 + v * 13, true)
		hills["rocha%d" % v] = mountain(707 + v * 17, false)

static func outline(src: Image, color: Color) -> Image:
	var out := Image.create(src.get_width() + 2, src.get_height() + 1, false, Image.FORMAT_RGBA8)
	out.blit_rect(src, Rect2i(Vector2i.ZERO, src.get_size()), Vector2i(1, 1))
	var base := out.duplicate() as Image
	for y in base.get_height():
		for x in base.get_width():
			if base.get_pixel(x, y).a > 0.0:
				continue
			for d: Vector2i in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
				var q := Vector2i(x, y) + d
				if q.x >= 0 and q.y >= 0 and q.x < base.get_width() and q.y < base.get_height() and base.get_pixel(q.x, q.y).a > 0.0:
					out.set_pixel(x, y, color)
					break
	return out

static var disc_tex: Texture2D

static func disc(c: CanvasItem, at: Vector2, r: float, color: Color):
	if disc_tex == null:
		c.draw_circle(at, r, color)
		return
	c.draw_texture_rect(disc_tex, Rect2(at - Vector2(r, r), Vector2(r, r) * 2.0), false, color)

static func dice(i: int) -> int:
	return absi(hash(i)) % 1000

# Cada extremo tem quatro áreas, de norte a sul, com chão, plantas, construções e bichos só dela.
const ZONES := ["Geleira Azul", "Taiga Branca", "Fontes da Aurora", "Aldeias de Gelo",
	"Mar de Dunas", "Cânion Vermelho", "Oásis Esmeralda", "Ruínas do Sol"]
const SOIL := ["cfe6f7", "e6eef2", "dfe7e4", "f3f6fa", "e8c57e", "d38a5c", "cbbd74", "d9c8a2"]
# Bichos de cada área: [figura, quantos andam juntos, tamanho]
const FAUNA := [
	[["morsa", 2, 1.9], ["foca", 3, 1.6], ["morsa", 1, 2.1]],
	[["alce", 1, 2.4], ["lobo", 3, 1.7], ["coruja", 1, 1.5]],
	[["mamute", 2, 2.6], ["raposa", 1, 1.6], ["coruja", 1, 1.5]],
	[["pinguim", 5, 1.5], ["foca", 2, 1.6], ["lobo", 2, 1.7]],
	[["camelo", 2, 1.9], ["cobra", 1, 1.5], ["feneco", 2, 1.3]],
	[["abutre", 2, 1.7], ["lagarto", 2, 1.4], ["cobra", 1, 1.5]],
	[["flamingo", 4, 1.7], ["crocodilo", 1, 2.0], ["gazela", 3, 1.7]],
	[["suricato", 4, 1.3], ["escorpiao", 2, 1.2], ["avestruz", 2, 1.9]],
]

static func zone(col: int, row: int) -> int:
	# A divisa entre as áreas serpenteia.
	var at := row + sin(col * 0.13) * 14.0 + sin(col * 0.047 + row * 0.02) * 10.0
	return clampi(int(at / 160.0), 0, 3) + (0 if col < 32 else 4)

# Chão de um bloco dos extremos.
# Traço como retângulo girado: entra no mesmo lote de desenho do chão (draw_line não entra).
static func stroke(c: CanvasItem, a: Vector2, b: Vector2, color: Color, width: float):
	var origin: Vector2 = -(c as Node2D).position
	var way := b - a
	c.draw_set_transform(origin + a, way.angle(), Vector2.ONE)
	c.draw_rect(Rect2(0.0, -width / 2.0, way.length(), width), color)
	c.draw_set_transform(origin)

static func ground(c: CanvasItem, i: int, k: int, p: Vector2, col: int, row: int):
	var rect := Rect2(p - Vector2(12, 12), Vector2(24, 24))
	var snow := col < SNOW_END
	var n := dice(i)
	if k == 1 or k == 23:
		c.draw_rect(rect, Color("bfe3f2") if snow and k == 1 else (Color("2a6f9c") if snow else Color("1f8fa8")))
		if n < 180:
			stroke(c, p + Vector2(-7, n % 9 - 4), p + Vector2(5, n % 7 - 3), Color(1, 1, 1, 0.7), 1)
		return
	var full := amount(col, row)
	var area := zone(col, row)
	var base := Color(SOIL[area])
	var grass := Color("477f3f") if snow else Color("7f9a47")
	base = grass.lerp(base, full)
	c.draw_rect(rect, base.darkened((n % 7) * 0.006))
	if full < 0.9 and n % 3 == 0:
		c.draw_rect(Rect2(p + Vector2(n % 13 - 8, n % 11 - 6), Vector2(9, 5)), grass.lerp(Color("e9f1f8") if snow else Color("e3bf7a"), minf(full + 0.45, 1.0)))
	# Manchas grandes: lençóis de gelo, terra morna, lagoas, fendas.
	var spot := blot.get_noise_2d(col, row)
	if full > 0.9 and spot > 0.22:
		var edge := spot < 0.27
		match area:
			0: c.draw_rect(rect, Color("e2f4ff") if edge else Color("9fd2ee").darkened((n % 5) * 0.008))
			1: c.draw_rect(rect, Color("dbe3dc") if edge else Color("c3d0c4"))
			2: c.draw_rect(rect, Color("bfc8a8") if edge else Color("9fae82").darkened((n % 5) * 0.012))
			3: c.draw_rect(rect, Color("dfe6ee") if edge else Color("c9d5e2")) # neve pisada
			4: c.draw_rect(rect, base.lightened(0.07) if edge else base.lightened(0.14))
			5: c.draw_rect(rect, Color("a9562f") if edge else Color("8e4326").darkened((n % 5) * 0.015))
			6: c.draw_rect(rect, Color("e8dca0") if edge else Color("39a7b8").darkened((n % 5) * 0.008))
			7: c.draw_rect(rect, Color("cdb98d") if edge else Color("b8a274"))
		if not edge and n < 120:
			stroke(c, p + Vector2(-6, n % 9 - 4), p + Vector2(4, n % 9 - 6), Color(1, 1, 1, 0.45), 1.0)
	# O detalhe do chão diz em que área se está.
	var at := p + Vector2(n % 15 - 8, (n / 15) % 15 - 8)
	if area == 0 and n % 11 == 0: # rachaduras no gelo
		stroke(c, at, at + Vector2(7, 3), Color("8fc4e4"), 1.0)
		stroke(c, at + Vector2(7, 3), at + Vector2(10, -4), Color("8fc4e4"), 1.0)
	elif area == 1 and n % 9 == 0: # agulhas de pinheiro
		stroke(c, at, at + Vector2(3, -2), Color("7b8a6a"), 1.0)
	elif area == 2 and n % 13 == 0: # terra morna aparecendo
		disc(c, at, 3.0 + n % 3, Color("a9b89a"))
	elif area == 4 and posmod(row + int(sin(col * 0.6) * 2), 4) == 0: # ondas de areia
		stroke(c, p + Vector2(-12, n % 3), p + Vector2(12, -(n % 3)), base.lightened(0.14), 1.0)
	elif area == 5 and posmod(row, 5) == 0: # camadas de pedra vermelha
		c.draw_rect(Rect2(p + Vector2(-12, n % 4), Vector2(24, 2)), Color("b86a45"))
	elif area == 6 and n % 4 == 0: # capim do oásis
		stroke(c, at, at + Vector2(-2, -4), Color("6e9a46"), 1.0)
		stroke(c, at, at + Vector2(2, -5), Color("86b055"), 1.0)
	elif area == 7 and posmod(col, 13) < 6 and posmod(row, 15) < 5 and n % 3 != 0: # calçamento quebrado
		var slab := Rect2(p - Vector2(11 - n % 3, 11 - n % 4), Vector2(19 + n % 4, 18 + n % 5))
		c.draw_rect(slab, Color("c3b08a").darkened((n % 6) * 0.02))
		stroke(c, slab.position, slab.position + Vector2(slab.size.x, 0), Color("e6d7b4"), 1.0)
		stroke(c, slab.position + Vector2(0, slab.size.y), slab.end, Color("8f7d5a"), 1.0)
	# Montes de neve e dunas seguem o terreno, sem costura entre blocos.
	if posmod(row * 3 + int(sin(col * 0.35) * 5), 11) < 2:
		c.draw_rect(Rect2(p + Vector2(-12, n % 5 - 2), Vector2(24, 2)), base.darkened(0.07))
	if n < 260:
		c.draw_rect(Rect2(p + Vector2(n % 19 - 9, (n / 19) % 19 - 9), Vector2(2, 1)), Color("b9cfe3") if snow else Color("b98f55"))
	if k == 24:
		var rock := Color("7d8a9c") if snow else Color("a9603a")
		c.draw_rect(rect, base.lerp(rock, 0.55).darkened((n % 5) * 0.015))

# Uma montanha por célula de 5 x 4 blocos, de tamanhos bem diferentes; o resto é pedregal.
static func peak(c: CanvasItem, i: int, p: Vector2, col: int, row: int):
	# A pedrinha do bloco sai aqui, junto das outras figuras: no meio do chão ela partia o lote.
	var d := dice(i)
	var stone := Color("7d8a9c") if col < SNOW_END else Color("a9603a")
	disc(c, p + Vector2(d % 15 - 8, (d / 15) % 15 - 8), 2.0 + d % 4, stone.darkened(0.1))
	var cell := Vector2i(floori(col / 5.0), floori(row / 4.0))
	var h := absi(hash(cell * 17))
	if posmod(col, 5) != 1 + h % 3 or posmod(row, 4) != 1 + (h / 3) % 2:
		# Matacões soltos entre os picos.
		var n := dice(i)
		if n < 90:
			var rock := Color("8d99ad") if col < SNOW_END else Color("a85f3c")
			var at := p + Vector2(n % 11 - 5, n % 7)
			disc(c, at, 5.0 + n % 4, rock.darkened(0.3))
			disc(c, at + Vector2(-1.5, -2), 3.5 + n % 3, rock.lightened(0.08))
		return
	var tex: Texture2D = hills[("neve" if col < SNOW_END else "rocha") + str((h / 7) % VARIANTS)]
	var sizes: Array[float] = [0.7, 0.9, 1.0, 1.15, 1.55]
	var dims: Vector2 = tex.get_size() * sizes[(h / 11) % 5]
	if h % 2 == 0:
		dims.x *= 1.2
	var foot := p + Vector2(h % 15 - 7, 16)
	c.draw_texture_rect(tex, Rect2((foot - Vector2(dims.x / 2, dims.y)).round(), dims), false)

const VARIANTS := 9
static var hills := {}
static var blot: FastNoiseLite

# Uma montanha desenhada ponto a ponto: cristas tortas, face de luz e de sombra, estrias,
# capa de neve escorrendo (ou camadas de pedra) e pedras soltas no pé.
static func mountain(seed_: int, snowy: bool) -> ImageTexture:
	var noise := FastNoiseLite.new()
	noise.seed = seed_
	noise.frequency = 0.09
	var rng := RandomNumberGenerator.new()
	rng.seed = seed_
	var wide := 104
	var tall := 84
	var img := Image.create(wide, tall, false, Image.FORMAT_RGBA8)
	var peaks := [Vector2(rng.randi_range(40, 62), rng.randi_range(64, 78))] # x, altura
	peaks.append(Vector2(rng.randi_range(14, 32), rng.randi_range(32, 52)))
	peaks.append(Vector2(rng.randi_range(70, 90), rng.randi_range(28, 56)))
	var slopes := [rng.randf_range(1.35, 1.7), rng.randf_range(1.2, 1.8), rng.randf_range(1.2, 1.8)]
	var rock := Color("7f8aa0") if snowy else Color("b4663f")
	for x in wide:
		var best := 0.0
		var owner := 0
		for k in 3:
			var h: float = peaks[k].y - absf(x - peaks[k].x) * slopes[k]
			if h > best:
				best = h
				owner = k
		best += noise.get_noise_2d(x * 1.7, seed_) * 7.0
		if not snowy and seed_ % 3 == 0: # chapada de topo plano
			best = minf(best * 1.35, peaks[0].y * 0.7 + noise.get_noise_2d(x * 2.0, 5.0) * 3.0)
		best = minf(best, minf(x, wide - 1 - x) * 1.6)
		if best < 1.0:
			continue
		var top := tall - 1 - int(best)
		var summit: float = tall - 1 - peaks[owner].y
		for y in range(maxi(top, 0), tall):
			var down := y - summit
			var ridge: float = peaks[owner].x + noise.get_noise_2d(y * 2.3, seed_ + owner * 40) * 13.0 + down * 0.12
			var lit := x < ridge
			var color := rock.lightened(0.12) if lit else rock.darkened(0.30)
			# Sulcos que descem a encosta.
			var groove := noise.get_noise_2d((x + (y if lit else -y) * 0.7) * 3.1, y * 0.6)
			if groove > 0.22:
				color = color.darkened(0.16)
			elif groove < -0.3:
				color = color.lightened(0.10)
			if snowy:
				var reach: float = peaks[owner].y * 0.42 + noise.get_noise_2d(x * 4.0, owner * 9.0) * 16.0
				if down < reach or (groove < -0.38 and down < reach + 20):
					color = Color("f6fafe") if lit else Color("b7cbe2")
					if groove > 0.3:
						color = color.darkened(0.08)
			else:
				var band := posmod(y + int(noise.get_noise_2d(x * 1.5, 3.0) * 5.0), 13)
				if band < 3:
					color = color.lerp(Color("e2a06a"), 0.55 if lit else 0.25)
				elif band == 3:
					color = color.darkened(0.2)
			color = color.darkened(clampf((y - (tall - 14)) / 60.0, 0.0, 0.2))
			if y == top or (x > 0 and img.get_pixel(x - 1, y).a == 0.0):
				color = rock.darkened(0.55)
			if y > tall - 6 and (x + y * 3) % (tall - y + 1) == 0:
				continue
			img.set_pixel(x, y, color)
	for k in 14: # pedras soltas no pé
		var at := Vector2i(rng.randi_range(6, wide - 9), rng.randi_range(tall - 6, tall - 3))
		for d in [Vector2i(0, 0), Vector2i(1, 0), Vector2i(2, 0), Vector2i(1, -1)]:
			img.set_pixelv(at + d, rock.darkened(0.1) if d.y == 0 else rock.lightened(0.2))
	return ImageTexture.create_from_image(img)

# Os bichos de cada área vivem em bandos pequenos, andando devagar em volta de casa.
static func wildlife(view: Rect2, clock: float, calm: bool, land_at: Callable) -> Array:
	var out := []
	const SPAN := 14 * 24.0
	for gy in range(floori(view.position.y / SPAN), floori(view.end.y / SPAN) + 1):
		for gx in range(floori(view.position.x / SPAN), floori(view.end.x / SPAN) + 1):
			var h := absi(hash(Vector2i(gx, gy) * 31))
			var col := gx * 14 + 3 + h % 8
			var row := gy * 14 + 3 + (h / 8) % 8
			if not far(col) or col < -255 or col > 318 or row < 1 or row > 638 or h % 100 > 74:
				continue
			if not land_at.call(col, row) in [0, 2, 3, 5]:
				continue
			var list: Array = FAUNA[zone(col, row)]
			var kind: Array = list[(h / 64) % list.size()]
			for n: int in range(int(kind[1])):
				var own := h / 7 + n * 977
				var speed := 0.18 + (own % 9) * 0.02
				var turn := clock * speed + own % 62
				var still: bool = calm or kind[0] in ["coruja", "cobra"]
				var at := Vector2(col * 24 + (n % 3) * 34 - 30, row * 24 + (n / 3) * 30 + own % 17)
				if not still:
					at += Vector2(sin(turn) * 40.0, sin(turn * 2.0) * 7.0 - absf(sin(clock * 6.0 + n)) * 1.5)
				out.append([at.y, at, kind[0], kind[2] * 1.3, cos(turn) < 0.0, 0, 0])
	return out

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
	var area := zone(col, row)
	var n := dice(i * 7 + 3)
	if k == 4:
		return "pedra_neve" if snow else ("pedra_vermelha" if area == 5 else "pedra_areia")
	match area:
		0: # geleira: icebergs e cristais
			if k == 3: return "iceberg" if n < 260 else "cristal_gelo"
			if k == 2: return "cristal_gelo"
			if k == 5: return "gelo_tufo"
			if k == 0 and n < 7: return "iceberg"
		1: # taiga: mata fechada de pinheiros
			if k == 3: return "pinho_neve"
			if k == 2: return "moita_neve"
			if k == 5: return "tronco_neve"
			if k == 0 and n < 45: return "pinho_neve"
		2: # águas termais e cristais da aurora
			if k == 3: return "cristal_aurora" if n < 420 else "pinho_neve"
			if k == 2: return "moita_neve"
			if k == 0 and n < 9: return "termal"
			if k == 0 and n < 14: return "cristal_aurora"
		3: # aldeias: iglus em volta de um totem, com trenós e bonecos
			var h := dice(floori(col / 14.0) * 131 + floori(row / 12.0) * 977)
			if h < 650 and k in [0, 2, 3, 5]:
				var x := posmod(col, 14)
				var y := posmod(row, 12)
				if (y == 3 and x in [3, 9]) or (y == 8 and x == 6): return "iglu"
				if y == 6 and x == 6: return "totem"
				if y == 8 and x == 11: return "treno"
				if y == 5 and x == 2: return "boneco"
				if x >= 2 and x <= 11 and y >= 2 and y <= 9: return "" # praça limpa
			if k == 3: return "pinho_neve"
			if k == 2: return "moita_neve"
			if k == 5: return "gelo_tufo"
			if k == 0 and n < 4: return "buraco_pesca"
		4: # dunas: cactos, ossadas, mato rolando
			if k == 3: return "cacto"
			if k in [2, 5]: return "moita_seca"
			if k == 0 and n < 8: return "rola" if n < 5 else "osso"
		5: # cânion: torres e arcos de pedra
			if k == 3: return "mesa" if n < 500 else "cacto"
			if k == 2: return "moita_seca"
			if k == 0 and n < 6: return "arco"
		6: # oásis: palmeiras, juncos, flores
			if k == 3: return "palmeira"
			if k == 2: return "palma"
			if k == 5: return "reed"
			if k == 0 and n < 55: return "flower" if n < 30 else "palma"
		7: # ruínas: colunas, obeliscos, pirâmides
			if k == 3: return "coluna" if n < 420 else ("cacto" if n < 700 else "coluna_quebrada")
			if k == 2: return "moita_seca"
			if k == 0 and posmod(col, 23) == 11 and posmod(row, 29) == 14: return "piramide"
			if k == 0 and n < 6: return "obelisco"
	if oasis and k == 3:
		return "palmeira"
	return ""
