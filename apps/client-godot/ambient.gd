extends RefCounted
# Física e vida do cenário, só visual: vento, capim, água, folhas, poeira, poças, vagalumes e brasas.
# Nada aqui muda o mundo: árvores tombam e pedras lascam porque o estado do servidor mudou.
# Uso (main.gd): setup, state_changed, tick, draw_ground, draw_over, draw_glow. Ver docs/FISICA_AMBIENTE.md.
const Bits = preload("res://ambient_bits.gd")
const Grass = preload("res://ambient_grass.gd")
const Art = preload("res://ambient_art.gd")
const TILES := 368640
const SIDE := 16
const CELL := 24.0
const SPAN := SIDE * CELL
const CLOSE := 1.1 # abaixo deste zoom os detalhes teriam menos de um pixel
const FLAMES := ["fogueira", "lareira", "tocha", "lampião", "forja de campo", "forno", "fornalha"]

# Capim por cima do chão de land.gd e por baixo das figuras; só é redesenhado quando os pedaços mudam.
class Turf extends Node2D:
	var ambient
	var drawn: Array[Zone] = []
	func _draw():
		for z in drawn:
			for m in 2:
				if z.grass.meshes[m].instance_count > 0:
					draw_multimesh(z.grass.meshes[m], ambient.art.tufts[m])

# O que interessa em cada pedaço de 16x16 blocos, lido uma vez e refeito só quando muda.
class Zone:
	var grass: Grass
	var shores := PackedVector2Array() # pares: ponto na borda da água e direção da margem
	var puddles := []  # [centro, desenho]
	var mirrors := []  # reflexos de árvores: [textura, [[destino, recorte], ...]]
	var banks := [] # trechos da margem pintada: [ponto, ponto, para dentro]
	var at := Vector2i.ZERO
	var read := 0
	var used := 0
	var dirty := false

var game
var art: Art
var bits: Bits
var turf := Turf.new()
var zones := {}
var shown: Array[Zone] = []
var pending: Zone = null
var area := Rect2()
var frame := 0
var clock := 0.0
var breeze := 0.0
var target := 9.0
var shift := 4.0
var wet := -1.0
var inside := false
var close := false
var ripples := []  # [ponto, idade, duração, escala, força]
var prints := []   # [ponto, idade, cor, vira]
var toppling := []
var logs := []
var sparks := []   # vagalumes: [ponto, velocidade, fase, idade]
var fires := []    # [ponto, tamanho]
var trees := []    # árvores dos pedaços visíveis
var falls := []
var look_at := 0.0
var mirrored := {} # pessoa -> [ponto, faixas do reflexo]
var flicker := 1.0
var flick_goal := 1.0
var walkers := {}  # figura -> [ponto, passo acumulado, lado]
var foam := PackedVector2Array()
var foam_at := -1.0
var debts := {}
var banks := [PackedFloat32Array(), PackedFloat32Array()] # margens do rio pintado, a cada 4 px
var vale: Image
var palettes := {}
var saved := 0.0
var usec_tick := 0
var usec_draw := 0

func setup(owner_game):
	game = owner_game
	art = Art.new()
	bits = Bits.new()
	bits.host = self
	turf.ambient = self
	turf.material = ShaderMaterial.new()
	turf.material.shader = preload("res://ambient_grass.gdshader")
	game.land.add_child(turf) # herda posição, escala e visibilidade do chão
	Prefs.changed.connect(func():
		pending = null
		for z in zones.values():
			z.dirty = true)
	# Ler uma figura de volta da placa trava o quadro: as cores são tiradas agora, na abertura.
	for n in ["tree0", "tree1", "tree2", "tree3", "tree4", "tree5", "stone", "rock", "ore", "glowshroom", "fruit", "berry", "fern", "reed"]:
		if game.art.has(n):
			palette(n)
	vale = picture(game.art.vale)
	if vale == null:
		return
	for row in 384:
		var y := row * 4 + 2
		var v := y / 24.0 - 0.5
		var mid := int((35.5 + 6 * sin(v / 6) + 2 * cos(v / 3.7)) * 24)
		for side in 2:
			var step := -1 if side == 0 else 1
			var x := mid
			# Junco pintado na água não é margem: só para depois de oito pontos secos.
			var dry := 0
			while x > 1 and x < 1534 and absi(x - mid) < 130 and dry < 8:
				dry = 0 if blue(vale.get_pixel(x, y)) else dry + 1
				x += step
			x -= step * dry
			banks[side].append(x)

func picture(tex: Texture2D) -> Image:
	var image := tex.get_image()
	if image != null and image.is_compressed():
		image.decompress()
	return image

static func blue(c: Color) -> bool:
	return c.b > 0.58 and c.r < 0.45

# ---------------------------------------------------------------- leitura do mapa

func tile(col: int, row: int) -> int:
	if col < -256 or col > 319 or row < 0 or row > 639:
		return -1
	return int(game.data.tiles[game.tile_id(col, row)])

func watery(p: Vector2) -> bool:
	var col := floori(p.x / CELL)
	var row := floori(p.y / CELL)
	var k := tile(col, row)
	if k == 22 or k < 0:
		return false
	if col >= 0 and col < 64 and row < 64 and vale != null and k < 30:
		return blue(vale.get_pixel(clampi(int(p.x), 0, 1535), clampi(int(p.y), 0, 1535)))
	return k == 1 or k == 23

func sandy(p: Vector2) -> bool:
	var row := floori(p.y / CELL)
	var k := tile(floori(p.x / CELL), row)
	if floori(p.x / CELL) >= preload("res://extremes.gd").SAND_START and k in [0, 2, 3, 5]:
		return true
	return k in [25, 37, 58] or row > 565 and k == 31

func ground_color(p: Vector2) -> Color:
	# Neve e areia: nada de capim nem poça verde nos extremos.
	var cover: float = preload("res://extremes.gd").amount(floori(p.x / CELL), floori(p.y / CELL))
	if cover > 0.35:
		return Color("e9f1f8") if p.x < 0 else Color("e3bf7a")
	if preload("res://extremes.gd").far(floori(p.x / CELL)):
		return Color("3f7f48")
	if vale == null:
		return Color("3f7f48")
	var col := floori(p.x / CELL)
	var row := floori(p.y / CELL)
	if col < 0 or col > 63 or row > 63:
		p = Vector2(posmod(col, 20) * 24 + fposmod(p.x, 24), row % 64 * 24 + fposmod(p.y, 24))
	return vale.get_pixel(clampi(int(p.x), 0, 1535), clampi(int(p.y), 0, 1535))

# Lê um pedaço do mapa em fatias, para nenhum quadro engasgar. Devolve true quando termina.
func survey(z: Zone, budget: int) -> bool:
	var started := Time.get_ticks_usec()
	var at := z.at
	var g := z.grass
	var tiles: Array = game.data.tiles
	var plenty := 2.6 * Prefs.density()
	while z.read < SIDE * SIDE:
		if Time.get_ticks_usec() - started > budget:
			return false
		var cell := z.read
		z.read += 1
		g.starts.append(g.base.size())
		var col := at.x * SIDE + cell % SIDE
		var row := at.y * SIDE + cell / SIDE
		if col < -256 or col > 319 or row < 0 or row > 639:
			continue
		var i: int = game.tile_id(col, row)
		var k := int(tiles[i])
		var p := Vector2(col * CELL + 12, row * CELL + 12)
		var seed_id := (i * 7919 ^ (i >> 4) * 31) & 0xffff
		if k == 3:
			var n: String = game.tree_name(i)
			var dims: Vector2 = game.art[n].get_size() * (0.72 + (i % 7) * 0.05)
			if tile(col, row + 1) in [1, 23] or tile(col, row + 2) in [1, 23]:
				var strips := mirror(p, dims, game.art[n].get_size(), 6)
				if not strips.is_empty():
					z.mirrors.append([game.art[n], strips])
		elif k == 1 or k == 23:
			if i >= 4096:
				for edge in [Vector2.UP, Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT]:
					var other := tile(col + int(edge.x), row + int(edge.y))
					if other >= 0 and other not in [1, 22, 23]:
						z.shores.append(p + edge * 5)
						z.shores.append(edge)
		elif k == 0 and (i * 19 + i / 64) % 7 != 0 and seed_id % 13 == 0:
			if greenish(ground_color(p)) and greenish(ground_color(p + Vector2(9, 0))) and greenish(ground_color(p - Vector2(9, 0))):
				z.puddles.append([p + Vector2(seed_id % 7 - 3, 0), seed_id % 3])
				continue
		if k != 0 and k != 5 and k != 2:
			continue
		var many := int(plenty + (seed_id % 100) / 100.0)
		for n in many:
			var h := (seed_id * (n + 3) * 131 ^ seed_id >> 3) & 0xffff
			var q := p + Vector2(h % 23 - 11, (h >> 5) % 23 - 10)
			var c := ground_color(q)
			if greenish(c):
				g.plant(q.round(), 5.0 + (h >> 9) % 4, 1.0 if h & 4 else -1.0, brighter(c, 1.28 + ((h >> 3) % 5) * 0.09))
	g.starts.append(g.base.size())
	if at.y < 4 and vale != null:
		for row in range(at.y * 96, at.y * 96 + 96):
			if row % 5 == 4 or row >= banks[0].size() - 1:
				continue
			for side in 2:
				var a := Vector2(banks[side][row], row * 4 + 2)
				var b := Vector2(banks[side][row + 1], row * 4 + 6)
				var inward := 1.0 if side == 0 else -1.0
				if floori(a.x / SPAN) == at.x and watery(a + Vector2(inward * 3, 0)) and watery(b + Vector2(inward * 3, 0)):
					z.banks.append([a, b, inward])
	g.finish()
	return true

# Clareia sem acinzentar.
static func brighter(c: Color, by: float) -> Color:
	return Color(minf(1, c.r * by), minf(1, c.g * by), minf(1, c.b * by * 0.93))

static func greenish(c: Color) -> bool:
	return c.g > c.r * 1.12 and c.g > c.b * 1.12

# Faixas do reflexo já recortadas para caber só na água, do pé para baixo.
func mirror(p: Vector2, dims: Vector2, full: Vector2, thick: int) -> Array:
	var out := []
	var half := dims.x / 2
	for k in range(0, int(dims.y), thick):
		var y := p.y + k + 1
		var from := INF
		var to := -INF
		var x := -half
		while x <= half:
			if watery(Vector2(p.x + x, y)):
				from = minf(from, x)
				to = maxf(to, x)
			x += 4.0
		if to - from < 4.0:
			continue
		var scale := full / dims
		out.append([Rect2(p.x + from, y, to - from, thick), Rect2((from + half) * scale.x, maxf(0, full.y - (k + thick) * scale.y), (to - from) * scale.x, thick * scale.y)])
	return out

# ---------------------------------------------------------------- acontecimentos reais

# `patch` é o remendo do servidor. Sem ele (primeiro estado ou reconexão) só relê o mapa: nada tomba.
func state_changed(before: Dictionary, patch, now: Dictionary):
	if now.get("tiles", []).size() != TILES:
		return
	var change = patch.get("tiles") if patch is Dictionary else null
	if before.get("tiles", []).size() != TILES or not patch is Dictionary or change is Array:
		pending = null
		for z in zones.values():
			z.dirty = true
		walkers.clear()
		return
	if change is Dictionary:
		for key in change:
			var i := int(key)
			var old := int(before.tiles[i])
			var new := int(now.tiles[i])
			if old == new:
				continue
			var p: Vector2 = game.point(i)
			touch(p)
			if area.grow(80).has_point(p) and underground(old, new) == inside:
				became(i, old, new, p, before, now)
	if patch.has("creations"):
		var known := {}
		for c in before.get("creations", []):
			known[int(c.pos)] = true
		for c in now.get("creations", []):
			var p: Vector2 = game.point(int(c.pos))
			if not known.has(int(c.pos)) and area.has_point(p):
				built(p, 15.0)

static func underground(old: int, new: int) -> bool:
	return new >= 14 and new <= 19 or old >= 80

# A borda e o reflexo dependem dos vizinhos: refaz também o pedaço ao lado.
func touch(p: Vector2):
	for d in [Vector2.ZERO, Vector2(CELL, 0), Vector2(-CELL, 0), Vector2(0, CELL), Vector2(0, -CELL * 2)]:
		var z = zones.get(Vector2i(((p + d) / SPAN).floor()))
		if z != null:
			z.dirty = true
		elif pending != null and pending.at == Vector2i(((p + d) / SPAN).floor()):
			pending = null

func became(i: int, old: int, new: int, p: Vector2, before: Dictionary, now: Dictionary):
	if old == 3 and new != 3:
		topple(i, p, before, now)
	elif new == 6 or new >= 9 and new <= 13 or new >= 26 and new <= 29:
		built(p, 26.0 if new <= 13 else 40.0)
	elif new == 3 and old == 0:
		# Muda nova: um punhado de folhas, sem fingir que cresceu na hora.
		scatter(Bits.LEAF, p, 9, [Color("8fce58"), Color("5fa84a")], 24.0, 22.0)
	elif old in [4, 14, 17] or old >= 30 and new in [0, 15]:
		shatter(p, colors_of(old, i))
	elif old in [2, 5, 7, 8, 19] and new in [0, 7, 15]:
		scatter(Bits.LEAF, p, 8, colors_of(old, i), 10.0, 26.0)

func colors_of(k: int, i: int) -> Array:
	if k >= 30:
		var vein := Color(game.VEINS[(k - 30) % 50])
		return [vein, vein.darkened(0.3), vein.lightened(0.3), Color("8f8a86")]
	match k:
		4: return palette("stone")
		14: return palette("rock")
		17: return palette("ore")
		19: return palette("glowshroom")
	return palette(game.plant_name(i, k))

# Cores tiradas da própria figura: a lasca sai da cor do que quebrou.
func palette(n: String) -> Array:
	if palettes.has(n):
		return palettes[n]
	var out := []
	var path := "res://art/%s.png" % n # o arquivo da figura, não o atlas inteiro de land.gd
	var image := picture(load(path)) if ResourceLoader.exists(path) else null
	if image != null:
		for t in 60:
			var c := image.get_pixel(t * 37 % image.get_width(), t * 53 % image.get_height())
			if c.a > 0.9 and c.v > 0.28:
				out.append(c)
	if out.is_empty():
		out = [Color("a9a7a0"), Color("7c7d80")]
	palettes[n] = out
	return out

# Só os verdes da copa, para a folha solta combinar com a árvore de onde saiu.
func foliage(n: String) -> Array:
	var id := "copa " + n
	if not palettes.has(id):
		var greens: Array = palette(n).filter(func(c): return c.g > c.r and c.g > 0.35)
		palettes[id] = greens.map(func(c): return brighter(c, 1.15)) if not greens.is_empty() else [Color("5fa84a")]
	return palettes[id]

func some(base: float) -> int:
	if Prefs.reduced:
		return 0
	return maxi(1, int(base * lerpf(0.5, 1.0, Prefs.density())))

func scatter(k: int, p: Vector2, amount: int, colors: Array, height: float, force: float):
	for j in some(amount):
		var v := Vector2.from_angle(randf() * TAU) * force * randf_range(0.3, 1.0)
		bits.add(k, p + Vector2(randf_range(-8, 8), randf_range(-3, 3)), height * randf_range(0.4, 1.0), Vector2(v.x, v.y * 0.5), randf_range(5, 30), randf_range(1.8, 3.4), randf_range(2.5, 4), colors.pick_random())

func dust(p: Vector2, amount: int, force: float, color := Color("d9c69a"), wide := 6.0, s := 3.0):
	for j in some(amount):
		var angle := randf() * TAU
		var v := Vector2(cos(angle), sin(angle) * 0.45) * force * randf_range(0.5, 1.0)
		bits.add(Bits.DUST, p + Vector2(randf_range(-wide, wide), randf_range(-3, 3)), randf_range(0, 4), v, randf_range(4, 14), randf_range(0.5, 1.1), s * randf_range(0.67, 1.33), Color(color, 0.55))

func shatter(p: Vector2, colors: Array):
	for j in some(20):
		var v := Vector2.from_angle(randf() * TAU) * randf_range(12, 52)
		bits.add(Bits.CHIP, p + Vector2(randf_range(-7, 7), randf_range(-3, 4)), randf_range(3, 13), Vector2(v.x, v.y * 0.5), randf_range(35, 105), randf_range(1.3, 2.6), randf_range(1.8, 4.2), colors.pick_random())
	dust(p, 12, 30.0, colors.pick_random().lightened(0.25))
	shake_grass(p, 26.0, 1.2)

func built(p: Vector2, wide: float):
	dust(p, 26, 62.0, Color("dcc79c"), wide)
	for j in some(12):
		var v := Vector2(randf_range(-50, 50), randf_range(-8, 22))
		bits.add(Bits.CHIP, p + Vector2(randf_range(-wide, wide) * 0.7, 2), randf_range(8, 34), v, randf_range(10, 60), randf_range(1.2, 2.2), randf_range(2, 3.6), [Color("e0a05a"), Color("8a5428"), Color("c48952")].pick_random())
	shake_grass(p, 40.0, 1.3)

func topple(i: int, p: Vector2, before: Dictionary, now: Dictionary):
	if toppling.size() >= 8:
		return
	var n: String = game.tree_name(i, before.tiles)
	# Cai para o lado oposto de quem cortou; sem ninguém no bloco, para onde o vento sopra.
	var who := -1
	for j in now.get("people", []).size():
		if now.people[j][2] and int(now.people[j][0]) == i:
			who = j
	var side := 1.0 if breeze >= 0 else -1.0
	if who >= 0:
		side = 1.0
	toppling.append({"p": p, "tex": game.art[n], "dims": game.art[n].get_size() * (0.72 + (i % 7) * 0.05), "angle": 0.05 * side, "speed": 0.25 * side, "side": side, "hits": 0, "t": 0.0, "who": who, "leaf": foliage(n)})
	if not Prefs.reduced:
		for j in some(5):
			bits.add(Bits.CHIP, p, 5, Vector2(randf_range(-40, 40), randf_range(-8, 14)), randf_range(30, 70), 1.6, 3, Color("c48952"))

func thud(tree: Dictionary):
	var p: Vector2 = tree.p
	var long: float = tree.dims.y
	var side: float = tree.side
	for j in 5:
		var q := p + Vector2(side * long * (0.2 + j * 0.18), 0)
		dust(q, 5, 34.0)
		shake_grass(q, 24.0, 1.4)
		if watery(q):
			ripple(q, 1.3, 0.9)
	for j in some(24):
		var q := p + Vector2(side * long * randf_range(0.4, 1.0), randf_range(-6, 6))
		bits.add(Bits.LEAF, q, randf_range(4, 24), Vector2(randf_range(-45, 45), randf_range(-16, 16)), randf_range(14, 62), randf_range(2, 4.2), randf_range(3, 4.4), tree.leaf.pick_random())
	if tree.hits == 1 and logs.size() < 12:
		for j in 2:
			logs.append({"p": p + Vector2(side * long * (0.25 + j * 0.25), randf_range(-3, 5)), "z": 6.0, "v": Vector2(side * randf_range(8, 26), randf_range(-8, 12)), "up": randf_range(70, 105), "turn": randf() * TAU, "t": 0.0, "who": tree.who, "tex": game.art.ico_tora})

func shake_grass(p: Vector2, radius: float, force: float):
	if Prefs.reduced or not close:
		return
	var a := Vector2i(((p - Vector2(radius, radius)) / CELL).floor())
	var b := Vector2i(((p + Vector2(radius, radius)) / CELL).floor())
	for row in range(a.y, b.y + 1):
		for col in range(a.x, b.x + 1):
			var z = zones.get(Vector2i(floori(col / float(SIDE)), floori(row / float(SIDE))))
			if z != null:
				z.grass.shove(posmod(row, SIDE) * SIDE + posmod(col, SIDE), p, radius, force)

func ripple(p: Vector2, big := 1.0, strong := 0.7):
	if ripples.size() < 70:
		ripples.append([p, 0.0, 0.7 + 0.5 * big, big, strong])

# Chamado pelas partículas quando tocam o chão: 1 repousa, 2 boia, 3 some.
func landed(k: int, p: Vector2) -> int:
	if inside:
		if k == Bits.DROP:
			ripple(p, 0.5, 0.5)
			return 3
		return 1
	if watery(p):
		ripple(p, 0.55 if k == Bits.LEAF else 0.7, 0.6)
		return 2 if k == Bits.LEAF else 3
	return 3 if k == Bits.DROP else 1

# ---------------------------------------------------------------- passagem do tempo

# Escuridão da tela, com a mesma conta do véu noturno desenhado por main.gd.
func darkness() -> float:
	return clampf(-sin((float(game.data.tick) / 1440.0 + 0.08) * TAU), 0, 1)

# Bruma perto da hora em que o véu da noite termina, e um pouco depois da chuva.
func haze() -> float:
	var t := fposmod(float(game.data.tick) / 1440.0 + 0.08, 1.0)
	var dawn := clampf(1.0 - absf(t - 0.98) / 0.09, 0, 1)
	return clampf(dawn + maxf(0.0, wet) * 0.45, 0, 1)

func due(id: String, rate: float, dt: float) -> int:
	# Taxa por segundo virando quantidade inteira por quadro, sem depender dos quadros.
	var debt: float = debts.get(id, 0.0) + rate * dt
	debts[id] = debt - floorf(debt)
	return int(debt)

func tick(delta: float, seen: Rect2):
	var started := Time.get_ticks_usec()
	usec_tick = 0
	usec_draw = 0
	if game.data.get("tiles", []).size() != TILES or game.data.get("me") == null:
		return
	# Em telas rápidas a física anda a 60 por segundo; o tempo que sobra fica guardado.
	saved += delta
	if saved < 0.0155:
		return
	var dt := minf(saved, 0.05)
	saved = 0.0
	clock += dt
	frame += 1
	area = seen
	close = game.zoom >= CLOSE
	var was: bool = inside
	inside = game.inside_view()
	if inside != was:
		bits.clear()
		ripples.clear()
		walkers.clear()
		sparks.clear()
		fires.clear()
		trees = []
	bits.limit = int(Bits.MAX * lerpf(0.4, 1.0, Prefs.density()))
	var rain := bool(game.data.get("weather", [false])[0])
	if wet < 0:
		wet = 0.6 if rain else 0.0
	wet = clampf(wet + (dt / 22.0 if rain else -dt / 55.0), 0, 1)
	blow(dt, rain)
	arrange()
	physics(dt)
	if not Prefs.reduced:
		if close:
			follow_steps(dt)
			var step := Grass.solve(dt)
			for z: Zone in shown:
				z.grass.tick(step)
		if inside:
			cave_life(dt)
		elif close:
			field_life(dt, rain)
	bits.tick(dt, 0.0 if inside else breeze)
	usec_tick = Time.get_ticks_usec() - started

# O vento persegue um alvo que muda de tempos em tempos; às vezes vem uma rajada forte.
func blow(dt: float, rain: bool):
	shift -= dt
	if shift <= 0:
		shift = randf_range(3.0, 9.0)
		target = clampf(target + randf_range(-9, 9), -24, 24)
		if randf() < 0.22:
			target = randf_range(22, 40) * (1 if randf() < 0.75 else -1)
			shift = randf_range(2.0, 4.0)
	var goal := target * (1.45 if rain else 1.0)
	breeze = goal + (breeze - goal) * exp(-0.9 * dt)
	if absf(flicker - flick_goal) < 0.03:
		flick_goal = randf_range(0.78, 1.12)
	flicker = flick_goal + (flicker - flick_goal) * exp(-13.0 * dt)

func arrange():
	shown.clear()
	if inside or not close:
		return
	var a := Vector2i((area.position / SPAN).floor())
	var b := Vector2i((area.end / SPAN).floor())
	var want = null
	for y in range(a.y, b.y + 1):
		for x in range(a.x, b.x + 1):
			var at := Vector2i(x, y)
			var z: Zone = zones.get(at)
			if z != null:
				z.used = frame
				shown.append(z)
			if want == null and (z == null or z.dirty):
				want = at
	if want == null and pending == null and frame % 15 == 0:
		# Com a tela pronta, adianta os vizinhos para onde a câmera pode ir.
		for d in [Vector2(150, 0), Vector2(-150, 0), Vector2(0, 150), Vector2(0, -150)]:
			for corner in [area.position, area.end]:
				var at := Vector2i(((corner + d) / SPAN).floor())
				if want == null and not zones.has(at):
					want = at
	if pending == null and want != null:
		pending = Zone.new()
		pending.grass = Grass.new()
		pending.at = want
		if zones.has(want):
			zones[want].dirty = false
	if pending != null and survey(pending, 700):
		pending.used = frame
		zones[pending.at] = pending
		pending = null
	if frame % 200 == 0:
		mirrored.clear()
	if frame % 200 == 0 and zones.size() > 48:
		for at in zones.keys():
			if frame - zones[at].used > 600:
				zones.erase(at)

func physics(dt: float):
	var i := ripples.size()
	while i > 0:
		i -= 1
		ripples[i][1] += dt
		if ripples[i][1] >= ripples[i][2]:
			ripples.remove_at(i)
	i = prints.size()
	while i > 0:
		i -= 1
		prints[i][1] += dt * (2.5 if game.data.get("weather", [false])[0] else 1.0)
		if prints[i][1] > 9.0:
			prints.remove_at(i)
	i = toppling.size()
	while i > 0:
		i -= 1
		var tree: Dictionary = toppling[i]
		tree.t += dt
		if Prefs.reduced:
			if tree.t > 0.6:
				toppling.remove_at(i)
			continue
		var left := dt
		while left > 0 and tree.hits < 4:
			# Pêndulo invertido em passos curtos e fixos: começa devagar e despenca.
			var h := minf(left, 0.004)
			left -= h
			tree.speed += 7.5 * sin(tree.angle) * h
			tree.angle += tree.speed * h
			if absf(tree.angle) >= 1.5 and tree.speed * tree.side > 0:
				tree.angle = 1.5 * tree.side
				tree.speed *= -0.26
				tree.hits += 1
				if tree.hits <= 2:
					thud(tree)
				if tree.hits >= 4 or absf(tree.speed) < 0.1:
					tree.hits = 4
					tree.t = 0.0
		if tree.hits >= 4 and tree.t > 1.0:
			toppling.remove_at(i)
	i = logs.size()
	while i > 0:
		i -= 1
		var wood: Dictionary = logs[i]
		wood.t += dt
		if wood.z > 0 or wood.up > 0:
			wood.z += wood.up * dt - 150.0 * dt * dt
			wood.up -= 300.0 * dt
			wood.turn += wood.v.x * 0.12 * dt
			if wood.z <= 0:
				wood.z = 0.0
				if wood.up < -24:
					dust(wood.p, 4, 18.0)
				wood.up = -wood.up * 0.42 if wood.up < -24 else 0.0
				wood.v *= 0.62
				if watery(wood.p):
					ripple(wood.p, 1.0)
		else:
			wood.v *= exp(-5.0 * dt)
			wood.turn = lerp_angle(wood.turn, roundf(wood.turn / PI) * PI, 1.0 - exp(-9.0 * dt))
		wood.p += wood.v * dt
		var gone: bool = wood.t > 3.2
		# Quem cortou recolhe: a tora desliza até a pessoa, como o servidor já registrou.
		if wood.t > 1.5 and wood.who >= 0 and game.positions.has(wood.who):
			var to: Vector2 = game.positions[wood.who]
			if to.distance_to(wood.p) < 120:
				wood.p = to + (wood.p - to) * exp(-5.5 * dt)
				gone = gone or to.distance_to(wood.p) < 5
		if gone:
			logs.remove_at(i)

# ---------------------------------------------------------------- quem anda mexe no chão

func follow_steps(dt: float):
	var near := area.grow(20)
	var people: Array = game.data.people
	var total: int = people.size() + (0 if inside else game.data.animals.size())
	for i in total:
		var human: bool = i < people.size()
		if not game.positions.has(i) or human and not people[i][2]:
			continue
		var p: Vector2 = game.positions[i]
		if not near.has_point(p):
			walkers.erase(i)
			continue
		var past = walkers.get(i)
		if past == null:
			walkers[i] = [p, 0.0, 1]
			continue
		var moved: float = p.distance_to(past[0])
		past[0] = p
		if moved < 0.05 * dt * 60 or moved > 40:
			continue
		if inside:
			past[1] += moved
			if past[1] > 11:
				past[1] = 0.0
				dust(p, 2, 9.0, Color("8d8794"), 3.0, 1.5)
			continue
		var afloat := watery(p)
		if not afloat:
			shake_grass(p, 13.0 if human else 11.0, 1.15)
		past[1] += moved
		if past[1] < (9.0 if human else 12.0):
			continue
		past[1] = 0.0
		past[2] = -past[2]
		if afloat:
			ripple(p + Vector2(randf_range(-10, 10), 4), 1.25, 0.8)
			drops(p + Vector2(past[2] * 12, 2), 2, 24.0)
			continue
		if sandy(p):
			prints.append([(p + Vector2(past[2] * 2, 0)).round(), 0.0, Color("7d6236"), past[2]])
			for j in some(2):
				bits.add(Bits.CHIP, p, 1, Vector2(randf_range(-16, 16), randf_range(-6, 6)), randf_range(22, 44), 0.7, 1.4, Color("f0dba4"))
		elif wet > 0.35:
			prints.append([(p + Vector2(past[2] * 2, 0)).round(), 2.0, Color("23503d"), past[2]])
			drops(p, 1 + int(wet * 2), 26.0)
		if prints.size() > 90:
			prints.pop_front()
		for d in [Vector2(0, 11), Vector2(12, 3), Vector2(-12, 3), Vector2(0, -9)]:
			if watery(p + d):
				ripple(p + d * 1.15, 0.9, 0.75)
				drops(p + d, 2, 30.0)
				break
		for z: Zone in shown:
			for pool in z.puddles:
				if wet > 0.25 and absf(pool[0].x - p.x) < 13 and absf(pool[0].y - p.y) < 7:
					ripple(p, 0.8, 0.8)
					drops(p, 5, 40.0)

func drops(p: Vector2, amount: int, force: float):
	for j in some(amount):
		bits.add(Bits.DROP, p + Vector2(randf_range(-3, 3), 0), 1, Vector2(randf_range(-1, 1) * force, randf_range(-0.3, 0.3) * force), randf_range(1.0, 1.9) * force, 1.0, 1.3, Color("c9f3fb"))

func anywhere() -> Vector2:
	return area.position + Vector2(randf(), randf()) * area.size

func field_life(dt: float, rain: bool):
	var rich := Prefs.density()
	var gale := absf(breeze) / 20.0
	if clock > look_at or clock < look_at - 1.0:
		# O que muda devagar é relido quatro vezes por segundo.
		look_at = clock + 0.25
		find_things()
		find_fires()
	if not trees.is_empty():
		var few := minf(trees.size(), 60)
		for j in due("folha", few * rich * (0.03 + 0.11 * gale * gale), dt):
			var tree: Array = trees.pick_random()
			if area.has_point(tree[0]):
				bits.add(Bits.LEAF, tree[0] + Vector2(randf_range(-1, 1) * tree[2], randf_range(-3, 6)), tree[1] * randf_range(0.4, 0.8), Vector2(breeze * 0.5, 0), 0, randf_range(5, 8), randf_range(2.6, 3.8), tree[3].pick_random())
		# Depois da chuva a copa continua pingando enquanto o chão seca.
		if wet > 0.1:
			for j in due("pingo", few * rich * (0.5 if rain else 0.3 * wet), dt):
				var tree: Array = trees.pick_random()
				bits.add(Bits.DROP, tree[0] + Vector2(randf_range(-1, 1) * tree[2], randf_range(0, 5)), tree[1] * 0.45, Vector2.ZERO, 0, 2, 1.2, Color("bfeaf5"))
	if rain:
		for j in due("chuva", 95 * rich, dt):
			var p := anywhere()
			if watery(p):
				ripple(p, 0.6, 0.65)
			elif randf() < 0.6:
				bits.add(Bits.DROP, p, 0.5, Vector2(randf_range(-14, 14), randf_range(-4, 4)), randf_range(22, 46), 0.6, 1.1, Color("cfeffa", 0.8))
	for z: Zone in shown:
		if (rain or wet > 0.5) and not z.puddles.is_empty():
			for j in due("poça", z.puddles.size() * (2.2 if rain else 0.0) * rich, dt):
				ripple(z.puddles.pick_random()[0] + Vector2(randf_range(-8, 8), randf_range(-3, 3)), 0.35, 0.8)
	if not falls.is_empty():
		for j in due("queda", minf(falls.size(), 14) * 5.0 * rich, dt):
			var p: Vector2 = falls.pick_random() + Vector2(randf_range(-12, 12), 10)
			bits.add(Bits.DROP, p, 1, Vector2(randf_range(-20, 20), randf_range(2, 16)), randf_range(24, 60), 0.9, 1.4, Color("e2ffff"))
			if randf() < 0.35:
				bits.add(Bits.DUST, p, 3, Vector2(randf_range(-9, 9), 4), 9, 1.5, 4.0, Color("e2ffff", 0.22))
	# Areia solta corre rente ao chão quando a rajada passa pela praia.
	if gale > 0.7:
		for j in due("areia", 26 * rich * gale, dt):
			var p := anywhere()
			if sandy(p):
				bits.add(Bits.DUST, p, 1, Vector2(breeze * 1.6, 0), 3, 0.9, 1.3, Color("f3e0ae", 0.8))
	# Gente trabalhando em outra árvore ou pedra: a batida solta lascas do que está sendo batido.
	if due("golpe", 1.52, dt) > 0:
		var folk: Array = game.data.get("folk", [])
		for i in mini(folk.size(), game.data.people.size()):
			if i == int(game.data.id) or str(folk[i].get("action", "")) not in ["Coletando", "Extraindo minério"]:
				continue
			var at := int(game.data.people[i][0])
			var k := int(game.data.tiles[at])
			var p: Vector2 = game.point(at)
			if not k in [3, 4] or not area.has_point(p):
				continue
			for j in some(4):
				bits.add(Bits.CHIP, p + Vector2(-5, 1), 8, Vector2(randf_range(-42, 12), randf_range(-8, 10)), randf_range(30, 70), 1.2, 2.4, Color("c48952") if k == 3 else colors_of(4, at).pick_random())
			if k == 3:
				bits.add(Bits.LEAF, p + Vector2(randf_range(-12, 12), 2), 42, Vector2(breeze * 0.4, 0), 0, 5, 3.4, foliage(game.tree_name(at)).pick_random())
	embers(dt)
	fireflies(dt, rain)

# Árvores e cachoeiras saem dos objetos que land.gd já guardou por pedaço.
func find_things():
	trees = []
	falls = []
	var part_area: Rect2i = game.land.area
	for y in range(part_area.position.y, part_area.end.y):
		for x in range(part_area.position.x, part_area.end.x):
			var part = game.land.chunks.get(Vector2i(x, y))
			if part == null:
				continue
			falls.append_array(part.falls)
			for row in part.objects:
				for o in row:
					if o[3] and o[4].begins_with("tree") and area.has_point(o[0]):
						trees.append([o[0], o[2].size.y, o[2].size.x * 0.36, foliage(o[4])])

func find_fires():
	fires.clear()
	var people: Array = game.data.subjects if game.demo else [game.data.me]
	for a in people:
		if a == null:
			continue
		var action := str(a.get("action", ""))
		if a.get("home") != null and int(a.get("lodge", {}).get("level", 0)) < 3 and (a.get("fire", false) or action in ["Acendendo fogueira", "Acendendo lareira"]):
			var house: bool = a.get("business", {}).get("sites", []).size() >= 1
			fires.append([game.point(int(a.home)) + Vector2(-24 if house else 20, 8 if house else 4), 1.0])
		if a.get("furnace") != null and int(a.get("furnace_fuel", 0)) > 0:
			fires.append([game.point(int(a.furnace)) + Vector2(46, 6), 0.8])
	for c in game.data.get("creations", []):
		var title := str(c.design.name).to_lower()
		if title in FLAMES:
			fires.append([game.point(int(c.pos)) + Vector2(0, -10), 0.6 if title in ["tocha", "lampião"] else 1.0])
	fires = fires.filter(func(f): return area.grow(60).has_point(f[0]))

func embers(dt: float):
	if fires.is_empty():
		return
	for j in due("brasa", fires.size() * 5.0, dt):
		bits.add(Bits.EMBER, fires.pick_random()[0] + Vector2(randf_range(-4, 4), 6), 8, Vector2(randf_range(-6, 6), 0), randf_range(18, 42), randf_range(0.7, 1.5), 1.4, [Color("ffd36b"), Color("ff9a3c")].pick_random())
	for j in due("fumaça", fires.size() * 3.5, dt):
		bits.add(Bits.SMOKE, fires.pick_random()[0] + Vector2(randf_range(-3, 3), 6), 16, Vector2.ZERO, 14, 2.6, 3.0, Color("c9c4bd", 0.26))

func fireflies(dt: float, rain: bool):
	var most := int(26 * Prefs.density()) if darkness() > 0.35 and not rain else 0
	if sparks.size() < most and randf() < 1.0 - exp(-4.0 * dt):
		var p := anywhere()
		if tile(floori(p.x / CELL), floori(p.y / CELL)) in [0, 2, 5]:
			sparks.append([p, Vector2.ZERO, randf() * TAU, 0.0, randf_range(9, 18)])
	var i := sparks.size()
	while i > 0:
		i -= 1
		var s: Array = sparks[i]
		s[3] += dt
		var pull := Vector2.from_angle(sin(s[3] * 0.9 + s[2]) * 3.0 + s[2]) * 13.0
		s[1] = pull + (s[1] - pull) * exp(-1.8 * dt)
		s[0] += s[1] * dt
		if s[3] > s[4] or not area.grow(40).has_point(s[0]) or most == 0 and s[3] < s[4] - 1.0:
			if most == 0 and s[3] < s[4] - 1.0:
				s[4] = s[3] + 1.0
			else:
				sparks.remove_at(i)

func cave_life(dt: float):
	var rich := Prefs.density()
	if bits.glowing < 34 * rich:
		for j in due("cisco", 9, dt):
			bits.add(Bits.MOTE, anywhere(), 0, Vector2(randf_range(-3, 3), randf_range(-3, 1)), 0, randf_range(5, 9), 1.3, Color("ffdca6", 0.75))
	for j in due("goteira", 3.2 * rich, dt):
		var p := anywhere()
		var k := tile(floori(p.x / CELL), floori(p.y / CELL))
		if k in [15, 18]:
			bits.add(Bits.DROP, p, 58, Vector2.ZERO, 0, 2, 1.3, Color("9fdcec"))
	# Batida na rocha: quem minera por perto faz cair pó do teto.
	if due("teto", 1.52, dt) > 0:
		var folk: Array = game.data.get("folk", [])
		for i in mini(folk.size(), game.data.people.size()):
			if str(folk[i].get("action", "")) != "Extraindo minério":
				continue
			var p: Vector2 = game.point(int(game.data.people[i][0]))
			if area.has_point(p):
				for j in some(5):
					bits.add(Bits.CHIP, p + Vector2(randf_range(-26, 26), randf_range(-10, 12)), randf_range(40, 60), Vector2.ZERO, 0, 1.6, randf_range(1, 2), Color("77717f"))
				dust(p, 3, 16.0, Color("8d8794"), 14.0, 1.8)

# ---------------------------------------------------------------- desenho

func place(c: CanvasItem):
	c.draw_set_transform(((c.get_viewport_rect().size / 2) - game.cam * game.zoom).round(), 0, Vector2(game.zoom, game.zoom))

func owns(burst: String) -> bool:
	return burst == "fell"

# Depois do chão e antes das figuras: reflexos, espuma, poças, pegadas e capim.
func draw_ground(c: CanvasItem):
	var started := Time.get_ticks_usec()
	turf.visible = close
	if game.data.is_empty() or inside or not close:
		return
	place(c)
	turf.material.set_shader_parameter("gust", 0.0 if Prefs.reduced else breeze / 55.0)
	turf.material.set_shader_parameter("clock", 0.0 if Prefs.reduced else clock)
	if turf.drawn != shown:
		turf.drawn = shown.duplicate()
		turf.queue_redraw()
	reflections(c)
	if not Prefs.reduced:
		shoreline(c)
	if wet > 0.08:
		var grown := smoothstep(0.08, 0.7, wet)
		for z: Zone in shown:
			for pool in z.puddles:
				if area.has_point(pool[0]):
					var dims := (Art.PUDDLE * lerpf(0.45, 1.0, grown)).round()
					c.draw_texture_rect_region(art.puddle, Rect2((pool[0] - dims / 2).round(), dims), Rect2(Vector2(pool[1] * Art.PUDDLE.x, 0), Art.PUDDLE), Color(1, 1, 1, 0.75 * grown))
	draw_prints(c)
	draw_ripples(c)
	usec_draw = Time.get_ticks_usec() - started

func draw_prints(c: CanvasItem):
	for mark in prints:
		c.draw_rect(Rect2(mark[0], Vector2(3, 2)), Color(mark[2], 0.6 * (1.0 - mark[1] / 9.0)))

func draw_ripples(c: CanvasItem):
	for r in ripples:
		var u: float = r[1] / r[2]
		var f := mini(Art.RING_FRAMES - 1, int(u * Art.RING_FRAMES))
		var dims: Vector2 = Art.RING * r[3]
		c.draw_texture_rect_region(art.ring, Rect2(r[0] - dims / 2, dims), Rect2(Vector2(f * Art.RING.x, 0), Art.RING), Color(0.86, 1, 1, r[4] * (1.0 - u)))

func shoreline(c: CanvasItem):
	# A linha de espuma avança e recua; recalculada 15 vezes por segundo.
	if clock - foam_at > 0.066 or clock < foam_at:
		foam_at = clock
		foam.clear()
		var push := 1.0 + absf(breeze) * 0.03
		for z: Zone in shown:
			for i in range(0, z.shores.size(), 2):
				var p := z.shores[i]
				var edge := z.shores[i + 1]
				var side := edge.orthogonal()
				var beat := sin(clock * 1.4 + (p.x + p.y) * 0.05) * push
				foam.append(p + edge * beat - side * (7 + beat))
				foam.append(p + edge * beat + side * (4 + beat * 2))
			for bank in z.banks:
				var a: Vector2 = bank[0]
				if a.y < area.position.y or a.y > area.end.y:
					continue
				var beat := Vector2((2.6 + sin(clock * 1.4 + a.y * 0.0475 + bank[2]) * 1.5 * push) * bank[2], 0)
				foam.append(a + beat)
				foam.append(bank[1] + beat)
	if foam.size() > 1:
		c.draw_multiline(foam, Color("e6fffa8c"), 1)

func reflections(c: CanvasItem):
	var wobble := 0.0 if Prefs.reduced else 1.2
	var drawn := 0
	for z: Zone in shown:
		for m in z.mirrors:
			if drawn > 7 or Prefs.quality == 0:
				break
			drawn += 1
			for s in m[1]:
				var to: Rect2 = s[0]
				if area.intersects(to):
					to.position.x += sin(clock * 2.2 + to.position.y * 0.35) * wobble
					flipped(c, m[0], to, s[1], Color(0.55, 0.8, 0.85, 0.30))
	drawn = 0
	for i in game.data.people.size():
		var look: Array = game.data.people[i]
		if drawn > 7 or not look[2] or not game.positions.has(i):
			continue
		var p: Vector2 = game.positions[i].round()
		if not area.has_point(p):
			continue
		var seen = mirrored.get(i)
		if seen == null or seen[0] != p:
			var near_water := watery(p + Vector2(0, 8)) or watery(p + Vector2(0, 20))
			seen = [p, mirror(p, Vector2(20, 29), Vector2(20, 29), 3) if near_water else []]
			mirrored[i] = seen
		if seen[1].is_empty():
			continue
		drawn += 1
		var tex: Texture2D = game.Custom.avatar(game, look[1], look[4], int(look[5]) if look.size() > 5 else 0)
		for s in seen[1]:
			var to: Rect2 = s[0]
			to.position.x += sin(clock * 2.6 + to.position.y * 0.45) * wobble
			flipped(c, tex, to, s[1], Color(0.62, 0.85, 0.9, 0.42))

# Altura negativa no destino vira a figura de cabeça para baixo.
func flipped(c: CanvasItem, tex: Texture2D, to: Rect2, from: Rect2, tone: Color):
	c.draw_texture_rect_region(tex, Rect2(to.position, Vector2(to.size.x, -to.size.y)), from, tone)

# Por cima das figuras e por baixo da chuva e da noite.
func draw_over(c: CanvasItem):
	var started := Time.get_ticks_usec()
	if game.data.is_empty():
		return
	place(c)
	if inside:
		draw_ripples(c)
	var origin: Vector2 = ((c.get_viewport_rect().size / 2) - game.cam * game.zoom).round()
	for tree in toppling:
		var stump: Texture2D = game.art.stump
		var ss := stump.get_size() * 0.95
		var fade := 1.0
		if Prefs.reduced:
			fade = 1.0 - tree.t / 0.6
		elif tree.hits >= 4:
			fade = 1.0 - tree.t
		c.draw_texture_rect(stump, Rect2(tree.p - Vector2(ss.x / 2, ss.y), ss), false, Color(1, 1, 1, clampf(fade, 0, 1)))
		c.draw_set_transform(origin + (tree.p - Vector2(0, 5)) * game.zoom, 0.0 if Prefs.reduced else tree.angle, Vector2(game.zoom, game.zoom))
		c.draw_texture_rect(tree.tex, Rect2(Vector2(-tree.dims.x / 2, -tree.dims.y + 5), tree.dims), false, Color(1, 1, 1, clampf(fade, 0, 1)))
		c.draw_set_transform(origin, 0, Vector2(game.zoom, game.zoom))
	for wood in logs:
		var flat: float = clampf(1.0 - wood.z / 40.0, 0.3, 1.0)
		c.draw_rect(Rect2(wood.p + Vector2(-6 * flat, -1), Vector2(12 * flat, 2)), Color(0.04, 0.16, 0.13, 0.35))
		var bob := sin(wood.t * 4.0) if wood.z <= 0 and wood.t > 1.0 else 0.0
		c.draw_set_transform(origin + (wood.p - Vector2(0, wood.z + 5 + bob)) * game.zoom, wood.turn, Vector2(game.zoom, game.zoom))
		c.draw_texture_rect(wood.tex, Rect2(-7, -7, 14, 14), false, Color(1, 1, 1, clampf((3.2 - wood.t) * 3.0, 0, 1)))
		c.draw_set_transform(origin, 0, Vector2(game.zoom, game.zoom))
	if bits.solid.visible_instance_count > 0:
		c.draw_multimesh(bits.solid, null)
	if inside:
		if bits.light.visible_instance_count > 0:
			c.draw_multimesh(bits.light, null)
	elif close:
		var thick := haze() * (0.5 if Prefs.reduced else 1.0)
		if thick > 0.02:
			for j in int(3 + 6 * Prefs.density()):
				var dims := Vector2(300 + j % 3 * 70, 96 + j % 2 * 34)
				var room := area.size + dims * 2
				var x := fposmod(j * 211.0 + clock * (5 + j % 3 * 2) - area.position.x, room.x) - dims.x
				var y := fposmod(j * 97.0 - area.position.y, room.y) - dims.y
				c.draw_texture_rect(art.fog, Rect2(area.position + Vector2(x, y), dims), false, Color(0.86, 0.94, 0.95, 0.24 * thick))
	usec_draw += Time.get_ticks_usec() - started

# Depois do véu da noite: o que tem luz própria.
func draw_glow(c: CanvasItem):
	var started := Time.get_ticks_usec()
	if game.data.is_empty() or inside or not close:
		return
	place(c)
	var dark := darkness()
	for f in fires:
		var power: float = f[1] * (1.0 if Prefs.reduced else flicker)
		var r := (34 + 40 * dark) * power
		c.draw_texture_rect(art.glow, Rect2(f[0] - Vector2(r, r * 0.8), Vector2(r * 2, r * 1.6)), false, Color(1, 0.66, 0.3, (0.10 + 0.34 * dark) * power))
	for s in sparks:
		var blink := maxf(0.0, sin(s[3] * 2.1 + s[2])) * minf(1.0, minf(s[3], s[4] - s[3])) * dark
		if blink > 0.02:
			var p: Vector2 = s[0] + Vector2(0, -9 + sin(s[3] * 1.3 + s[2]) * 4)
			c.draw_texture_rect(art.glow, Rect2(p - Vector2(8, 8), Vector2(16, 16)), false, Color(0.8, 1, 0.42, 0.42 * blink))
			c.draw_rect(Rect2(p.round() - Vector2(0.5, 0.5), Vector2(1.5, 1.5)), Color(0.95, 1, 0.68, blink))
	if bits.light.visible_instance_count > 0:
		c.draw_multimesh(bits.light, null)
	c.draw_set_transform(Vector2.ZERO)
	usec_draw += Time.get_ticks_usec() - started
