extends RefCounted
# Bichos pequenos do cenário: só enfeite do cliente, sem peso na simulação.
# Cada pedaço do mapa tem moradas fixas (biomes.gd); aqui só vive quem está na tela.
enum { FROG, BUTTERFLY, BEE, DRAGONFLY, BIRD, FISH, CRAB, BAT, CRICKET, LIZARD, FIREFLY }
const NAMES := [
	["Sapo", "Canta de noite e na chuva. Mergulha se chegar perto."],
	["Borboleta", "Vai de flor em flor. Fique parado que ela vem."],
	["Abelha", "Ocupada demais para dar atenção."],
	["Libélula", "Caça mosquito em cima da água."],
	["Passarinho", "Cisca semente no chão e voa por qualquer susto."],
	["Peixe", "Some no fundo quando vê sombra na margem."],
	["Caranguejo", "Anda de lado e se enterra na areia."],
	["Morcego", "Sai da caverna quando escurece."],
	["Grilo", "Mais fácil ouvir do que ver."],
	["Lagartixa", "Toma sol na pedra. Some numa fresta."],
	["Vagalume", "Pisca para achar companhia."],
]
const FACES := ["Sapo-verde", "Sapo-cururu", "Perereca-azul"]
const BIRDS := ["Sabiá", "Tico-tico", "Canário"]
const SHARE := [.3, .4, .22, .15, .3, .25, .2, .15, .12, .1, .2] # fatia de cada espécie no limite da tela
const FLYERS := [BUTTERFLY, BEE, DRAGONFLY, BAT, FIREFLY]
const MAX := 44

class Bug:
	var kind := 0
	var key := 0
	var home := Vector2.ZERO
	var refuge := Vector2.ZERO
	var pos := Vector2.ZERO
	var goal := Vector2.ZERO
	var from := Vector2.ZERO
	var state := 0   # 0 parado, 1 indo, 2 fugindo, 3 escondido
	var wait := 0.0
	var span := 0.0
	var age := 0.0
	var high := 0.0
	var alpha := 0.0
	var left := false
	var leaving := false
	var row := 0
	var frame := 0
	var luck := 0.0
	var sing := 0.0
	var patch
	var foe := [9999.0, Vector2.ZERO, false]

var game
var life
var alive: Array[Bug] = []
var known := {}
var rng := RandomNumberGenerator.new()
var sheet: Texture2D
var corner := Vector2.ZERO
var clock := 0.0
var census := 0.0
var rings := []
var players: Array[AudioStreamPlayer] = []
var voices := {}
var next := 0
var quiet := {}
var still_for := 0.0
var fireflies := true
var usec := 0
var turn := 0

func setup(owner_game, owner_life):
	game = owner_game
	life = owner_life
	# O ambient.gd já tem vagalumes: com ele no jogo, os daqui não aparecem.
	fireflies = game.get("ambient") == null
	sheet = life.whole(game.art.bioma_fauna)
	corner = life.corner(game.art.bioma_fauna)
	for n in ["sapo1", "sapo2", "sapo3", "grilo1", "grilo2", "passaro1", "passaro2", "passaro3", "mergulho", "asas"]:
		var path := "res://audio/sfx/bioma_%s.wav" % n
		if ResourceLoader.exists(path):
			voices[n] = load(path)
	for i in 5:
		var p := AudioStreamPlayer.new()
		game.add_child(p)
		players.append(p)

# Um som curto vindo de um ponto: mais baixo longe do centro e com o mapa afastado.
func voice(n: String, at: Vector2, gain: float, rest := .25):
	if Prefs.muted or Prefs.sfx <= 0 or not voices.has(n) or DisplayServer.get_name() == "headless":
		return
	var family := n.rstrip("0123456789")
	if clock < quiet.get(family, 0.0):
		return
	quiet[family] = clock + rest
	var reach: float = game.get_viewport_rect().size.x / game.zoom * .6
	var near := 1.0 - at.distance_to(game.cam) / reach
	if near <= 0:
		return
	var p := players[next]
	next = (next + 1) % players.size()
	p.stream = voices[n]
	p.volume_linear = Prefs.sfx * gain * near * clampf(game.zoom / 2.0, .35, 1)
	p.pitch_scale = rng.randf_range(.92, 1.1)
	p.play()

func out_now(kind: int, dark: float, rain: bool, season: int) -> bool:
	match kind:
		BUTTERFLY: return dark < .35 and not rain and season != 3
		BEE: return dark < .3 and not rain and season != 3
		DRAGONFLY: return dark < .5 and not rain
		BIRD: return dark < .6 and not rain
		LIZARD: return dark < .4 and not rain
		BAT: return dark > .35 and not rain
		CRICKET: return dark > .4 and not rain
		FIREFLY: return fireflies and dark > .45 and not rain
	return true

func tick(dt: float, inside: bool):
	var started := Time.get_ticks_usec()
	clock += dt
	if inside or game.zoom < .9:
		alive.clear()
		known.clear()
		rings.clear()
		usec = 0
		return
	turn += 1
	still_for = 0.0 if life.people_moving else still_for + dt
	census -= dt
	if census <= 0:
		census = .4
		count()
	for n in range(alive.size() - 1, -1, -1):
		var b := alive[n]
		b.alpha = move_toward(b.alpha, 0.0 if b.leaving else 1.0, dt * 1.6)
		if b.leaving and b.alpha <= 0:
			known.erase(b.key)
			alive.remove_at(n)
			continue
		b.age += dt
		b.wait -= dt
		b.sing -= dt
		# Quem está perto muda devagar: cada bicho olha em volta um quadro a cada quatro.
		if (turn + n) % 4 == 0:
			b.foe = threat(b.pos)
		live(b, dt)
	for n in range(rings.size() - 1, -1, -1):
		rings[n][1] += dt
		if rings[n][1] > .7:
			rings.remove_at(n)
	usec = Time.get_ticks_usec() - started

# De tempos em tempos: quem entra, quem sai. O limite acompanha a área que aparece.
func count():
	var dark: float = life.darkness()
	var rain: bool = life.raining()
	var screen: Vector2 = game.get_viewport_rect().size / game.zoom
	var limit := int(clampf(screen.x * screen.y / 576.0 * .06, 14, MAX) * Prefs.density())
	var view := Rect2(game.cam - screen / 2, screen).grow(70)
	var tally := PackedInt32Array()
	tally.resize(SHARE.size())
	for b in alive:
		if not view.has_point(b.pos) or not out_now(b.kind, dark, rain, life.season) or not is_instance_valid(b.patch):
			b.leaving = true
		if not b.leaving:
			tally[b.kind] += 1
	var free := limit - alive.size()
	if free <= 0:
		return
	var area: Rect2i = game.land.area
	for y in range(area.position.y, area.end.y):
		for x in range(area.position.x, area.end.x):
			var c = game.land.chunks.get(Vector2i(x, y))
			if c == null or c.bio == null:
				continue
			for h in c.bio.homes:
				if not view.has_point(h[1]):
					continue
				var kind: int = h[0]
				if kind == CRICKET and fireflies and int(h[1].x) % 5 < 3:
					kind = FIREFLY
				if tally[kind] >= maxi(2, int(limit * SHARE[kind])) or not out_now(kind, dark, rain, life.season):
					continue
				var key := int(h[1].x) * 40000 + int(h[1].y) * 2
				if known.has(key):
					continue
				known[key] = true
				tally[kind] += 1
				born(kind, key, h, c.bio)
				free -= 1
				if free <= 0:
					return

func born(kind: int, key: int, h: Array, patch):
	var b := Bug.new()
	b.kind = kind
	b.key = key
	b.home = h[1]
	b.refuge = h[2]
	b.pos = h[1]
	b.goal = h[1]
	b.patch = patch
	b.luck = float(life.scatter(int(h[1].x), int(h[1].y)) % 1000) / 1000.0
	b.wait = b.luck * 3
	b.sing = 1.0 + b.luck * 5
	b.left = b.luck > .5
	match kind:
		FROG: b.row = int(b.luck * 3)
		BUTTERFLY: b.row = 3 + int(b.luck * 4)
		BEE: b.row = 7
		DRAGONFLY: b.row = 8 + int(b.luck * 2)
		BIRD: b.row = 10 + int(b.luck * 3)
		FISH: b.row = 14 if b.luck > .72 else 13
		CRAB: b.row = 15
		BAT: b.row = 16
		CRICKET: b.row = 17
		LIZARD: b.row = 18
	alive.append(b)

# Pessoa ou animal mais perto: [distância, ponto, andando].
func threat(p: Vector2) -> Array:
	var best := [9999.0, Vector2.ZERO, false]
	for w in life.walkers:
		var d := p.distance_to(w[0])
		if d < best[0]:
			best = [d, w[0], w[1]]
	return best

func tile(p: Vector2) -> int:
	var col := floori(p.x / 24)
	var row := floori(p.y / 24)
	if col < -128 or col > 191 or row < 0 or row > 639:
		return -1
	return int(game.data.tiles[game.tile_id(col, row)])

func splash(p: Vector2, size := 1.0):
	if rings.size() < 12:
		rings.append([p, 0.0, size])

func head(b: Bug, to: Vector2, time: float, state := 1):
	b.from = b.pos
	b.goal = to
	b.span = maxf(.05, time)
	b.wait = b.span
	b.state = state
	if absf(to.x - b.pos.x) > .5:
		b.left = to.x < b.pos.x

func glide(b: Bug) -> float:
	var u := clampf(1.0 - b.wait / b.span, 0, 1)
	b.pos = b.from.lerp(b.goal, u)
	return u

func live(b: Bug, dt: float):
	if Prefs.reduced:
		# Animações reduzidas: bichos de chão ficam parados; os que voam só aparecem pousados.
		b.frame = 2 if b.kind == BUTTERFLY else 0
		b.high = 0
		var near: Array = b.foe
		if b.kind in [BEE, DRAGONFLY, BAT] or near[0] < 26:
			b.alpha = 0
		return
	match b.kind:
		FROG: frog(b)
		BUTTERFLY: butterfly(b, dt)
		BEE: bee(b)
		DRAGONFLY: dragonfly(b)
		BIRD: bird(b)
		FISH: fish(b)
		CRAB: crab(b)
		BAT: bat(b)
		CRICKET: cricket(b)
		LIZARD: lizard(b)
		FIREFLY: firefly(b)

func frog(b: Bug):
	var t: Array = b.foe
	if b.state == 3:
		b.alpha = 0
		if b.wait <= 0 and t[0] > 70:
			b.pos = b.home
			b.state = 0
			b.wait = 2
			splash(b.refuge)
		return
	if b.state == 0 and t[0] < 38:
		# Salto para a água, com o corpo esticado.
		head(b, b.refuge, .42, 2)
		b.frame = 2
	if b.state > 0:
		var u := glide(b)
		b.high = sin(u * PI) * (13 if b.state == 2 else 7)
		b.frame = 2
		if u >= 1:
			b.high = 0
			if b.state == 2:
				splash(b.pos, 1.5)
				voice("mergulho", b.pos, .28)
				b.state = 3
				b.wait = 5 + b.luck * 6
			else:
				b.state = 0
				b.wait = rng.randf_range(2, 7)
		return
	var loud: bool = life.darkness() > .3 or life.raining()
	b.frame = 1 if loud and b.sing < .5 else 0
	if loud and b.sing <= 0:
		b.sing = rng.randf_range(2.5, 8)
		voice("sapo%d" % (b.row + 1), b.pos, .16, .5)
	if b.wait <= 0:
		# Pula perto de casa, sem entrar na água nem em cima de nada.
		var to := b.home + Vector2(rng.randf_range(-22, 22), rng.randf_range(-12, 12))
		if tile(to) == 0 and (to.y >= 1536 or to.x < 0 or to.x >= 1536 or life.dry(to, 0)):
			head(b, to, .34)
		else:
			b.wait = 1

func butterfly(b: Bug, _dt: float):
	var t: Array = b.foe
	if b.state == 0:
		b.high = 0
		b.frame = 2 if fmod(b.age * .8 + b.luck, 1.0) < .72 else 0
		if (t[0] < 24 and t[2]) or b.wait <= 0:
			var to := b.home
			var flowers: PackedVector2Array = b.patch.blooms
			if flowers.size() > 0:
				to = flowers[rng.randi() % flowers.size()]
			if to.distance_to(b.pos) > 170:
				to = b.home
			if still_for > 5 and t[0] < 110 and rng.randf() < .4:
				to = t[1] + Vector2(rng.randf_range(-14, 14), -26) # curiosa com quem está parado
			head(b, to, clampf(to.distance_to(b.pos) / 26.0, 1.2, 7))
		return
	var u := glide(b)
	var loose := sin(u * PI)
	b.pos += Vector2(sin(b.age * 3.1 + b.luck * 9) * 7, cos(b.age * 4.3) * 5) * loose
	b.high = loose * 9 + absf(sin(b.age * 7)) * 2
	b.frame = [0, 1][int(b.age * 9) % 2]
	if u >= 1:
		b.state = 0
		b.wait = rng.randf_range(2.5, 7)

func bee(b: Bug):
	b.frame = int(b.age * 24) % 2
	b.high = 3 + sin(b.age * 9) * 1.2
	if b.state == 0:
		b.pos = b.goal + Vector2(sin(b.age * 5 + b.luck * 6) * 3, cos(b.age * 7) * 2)
		if b.wait <= 0:
			var flowers: PackedVector2Array = b.patch.blooms
			var to := flowers[rng.randi() % flowers.size()] if flowers.size() > 0 else b.home
			if to.distance_to(b.pos) > 130:
				to = b.home
			head(b, to, clampf(to.distance_to(b.pos) / 46.0, .4, 3))
	elif glide(b) >= 1:
		b.state = 0
		b.wait = rng.randf_range(1.2, 3.4)

func dragonfly(b: Bug):
	b.frame = int(b.age * 20) % 2
	b.high = 7 + sin(b.age * 3) * 1.5
	var t: Array = b.foe
	if b.state == 0:
		if b.wait <= 0 or t[0] < 34:
			var to := b.home + Vector2(rng.randf_range(-60, 60), rng.randf_range(-44, 44))
			if tile(to) == 1:
				head(b, to, to.distance_to(b.pos) / 130.0 + .1)
			else:
				b.wait = .2
	elif glide(b) >= 1:
		b.state = 0
		b.wait = rng.randf_range(.6, 2.8)

func bird(b: Bug):
	if b.state == 3:
		b.alpha = 0
		if b.wait <= 0 and threat(b.home)[0] > 110:
			# Volta planando de fora da tela.
			b.pos = b.home + Vector2(-140 if b.luck > .5 else 140, -120)
			head(b, b.home, 1.8, 4)
		return
	if b.state == 2 or b.state == 4:
		var u := glide(b)
		b.frame = 2 + int(b.age * 11) % 2
		b.high = 70 * (u * u if b.state == 2 else (1 - u) * (1 - u))
		if b.state == 2:
			b.alpha = minf(b.alpha, 1.6 - u * 1.6)
		if u >= 1:
			b.high = 0
			b.wait = rng.randf_range(9, 20) if b.state == 2 else 1.0
			b.state = 3 if b.state == 2 else 0
		return
	var t: Array = b.foe
	if t[0] < (62 if t[2] else 34):
		var away: Vector2 = (b.pos - t[1]).normalized() * 190
		head(b, b.pos + Vector2(away.x + (60 if away.x > 0 else -60), away.y * .5), 1.7, 2)
		voice("asas", b.pos, .22, .4)
		return
	if b.state == 1:
		var u := glide(b)
		b.high = sin(u * PI) * 3
		b.frame = 0
		if u >= 1:
			b.state = 0
			b.high = 0
			b.wait = rng.randf_range(.8, 3)
		return
	b.frame = 1 if fmod(b.age * 1.7 + b.luck * 3, 2.4) < .7 and int(b.age * 7) % 2 == 0 else 0
	if b.sing <= 0:
		b.sing = rng.randf_range(6, 16)
		voice("passaro%d" % (b.row - 9), b.pos, .13, 1.2)
	if b.wait <= 0:
		var to := b.home + Vector2(rng.randf_range(-26, 26), rng.randf_range(-14, 14))
		if tile(to) == 0 and life.dry(to, 0 if to.y < 1536 and to.x >= 0 and to.x < 1536 else 9999):
			head(b, to, .22)
		b.wait = maxf(b.wait, .22)

func fish(b: Bug):
	b.frame = int(b.age * (9 if b.state == 2 else 3)) % 2
	var t: Array = b.foe
	if b.state != 2 and t[0] < 46 and t[2]:
		var to: Vector2 = b.pos + (b.pos - t[1]).normalized() * 46
		head(b, to if wet(to) else b.home, .5, 2)
	if b.state > 0:
		var u := glide(b)
		if u >= 1:
			b.state = 0
			b.wait = rng.randf_range(.3, 2)
			# De vez em quando belisca a superfície.
			if rng.randf() < .16:
				splash(b.pos)
	elif b.wait <= 0:
		var to := b.home + Vector2(rng.randf_range(-58, 58), rng.randf_range(-34, 34))
		if t[0] < 90 and still_for > 4:
			to = b.pos.lerp(t[1], .35) # curioso com quem espera na margem
		if wet(to):
			head(b, to, to.distance_to(b.pos) / 15.0 + .3)
		else:
			b.wait = .3

func wet(p: Vector2) -> bool:
	for dx in [-11, 11]:
		if tile(p + Vector2(dx, 0)) != 1:
			return false
	return tile(p - Vector2(0, 9)) == 1 and life.soaked(p, 0 if p.y < 1536 and p.x >= 0 and p.x < 1536 else 9999)

func crab(b: Bug):
	var t: Array = b.foe
	if b.state == 3:
		b.alpha = 0
		if b.wait <= 0 and t[0] > 66:
			b.state = 0
			b.wait = 1.5
		return
	if b.state != 2 and t[0] < 36:
		var side := -1.0 if t[1].x > b.pos.x else 1.0
		var to := b.pos + Vector2(side * 30, 0)
		head(b, to if tile(to) == 25 else b.pos + Vector2(-side * 6, 0), .45, 2)
	if b.state > 0:
		var u := glide(b)
		b.frame = int(b.age * (16 if b.state == 2 else 8)) % 2
		if u >= 1:
			if b.state == 2:
				b.state = 3
				b.wait = rng.randf_range(4, 9)
			else:
				b.state = 0
				b.wait = rng.randf_range(1, 4)
	else:
		b.frame = 0
		if b.wait <= 0:
			var to := b.home + Vector2(rng.randf_range(-34, 34), rng.randf_range(-8, 8))
			if tile(to) == 25:
				head(b, to, absf(to.x - b.pos.x) / 24.0 + .2)
			else:
				b.wait = .3

func bat(b: Bug):
	var t := b.age * (1.1 + b.luck * .5) + b.luck * 20
	var next_pos := b.home + Vector2(sin(t) * (46 + b.luck * 40), sin(t * 1.7 + 1) * 26)
	b.left = next_pos.x < b.pos.x
	b.pos = next_pos
	b.high = 22 + sin(b.age * 3) * 6
	b.frame = int(b.age * 10) % 2

func cricket(b: Bug):
	var t: Array = b.foe
	if b.state == 0 and t[0] < 26:
		head(b, b.pos + (b.pos - t[1]).normalized() * 26, .3)
	if b.state > 0:
		b.high = sin(glide(b) * PI) * 10
		if b.wait <= 0:
			b.state = 0
			b.high = 0
			b.pos = b.goal
			b.sing = 4
	if b.sing <= 0 and b.state == 0:
		b.sing = rng.randf_range(2, 5)
		voice("grilo%d" % (1 + int(b.luck * 2)), b.pos, .09, .9)

func lizard(b: Bug):
	var t: Array = b.foe
	if b.state == 3:
		b.alpha = 0
		if b.wait <= 0 and t[0] > 60:
			b.state = 0
			b.pos = b.home
		return
	if b.state != 2 and t[0] < 40:
		head(b, b.refuge, .25, 2)
	if b.state > 0:
		b.frame = int(b.age * 16) % 2
		if glide(b) >= 1:
			b.wait = 6 if b.state == 2 else rng.randf_range(2, 6)
			b.state = 3 if b.state == 2 else 0
	elif b.wait <= 0:
		head(b, b.home + Vector2(rng.randf_range(-12, 12), rng.randf_range(-3, 3)), .3)

func firefly(b: Bug):
	b.pos = b.home + Vector2(sin(b.age * .5 + b.luck * 9) * 18, cos(b.age * .37 + b.luck * 5) * 11)
	b.high = 12 + sin(b.age * .9) * 5

# ---------------------------------------------------------------- desenho

func draw(c: CanvasItem, above: bool):
	if alive.is_empty() and rings.is_empty():
		return
	var shade: Texture2D = game.art.shadow
	var dim := .3 * Prefs.shadow_alpha()
	if not above:
		for r in rings:
			var u: float = r[1] / .7
			var w: float = (2 + u * 9) * r[2]
			c.draw_polyline(PackedVector2Array([r[0] + Vector2(-w, 0), r[0] + Vector2(-w * .6, w * .32), r[0] + Vector2(w * .6, w * .32), r[0] + Vector2(w, 0), r[0] + Vector2(w * .6, -w * .32), r[0] + Vector2(-w * .6, -w * .32), r[0] + Vector2(-w, 0)]), Color(.83, .97, 1, .7 * (1 - u)), 1)
	for b in alive:
		var flying := b.kind in FLYERS or (b.kind == BIRD and b.high > 5)
		if flying != above or b.alpha <= .01:
			continue
		var at := Vector2(b.pos.x, b.pos.y - b.high).round()
		if b.kind == FIREFLY:
			var glow := maxf(0, sin(b.age * 2 + b.luck * 6)) * b.alpha
			c.draw_texture_rect(shade, Rect2(at - Vector2(7, 7), Vector2(14, 14)), false, Color(.75, 1, .4, .22 * glow))
			c.draw_rect(Rect2(at - Vector2(1, 1), Vector2(2, 2)), Color(.95, 1, .6, glow))
			continue
		if b.kind != FISH and dim > 0:
			var w := 5.0 if b.high < 5 else 3.5
			c.draw_texture_rect(shade, Rect2(b.pos.round() - Vector2(w, w * .35), Vector2(w * 2, w * .7)), false, Color(.035, .157, .129, dim * b.alpha))
		var flip := b.left
		if b.kind == FISH:
			flip = not flip # a figura do peixe nada para a esquerda
		var tone := Color(1, 1, 1, b.alpha * (.62 if b.kind == FISH else 1.0))
		c.draw_texture_rect_region(sheet, Rect2(at - Vector2(8, 15 if b.kind != FISH else 8), Vector2(-16 if flip else 16, 16)), Rect2(corner + Vector2(b.frame, b.row) * 16, Vector2(16, 16)), tone)

func under(p: Vector2):
	var best := 10.0
	var found = null
	for b in alive:
		var d := p.distance_to(b.pos - Vector2(0, b.high + (0 if b.kind == FISH else 5)))
		if d < best and b.alpha > .5:
			best = d
			found = [NAMES[b.kind][0], NAMES[b.kind][1]]
			if b.kind == FROG:
				found[0] = FACES[b.row]
			elif b.kind == BIRD:
				found[0] = BIRDS[b.row - 10]
	return found
