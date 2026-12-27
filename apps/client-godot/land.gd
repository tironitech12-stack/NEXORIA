extends Node2D
# Chão e objetos parados do mapa, desenhados uma vez por pedaço e reaproveitados a cada quadro.
# Um pedaço só é refeito quando algum bloco dele muda; o que se mexe continua no _draw do jogo.
const SIZE := 16
const BUDGET_MS := 8.0
const SPARE := 2
const Homes = preload("res://homes.gd")
const SOLID := ["casa_tijolo", "casa_moderna", "predio_baixo", "predio_alto", "hut", "house", "depot", "sawmill", "shop", "cave"]

class Chunk extends Node2D:
	var land
	var at := Vector2i.ZERO
	var dirty := true
	var used := 0
	# Por linha: [pé, textura, retângulo, some atrás de gente, nome, escala]
	var objects := []
	var waves := []
	var falls := []
	var springs := []
	var bio = null # BIOMA
	func _draw():
		land.paint(self)

# Pintura do vale com o brilho do rio, por baixo de todos os pedaços.
class River extends Node2D:
	var land
	func _draw():
		draw_texture(land.game.art.vale, Vector2.ZERO)
		if land.game.data.get("tiles", []).size() != 368640:
			return
		var lines := PackedVector2Array()
		var t: float = land.game.elapsed
		for i in 145:
			var y := fmod(i * 63.7 + t * 4, 1536)
			var v := y / 24 - 0.5
			var x := (35.5 + 6 * sin(v / 6) + 2 * cos(v / 3.7)) * 24 + sin(i * 16.4) * 48
			lines.append(Vector2(x, y))
			lines.append(Vector2(x + 3 + sin(i + t) * 3, y))
		draw_multiline(lines, Color("bafaff87"), 1)

var game
var river := River.new()
var ground_layer := Node2D.new()
var area := Rect2i()
var chunks := {}
var frame := 0
var cost := 2.0

func setup(owner_game):
	game = owner_game
	show_behind_parent = true
	river.land = self
	add_child(river)
	# Quem está mais ao sul cobre quem está ao norte, como no mapa inteiro.
	ground_layer.y_sort_enabled = true
	add_child(ground_layer)
	Prefs.changed.connect(mark_all)

# Junta as figuras do mundo numa textura só: menos trocas de textura, mesma imagem.
static func pack(art: Dictionary):
	var names := []
	var images := {}
	for n in art:
		if n == "vale" or n.begins_with("person") or n.begins_with("ico_"):
			continue
		var image: Image = art[n].get_image()
		if image.is_compressed():
			image.decompress()
		image.clear_mipmaps()
		image.convert(Image.FORMAT_RGBA8)
		images[n] = image
		names.append(n)
	var disc := Image.create_empty(64, 64, false, Image.FORMAT_RGBA8)
	for y in 64:
		for x in 64:
			var gap := 32.0 - Vector2(x - 31.5, y - 31.5).length()
			disc.set_pixel(x, y, Color(1, 1, 1, clampf(gap, 0, 1)))
	images["shadow"] = disc
	names.append("shadow")
	names.sort_custom(func(a, b): return images[a].get_height() > images[b].get_height())
	var spots := {}
	var pen := Vector2i(2, 2)
	var tall := 0
	for n in names:
		var dims: Vector2i = images[n].get_size()
		if pen.x + dims.x + 2 > 2048:
			pen = Vector2i(2, pen.y + tall + 2)
			tall = 0
		spots[n] = Rect2i(pen, dims)
		pen.x += dims.x + 2
		tall = maxi(tall, dims.y)
	if pen.y + tall + 2 > 4096:
		push_warning("As figuras não cabem numa textura só.")
		art["shadow"] = ImageTexture.create_from_image(disc)
		return
	var sheet := Image.create_empty(2048, pen.y + tall + 2, false, Image.FORMAT_RGBA8)
	for n in names:
		sheet.blit_rect(images[n], Rect2i(Vector2i.ZERO, images[n].get_size()), spots[n].position)
	var whole := ImageTexture.create_from_image(sheet)
	for n in names:
		var piece := AtlasTexture.new()
		piece.atlas = whole
		piece.region = Rect2(spots[n])
		art[n] = piece

func mark(i: int):
	# A borda da água e o tipo de árvore dependem do vizinho.
	var x: int = game.tile_x(i)
	var y: int = i % game.STRIP_SIZE / 64
	for d in [Vector2i.ZERO, Vector2i.UP, Vector2i.DOWN, Vector2i.LEFT, Vector2i.RIGHT]:
		var c = chunks.get(Vector2i(floori((x + d.x) / float(SIZE)), floori((y + d.y) / float(SIZE))))
		if c != null:
			c.dirty = true

func mark_all():
	for c in chunks.values():
		c.dirty = true

# Recebe a mudança do servidor: lista nova refaz tudo; remendo refaz só os pedaços tocados.
func changed(patch):
	if patch is Dictionary:
		for key in patch:
			mark(int(key))
	else:
		mark_all()

func clear():
	for c in chunks.values():
		drop(c)
	chunks.clear()

# BIOMA: o pedaço leva junto a camada de plantas dele.
func drop(c: Chunk):
	if c.bio != null:
		c.bio.queue_free()
	c.queue_free()

func span(area: Rect2) -> Rect2i:
	var a := Vector2i((area.position / (24.0 * SIZE)).floor()).clamp(Vector2i(-320 / SIZE, 0), Vector2i(320 / SIZE, 640 / SIZE))
	var b := Vector2i((area.end / (24.0 * SIZE)).ceil()).clamp(Vector2i(-320 / SIZE, 0), Vector2i(320 / SIZE, 640 / SIZE))
	return Rect2i(a, b - a)

func sync(offset: Vector2, z: float, near: Rect2):
	position = offset
	scale = Vector2(z, z)
	frame += 1
	river.queue_redraw()
	area = span(near)
	# O que está na tela nunca espera; o que mudou é refeito aos poucos.
	var left := maxi(1, int(BUDGET_MS / cost))
	left = build(area, left, true)
	if left > 0 and frame % 3 == 0:
		build(span(near.grow(24.0 * SIZE * SPARE)), 1, false)
	if frame % 240 == 0 and chunks.size() > 420:
		for at in chunks.keys():
			if frame - chunks[at].used > 600:
				drop(chunks[at])
				chunks.erase(at)

func build(zone: Rect2i, left: int, now: bool) -> int:
	for y in range(zone.position.y, zone.end.y):
		for x in range(zone.position.x, zone.end.x):
			var at := Vector2i(x, y)
			var c: Chunk = chunks.get(at)
			if c == null:
				if left <= 0 and not now:
					continue
				c = Chunk.new()
				c.land = self
				c.at = at
				c.position = Vector2(at) * SIZE * 24.0
				c.dirty = false
				chunks[at] = c
				ground_layer.add_child(c)
				left -= 1
			elif c.dirty and left > 0:
				c.dirty = false
				c.queue_redraw()
				left -= 1
			c.used = frame
	return left

func paint(c: Chunk):
	var started := Time.get_ticks_usec()
	c.objects = []
	c.waves = []
	c.falls = []
	c.springs = []
	for row in SIZE:
		c.objects.append([])
	var tiles: Array = game.data.get("tiles", [])
	if tiles.size() != 368640:
		c.dirty = true
		return
	var col0 := c.at.x * SIZE
	var row0 := c.at.y * SIZE
	var cells := []
	c.draw_set_transform(-c.position)
	for row in range(row0, row0 + SIZE):
		for col in range(col0, col0 + SIZE):
			var i: int = game.tile_id(col, row)
			var k := int(tiles[i])
			var p := Vector2(col * 24 + 12, row * 24 + 12)
			cells.append([i, k, p, row, col])
			# Os primeiros 4096 blocos já estão na pintura do vale.
			# Um recurso que nasce nele fica sobre a própria pintura: copiar grama de outro canto deixava um quadrado escuro.
			if i >= 4096 and not game.Extremes.far(col):
				if not (k in [1, 23, 25, 37, 58] or row > 565 and k == 31):
					c.draw_texture_rect_region(game.art.vale, Rect2(p - Vector2(12, 12), Vector2(24, 24)), Rect2(posmod(col, 20) * 24, (row % 64) * 24, 24, 24))
	# Os pedaços dos extremos têm chão próprio (os limites caem em bordas de pedaço).
	var far: bool = game.Extremes.far(col0)
	if not far:
		game.biomes.tint(c) # BIOMA
	for cell in cells:
		var i: int = cell[0]
		var k: int = cell[1]
		if far:
			game.Extremes.ground(c, i, k, cell[2], cell[4], cell[3])
			if k >= 30:
				ground(c, i, k, cell[2], cell[3], cell[4], tiles)
		elif i >= 4096 or k >= 30:
			ground(c, i, k, cell[2], cell[3], cell[4], tiles)
	if far:
		for cell in cells:
			if cell[1] == 24:
				game.Extremes.peak(c, cell[0], cell[2], cell[4], cell[3])
	for cell in cells:
		if far and cell[1] in [0, 2, 3, 4, 5]:
			wild(c, cell, tiles)
		else:
			place(c, cell[0], cell[1], cell[2], cell[3], tiles)
	if not far:
		game.biomes.painted(c) # BIOMA
		if col0 < -100 or col0 + SIZE > 164:
			for cell in cells:
				if not cell[1] in [1, 22, 23]:
					game.Extremes.creep(c, cell[2], cell[4], cell[3])
	cost = lerpf(cost, clampf((Time.get_ticks_usec() - started) / 1000.0, .2, 20.0), .2)

func ground(c: Chunk, i: int, k: int, p: Vector2, row: int, col: int, tiles: Array):
	var rect := Rect2(p - Vector2(12, 12), Vector2(24, 24))
	var n := (i * 73 ^ (i >> 3)) % 17
	if k == 1 or k == 23:
		var water := Color("188da7") if k == 1 else Color("146990").lerp(Color("103e66"), clampf((row - 570) / 50.0, 0, 1))
		c.draw_rect(rect, water.lightened(0.025 * sin(row * 0.4 + col * 0.3)))
		for edge in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
			var x := col + int(edge.x)
			var y := row + int(edge.y)
			if x < -256 or x > 319 or y < 0 or y > 639:
				continue
			if int(tiles[game.tile_id(x, y)]) in [1, 22, 23]:
				continue
			var side: Vector2 = edge.orthogonal() * 12
			game.Extremes.stroke(c, p + edge * 9 - side, p + edge * 9 + side, Color("42bcc1"), 6)
			game.Extremes.stroke(c, p + edge * 11 - side, p + edge * 11 + side, Color("f4e5b1"), 2)
		if k == 1 and row in [114, 208, 302, 396]:
			c.draw_rect(rect, Color("59bdce"))
			c.falls.append(p)
		if n < 6:
			c.waves.append([p, i, n])
		return
	if k in [25, 37, 58] or row > 565 and k == 31:
		c.draw_rect(rect, Color("e4c68a").darkened(n * 0.003))
		c.draw_rect(Rect2(p + Vector2(n - 8, 3), Vector2(3, 1)), Color("b29563"))
	if k == 24 or k >= 80 or k in [14, 15, 17, 18, 19]:
		c.draw_rect(rect, Color("414754"))
		for j in range(0, 24, 2):
			var top := roundi((14 + n) * (1.0 - absf(j - 12) / 13.0))
			var q := p + Vector2(j - 12, 12 - top)
			c.draw_rect(Rect2(q, Vector2(2, top)), Color("92918a") if j < 12 else Color("595c69"))
			if top > 18:
				c.draw_rect(Rect2(q, Vector2(2, top - 17)), Color("e3ede8") if j < 12 else Color("b2cada"))
	elif k >= 30:
		game.draw_deposit(k - 30, p, c)
		if k - 30 == 49:
			c.springs.append(p)

func place(c: Chunk, i: int, k: int, p: Vector2, row: int, tiles: Array):
	if (i >= 4096 or k >= 30) and (k in [23, 24, 25] or k >= 30):
		return
	if k >= 14 and k <= 19:
		if k == 16 and (i == 1036 or i >= 4096):
			add(c, row, "cave", p + Vector2(12, 6), 1.65, i)
		elif k != 16 and ((i * 73) ^ (i >> 2) ^ (i * 7 >> 3)) % 5 == 0:
			add(c, row, game.tree_name(i, tiles), p, 0.78 + (i % 5) * 0.06, i)
		return
	if k == 0 and (i * 19 + i / 64) % 7 == 0:
		add(c, row, ["flower", "fern", "bush", "mushroom"][(i * 5) % 4], p + Vector2((i % 5) - 2, 2), 0.7, i)
		return
	if k == 22:
		var corner := p - Vector2(12, 12)
		c.draw_texture(game.art["work_piso de ponte"], corner)
		if row == 0 or tiles[i - 64] != 22:
			c.draw_texture(game.art["work_borda norte"], corner)
		if row == 639 or tiles[i + 64] != 22:
			c.draw_texture(game.art["work_borda sul"], corner)
		return
	if k == 21 or k < 2:
		return
	var n := "fruit"
	var s := 0.88
	if k == 3:
		n = game.tree_name(i, tiles)
		s = 0.72 + (i % 7) * 0.05
	elif k == 2 or k == 8 or k == 5 or k == 7:
		n = game.plant_name(i, k)
	elif k == 4:
		n = "stone"
	elif k == 6 or (k >= 9 and k <= 13) or Homes.has(k):
		n = game.building_art(k)
		s = game.building_scale(k)
	add(c, row, n, p, s, i)

const BIG := {"iglu": 3.0, "piramide": 6.0, "arco": 3.6, "mesa": 3.0, "termal": 3.0, "iceberg": 3.2, "coluna": 2.8, "coluna_quebrada": 2.4,
	"obelisco": 3.2, "totem": 2.8, "treno": 2.0, "pinho_neve": 2.3, "cacto": 2.2, "palmeira": 2.7, "cristal_gelo": 2.2, "cristal_aurora": 2.6, "boneco": 2.0}

func wild(c: Chunk, cell: Array, tiles: Array):
	var i: int = cell[0]
	var row: int = cell[3]
	var col: int = cell[4]
	var oasis := false
	if cell[1] == 3 and col >= game.Extremes.SAND_START:
		for d in [Vector2i(-4, 0), Vector2i(4, 0), Vector2i(0, -3), Vector2i(0, 3), Vector2i(-2, -2), Vector2i(2, 2)]:
			var x: int = clampi(col + d.x, -256, 319)
			var y: int = clampi(row + d.y, 0, 639)
			oasis = oasis or int(tiles[game.tile_id(x, y)]) == 1
	var n: String = game.Extremes.scenery(i, cell[1], col, row, oasis)
	if n != "":
		add(c, row, n, cell[2] + Vector2(0, 6), BIG.get(n, 1.5) * (0.85 + (i % 7) * 0.05), i)

func add(c: Chunk, row: int, n: String, p: Vector2, s: float, i: int):
	var tex: Texture2D = game.art[n]
	var dims := tex.get_size() * s
	c.objects[posmod(row, SIZE)].append([p, tex, Rect2((p - Vector2(dims.x / 2, dims.y)).round(), dims), n.begins_with("tree") or n in SOLID, n, s, Homes.is_big(n)])
	shadow(c, p, dims.x * 0.38)

func shadow(c: CanvasItem, p: Vector2, w: float):
	c.draw_texture_rect(game.art.shadow, Rect2(p - Vector2(w, w * 0.35), Vector2(w * 2, w * 0.7)), false, Color(0.035, 0.157, 0.129, 0.396 * Prefs.shadow_alpha()))

# Figura parada desenhada no próprio pedaço (jazidas).
func stamp(c: CanvasItem, n: String, p: Vector2, s: float):
	var tex: Texture2D = game.art[n]
	var dims := tex.get_size() * s
	shadow(c, p, dims.x * 0.38)
	c.draw_texture_rect(tex, Rect2((p - Vector2(dims.x / 2, dims.y)).round(), dims), false)

# Água, cachoeiras e nascentes: só o que se mexe, juntado em poucas chamadas.
func draw_moving(t: float):
	var waves := PackedVector2Array()
	var falls := PackedVector2Array()
	for y in range(area.position.y, area.end.y):
		for x in range(area.position.x, area.end.x):
			var c: Chunk = chunks.get(Vector2i(x, y))
			if c == null:
				continue
			for w in c.waves:
				var a: Vector2 = w[0] + Vector2(-6, w[2] - 3 + sin(t + w[1]) * 2)
				waves.append(a)
				waves.append(a + Vector2(5 + w[2], 0))
			for p in c.falls:
				for j in 6:
					var a: Vector2 = p + Vector2(-11 + j * 4, -12 + fposmod(t * 19 + j * 7, 11))
					falls.append(a)
					falls.append(a + Vector2(0, 10))
			for p in c.springs:
				game.draw_spring(p)
	if not falls.is_empty():
		game.draw_multiline(falls, Color("b6f6ff"), 2)
		for y in range(area.position.y, area.end.y):
			for x in range(area.position.x, area.end.x):
				var c: Chunk = chunks.get(Vector2i(x, y))
				if c == null:
					continue
				for p in c.falls:
					for j in 6:
						game.Extremes.disc(game, p + Vector2(j * 4 - 10, 9 + sin(j + t * 4)), 3, Color("e2ffff"))
	if not waves.is_empty():
		game.draw_multiline(waves, Color("b0f7ff99"), 1)
