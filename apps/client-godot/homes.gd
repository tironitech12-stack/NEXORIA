extends RefCounted
# Moradias que evoluem: figuras, obra com andaime, janelas acesas e fumaça. As regras ficam em sim/housing.rs.
const ART := {26: "casa_tijolo", 27: "casa_moderna", 28: "predio_baixo", 29: "predio_alto"}
const TITLES := {6: "Cabana", 9: "Casa de madeira", 26: "Casa de tijolo", 27: "Casa moderna", 28: "Prédio baixo", 29: "Prédio alto"}
const ROOM := {27: 2, 28: 4, 29: 8}
const CHIMNEY := {9: Vector2(18, -52), 26: Vector2(18, -64)}
const CELL := 24.0

static func load_art(art: Dictionary):
	for n in ART.values():
		art[n] = load("res://art/%s.png" % n)
		art[n + "_luz"] = load("res://art/%s_luz.png" % n)
	art["house_luz"] = load("res://art/house_luz.png")
	art["andaime"] = load("res://art/andaime.png")

static func has(k: int) -> bool:
	return k >= 26 and k <= 29

static func is_big(n: String) -> bool:
	return n in ["casa_tijolo", "casa_moderna", "predio_baixo", "predio_alto"]

static func figure(k: int) -> String:
	return "house" if k == 9 else ART.get(k, "")

# Só gente: bicho atrás da casa não deixa ela transparente.
static func folk(game) -> Array:
	var out := []
	for i in game.data.people.size():
		if game.data.people[i][2] and game.positions.has(i):
			out.append(game.positions[i])
	return out

# Gente atrás da casa: a figura inteira conta, não só a altura de uma árvore.
static func covers(rect: Rect2, foot: Vector2, people: Array) -> bool:
	for at in people:
		if at.y < foot.y - 4 and at.y > rect.position.y + 8 and absf(at.x - foot.x) < rect.size.x / 2 + 6:
			return true
	return false

static func spot(game, b) -> Rect2:
	var p: Vector2 = game.point(int(b.pos))
	var dims: Vector2 = game.art[figure(int(b.kind))].get_size()
	return Rect2((p - Vector2(dims.x / 2, dims.y)).round(), dims)

static func site_foot(game) -> Vector2:
	var site = game.data.get("civilization", {}).get("house")
	return Vector2(-1e6, -1e6) if site == null else game.point(int(site.pos))

# Obra em andamento: a casa nova sobe por trás do andaime, no lote já reservado.
static func draw_site(game):
	var site = game.data.get("civilization", {}).get("house")
	if site == null or not game.art.has(figure(int(site.kind))):
		return
	var area := spot(game, site)
	var tex: Texture2D = game.art[figure(int(site.kind))]
	var done := clampf(float(site.progress) / 100.0, 0.0, 1.0)
	var w := area.size.x
	var h := area.size.y
	var up := roundf(h * lerpf(0.12, 1.0, done))
	# Terra batida cobrindo o pé da casa antiga.
	game.draw_rect(Rect2(area.position.x, area.end.y - 5, w, 6), Color("8a6a44"))
	game.draw_rect(Rect2(area.position.x + 2, area.end.y - 5, w - 4, 2), Color("a98556"))
	game.draw_texture_rect_region(tex, Rect2(area.position.x, area.end.y - up, w, up), Rect2(0, h - up, w, up))
	var level := minf(h, up + 14)
	var y := area.end.y
	var last := area.end.y - level
	while y > last:
		var tall := minf(CELL, y - last)
		var x := area.position.x - 2
		while x < area.end.x:
			var wide := minf(CELL, area.end.x + 2 - x)
			game.draw_texture_rect_region(game.art.andaime, Rect2(x, y - tall, wide, tall), Rect2(0, CELL - tall, wide, tall))
			x += CELL
		y -= CELL

static func seen(game, b, near: Rect2) -> bool:
	return figure(int(b.kind)) != "" and near.intersects(spot(game, b))

# Fumaça em blocos de pixel saindo da chaminé, só com a lareira acesa.
static func draw_smoke(game, near: Rect2):
	if game.zoom < 0.7:
		return
	for b in game.world_buildings():
		if not b.get("smoke", false) or not seen(game, b, near):
			continue
		var top: Vector2 = game.point(int(b.pos)) + CHIMNEY[int(b.kind)]
		for j in 5:
			var u := fposmod(game.elapsed * 0.22 + j * 0.2 + int(b.pos) % 7 * 0.13, 1.0)
			var size := 2.0 + roundf(u * 4)
			var at := (top + Vector2(sin(u * 5 + j) * 3 + u * 9, -u * 26)).round()
			game.draw_rect(Rect2(at - Vector2(size, size) / 2, Vector2(size, size)), Color(0.86, 0.84, 0.8, 0.5 * (1 - u)))

# Depois do véu da noite: só as janelas, e mais fracas onde há gente passando atrás da casa.
static func draw_lights(game, offset: Vector2, z: float, near: Rect2):
	var dark := clampf(-sin((float(game.data.tick) / 1440.0 + 0.08) * TAU) * 2.2, 0, 1)
	if dark <= 0.02:
		return
	var site = game.data.get("civilization", {}).get("house")
	var people := folk(game)
	game.draw_set_transform(offset, 0, Vector2(z, z))
	for b in game.world_buildings():
		var k := int(b.kind)
		if not seen(game, b, near) or site != null and int(site.pos) == int(b.pos):
			continue
		# Casa sem ninguém vivo fica apagada.
		if str(b.get("owner", "")) == "" and b.get("residents", []).is_empty():
			continue
		var area := spot(game, b)
		var see := 0.55 if k >= 26 and covers(area, game.point(int(b.pos)), people) else 1.0
		game.draw_texture_rect(game.art[figure(k) + "_luz"], area, false, Color(1, 1, 1, 0.92 * dark * see))
	game.draw_set_transform(Vector2.ZERO)

static func detail(b) -> String:
	var k := int(b.kind)
	if not ROOM.has(k):
		return ""
	var names: Array = b.get("residents", [])
	return "\nMoradores  ·  %d de %d%s" % [names.size(), ROOM[k], "" if names.is_empty() else "\n" + ", ".join(names)]
