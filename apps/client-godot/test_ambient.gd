extends SceneTree
# Física do ambiente sem servidor: mesma trajetória em qualquer taxa de quadros, reação só a
# mudanças que vieram no remendo, pool limitado e nenhum bloco do mundo alterado.
class FakeLand extends Node2D:
	var area := Rect2i()
	var chunks := {}
class FakeGame extends Node2D:
	const VEINS = ["d97951"]
	var data := {}
	var art := {}
	var positions := {}
	var zoom := 2.35
	var cam := Vector2(400, 400)
	var demo := false
	var cave := false
	var land := FakeLand.new()
	func tile_id(x, y): return [7, 5, 3, 4, 0, 1, 2, 6, 8][(int(x) + 256) / 64] * 40960 + int(y) * 64 + posmod(int(x), 64)
	func point(i): return Vector2(([4, 5, 6, 2, 3, 1, 7, 0, 8][int(i) / 40960] - 4) * 64 + int(i) % 64, int(i) % 40960 / 64) * 24 + Vector2(12, 12)
	func tree_name(_i, _tiles = null): return "tree0"
	func plant_name(_i, _k): return "fruit"
	func inside_view(): return cave

var prefs
var failed := 0

func _initialize():
	run.call_deferred()

func check(ok: bool, what: String):
	if not ok:
		failed += 1
		printerr("FALHOU: ", what)

func world() -> Dictionary:
	var tiles := []
	tiles.resize(368640)
	tiles.fill(0)
	for i in 300:
		tiles[(10 + i / 20) * 64 + 8 + i % 20] = [3, 4, 0, 0][i % 4]
	return {"tiles": tiles, "tick": 0, "weather": [false, 20], "people": [], "animals": [], "folk": [], "creations": [], "id": 0, "me": {"action": ""}}

func stage():
	var game := FakeGame.new()
	for n in ["vale", "tree0", "stone", "fruit", "rock", "ore", "stump", "ico_tora", "glowshroom"]:
		game.art[n] = load("res://art/" + n + ".png")
	game.data = world()
	game.add_child(game.land)
	root.add_child(game)
	var ambient = load("res://ambient.gd").new()
	ambient.setup(game)
	return [game, ambient]

func change(game, ambient, at: int, to: int, patch = true):
	var now: Dictionary = game.data.duplicate()
	now.tiles = game.data.tiles.duplicate()
	now.tiles[at] = to
	ambient.state_changed(game.data, {"tiles": {str(at): [to]}} if patch else null, now)
	game.data = now

func run():
	prefs = root.get_node("Prefs")
	prefs.reduced = false
	prefs.quality = 2
	var view := Rect2(130, 230, 545, 306)
	var ends := []
	for fps in [30, 60, 240]:
		var pair = stage()
		var bits = pair[1].bits
		pair[1].vale = null
		pair[0].data.tiles[0] = 0
		bits.add(bits.CHIP, Vector2(300, 900), 10, Vector2(40, 10), 90, 9, 3, Color.WHITE)
		bits.add(bits.LEAF, Vector2(300, 900), 40, Vector2(0, 0), 0, 9, 3, Color.WHITE)
		var grass = load("res://ambient_grass.gd")
		var step: PackedFloat32Array = grass.solve(1.0 / fps)
		var x := 1.0
		var v := 0.0
		for f in fps * 3 / 10:
			var old := x
			x = step[0] * old + step[1] * v
			v = step[2] * old + step[3] * v
		for f in fps * 3:
			bits.tick(1.0 / fps, 12.0)
		ends.append([bits.px[0], bits.px[1], x, bits.pz[0]])
		pair[0].free()
	print("fim a 30/60/240 fps: ", ends)
	for e in ends:
		check(absf(e[0] - ends[2][0]) < 4 and absf(e[1] - ends[2][1]) < 4, "trajetória muda com os quadros")
		check(absf(e[2] - ends[2][2]) < 0.001, "mola do capim muda com os quadros")
		check(e[3] == 0.0, "lasca não assentou")

	var pair = stage()
	var game = pair[0]
	var ambient = pair[1]
	for f in 60:
		ambient.tick(1 / 60.0, view)
	check(ambient.toppling.is_empty() and ambient.logs.is_empty(), "árvore caiu sem o servidor mandar")
	var tree := 10 * 64 + 12
	change(game, ambient, tree, 0, false)
	check(ambient.toppling.is_empty(), "estado completo não pode derrubar árvore")
	tree += 4
	check(int(game.data.tiles[tree]) == 3, "cenário do teste")
	change(game, ambient, tree, 0)
	check(ambient.toppling.size() == 1, "árvore cortada não tombou")
	var stone := 10 * 64 + 17
	check(int(game.data.tiles[stone]) == 4, "cenário do teste")
	var before: int = ambient.bits.count
	change(game, ambient, stone, 0)
	check(ambient.bits.count > before + 15, "pedra quebrada sem lascas")
	var print_of := hash(game.data.tiles)
	var saw_logs := false
	for f in 60 * 8:
		ambient.tick(1 / 60.0, view)
		saw_logs = saw_logs or ambient.logs.size() == 2
	check(saw_logs and ambient.logs.is_empty() and ambient.toppling.is_empty(), "queda não terminou")
	check(hash(game.data.tiles) == print_of, "o ambiente alterou o mundo")

	for i in 60:
		ambient.shatter(Vector2(400, 400), [Color.WHITE])
		ambient.built(Vector2(400, 400), 20)
	check(ambient.bits.count <= ambient.bits.limit, "pool estourou")
	prefs.quality = 0
	ambient.bits.clear()
	ambient.tick(1 / 60.0, view)
	check(ambient.bits.limit < 180, "qualidade baixa não reduz o pool")
	prefs.quality = 2
	prefs.reduced = true
	ambient.bits.clear()
	change(game, ambient, tree + 4, 0)
	for f in 90:
		ambient.tick(1 / 60.0, view)
	check(ambient.bits.count == 0 and ambient.toppling.is_empty() and ambient.logs.is_empty(), "animações reduzidas ainda soltam partículas")
	prefs.reduced = false

	print("AMBIENT OK" if failed == 0 else "AMBIENT FALHOU")
	quit(failed)
