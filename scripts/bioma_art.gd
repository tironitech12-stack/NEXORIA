extends SceneTree
# Figuras originais dos biomas, em três folhas: flora baixa, flora alta e bichos pequenos.
# Uso, na raiz: godot --headless --script scripts/bioma_art.gd
# As linhas seguem a ordem de LOW, TALL e FAUNA em apps/client-godot/biomes.gd e critters.gd.
const OUT := "apps/client-godot/art/bioma/"
const LOW := 24
const TALL := 40
const G0 := "0f3a35"
const G1 := "1b5a40"
const G2 := "2f7f45"
const G3 := "5aa548"
const G4 := "9ccb58"

var img: Image
var ox := 0
var oy := 0
var cell := 24
var rng := RandomNumberGenerator.new()

func dot(x: int, y: int, c: String):
	if x >= 0 and y >= 0 and x < cell and y < cell:
		img.set_pixel(ox + x, oy + y, Color(c))

func bar(x: int, y: int, w: int, h: int, c: String):
	for j in h:
		for i in w:
			dot(x + i, y + j, c)

func seg(x0: float, y0: float, x1: float, y1: float, c: String):
	var n := int(maxf(absf(x1 - x0), absf(y1 - y0)))
	for i in n + 1:
		var u := float(i) / maxi(1, n)
		dot(roundi(lerpf(x0, x1, u)), roundi(lerpf(y0, y1, u)), c)

# Folha comprida em arco: sai de (x, y), sobe e cai para o lado.
func blade(x: float, y: float, reach: float, tall: float, dark: String, light: String):
	var last := Vector2i(-1, -1)
	for i in 61:
		var u := i / 60.0
		var p := Vector2i(roundi(x + reach * pow(u, 1.4)), roundi(y - tall * sin(u * 2.0)))
		if p == last:
			continue
		last = p
		dot(p.x, p.y, light if u > .4 else dark)

func stamp(rows: Array, pal: Dictionary, x: int, y: int):
	for j in rows.size():
		for i in rows[j].length():
			if pal.has(rows[j][i]):
				dot(x + i, y + j, pal[rows[j][i]])

func blob(cx: float, cy: float, rx: float, ry: float, tones: Array, rough := .18):
	for y in range(int(cy - ry - 2), int(cy + ry + 3)):
		for x in range(int(cx - rx - 2), int(cx + rx + 3)):
			var d := Vector2((x - cx) / rx, (y - cy) / ry)
			if d.length() + rng.randf_range(-rough, rough) > 1.0:
				continue
			var lit := clampf(.5 - d.y * .5 - d.x * .25 + rng.randf_range(-.12, .12), 0, .999)
			dot(x, y, tones[int(lit * tones.size())])

func at(col: int, row: int, size: int):
	cell = size
	ox = col * size
	oy = row * size

func fresh(name_seed: int, v: int):
	rng.seed = name_seed * 977 + v * 131 + 5

const DAISY := [".www.", "wwyww", "wyYyw", "wwyww", ".wsw."]
const DAISY_SHUT := [".w.", "wws", "gsg", ".g."]
const POPPY := [".ll.rr.", "lrrdrrr", "rrdkdrr", ".rrdrr.", "..rrr.."]
const POPPY_SHUT := [".r.", "rrd", "rrd", ".g."]
const TULIP := ["l.r.d", "lrrrd", "lrrrd", "lrrdd", ".rdd."]
const TULIP_SHUT := [".r.", "lrd", "lrd", "lrd", ".d."]
const ROSE := [".lrr.", "lrdrr", "rdlrd", "rrrdr", ".drd."]
const ROSE_BUD := [".r.", "rrd", "gdg"]
const TINY := [".b.", "byb", ".b."]
const SUN := ["....yYy....", "..yYyYyYy..", ".yYYYYYYYy.", ".yYYbbbYYy.", "yYYbnbnbYYy", "YyYbbnbbYyY", "yYYbnbnbYYo", ".yYYbbbYYo.", ".yyYYYYYyo.", "..oyoyoyo..", "....oyo...."]
const SUN_SHUT := ["..gggg...", ".gyYYyg..", "gyYbbYyg.", "gYbnnbYyg", ".yYbbYyy.", "..yyYyy..", "...y.y..."]

func leaves(x: int, y: int, n: int, wide: float, tall: float):
	for i in n:
		var side := lerpf(-1, 1, i / float(maxi(1, n - 1)))
		var tip := Vector2(x + side * wide * rng.randf_range(.6, 1.0), y - tall * rng.randf_range(.55, 1.0) * (1.1 - absf(side) * .5))
		seg(x + side, y, tip.x, tip.y, G1 if i % 2 else G2)
		dot(roundi(tip.x), roundi(tip.y), G3)

# Flores de haste: aberta, fechada e só folhas, lado a lado.
func posy(row: int, v: int, open: Array, shut: Array, pal: Dictionary, tall: Vector2, count: int, leaf := 5.0):
	for f in 3:
		fresh(row, v)
		at(v * 3 + f, row, LOW)
		var spots := []
		for i in count:
			spots.append([rng.randf_range(4.5, 18.5), rng.randf_range(tall.x, tall.y), rng.randi_range(-2, 2)])
		if count > 1:
			for i in count:
				spots[i][0] = 5.0 + 13.5 * i / (count - 1) + rng.randf_range(-1.5, 1.5)
		spots.sort_custom(func(a, b): return a[1] > b[1])
		for s in spots:
			var root := roundi(lerpf(12, s[0], .6))
			leaves(root, 22, 4, leaf * .8, leaf)
			if f == 2:
				continue
			var top := roundi(22 - s[1])
			seg(root, 22, s[0], top + 2, G2)
			var art: Array = open if f == 0 else shut
			stamp(art, pal, roundi(s[0]) - art[0].length() / 2, top - art.size() / 2)

func low_sheet():
	img = Image.create_empty(LOW * 12, LOW * 24, false, Image.FORMAT_RGBA8)
	for v in 4:
		posy(0, v, DAISY, DAISY_SHUT, {"w": "fff8e6", "s": "cfd3c4", "y": "f5c33d", "Y": "d98e2b", "g": G3}, Vector2(6, 12), 2 + v % 3)
		posy(1, v, POPPY, POPPY_SHUT, {"l": "ff8560", "r": "e2452f", "d": "a8262c", "k": "2a1a22", "g": G3}, Vector2(8, 15), 2 + v % 2)
		var tone: Array = [["ff9a86", "e2504a", "a52c40"], ["ffe98f", "f4b93a", "c47a27"], ["ffd0dd", "ec7fa6", "b14a7c"], ["dcb7ff", "9d68d6", "66409c"]][v]
		posy(2, v, TULIP, TULIP_SHUT, {"l": tone[0], "r": tone[1], "d": tone[2]}, Vector2(9, 14), 2 + v % 2, 7.0)
		lavender(v)
		posy(4, v, TINY, [".b.", ".g."], {"b": ["86b8f2", "a9a2f5", "86b8f2", "f2f0ff"][v], "y": "ffe07a", "g": G3}, Vector2(3, 8), 5, 4.0)
		calla(v)
		lily(v)
		vine(v, 7, {"b": "7f8cf0", "y": "fff3c9"}, false)
		vine(v, 8, {"b": "c569c9", "y": "fff3c9"}, true)
		cactus_ball(v)
	for v in 12:
		mushrooms(v)
		moss(v)
		fern(v)
		bromelia(v)
		needles(v)
		litter(v)
		dry_grass(v)
		beach_grass(v)
		starfish(v)
		seaweed(v)
		pebbles(v)
		clover(v)
		hanging(v)
	img.save_png(OUT + "flora_baixa.png")

func lavender(v: int):
	for f in 3:
		fresh(3, v)
		at(v * 3 + f, 3, LOW)
		for i in 5 + v % 3:
			var x := 4.0 + 16.0 * i / (4 + v % 3) + rng.randf_range(-1, 1)
			var top := rng.randi_range(4, 10)
			var root := roundi(lerpf(12, x, .55))
			seg(root, 22, x, top + 7, "5d8f6a")
			if f == 2:
				seg(x, top + 7, x, top + 9, "86ad7c")
				continue
			var c := roundi(x)
			for k in 7:
				dot(c, top + k, "b79cf0" if k % 2 == 0 else "8a63cf")
				if k > 0 and k % 2 == 1:
					dot(c - 1, top + k, "a585e6")
					dot(c + 1, top + k, "6a47ab")
			if f == 1:
				dot(c, top, "8a63cf")
		for i in 7:
			var side := (i - 3) / 3.0
			seg(12 + side * 2, 22, 12 + side * 7, 22 - rng.randf_range(3, 6) * (1.2 - absf(side) * .5), "3f7058" if i % 2 else "6d9d74")

func calla(v: int):
	for f in 3:
		fresh(5, v)
		at(v * 3 + f, 5, LOW)
		for i in 4:
			var side := i - 1.5
			blade(12 + side, 22, side * 4.6, rng.randf_range(7, 11), G1, G3)
			blade(12 + side, 22, side * 4.0, rng.randf_range(5, 8), G2, G4)
		if f == 2:
			continue
		for i in 1 + v % 3:
			var x := 8 + i * 5 + rng.randi_range(-1, 1)
			var top := rng.randi_range(4, 9)
			seg(12, 21, x, top + 4, G2)
			if f == 0:
				stamp(["w....", "ww.yw", "wwyww", ".wwws", "..ss."], {"w": "fffaf0", "s": "cddccb", "y": "f1b93c"}, x - 2, top)
			else:
				stamp([".w.", "ww.", "ws.", ".g."], {"w": "f3f5e6", "s": "cddccb", "g": G3}, x - 1, top)

func lily(v: int):
	for f in 3:
		fresh(6, v)
		at(v * 3 + f, 6, LOW)
		var pads := [[12, 14, 10.0, 5.0]] if v % 2 == 0 else [[7, 11, 6.0, 3.2], [16, 17, 7.0, 3.6]]
		for q in pads:
			var notch := rng.randf_range(-.8, .8)
			for y in range(24):
				for x in range(24):
					var d := Vector2((x - q[0]) / q[2], (y - q[1]) / q[3])
					if d.length() > 1.0:
						continue
					if absf(angle_difference(d.angle(), notch)) < .22 and d.length() > .15:
						continue
					var edge := d.length() > .78
					dot(x, y, ("7fc05a" if d.y < 0 else "255f45") if edge else ("4f9f4c" if (int(d.angle() * 4 + 20) % 2 == 0) else "3f8c48"))
			for x in range(q[0] - int(q[2]) + 1, q[0] + int(q[2])):
				dot(x, q[1] + roundi(q[3] * sqrt(maxf(0, 1.0 - pow((x - q[0]) / q[2], 2)))) + 1, "0f4d5f")
		if v == 3 or f == 2:
			continue
		var c := {"p": "f7a9c8", "P": "ffe3ee", "d": "c8628f", "y": "ffd75e"} if v != 1 else {"p": "fff6ea", "P": "ffffff", "d": "c9ccd8", "y": "ffd75e"}
		var px: int = pads[-1][0] - 4
		var py: int = pads[-1][1] - 6
		if f == 0:
			stamp(["....P....", ".p.PPP.p.", ".ppPPPpp.", "pdPpyPpdp", ".ppyyypp.", "..dpppd.."], c, px, py)
		else:
			stamp(["....p....", "...pPp...", "...pPd...", "...pdd...", "....d...."], c, px, py + 1)

func vine(v: int, row: int, pal: Dictionary, sand: bool):
	for f in 3:
		fresh(row, v)
		at(v * 3 + f, row, LOW)
		var y := 15.0
		var heads := []
		for x in range(1, 23):
			y = clampf(y + rng.randf_range(-1.1, 1.1), 11, 20)
			dot(x, roundi(y), "6b8b3f" if sand else G1)
			if x % 3 == v % 3:
				var up := -1 if rng.randf() < .5 else 1
				var ly := roundi(y) + up * 2
				stamp([".g", "gG", "Gd"], {"g": G4, "G": G3, "d": G1}, x, ly - 1)
			if x % 6 == 3:
				heads.append(Vector2i(x, roundi(y) + (2 if rng.randf() < .5 else -3)))
		for h in heads:
			if f == 0:
				stamp([".bb.", "bbyb", "bybb", ".bb."], pal, h.x - 1, h.y - 1)
			elif f == 1:
				stamp(["b", "b"], pal, h.x, h.y)

# Flor do cacto abre à noite: a primeira figura é a fechada.
func cactus_ball(v: int):
	for f in 3:
		fresh(9, v)
		at(v * 3 + f, 9, LOW)
		var balls := [[12, 17, 6.0]] if v % 2 == 0 else [[8, 18, 4.4], [16, 17, 5.2]]
		for q in balls:
			for y in 24:
				for x in 24:
					var d: Vector2 = Vector2(x - q[0], y - q[1]) / q[2]
					if d.length() > 1.0:
						continue
					var rib := posmod(roundi(d.x * 5.0 / maxf(.35, sqrt(1 - minf(.95, d.y * d.y)))), 2)
					dot(x, y, G0 if d.length() > .84 and d.y > .1 else (["4c9a57", "2f7650"][rib] if d.x < .3 else ["2f7650", "1f5a47"][rib]))
			for k in 5:
				dot(q[0] + rng.randi_range(-4, 4), q[1] + rng.randi_range(-4, 3), "e9e6b8")
			var top := int(q[1] - q[2])
			if f == 1:
				stamp(["p.P.p", "pPyPp", ".ppp."], {"p": "f06f9f", "P": "ffc1d3", "y": "ffe27d"}, q[0] - 2, top - 2)
			elif f == 0:
				stamp(["p", "d"], {"p": "f06f9f", "d": "a93f6b"}, q[0], top - 1)

func mushrooms(v: int):
	fresh(10, v)
	at(v, 10, LOW)
	var caps: Array = [["c98a52", "8f5a37", "e8bd84"], ["e9dcc3", "b7a588", "fff7e2"], ["8c6bb0", "5d4583", "c4a6e0"], ["d9763a", "984424", "f7b26c"]][v % 4]
	var spots := [[12, 13], [7, 17], [17, 18]].slice(0, 1 + (v / 4 + 1) % 3 + (0 if v < 4 else 0))
	if v % 3 == 0:
		spots.append([14, 19])
	for s in spots:
		var w := rng.randi_range(2, 4)
		bar(s[0], s[1], 2, 22 - s[1], "e6d8b8")
		dot(s[0] + 1, 21, "b9a783")
		for j in 3:
			var half := w - (2 - j)
			for x in range(s[0] - half, s[0] + half + 2):
				dot(x, s[1] - 3 + j, caps[2] if j == 0 or x < s[0] - half + 2 else caps[0])
		for x in range(s[0] - w + 1, s[0] + w + 1):
			dot(x, s[1], caps[1])

func moss(v: int):
	fresh(11, v)
	at(v, 11, LOW)
	for k in 2 + v % 3:
		blob(rng.randf_range(7, 17), rng.randf_range(14, 19), rng.randf_range(4, 6.5), rng.randf_range(1.8, 3.2), ["255f42", "357c44", "4c9647", "6fae4c"], .3)
	for k in 5:
		dot(rng.randi_range(5, 19), rng.randi_range(12, 19), "a5cc62")

func fern(v: int):
	fresh(12, v)
	at(v, 12, LOW)
	# De trás para a frente: folhas do meio em pé, as de fora caindo em arco.
	var order := [0, 1, -1, 2, -2, 3, -3] if v % 2 == 0 else [1, -1, 2, -2, 3, -3]
	for n in order:
		var side: float = n / 3.0
		var reach := side * rng.randf_range(8.5, 10.5)
		var tall := rng.randf_range(14, 17) * (1.0 - absf(side) * .42)
		var bend := 1.5 + absf(side) * .75
		for k in 31:
			var u := k / 30.0
			var p := Vector2(12 + reach * pow(u, 1.25) + side, 22 - tall * sin(u * bend))
			var wide := 0 if k % 5 == 0 or u < .12 else roundi(2.2 * (1.0 - u) + .2)
			var out := Vector2(1, 0) if absf(side) < .5 else Vector2(0, 1)
			for s in range(-wide, wide + 1):
				var q := p + out * s
				dot(roundi(q.x), roundi(q.y), "2a6b4a" if absi(s) == wide and s > 0 else ("74b86a" if s < 0 else "46935a"))
			dot(roundi(p.x), roundi(p.y), "1d5240")

func bromelia(v: int):
	fresh(13, v)
	at(v, 13, LOW)
	var hot: Array = [["d8405f", "ff9a94"], ["e07f2c", "ffd673"], ["9a48bd", "eba8ff"]][v % 3]
	for i in 9:
		var a := lerpf(-1.35, 1.35, i / 8.0) + rng.randf_range(-.08, .08)
		var tip := Vector2(12 + sin(a) * 9.5, 21 - cos(a) * 11.0)
		for w in 2:
			seg(12 + w, 21, tip.x, tip.y, "20584a" if w else ("56a05e" if i % 2 else "3c8558"))
		dot(roundi(tip.x), roundi(tip.y), "9ccb58")
	for i in 5:
		var a := lerpf(-.9, .9, i / 4.0)
		seg(12, 17, 12 + sin(a) * 5, 16 - cos(a) * 7, hot[0] if i % 2 else hot[1])
	bar(12, 8, 1, 5, hot[1])
	dot(12, 7, "fff3c9")

func needles(v: int):
	fresh(14, v)
	at(v, 14, LOW)
	for k in 16:
		var p := Vector2(rng.randf_range(3, 20), rng.randf_range(12, 21))
		var a := rng.randf_range(0, PI)
		seg(p.x, p.y, p.x + cos(a) * 3, p.y + sin(a) * 1.6, ["8a5a35", "a87442", "6b4630"][k % 3])
	if v % 3 == 0:
		stamp([".nn.", "nNnd", "NnNd", ".dd."], {"n": "9a6238", "N": "c48a52", "d": "5b3826"}, rng.randi_range(6, 14), 14)

func litter(v: int):
	fresh(15, v)
	at(v, 15, LOW)
	var tones: Array = [["b0803c", "7f5a30", "8f9a42"], ["c9683a", "8f4630", "d19a45"]][v % 2]
	for k in 6 + v % 3:
		var x := rng.randi_range(3, 19)
		var y := rng.randi_range(12, 20)
		stamp([["aa.", ".ab"], [".a", "ab"], ["ab.", ".aa"]][k % 3], {"a": tones[k % 3], "b": "5c4028"}, x, y)

func dry_grass(v: int):
	fresh(16, v)
	at(v, 16, LOW)
	for i in 9:
		var side := (i - 4) / 4.0
		blade(12 + side * 1.6, 22, side * rng.randf_range(7, 10), rng.randf_range(10, 16) * (1.15 - absf(side) * .4), "8a7a3c", ["d8bd63", "bda04c", "efd98a"][i % 3])
	if v % 2 == 0:
		for i in 3:
			var x := 8 + i * 4 + rng.randi_range(-1, 1)
			seg(12, 21, x, 7, "bda04c")
			bar(x, 5 + i % 2, 1, 4, "fff0bd")

func beach_grass(v: int):
	fresh(17, v)
	at(v, 17, LOW)
	for i in 8:
		var side := (i - 3.5) / 3.5
		blade(12 + side * 1.5, 22, side * rng.randf_range(7, 10), rng.randf_range(8, 13) * (1.15 - absf(side) * .4), "5f8450", ["a4bb6b", "84a55c"][i % 2])

func starfish(v: int):
	fresh(18, v)
	at(v, 18, LOW)
	var c: Array = [["f0855a", "b4513c", "ffc29a"], ["c95f8b", "87395f", "f2a6c2"], ["e8b04a", "a8702c", "ffe39b"]][v % 3]
	stamp(["....a....", "....l....", "aall.laab", ".alalalb.", "..aldlb..", "..alblb..", ".aab.aab.", ".ab...ab."], {"a": c[0], "b": c[1], "l": c[2], "d": c[0]}, 6 + v % 4, 13)

func seaweed(v: int):
	fresh(19, v)
	at(v, 19, LOW)
	for k in 3 + v % 2:
		var x := rng.randf_range(3, 14)
		var y := rng.randf_range(14, 20)
		for i in 8:
			var q := Vector2i(roundi(x + i), roundi(y + sin(i * 1.1 + k) * 1.4))
			dot(q.x, q.y, ["3e6b4a", "5c8a4d", "7a5a48"][(k + i / 4) % 3])
			if i % 3 == 1:
				dot(q.x, q.y - 1, "7fa35a")

func pebbles(v: int):
	fresh(20, v)
	at(v, 20, LOW)
	for k in 3 + v % 3:
		var x := rng.randi_range(3, 17)
		var y := rng.randi_range(14, 20)
		stamp([[".ab.", "abbc", ".cc."], [".a.", "abc"], ["ab", "bc"]][k % 3], {"a": "aab0a8", "b": "7d8585", "c": "4c5559"}, x, y)
		if k % 2 == 0:
			dot(x + 1, y, ["c9c65a", "e29a4c"][v % 2])

func clover(v: int):
	fresh(21, v)
	at(v, 21, LOW)
	for k in 9:
		var x := rng.randi_range(3, 18)
		var y := rng.randi_range(13, 20)
		stamp(["g.g", ".G.", ".g."] if k % 2 else [".g.", "gGg"], {"g": G3, "G": G4}, x, y)
	for k in 2:
		stamp([".w.", "wpw"], {"w": "f7eef2", "p": "e39bbb"}, rng.randi_range(5, 17), rng.randi_range(11, 17))

func hanging(v: int):
	fresh(22, v)
	at(v, 22, LOW)
	for i in 5 + v % 3:
		var x := 2.0 + i * 3.2 + rng.randf_range(-.6, .6)
		var end := rng.randi_range(9, 21)
		for y in range(1, end):
			var q := roundi(x + sin(y * .5 + i) * .8)
			dot(q, y, "255a3d")
			if y % 3 == i % 3:
				dot(q + (1 if y % 2 else -1), y, "4f9a4a")
				dot(q + (1 if y % 2 else -1), y - 1, "86bd55")
	bar(3, 0, 18, 2, "357c44")
	for i in 7:
		dot(3 + rng.randi_range(0, 17), 0, "86bd55")

# ------------------------------------------------------------------ flora alta (pé em y = 38)

func tall_sheet():
	img = Image.create_empty(TALL * 12, TALL * 10, false, Image.FORMAT_RGBA8)
	for v in 4:
		sunflower(v)
		for c in 3:
			rosebush(1 + c, v, [["ff8c8c", "d9304a", "8c1f3c"], ["ffd3dc", "ee7fa4", "b14c78"], ["ffffff", "f0e8dc", "b9b3b5"]][c])
		cactus(v)
	for v in 12:
		cattail(v)
		rush(v)
		log_fallen(v)
		stump(v)
		boulder(v)
	img.save_png(OUT + "flora_alta.png")

func sunflower(v: int):
	for f in 3:
		fresh(30, v)
		at(v * 3 + f, 0, TALL)
		var plants := [[20, rng.randi_range(27, 31)]] if v % 2 == 0 else [[13, 23], [26, 29]]
		for q in plants:
			var x: int = q[0]
			var top: int = 38 - q[1]
			var lean := rng.randi_range(-1, 1)
			for w in 2:
				seg(x + w, 38, x + w + lean, top + 6, G2 if w == 0 else G1)
			for k in 4:
				var y := 33 - k * 5
				var side := -1 if k % 2 == 0 else 1
				if y < top + 9:
					break
				var lx := x + (side * 2 if side < 0 else 2)
				stamp([".ggg.", "gGGgd", ".gGgd", "..dd."] if side > 0 else [".ggg.", "dgGGg", "dgGg.", ".dd.."], {"g": G3, "G": G4, "d": G1}, lx if side > 0 else lx - 3, y)
			var pal := {"y": "f6b62c", "Y": "ffdc55", "o": "d0861f", "b": "6b3a22", "n": "3d2018", "g": G3}
			if f == 0:
				stamp(SUN, pal, x + lean - 5, top - 4)
			elif f == 1:
				stamp(SUN_SHUT, pal, x + lean - 3, top + 1)
			else:
				stamp([".gg.", "gGGd", ".dd."], {"g": G3, "G": G4, "d": G1}, x + lean - 1, top + 3)

func rosebush(row: int, v: int, tone: Array):
	for f in 3:
		fresh(31, v)
		at(v * 3 + f, row, TALL)
		var crown := [[20, 24, 9, 7], [13, 28, 6, 5], [27, 28, 6, 5]] if v % 2 == 0 else [[17, 25, 8, 6], [25, 23, 6, 6], [21, 30, 9, 4]]
		for q in crown:
			seg(20, 38, q[0], q[1], "5b3a28")
			seg(21, 38, q[0] + 1, q[1], "7c5233")
		# Folhas em cachos soltos, com vãos: arbusto de rosa, não a moita redonda das frutas.
		for q in crown:
			for k in int(q[2] * q[3] * .62):
				var a := rng.randf_range(0, TAU)
				var d := sqrt(rng.randf())
				var x := roundi(q[0] + cos(a) * d * q[2])
				var y := roundi(q[1] + sin(a) * d * q[3])
				var lit: bool = y < q[1] - 1
				stamp([".a.", "aab", ".b."], {"a": G3 if lit else G2, "b": G1 if lit else G0}, x - 1, y - 1)
		if f == 2:
			continue
		var pal := {"l": tone[0], "r": tone[1], "d": tone[2], "g": G3}
		var spots := []
		for q in crown:
			for k in 2:
				var a := rng.randf_range(0, TAU)
				spots.append(Vector2i(roundi(q[0] + cos(a) * q[2] * .62), roundi(q[1] - 1 + sin(a) * q[3] * .6)))
		var kept := []
		for s in spots:
			if kept.all(func(o): return absi(o.x - s.x) > 4 or absi(o.y - s.y) > 4):
				kept.append(s)
		for s in kept:
			if f == 0:
				stamp(ROSE, pal, s.x - 2, s.y - 2)
			else:
				stamp(ROSE_BUD, pal, s.x - 1, s.y - 1)

# A flor do mandacaru também abre à noite.
func cactus(v: int):
	for f in 3:
		fresh(34, v)
		at(v * 3 + f, 4, TALL)
		var top := 10 + v * 2
		var tips := [Vector2i(20, top)]
		column(18, top, 38)
		if v != 3:
			var y := 24 - v
			bar(12, y, 6, 4, "2f7650")
			bar(12, y, 6, 1, "4c9a57")
			column(10, y - 9 + v, y + 4)
			tips.append(Vector2i(12, y - 9 + v))
		if v != 1:
			var y := 27 - v
			bar(23, y, 6, 4, "2f7650")
			bar(23, y, 6, 1, "4c9a57")
			column(26, y - 7, y + 4)
			tips.append(Vector2i(28, y - 7))
		for t in tips:
			if f == 1:
				stamp(["w.W.w", "wWyWw", ".wWw.", "..g.."], {"w": "f1e3ec", "W": "ffffff", "y": "ffd75e", "g": G2}, t.x - 2, t.y - 3)
			elif f == 0:
				stamp(["w", "g"], {"w": "e7d3dd", "g": G2}, t.x, t.y - 1)

func column(x: int, top: int, bottom: int):
	for y in range(top, bottom):
		var tones := ["1f5a47", "4c9a57", "2f7650", "4c9a57", "2f7650", "1f5a47"]
		for i in 5:
			if y == top and (i == 0 or i == 4):
				continue
			dot(x + i, y, tones[i])
		if y % 4 == 1:
			dot(x + 1 + (y / 4) % 2 * 2, y, "f0eec4")

func cattail(v: int):
	fresh(35, v)
	at(v, 5, TALL)
	for i in 8:
		var side := (i - 3.5) / 3.5
		blade(20 + side * 5, 38, side * rng.randf_range(3, 8), rng.randf_range(17, 26), G1, [G2, G3, "7cb356"][i % 3])
	for i in 2 + v % 3:
		var x := 13 + i * 6 + rng.randi_range(-1, 1)
		var top := rng.randi_range(5, 12)
		seg(20 + (x - 20) * .5, 38, x, top, "6f9a4c")
		bar(x - 1, top + 2, 3, 8, "7a4526")
		bar(x - 1, top + 2, 1, 8, "a8683a")
		dot(x, top - 1, "c9b06a")

func rush(v: int):
	fresh(36, v)
	at(v, 6, TALL)
	for i in 13:
		var x := 10.0 + i * 1.7
		var top := rng.randf_range(14, 24)
		seg(20 + (x - 20) * .55, 38, x + rng.randf_range(-2, 2), top, [G1, G2, "4b9159"][i % 3])
		if i % 3 == v % 3:
			bar(roundi(x), int(top) + 2, 2, 2, "8d6a44")

func log_fallen(v: int):
	fresh(37, v)
	at(v, 7, TALL)
	var slim := v % 2
	var h := 8 - slim
	for x in range(3 + slim * 3, 35 - slim * 2):
		for j in h:
			if (j == 0 and sin(x * .45 + v) > .75) or (j == h - 1 and sin(x * .6 + v * 2) > .7):
				continue
			var bark: String = ["a0714e", "7f543b", "684330", "4b3028"][clampi(j * 4 / h, 0, 3)]
			if (x * 3 + j * 5 + v) % 11 == 0:
				bark = "442b25"
			dot(x, 30 + j, bark)
	for j in h:
		for i in 5:
			var d := Vector2((i - 2) / 2.4, (j - h / 2.0 + .5) / (h / 2.0))
			if d.length() < 1.05:
				dot(33 - slim * 2 + i, 30 + j, "c79a68" if d.length() < .5 else ("e0b985" if d.length() < .8 else "6b4630"))
	for x in range(5 + v % 4, 27, 1):
		if sin(x * .55 + v) > .1:
			if x % 3 == 0:
				bar(x, 31, 1, 2 + (x + v) % 3, "357c44")
			dot(x, 29, "6fae4c")
			dot(x, 30, "4c9647")
			if x % 2 == 0:
				dot(x, 31, "357c44")
			if x % 5 == 0:
				dot(x, 32, "357c44")
	if v % 3 != 2:
		for k in 2 + v % 2:
			var x := 9 + k * 7 + rng.randi_range(0, 2)
			var up := rng.randi_range(0, 1)
			bar(x, 26 - up, 1, 4 + up, "e6d8b8")
			stamp([".aa..", "abbbc", ".ccc."] if k % 2 == 0 else [".a.", "abc"], {"a": "f3c48a", "b": "d08a4c", "c": "8f5a37"}, x - (2 if k % 2 == 0 else 1), 24 - up)
	# Galho quebrado para cima.
	seg(24, 30, 27, 25 + v % 2, "7f543b")
	seg(25, 30, 28, 25 + v % 2, "55362a")
	if v % 3 == 2:
		stamp(["..g.g", ".g.g.", "g.g..", ".gg.."], {"g": "5fa872"}, 10, 26)

func stump(v: int):
	fresh(38, v)
	at(v, 8, TALL)
	for y in range(26, 38):
		var half := 6 + (1 if y > 33 else 0) + (2 if y > 35 else 0)
		for x in range(20 - half, 20 + half):
			dot(x, y, "55362a" if x > 23 else ("8f6446" if x < 17 else "6f4936"))
			if (x * 5 + y / 3 + v) % 7 == 0:
				dot(x, y, "442b25")
	for y in range(22, 29):
		for x in range(13, 28):
			var d := Vector2((x - 20) / 6.6, (y - 25.5) / 2.9)
			if d.length() < 1:
				dot(x, y, "6b4630" if d.length() > .82 else ("c79a68" if int(d.length() * 6) % 2 == 0 else "a87a50"))
	for x in range(13, 28):
		if sin(x * .9 + v * 2) > .1:
			var n := rng.randi_range(2, 7)
			for j in n:
				dot(x, 27 + j, ["6fae4c", "4c9647", "357c44"][mini(2, j / 2)])
	if v % 2 == 0:
		for k in 3:
			stamp(["aab", ".cc"], {"a": "f0d9a8", "b": "d3a868", "c": "8f6a48"}, 26 - k % 2, 28 + k * 3)
	else:
		stamp([".g...g", "g.g.g.", ".g.gg."], {"g": "5fa872"}, 9 + v % 3, 35)

# Pedra baixa e arredondada, quase toda coberta: a pedra que se colhe é clara e pontuda.
func boulder(v: int):
	fresh(39, v)
	at(v, 9, TALL)
	var rx := 9.0 + v % 3 * 1.6
	var ry := 5.0 + v % 2
	blob(20, 37 - ry, rx, ry, ["3b474c", "4c5a5c", "5f6d69", "74827a"], .06)
	for x in range(int(20 - rx), int(20 + rx) + 1):
		var arc := sqrt(maxf(0, 1.0 - pow((x - 20) / rx, 2)))
		var top := roundi(37 - ry - ry * arc)
		var n := int(ry * arc * (1.0 + .45 * sin(x * .8 + v)))
		for j in n:
			dot(x, top + j, ["8bbf57", "5aa04a", "3d8246", "2c6a43"][clampi(j * 4 / maxi(1, n), 0, 3)])
	for k in 3:
		dot(20 + rng.randi_range(-6, 6), 33 + rng.randi_range(-3, 1), "b8d873")

# ------------------------------------------------------------------ bichos (16x16, virados para a direita)

const FROG := ["........dd...", ".......dwkd..", "....dddglggd.", "..ddgglggggdd", ".dglggggggccd", ".dggdggggccd.", "dggddggdgcd..", "dggggdgdggd..", ".ddddd.ddddd."]
const FROG_SING := ["........dd...", ".......dwkd..", "....dddglggd.", "..ddgglgggdcc", ".dglggggdcccs", ".dggdgggdcccs", "dggddggdgdss.", "dggggdgdggd..", ".ddddd.ddddd."]
const FROG_LEAP := ["...........dd..", ".........ddwkd.", "......dddglgggd", "....ddgglggggcd", "...dggggggggcd.", "..dggdddddd.gd.", ".dgd.........dd", "dgd............", "dd............."]
const FLY_OPEN := [".aa...aa.", "abba.abba", "abcbkbcba", ".abbkbba.", "..abkba..", ".acakaca.", "..a...a.."]
const FLY_HALF := [".a.a.", "abkba", "acbca", ".bkb.", ".aka.", "..k.."]
const FLY_SHUT := [".aaa.", "abcba", ".abba", "..aba", "..kk."]
const BIRD := [".....ddd..", "....dhhkd.", "d...dhhhyy", "dddddhoo..", ".dwwwdooo.", "..dwwdooo.", "...ddooo..", ".....l.l.."]
const BIRD_PECK := ["dd........", ".dddd.....", "..dwwdd...", "..dwwwdd..", "...dooohd.", "....ooohkd", ".....l.hhd", ".....l..y."]
const BIRD_UP := ["..dd.......", "..dwd......", "...dwd.ddd.", "dd.dwwdhhkd", ".dddwwohhyy", "...dooooo..", ".....oo...."]
const BIRD_DOWN := [".......ddd.", "dd.ddddhhkd", ".dddwwohhyy", "...dwwdoo..", "..dwwd.....", "..dwd......", "...d......."]
const FISH := ["....ddd....", ".ddfffffd.t", "dkfffffffdt", ".dfffsssd.t", "...dddd...."]
const FISH_WAG := ["....ddd...t", ".ddfffffdt.", "dkfffffffd.", ".dfffsssdt.", "...dddd...t"]
const CRAB := ["r..........r", "rr.k....k.rr", ".r.r....r.r.", "..rRRRRRRr..", ".rRRRRRRRRr.", "r.rrrrrrrr.r", ".r.r....r.r.", "r.r......r.r"]
const CRAB_STEP := ["............", "rr.k....k.rr", "rr.r....r.rr", ".rrRRRRRRrr.", "..RRRRRRRR..", ".rrrrrrrrrr.", "r..r.rr.r..r", "..r......r.."]
const BAT_UP := ["k............k", "kkk..k..k..kkk", "kpkkkkkkkkkkpk", ".kpppkkkkpppk.", "..k.k.kk.k.k.."]
const BAT_DOWN := [".....k..k.....", "..kkkkkkkkkk..", ".kpppkrrkpppk.", "kpk.k.kk.k.kpk", "k............k"]
const BEE := [".ww...", "..ww..", "ybybk.", "ybybb.", ".b.b.."]
const BEE_B := ["......", "www...", "ybybk.", "ybybb.", ".b.b.."]
const DRAGON := ["...w..w....", "....ww.....", "aabaabaaakk", "....ww.....", "...w..w...."]
const DRAGON_B := ["....w.w....", "....www....", "aabaabaaakk", "....www....", "....w.w...."]
const CRICKET := ["....g..k", ".g.gg.k.", "gggggkk.", "g.g.g.g."]
const LIZARD := ["....g...g...", "t..gGGGGGgg.", ".ttgGbGbGGkg", "...ggggggg..", "....g...g..."]
const LIZARD_B := ["...g....g...", "..tgGGGGGgg.", "tt.gGbGbGGkg", "...ggggggg..", ".....g.g...."]

func fauna_row(row: int, frames: Array, pal: Dictionary):
	for f in frames.size():
		at(f, row, 16)
		var art: Array = frames[f]
		stamp(art, pal, (16 - art[0].length()) / 2, 16 - art.size())

func fauna_sheet():
	img = Image.create_empty(64, 16 * 22, false, Image.FORMAT_RGBA8)
	var frog := [FROG, FROG_SING, FROG_LEAP]
	fauna_row(0, frog, {"d": "1c4a30", "g": "58a845", "l": "a5d95c", "c": "eef0b8", "s": "c3cf8c", "w": "fff3c0", "k": "1a1420"})
	fauna_row(1, frog, {"d": "46301f", "g": "9a7442", "l": "c9a663", "c": "f0dfae", "s": "cdb583", "w": "ffe9a0", "k": "1a1420"})
	fauna_row(2, frog, {"d": "164a4a", "g": "3fa88f", "l": "8fe0b0", "c": "ffd98a", "s": "e0a860", "w": "ff9a6a", "k": "1a1420"})
	var fly := [FLY_OPEN, FLY_HALF, FLY_SHUT]
	fauna_row(3, fly, {"a": "6b2f1c", "b": "f28a2c", "c": "ffd079", "k": "24161a"})
	fauna_row(4, fly, {"a": "1c3a80", "b": "3f8ff0", "c": "a8e4ff", "k": "18182a"})
	fauna_row(5, fly, {"a": "d8a93a", "b": "ffe96e", "c": "fffbd0", "k": "3a2a20"})
	fauna_row(6, fly, {"a": "a84a86", "b": "f7a6d0", "c": "fff0f6", "k": "331c2c"})
	fauna_row(7, [BEE, BEE_B], {"w": "e8f6ffc8", "y": "ffc933", "b": "4a2c18", "k": "24161a"})
	fauna_row(8, [DRAGON, DRAGON_B], {"w": "dff6ffb0", "a": "2fb6c8", "b": "176a8c", "k": "1f5a3a"})
	fauna_row(9, [DRAGON, DRAGON_B], {"w": "ffeedfb0", "a": "e2553c", "b": "9c2c30", "k": "5a2222"})
	var bird := [BIRD, BIRD_PECK, BIRD_UP, BIRD_DOWN]
	fauna_row(10, bird, {"d": "4b3a34", "h": "8a6b55", "w": "6b5145", "o": "e58a3f", "y": "f2c14e", "k": "17121a", "l": "a8743c"})
	fauna_row(11, bird, {"d": "3a3a3c", "h": "d8b48a", "w": "8a6a4c", "o": "f3ead6", "y": "d98a4a", "k": "17121a", "l": "b98a5a"})
	fauna_row(12, bird, {"d": "8a5a1c", "h": "ffd84a", "w": "7d8f3a", "o": "ffe98a", "y": "c9793a", "k": "17121a", "l": "8a6a3c"})
	fauna_row(13, [FISH, FISH_WAG], {"d": "0e5577", "f": "0f6180", "s": "2b86a0", "t": "0e5577", "k": "0a3a55"})
	fauna_row(14, [FISH, FISH_WAG], {"d": "b0603c", "f": "ee9a55", "s": "ffd9a0", "t": "d9824a", "k": "3a2430"})
	fauna_row(15, [CRAB, CRAB_STEP], {"r": "b63c2e", "R": "ee6a44", "k": "1d1420"})
	fauna_row(16, [BAT_UP, BAT_DOWN], {"k": "2b2236", "p": "5d4a6e", "r": "ff7a6a"})
	fauna_row(17, [CRICKET], {"g": "7fae4a", "k": "2f4a26"})
	fauna_row(18, [LIZARD, LIZARD_B], {"g": "6b7a4a", "G": "9aa860", "b": "3f4c34", "k": "17121a", "t": "6b7a4a"})
	img.save_png(OUT + "fauna.png")

# ------------------------------------------------------------------ ipês: a copa das árvores do jogo com outra florada

func ipe(source: String, out: String, tones: Array):
	var base := Image.load_from_file("apps/client-godot/art/" + source)
	base.convert(Image.FORMAT_RGBA8)
	rng.seed = 77
	for y in base.get_height():
		for x in base.get_width():
			var c := base.get_pixel(x, y)
			if c.a < .5 or c.r > c.g * 1.02:
				continue
			var lit := clampf((c.get_luminance() - .10) * 1.75, 0, .999)
			base.set_pixel(x, y, Color(tones[int(lit * tones.size())]))
	# Flores caídas em volta do pé.
	for k in 22:
		var a := rng.randf_range(0, TAU)
		var p := Vector2i(roundi(29 + cos(a) * rng.randf_range(8, 25)), roundi(76 + sin(a) * 5))
		if base.get_pixelv(p.clamp(Vector2i.ZERO, Vector2i(57, 81))).a < .5:
			base.set_pixelv(p.clamp(Vector2i.ZERO, Vector2i(57, 81)), Color(tones[2 + k % 3]))
	base.save_png(OUT + out)

func _initialize():
	low_sheet()
	tall_sheet()
	fauna_sheet()
	ipe("tree2.png", "ipe_amarelo.png", ["7a4a1c", "b8761f", "e3a126", "f7c638", "ffe169", "fff3a8"])
	ipe("tree2.png", "ipe_rosa.png", ["5f2450", "93386f", "c75690", "e67fb0", "f8a9cb", "ffd6e6"])
	quit()
