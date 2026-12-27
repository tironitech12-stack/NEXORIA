extends RefCounted
# Biomas do vale: tom do chão, flora parada e o que ela faz quando alguém passa. Só decoração.
# O bioma sai da posição e dos vizinhos (água, serra, areia, caverna): igual para todos e entre sessões.
# Uso (main.gd): load_art, setup, tick, draw_low, draw_high, draw_label; land.gd chama tint e painted.
const Critters = preload("res://critters.gd")
const SIDE := 16
const CELL := 24.0
const VIEW := 32 # pedaço de 16 com 8 blocos de folga de cada lado
const LOW := 24
const TALL := 40
const DAYS_PER_SEASON := 15
const SEASONS := ["primavera", "verão", "outono", "inverno"]

enum { CAMPINA, BREJO, CAMPO, MATA, PINHAL, ENCOSTA, PRAIA, GRUTA, CERRADO }
const NAMES := ["Campina", "Beira de rio", "Campo florido", "Mata fechada", "Bosque de pinheiros", "Encosta pedregosa", "Praia e restinga", "Boca de caverna", "Cerrado"]
const TINTS := [Color(.62, .76, .3, 0), Color(.08, .42, .4, .3), Color(.75, .82, .3, .22), Color(.03, .17, .14, .4), Color(.45, .33, .17, .34), Color(.58, .58, .52, .36), Color(.88, .76, .47, .42), Color(.22, .24, .32, .42), Color(.85, .62, .22, .34)]

# [nome, frase, linha na folha, tipo, flexível, estações em flor (bits: primavera 1, verão 2, outono 4, inverno 8)]
# Tipos: 0 doze figuras paradas; 1 flor (aberta, fechada, só folhas). Alta: linha + 100.
const SPECIES := [
	["Margarida", "Fecha as pétalas quando escurece.", 0, 1, .9, 7],
	["Papoula", "Pétalas finas, abre com o sol.", 1, 1, 1.0, 3],
	["Tulipa", "Aparece na primavera e some no calor.", 2, 1, .9, 9],
	["Lavanda", "O cheiro chama as abelhas.", 3, 1, .8, 7],
	["Miosótis", "Gosta de chão úmido.", 4, 1, .8, 5],
	["Copo-de-leite", "Cresce com os pés no brejo.", 5, 1, .8, 9],
	["Vitória-régia", "Boia no remanso. A flor fecha à noite.", 6, 1, 0.0, 7],
	["Ipomeia", "Trepadeira que abre cedo e fecha tarde.", 7, 1, .3, 7],
	["Ipomeia-da-praia", "Segura a areia no lugar.", 8, 1, .2, 15],
	["Coroa-de-frade", "Cacto baixo. Floresce de noite.", 9, 1, 0.0, 7],
	["Cogumelos", "Nascem da madeira velha. Melhor não provar.", 10, 0, .1, 15],
	["Musgo", "Guarda a água da última chuva.", 11, 0, 0.0, 15],
	["Samambaia", "Vive na sombra da mata.", 12, 0, .8, 15],
	["Bromélia", "Junta água no meio das folhas.", 13, 0, .3, 15],
	["Agulhas de pinheiro", "Forram o chão do bosque.", 14, 0, 0.0, 15],
	["Folhas secas", "A mata troca de roupa.", 15, 0, 0.0, 15],
	["Capim-dourado", "Brilha no sol da tarde.", 16, 0, 1.0, 15],
	["Capim-da-praia", "Aguenta sal e vento.", 17, 0, 1.0, 15],
	["Estrela-do-mar", "A maré deixou aqui.", 18, 0, 0.0, 15],
	["Alga", "Veio com a última onda.", 19, 0, 0.0, 15],
	["Líquen", "Cresce devagar em cima da pedra.", 20, 0, 0.0, 15],
	["Trevo", "Este tem três folhas.", 21, 0, .5, 15],
	["Cipó", "Desce pela pedra atrás de luz.", 22, 0, 0.0, 15],
	["Girassol silvestre", "Baixa a cabeça quando o sol se vai.", 100, 1, .0, 6],
	["Roseira vermelha", "Bonita de ver. Cuidado com o espinho.", 101, 1, .0, 7],
	["Roseira rosa", "As abelhas conhecem o caminho.", 102, 1, .0, 7],
	["Roseira branca", "Fecha em botão ao anoitecer.", 103, 1, .0, 7],
	["Mandacaru", "A flor branca só abre de noite.", 104, 1, .0, 7],
	["Taboa", "Abrigo de sapo e de libélula.", 105, 0, .0, 15],
	["Junco-do-brejo", "Fino demais para trançar.", 106, 0, .0, 15],
	["Tronco caído", "Podre por dentro. Virou casa de cogumelo.", 107, 0, .0, 15],
	["Toco com musgo", "Uma árvore antiga morou aqui.", 108, 0, .0, 15],
	["Pedra com limo", "Escorrega. Presa demais para levar.", 109, 0, .0, 15],
]
enum { DAISY, POPPY, TULIP, LAVENDER, FORGET, CALLA, LILY, VINE, BEACHVINE, MELON, SHROOM, MOSS, FERN, BROMELIA, NEEDLES, LEAVES, GOLD, DUNE, STAR, ALGA, LICHEN, CLOVER, LIANA, SUN, ROSE_R, ROSE_P, ROSE_W, CACTUS, CATTAIL, RUSH, LOG, STUMP, BOULDER }
const BLOOMS := [DAISY, POPPY, TULIP, LAVENDER, FORGET, CALLA, VINE, BEACHVINE, SUN, ROSE_R, ROSE_P, ROSE_W]
# Por bioma: chance de haver algo no bloco (de 100) e o cardápio [baixas], [altas], chance de alta.
# Baixas em ordem de vizinhança: manchas da mesma flor, uma puxando a seguinte.
const MENU := [
	[17, [CLOVER, DAISY, CLOVER, FORGET, DAISY, CLOVER], [ROSE_R, SUN, BOULDER], 5],
	[62, [FORGET, CALLA, MOSS, FORGET, FERN, CALLA], [CATTAIL, RUSH, CATTAIL, RUSH, BOULDER], 40],
	[72, [DAISY, POPPY, LAVENDER, TULIP, DAISY, POPPY, LAVENDER, TULIP], [ROSE_R, SUN, ROSE_P, SUN, ROSE_W], 13],
	[58, [FERN, LEAVES, MOSS, SHROOM, FERN, BROMELIA, LEAVES, FERN], [LOG, STUMP, BOULDER, LOG], 11],
	[52, [NEEDLES, SHROOM, NEEDLES, FERN, NEEDLES, MOSS], [STUMP, LOG, BOULDER], 9],
	[46, [LICHEN, MOSS, LICHEN, GOLD, LAVENDER, LICHEN], [BOULDER, BOULDER, STUMP], 16],
	[42, [DUNE, BEACHVINE, DUNE, BEACHVINE, DUNE], [BOULDER], 0],
	[56, [MOSS, FERN, LICHEN, SHROOM, MOSS, VINE], [BOULDER, LOG, BOULDER, STUMP], 18],
	[50, [GOLD, GOLD, MELON, GOLD, POPPY, BROMELIA, GOLD], [CACTUS, BOULDER, CACTUS, SUN], 13],
]

# O que cada pedaço guarda depois da primeira leitura.
class Patch extends Node2D:
	var life
	func _notification(what):
		if what == NOTIFICATION_PREDELETE and draft != null:
			draft.free()
	var near := PackedByteArray() # por bloco da janela: água, areia e mar, serra, caverna
	var mesh: ArrayMesh
	var plants := []  # baixas: [espécie, pé, coluna, tipo, flexível]
	var tall := []    # altas: [espécie, pé, coluna, bloco]
	var homes := []   # moradas de bichos: [tipo, ponto, ponto de fuga]
	var blooms := PackedVector2Array()
	var stale := true
	var draft: Patch = null # plantio novo, montado em duas metades para não pesar num quadro só
	var win := PackedByteArray()
	var row := 0
	func _draw():
		life.paint_patch(self)

var game
var critters := Critters.new()
var layer := Node2D.new()
var skin := ShaderMaterial.new()
var region := FastNoiseLite.new() # manchas grandes
var pines := FastNoiseLite.new()
var ragged := FastNoiseLite.new() # recorte das bordas
var kinds := PackedByteArray()    # bloco -> 1 água, 2 areia e mar, 3 serra, 4 caverna
var solid := PackedByteArray()    # bloco -> 1 construção, 2 árvore de jazida, 3 recurso pequeno
var sheet: Texture2D
var low_at := Vector2.ZERO
var tall_at := Vector2.ZERO
var figures := {}  # figuras altas com três quadros: [textura, posição base, espécie, coluna]
var bases := {}    # espécie * 16 + coluna -> textura
var vale: Image
var season := -1
var works_seen := []
var works := {}    # pedaço -> blocos com obra
var feet := []     # pontos de quem anda perto: [x, y, força]
var walkers := []  # [ponto, andando, é gente]
var people_moving := false
var trail := {}
var clock := 0.0
var gust := 0.0
var turn := 0
var dark_seen := -1.0
var usec_tick := 0
var usec_draw := 0
var usec_grow := 0
var pointer := Vector2.ZERO
var pointer_age := 9.0
var card := []     # [nome, frase]
var card_at := Vector2.ZERO
var probe := 0.0

func load_art(art: Dictionary):
	art["bioma_baixa"] = load("res://art/bioma/flora_baixa.png")
	art["bioma_alta"] = load("res://art/bioma/flora_alta.png")
	art["bioma_fauna"] = load("res://art/bioma/fauna.png")
	art["tree6"] = load("res://art/bioma/ipe_amarelo.png")
	art["tree7"] = load("res://art/bioma/ipe_rosa.png")

func setup(owner_game):
	game = owner_game
	for n in [region, pines, ragged]:
		n.noise_type = FastNoiseLite.TYPE_SIMPLEX
		n.fractal_type = FastNoiseLite.FRACTAL_NONE
	region.seed = 4021
	region.frequency = .021
	pines.seed = 77
	pines.frequency = .015
	ragged.seed = 913
	ragged.frequency = .19
	kinds.resize(256)
	solid.resize(256)
	for k in [1, 22]:
		kinds[k] = 1
	for k in [23, 25, 37, 58]:
		kinds[k] = 2
	kinds[24] = 3
	for k in range(14, 20):
		kinds[k] = 4
	for k in range(80, 130):
		kinds[k] = 4
	for k in [6, 9, 10, 11, 12, 13, 20, 21, 22]:
		solid[k] = 1
	for k in range(30, 80):
		solid[k] = 3
	for k in [61, 65, 66, 67]:
		solid[k] = 2
	for k in [2, 4, 5, 7, 8]:
		solid[k] = 3
	sheet = whole(game.art.bioma_baixa)
	low_at = corner(game.art.bioma_baixa)
	tall_at = corner(game.art.bioma_alta)
	vale = game.art.vale.get_image()
	if vale.is_compressed():
		vale.decompress()
	skin.shader = preload("res://biomes.gdshader")
	layer.material = skin
	game.land.add_child(layer)
	critters.setup(game, self)
	Prefs.changed.connect(refresh)

static func whole(tex: Texture2D) -> Texture2D:
	return tex.atlas if tex is AtlasTexture else tex

static func corner(tex: Texture2D) -> Vector2:
	return tex.region.position if tex is AtlasTexture else Vector2.ZERO

func refresh():
	for c in game.land.chunks.values():
		if c.bio != null:
			c.bio.stale = true

# ---------------------------------------------------------------- que bioma é este

static func scatter(col: int, row: int) -> int:
	var h := (col * 73856093) ^ (row * 19349663)
	h = ((h ^ (h >> 13)) * 1274126177) & 0x7fffffff
	return h ^ (h >> 15)

# Mata, pinhal, campo ou cerrado, longe de água e pedra. A mata acompanha as mesmas ondas
# com que o servidor plantou as árvores (sim.rs e geography.rs), some antes das emendas do mapa.
func inland(col: int, row: int, edge: float) -> int:
	var wide := region.get_noise_2d(col, row)
	var cold := pines.get_noise_2d(col, row)
	var wood := 0.0
	var seam := minf(absf(col), absf(col - 64))
	if col < 0 or col > 63:
		wood = (sin(col / 7.0 + row / 31.0) + cos(row / 9.0 - col / 18.0)) * .5
	elif row < 64:
		wood = (sin(col / 3.0) + cos(row / 4.0)) * .5
	else:
		wood = (125 * sin(col / 5.0) + 100 * cos(row / 7.0)) / 225.0
	if col >= 0 and col < 64:
		seam = minf(seam, absf(row - 64))
	wood *= minf(1.0, seam / 7.0)
	if cold + (300 - row) / 900.0 + edge > .46 and wood > -.2:
		return PINHAL
	if wood + edge > .42:
		return MATA
	if (row - 300) / 800.0 - cold + edge > .3:
		return CERRADO
	return CAMPO if wide + edge * .7 > -.02 else CAMPINA

func biome(col: int, row: int, near: PackedByteArray, o: int, loose: float) -> int:
	var edge := ragged.get_noise_2d(col, row) * .24 + loose
	var push := edge * 130.0
	if near[o + 1] + push > 62:
		return PRAIA
	if near[o + 3] + push > 34:
		return GRUTA
	if near[o] + push > 40:
		return BREJO
	if near[o + 2] + push > 30:
		return ENCOSTA
	return inland(col, row, edge)

# Consulta avulsa (dica do mouse, testes): bioma de um bloco qualquer já lido.
func biome_at(col: int, row: int) -> int:
	var c = game.land.chunks.get(Vector2i(floori(col / 16.0), floori(row / 16.0)))
	if c == null or c.bio == null or c.bio.near.is_empty():
		return inland(col, row, 0)
	return biome(col, row, c.bio.near, ((posmod(row, 16) + 8) * VIEW + posmod(col, 16) + 8) * 4, 0)

# Espécie de árvore pelo lugar: pinheiro no pinhal, ipê no campo, copa larga na mata. É a mesma
# árvore de antes para o servidor: dá tora do mesmo jeito.
func tree(i: int, col: int, row: int) -> String:
	var old := (i * 17 + i / 64) % 6
	var h := scatter(col, row)
	match inland(col, row, 0):
		PINHAL:
			if h % 10 < 8:
				old = h % 2
		MATA:
			if old < 2 and h % 4 != 0:
				old = 2 + h % 2 * 3
		CERRADO:
			if h % 5 == 0:
				old = 6
		_:
			if h % 11 == 0:
				old = 6 + h / 11 % 2
	return "tree%d" % old

# ---------------------------------------------------------------- leitura de um pedaço

func window(c) -> PackedByteArray:
	var tiles: Array = game.data.tiles
	var out := PackedByteArray()
	var x0: int = c.at.x * SIDE - 8
	var y0: int = c.at.y * SIDE - 8
	var gap := PackedByteArray()
	gap.resize(VIEW)
	gap.fill(255)
	for y in range(y0, y0 + VIEW):
		if y < 0 or y > 639:
			out.append_array(gap)
			continue
		var x := x0
		while x < x0 + VIEW:
			var stop := mini(x0 + VIEW, (floori(x / 64.0) + 1) * 64)
			if x < -256 or x > 319:
				out.append_array(gap.slice(0, stop - x))
			else:
				var i: int = game.tile_id(x, y)
				out.append_array(PackedByteArray(tiles.slice(i, i + stop - x)))
			x = stop
	return out

# Quanto há de água, areia, serra e caverna em volta de cada bloco, borrado pela própria Image.
func survey(c):
	var p := Patch.new()
	p.life = self
	p.use_parent_material = true
	c.bio = p
	layer.add_child(p)
	var win := window(c)
	var raw := PackedByteArray()
	raw.resize(VIEW * VIEW * 4)
	var any := false
	for o in VIEW * VIEW:
		var k := kinds[win[o]]
		if k > 0:
			raw[o * 4 + k - 1] = 255
			any = true
	if any:
		var blur := Image.create_from_data(VIEW, VIEW, false, Image.FORMAT_RGBA8, raw)
		blur.shrink_x2()
		blur.shrink_x2()
		blur.resize(VIEW, VIEW, Image.INTERPOLATE_BILINEAR)
		raw = blur.get_data()
	p.near = raw
	# Tom do chão: um ponto a cada quatro blocos, suavizado com os vizinhos.
	var tones := PackedColorArray()
	var col0: int = c.at.x * SIDE
	var row0: int = c.at.y * SIDE
	for y in range(-1, 6):
		for x in range(-1, 6):
			var o := ((y * 4 + 8) * VIEW + x * 4 + 8) * 4
			var tone: Color = TINTS[biome(col0 + x * 4, row0 + y * 4, raw, o, 0)]
			# No vale pintado a água está na própria figura do chão: o tom some perto dela.
			if row0 < 64 and col0 >= 0 and col0 < 64:
				tone.a *= clampf(1.0 - raw[o] / 110.0, 0, 1)
			tones.append(tone)
	var points := PackedVector2Array()
	var colors := PackedColorArray()
	for y in 5:
		for x in 5:
			var m := y * 7 + x
			points.append(Vector2(col0 + x * 4, row0 + y * 4) * CELL)
			colors.append((tones[m + 8] * 2 + tones[m + 1] + tones[m + 7] + tones[m + 9] + tones[m + 15] + (tones[m] + tones[m + 2] + tones[m + 14] + tones[m + 16]) * .5) / 8.0)
	if corners.is_empty():
		for y in 4:
			for x in 4:
				var a := y * 5 + x
				corners.append_array([a, a + 1, a + 5, a + 1, a + 6, a + 5])
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = points
	arrays[Mesh.ARRAY_COLOR] = colors
	arrays[Mesh.ARRAY_INDEX] = corners
	p.mesh = ArrayMesh.new()
	p.mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
var corners := PackedInt32Array()

# land.gd: por cima do gramado e por baixo de água, areia e serra.
func tint(c):
	if c.bio == null:
		survey(c)
	c.draw_mesh(c.bio.mesh, null)

# land.gd: o pedaço foi repintado. As plantas altas voltam já; as que perderam o lugar saem no refazer.
func painted(c):
	c.bio.stale = true
	for t in c.bio.tall:
		if int(game.data.tiles[t[3]]) == t[4]:
			stand(c, t)

func stand(c, t: Array):
	var tex: Texture2D = figure(t[0], t[2])
	c.objects[posmod(floori(t[1].y / CELL), SIDE)].append([t[1], tex, Rect2(t[1] - Vector2(20, 39), Vector2(TALL, TALL)), false, "bioma", 1.0, false])

# Cada figura alta é uma textura só: trocar o recorte dela muda todas as plantas de uma vez.
func figure(s: int, col: int) -> Texture2D:
	var key := s * 16 + col
	if not bases.has(key):
		var tex := AtlasTexture.new()
		tex.atlas = sheet
		tex.region = Rect2(tall_at + Vector2(col, SPECIES[s][2] - 100) * TALL, Vector2(TALL, TALL))
		bases[key] = tex
		if SPECIES[s][3] == 1:
			tex.region.position.x = tall_at.x + col * 3 * TALL
			figures[key] = [tex, tex.region.position, s, col]
			dark_seen = -1.0
	return bases[key]

# Metade das linhas por chamada; o que está na tela só troca quando a segunda termina.
func grow(c):
	var shown: Patch = c.bio
	if shown.stale or shown.draft == null:
		shown.stale = false
		if shown.draft != null:
			shown.draft.free()
		shown.draft = Patch.new()
		shown.row = 0
		shown.win = window(c)
		for q in works.get(c.at, []):
			shown.win[(q.y - c.at.y * SIDE + 8) * VIEW + q.x - c.at.x * SIDE + 8] = 9
	var p := shown.draft
	var win := shown.win
	var near := shown.near
	var col0: int = c.at.x * SIDE
	var row0: int = c.at.y * SIDE
	var lush: float = [.5, .8, 1.0][Prefs.quality]
	var top := shown.row
	shown.row += SIDE / 2
	for y in range(top, top + SIDE / 2):
		var row := row0 + y
		var first: int = game.tile_id(col0, row)
		for x in SIDE:
			var o := (y + 8) * VIEW + x + 8
			var k := win[o]
			if k != 0 and k != 1 and k != 25 and k != 24 and k != 16:
				continue
			var i := first + x
			var col := col0 + x
			var h := scatter(col, row)
			var luck := (h >> 3) % 100
			var mid := Vector2(col * CELL + 12, row * CELL + 12)
			if k == 1:
				water(p, win, near, o, h, luck, mid, i, lush)
				continue
			if k == 16:
				p.homes.append([Critters.BAT, mid + Vector2(12, -16), mid])
				p.homes.append([Critters.BAT, mid + Vector2(4, -22), mid])
				p.homes.append([Critters.BAT, mid + Vector2(20, -12), mid])
				continue
			if k == 24:
				# Cipó e musgo onde a serra termina.
				if win[o + VIEW] == 0 and luck < 34 * lush:
					put(p, LIANA if luck % 3 else MOSS, mid + Vector2(h % 7 - 3, 12), h)
				elif luck > 95:
					p.homes.append([Critters.LIZARD, mid + Vector2(0, 8), mid])
				continue
			if k == 25:
				shore(p, win, o, h, luck, mid, lush)
				continue
			if (i * 19 + i / 64) % 7 == 0: # aqui já há a flor, moita ou samambaia de antes
				continue
			if luck >= 72 and luck < 94 and luck % 4 != 0:
				continue
			var b := biome(col, row, near, o * 4, ((h >> 9) % 100 - 50) * .0016)
			var menu: Array = MENU[b]
			var wet := win[o - 1] == 1 or win[o + 1] == 1 or win[o - VIEW] == 1 or win[o + VIEW] == 1
			if wet and luck % 4 == 0:
				var sea := Vector2(24 * (int(win[o + 1] == 1) - int(win[o - 1] == 1)), 24 * (int(win[o + VIEW] == 1) - int(win[o - VIEW] == 1)))
				p.homes.append([Critters.FROG, mid, mid + sea])
			if luck >= menu[0] * lush:
				if luck > 97 and b in [CAMPINA, CAMPO, PINHAL]:
					p.homes.append([Critters.BIRD, mid, mid])
				elif luck == 97 or luck == 94:
					p.homes.append([Critters.CRICKET, mid, mid])
				continue
			var root := mid + Vector2((h >> 5) % 13 - 6, (h >> 11) % 12 - 3)
			if not clear_spot(win, o) or not dry(root, i):
				continue
			var tall_luck := (h >> 14) % 100
			if tall_luck < menu[3] + (28 if wet and b == BREJO else 0):
				var s: int = menu[1 + 1][(h >> 7) % menu[2].size()]
				if solid[win[o - VIEW]] == 0 and win[o - VIEW] != 3 and solid[win[o - 1]] == 0 and solid[win[o + 1]] == 0:
					raise(c, p, s, root, h, i, 0)
					continue
			# A mancha escolhe a flor; um empurrão pequeno mistura as bordas.
			var list: Array = menu[1]
			var patch := region.get_noise_2d(col * 3.1 + 500, row * 3.1) * .5 + .5 + ((h >> 17) % 100 - 50) * .0022
			var s: int = list[clampi(int(patch * list.size()), 0, list.size() - 1)]
			put(p, s, root, h)
			if b == CAMPO and (h >> 21) % 100 < 55 * lush:
				put(p, s, mid + Vector2((h >> 6) % 15 - 7, -6 - (h >> 12) % 4), h >> 4)
	if shown.row < SIDE:
		return
	for n in range(0, p.blooms.size(), 5):
		var q := p.blooms[n]
		p.homes.append([Critters.BEE if scatter(int(q.x), int(q.y)) % 3 == 0 else Critters.BUTTERFLY, q, q])
	if not shown.tall.is_empty():
		for row in c.objects:
			for n in range(row.size() - 1, -1, -1):
				if row[n][4] == "bioma":
					row.remove_at(n)
	shown.plants = p.plants
	shown.tall = p.tall
	shown.homes = p.homes
	shown.blooms = p.blooms
	shown.draft = null
	shown.win = PackedByteArray()
	p.free()
	for t in shown.tall:
		stand(c, t)
	shown.queue_redraw()

# Nada em cima de casa, obra ou jazida, nem na porta.
func clear_spot(win: PackedByteArray, o: int) -> bool:
	for dy in range(-1, 4):
		for dx in range(-2, 3):
			var s := solid[win[o + dy * VIEW + dx]]
			if s == 1 or (s == 2 and absi(dx) < 2 and dy >= 0):
				return false
	return win[o + VIEW] < 30 and win[o + VIEW] != 24

# O rio do vale inicial é pintado e não segue os blocos: confere a cor do chão.
func dry(p: Vector2, i: int) -> bool:
	if i >= 4096:
		return true
	for dx in [-7, 0, 7]:
		var c := vale.get_pixel(clampi(int(p.x) + dx, 0, 1535), clampi(int(p.y) - 1, 0, 1535))
		if c.g < c.r * 1.08 or c.b > .45:
			return false
	return true

func soaked(p: Vector2, i: int) -> bool:
	if i >= 4096:
		return true
	for d in [Vector2(-11, 0), Vector2(11, 0), Vector2(0, -8), Vector2(0, 5)]:
		var c := vale.get_pixelv((p + d).clamp(Vector2.ZERO, Vector2(1535, 1535)))
		if c.b < .5 or c.r > .45:
			return false
	return true

func water(p: Patch, win: PackedByteArray, near: PackedByteArray, o: int, h: int, luck: int, mid: Vector2, i: int, lush: float):
	var open := true
	for d in [-1, 1, -VIEW, VIEW]:
		if win[o + d] != 1:
			open = false
	if open and luck > 92:
		p.homes.append([Critters.FISH, mid, mid])
	elif open and luck > 90:
		p.homes.append([Critters.DRAGONFLY, mid, mid])
	# Remanso: perto da margem e em manchas, longe das quedas.
	if near[o * 4] < 236 and luck < 46 * lush and region.get_noise_2d(mid.x * .2, mid.y * .2) > .12:
		for dy in range(-3, 4):
			if (int(mid.y / CELL) + dy) in [114, 208, 302, 396]:
				return
		for d in [-1, 1, -VIEW, VIEW]:
			if win[o + d] == 22:
				return
		var root := mid + Vector2(h % 5 - 2, 6)
		if soaked(root - Vector2(0, 9), i) and (open or i < 4096 or (win[o + VIEW] == 1 and win[o - 1] == 1 and win[o + 1] == 1)):
			put(p, LILY, root, h)

func shore(p: Patch, win: PackedByteArray, o: int, h: int, luck: int, mid: Vector2, lush: float):
	var tide := win[o - 1] == 23 or win[o + 1] == 23 or win[o - VIEW] == 23 or win[o + VIEW] == 23
	if luck > 86:
		p.homes.append([Critters.CRAB, mid, mid])
	if luck >= 34 * lush or not clear_spot(win, o):
		return
	var root := mid + Vector2((h >> 5) % 11 - 5, (h >> 11) % 9 - 1)
	if tide:
		if luck < 16:
			put(p, STAR if luck % 5 == 0 else ALGA, root, h)
	else:
		put(p, BEACHVINE if region.get_noise_2d(mid.x * .12, mid.y * .12) > .1 else DUNE, root, h)

func put(p: Patch, s: int, root: Vector2, h: int):
	var data: Array = SPECIES[s]
	root = root.round()
	var v := (h >> 8) & 0xffff
	if data[3] == 0:
		p.plants.append([s, root, v % 12, 0.0, data[4]])
		return
	if data[5] & (1 << season):
		p.plants.append([s, root, v % 4 * 3, .5, data[4]])
		if s in BLOOMS and p.blooms.size() < 60:
			p.blooms.append(root - Vector2(0, 11))
	else:
		p.plants.append([s, root, v % 4 * 3 + 2, 0.0, data[4]])

func raise(_c, p: Patch, s: int, root: Vector2, h: int, i: int, k: int):
	var v := (h >> 8) & 0xffff
	p.tall.append([s, root.round(), v % (4 if SPECIES[s][3] == 1 else 12), i, k])
	if s in BLOOMS and SPECIES[s][5] & (1 << season):
		p.blooms.append(root - Vector2(0, 20))

func paint_patch(p: Patch):
	var dark := Color(.035, .157, .129, .34 * Prefs.shadow_alpha())
	if dark.a > 0:
		var tex: Texture2D = game.art.shadow
		for t in p.tall:
			var w := 11.0 if t[0] < LOG else 16.0
			p.draw_texture_rect(tex, Rect2(t[1] - Vector2(w, w * .3), Vector2(w * 2, w * .6)), false, dark)
	for q in p.plants:
		var at: Vector2 = q[1] - Vector2(12, 23)
		var lily := 1.0 if q[0] == LILY else 0.0
		# Sem recorte de UV (último argumento): o shader troca de quadro andando na folha.
		# A cor leva os dados da figura ao shader: base e lado (módulo 64), tipo e flexibilidade.
		p.draw_texture_rect_region(sheet, Rect2(at, Vector2(LOW, LOW)), Rect2(low_at + Vector2(q[2], SPECIES[q[0]][2]) * LOW, Vector2(LOW, LOW)), Color(2.0 + fposmod(at.y + LOW, 64) / 64, fposmod(at.x, 64) / 64, q[3] + lily, q[4]), false, false)

# ---------------------------------------------------------------- a cada quadro

# Escuro como o jogo pinta o céu (mesma conta do _draw de main.gd), de 0 a 1.
func darkness() -> float:
	return clampf(-sin((float(game.data.tick) / 1440.0 + .08) * TAU), 0, 1)

func raining() -> bool:
	return bool(game.data.get("weather", [false])[0])

# Vento do cenário, de -1 a 1. Para usar o de outro sistema: biomes.wind_source = ambient.algo
var wind_source := Callable()
func wind() -> float:
	if Prefs.reduced:
		return 0.0
	if wind_source.is_valid():
		return clampf(float(wind_source.call()), -1, 1)
	return sin(clock * .31) * .5 + sin(clock * .83 + 1.7) * .3 + (.35 if raining() else 0.0)

# O vento é o do ambient.gd, quando ele está no jogo.
var linked := false
func link_ambient():
	linked = true
	var ambient = game.get("ambient")
	if ambient == null:
		return
	wind_source = func(): return ambient.breeze / 30.0

func tick(dt: float):
	if not linked:
		link_ambient()
	if game.screen != "world" or game.data.is_empty() or game.data.get("tiles", []).size() != 368640:
		return
	var started := Time.get_ticks_usec()
	clock += dt
	turn += 1
	var now := posmod(int(game.data.tick) / (1440 * DAYS_PER_SEASON), 4)
	if now != season:
		season = now
		refresh()
		for pair in [["tree6", "ipe"], ["tree7", "ipe"]]:
			bloom_tree(pair[0])
		dark_seen = -1.0
	watch_works()
	var inside: bool = game.inside_view()
	if not inside:
		sprout()
	if turn % 2 == 0:
		follow_feet(dt * 2, inside)
	var dark := maxf(darkness(), .5 if raining() else 0.0)
	if absf(dark - dark_seen) > .01:
		dark_seen = dark
		for f in figures.values():
			var shift := 2 if not SPECIES[f[2]][5] & (1 << season) else int(dark > .3 + .1 * f[3])
			f[0].region.position.x = f[1].x + shift * TALL
	gust = wind()
	skin.set_shader_parameter(&"clock", fmod(clock, 3600.0))
	skin.set_shader_parameter(&"wind", gust)
	skin.set_shader_parameter(&"dark", dark)
	skin.set_shader_parameter(&"faint", remap(clampf(game.zoom, .5, 1.1), .5, 1.1, .5, 1.0))
	skin.set_shader_parameter(&"still", Prefs.reduced)
	usec_tick = Time.get_ticks_usec() - started
	critters.tick(dt, inside)
	hover(dt, inside)

# Ipê florido no fim do inverno e na primavera; no resto do ano, copa verde.
var trees := {}
func bloom_tree(n: String):
	var tex: Texture2D = game.art[n]
	if not tex is AtlasTexture:
		return
	if not trees.has(n):
		trees[n] = tex.region
	var bloom := season in [0, 3]
	tex.region = trees[n] if bloom else game.art.tree2.region
	# As folhas que o ambient.gd solta desta árvore: pétalas na florada, verdes no resto do ano.
	var ambient = game.get("ambient")
	if ambient != null:
		var petals := [Color("f7c638"), Color("ffe169"), Color("e3a126")] if n == "tree6" else [Color("e67fb0"), Color("f8a9cb"), Color("c75690")]
		ambient.palettes[n] = petals if bloom else ambient.palette("tree2")
		ambient.palettes["copa " + n] = petals if bloom else ambient.foliage("tree2")

func watch_works():
	if turn % 20 != 0:
		return
	var list := []
	for c in game.data.get("creations", []):
		list.append(int(c.pos))
	if list == works_seen:
		return
	works_seen = list
	var before := works
	works = {}
	for i in list:
		var q := Vector2i(game.tile_x(i), i % game.STRIP_SIZE / 64)
		for y in range(floori((q.y - 8) / 16.0), floori((q.y + 8) / 16.0) + 1):
			for x in range(floori((q.x - 8) / 16.0), floori((q.x + 8) / 16.0) + 1):
				var a := Vector2i(x, y)
				# Só o que cai dentro da janela de 32 do pedaço.
				var d := q - a * SIDE
				if d.x >= -8 and d.x < 24 and d.y >= -8 and d.y < 24:
					works.get_or_add(a, []).append(q)
	for a in works.keys() + before.keys():
		var c = game.land.chunks.get(a)
		if c != null and c.bio != null:
			c.bio.stale = true

# Um pedaço por quadro: primeiro o que está na tela, depois a volta.
func sprout():
	var land = game.land
	var area: Rect2i = land.area
	if turn % 4 == 0:
		area = area.grow(1)
	for y in range(area.position.y, area.end.y):
		for x in range(area.position.x, area.end.x):
			var c = land.chunks.get(Vector2i(x, y))
			if c != null and c.bio != null and (c.bio.stale or c.bio.draft != null) and not c.dirty and c.objects.size() == SIDE:
				var started := Time.get_ticks_usec()
				grow(c)
				usec_grow = Time.get_ticks_usec() - started
				return

# Quem está andando perto: serve às flores (shader) e aos bichos.
func follow_feet(dt: float, inside: bool):
	walkers.clear()
	feet.clear()
	people_moving = false
	if inside or game.zoom < .9:
		skin.set_shader_parameter(&"crowd", 0)
		return
	var half: Vector2 = game.get_viewport_rect().size / (2 * game.zoom) + Vector2(60, 60)
	var view := Rect2(game.cam - half, half * 2)
	var ease := 1.0 - exp(-dt * 3.5)
	var people: int = game.data.people.size()
	for i in game.positions:
		var p: Vector2 = game.positions[i]
		if not view.has_point(p):
			trail.erase(i)
			continue
		if i < people and not game.data.people[i][2]:
			continue
		var late: Vector2 = trail.get(i, p)
		late = late.lerp(p, ease)
		trail[i] = late
		var moving := late.distance_squared_to(p) > 4.0
		walkers.append([p, moving, i < people])
		people_moving = people_moving or (moving and i < people)
		if feet.size() < 15 and not Prefs.reduced:
			feet.append(Vector3(p.x, p.y, 1))
			if moving:
				feet.append(Vector3(late.x, late.y, .6))
	var count := feet.size()
	while feet.size() < 16:
		feet.append(Vector3.ZERO)
	skin.set_shader_parameter(&"crowd", 0 if Prefs.reduced else count)
	skin.set_shader_parameter(&"feet", feet)

func draw_low(c: CanvasItem):
	var started := Time.get_ticks_usec()
	critters.draw(c, false)
	usec_draw = Time.get_ticks_usec() - started

func draw_high(c: CanvasItem):
	var started := Time.get_ticks_usec()
	critters.draw(c, true)
	usec_draw += Time.get_ticks_usec() - started

# ---------------------------------------------------------------- nome do que está sob o mouse

func hover(dt: float, inside: bool):
	var at: Vector2 = game.get_viewport().get_mouse_position()
	if at.distance_squared_to(pointer) > 4 or Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):
		pointer_age = 0.0
	pointer = at
	pointer_age += dt
	probe -= dt
	if inside or game.zoom < 1.0 or pointer_age > 4.0 or game.panning:
		card = []
		return
	if probe > 0:
		return
	probe = .12
	card = []
	if game.get_viewport().gui_get_hovered_control() == null:
		seek(at)

# O que está neste ponto da tela. Gente, animais e construções têm a vez: aqui só entra o enfeite.
func seek(at: Vector2):
	var world: Vector2 = game.world_from_screen(at)
	for hit in game.person_hits:
		if Rect2(hit[1] - Vector2(12, 34) * game.zoom, Vector2(24, 38) * game.zoom).has_point(at):
			return
	var found = critters.under(world)
	if found != null:
		card = found
		return
	var best := 999.0
	for y in [0, 1]:
		var a := Vector2i(floori(world.x / (CELL * SIDE)), floori((world.y + y * 30) / (CELL * SIDE)))
		var c = game.land.chunks.get(a)
		if c == null or c.bio == null:
			continue
		for t in c.bio.tall:
			var d: Vector2 = world - t[1]
			if absf(d.x) < 12 and d.y > (-32 if t[0] < LOG else -15) and d.y < 3 and absf(d.x) < best:
				best = absf(d.x)
				card = SPECIES[t[0]]
		if best < 999:
			return
		for q in c.bio.plants:
			var d: Vector2 = world - q[1]
			if absf(d.x) < 9 and d.y > -16 and d.y < 3 and absf(d.x) < best:
				best = absf(d.x)
				card = SPECIES[q[0]]

func draw_label(c: CanvasItem):
	if card.is_empty():
		return
	var font := ThemeDB.fallback_font
	var wide := maxf(font.get_string_size(card[0], 0, -1, 14).x, font.get_string_size(card[1], 0, -1, 12).x)
	var screen: Vector2 = c.get_viewport_rect().size
	var box := Rect2(pointer + Vector2(16, 18), Vector2(wide + 18, 41))
	if box.end.x > screen.x - 6:
		box.position.x = pointer.x - 12 - box.size.x
	if box.end.y > screen.y - 6:
		box.position.y = pointer.y - 12 - box.size.y
	var fade := clampf((4.0 - pointer_age) * 2, 0, 1)
	c.draw_rect(box, Color(.063, .157, .17, .88 * fade))
	c.draw_rect(box, Color(.44, .58, .48, fade), false, 1)
	c.draw_string(font, box.position + Vector2(9, 16), card[0], 0, -1, 14, Color(1, .81, .47, fade))
	c.draw_string(font, box.position + Vector2(9, 33), card[1], 0, -1, 12, Color(.93, .95, .85, fade))
