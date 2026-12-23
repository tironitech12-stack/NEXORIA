extends SceneTree
# Figuras originais das moradias novas e das janelas acesas, na paleta e na luz de scripts/art.py.
# Uso, na raiz: godot --headless --script scripts/moradias_art.gd
# Cada casa tem o par "_luz": só as janelas que acendem, desenhadas por cima da noite.
const OUT := "apps/client-godot/art/"
const FRAME := "2a1a10"
const GLASS := "7ec8d8"
const SHINE := "e8f8ff"
const WARM := ["ffd98a", "ffc561", "fff0bd"]

var img: Image
var glow: Image
var rng := RandomNumberGenerator.new()

func canvas(w: int, h: int):
	img = Image.create_empty(w, h, false, Image.FORMAT_RGBA8)
	glow = Image.create_empty(w, h, false, Image.FORMAT_RGBA8)

func save(n: String, only_glow := false):
	if not only_glow:
		img.save_png(OUT + n + ".png")
	glow.save_png(OUT + n + "_luz.png")

func dot(x: int, y: int, c: String, on: Image = null):
	var to := img if on == null else on
	if x >= 0 and y >= 0 and x < to.get_width() and y < to.get_height():
		to.set_pixel(x, y, Color(c))

func bar(x: int, y: int, w: int, h: int, c: String, on: Image = null):
	for j in h:
		for i in w:
			dot(x + i, y + j, c, on)

# Laje de pedra no chão, igual à da casa de madeira.
func ground(w: int, h: int, x0: int, x1: int):
	for i in 4:
		bar(x0 - 5 - i / 2, h - 7 + i, x1 - x0 + 11 + i / 2 * 2, 1, "7a7468" if i < 2 else "4a463e")
	bar(x0 - 3, h - 7, x1 - x0 + 7, 1, "a09a8a")

func bricks(x: int, y: int, w: int, h: int, mid := "a94c36", dark := "7c3327", light := "c96a4b"):
	bar(x, y, w, h, mid)
	for j in h:
		if j % 4 == 3:
			bar(x, y + j, w, 1, dark)
			continue
		var gap := 0 if j / 4 % 2 == 0 else 4
		for i in w:
			if (i + gap) % 8 == 7:
				dot(x + i, y + j, dark)
			elif j % 4 == 0 and (i * 7 + j * 5) % 11 < 4:
				dot(x + i, y + j, light)
	# Luz da esquerda, sombra na direita e sob o telhado.
	shade(x + w - 5, y, 5, h, .18)
	shade(x, y, w, 2, .3)

func shade(x: int, y: int, w: int, h: int, amount: float):
	for j in h:
		for i in w:
			if x + i < img.get_width() and y + j < img.get_height():
				img.set_pixel(x + i, y + j, img.get_pixel(x + i, y + j).darkened(amount))

# Janela com moldura; a luz de dentro vai para a figura da noite.
func window(x: int, y: int, w: int, h: int, frame := FRAME, cross := true, lit := true, sill := ""):
	bar(x, y, w, h, frame)
	bar(x + 1, y + 1, w - 2, h - 2, GLASS)
	bar(x + 1, y + h / 2, w - 2, h - h / 2 - 1, "62aabd")
	dot(x + 2, y + 2, SHINE)
	dot(x + 3, y + 2, SHINE)
	dot(x + 2, y + 3, SHINE)
	if lit:
		bar(x + 1, y + 1, w - 2, h - 2, WARM[0], glow)
		bar(x + 1, y + h / 2, w - 2, h - h / 2 - 1, WARM[1], glow)
		dot(x + 2, y + 2, WARM[2], glow)
	if cross:
		for j in h - 2:
			dot(x + w / 2, y + 1 + j, frame)
			if lit:
				dot(x + w / 2, y + 1 + j, "8a5a2c", glow)
		for i in w - 2:
			dot(x + 1 + i, y + h / 2, frame)
			if lit:
				dot(x + 1 + i, y + h / 2, "8a5a2c", glow)
	if sill != "":
		bar(x - 1, y + h, w + 2, 1, sill)

func door(x: int, y: int, w: int, h: int, dark: String, mid: String, light: String):
	bar(x, y, w, h, "20140e")
	bar(x + 1, y + 1, w - 2, h - 1, mid)
	bar(x + 1, y + 1, 1, h - 1, light)
	bar(x + 3, y + 3, w - 6, 5, dark)
	bar(x + 3, y + 10, w - 6, maxi(1, h - 13), dark)
	dot(x + w - 3, y + h / 2 + 1, "f0d080")

func bush(x: int, y: int, r: int):
	for j in range(-r, 1):
		for i in range(-r, r + 1):
			if i * i + j * j <= r * r:
				var c := "2f7f45" if i + j < 0 else "1b5a40"
				if i + j < -r and (i * 3 + j) % 2 == 0:
					c = "5aa548"
				dot(x + i, y + j, c)

# ------------------------------------------------------------ casa de madeira: só as luzes (a figura já existe)
func wooden_glow():
	canvas(72, 60)
	window(16, 34, 9, 9)
	window(48, 34, 9, 9)
	save("house", true)

func brick_house():
	canvas(72, 66)
	ground(72, 66, 10, 61)
	bricks(10, 30, 52, 29)
	# Cunhais e rodapé de pedra clara.
	for j in range(30, 59, 6):
		bar(10, j, 4 if j / 6 % 2 == 0 else 3, 5, "cfc4ac")
		bar(62 - (4 if j / 6 % 2 == 0 else 3), j, 4 if j / 6 % 2 == 0 else 3, 5, "a79b84")
	bar(10, 56, 52, 3, "8f8878")
	bar(10, 56, 52, 1, "bdb5a2")
	# Telhado de ardósia em quatro águas.
	for y in range(9, 33):
		var u := (y - 9) / 23.0
		var a := roundi(lerpf(20, 4, u))
		var b := roundi(lerpf(51, 67, u))
		bar(a, y, b - a + 1, 1, "46536a")
		if y % 3 == 0:
			bar(a, y, b - a + 1, 1, "2b3547")
		elif y % 3 == 1:
			for x in range(a, b, 6):
				bar(x + (y / 3 % 2) * 3, y, mini(3, b - x - (y / 3 % 2) * 3), 1, "6f819b")
		dot(a, y, "8fa1b8")
		dot(a + 1, y, "6f819b")
		dot(b, y, "1d2433")
		dot(b - 1, y, "2b3547")
	bar(19, 8, 34, 2, "8fa1b8")
	bar(4, 32, 64, 1, "1d2433")
	bar(6, 33, 60, 1, "d8cdb4")
	# Chaminé.
	bricks(50, 2, 9, 17, "8f4333", "642a21", "b4604a")
	bar(49, 1, 11, 3, "3a2a26")
	bar(49, 1, 11, 1, "6b5148")
	door(31, 39, 11, 20, "1f4b46", "2f6f63", "58a08d")
	bar(29, 37, 15, 2, "e6dcc4")
	bar(30, 59, 13, 2, "a09a8a")
	window(17, 39, 10, 11, "efe6d0", true, true, "cfc4ac")
	window(46, 39, 10, 11, "efe6d0", true, true, "cfc4ac")
	bush(20, 58, 3)
	bush(52, 58, 3)
	save("casa_tijolo")

func modern_house():
	canvas(84, 60)
	ground(84, 60, 6, 77)
	# Bloco baixo, com ripas de madeira.
	bar(44, 26, 34, 27, "a86a3c")
	for x in range(44, 78, 3):
		bar(x, 26, 1, 27, "7a4626")
		bar(x + 1, 26, 1, 27, "c98a54")
	shade(73, 26, 5, 27, .2)
	bar(42, 22, 38, 4, "39424f")
	bar(42, 22, 38, 1, "7d8998")
	bar(44, 26, 34, 2, "4a2c1a")
	# Bloco alto de reboco claro.
	bar(6, 12, 40, 41, "ece5d6")
	bar(6, 12, 2, 41, "fffaf0")
	bar(40, 12, 6, 41, "c9bfac")
	bar(4, 8, 44, 4, "39424f")
	bar(4, 8, 44, 1, "7d8998")
	bar(6, 12, 40, 2, "a89f8e")
	# Placas solares no telhado.
	for k in 3:
		var x := 9 + k * 12
		bar(x, 2, 10, 6, "1c2f55")
		bar(x + 1, 3, 8, 2, "3f6aa8")
		bar(x + 1, 6, 8, 1, "2d4f86")
		dot(x + 2, 3, "a9d2f2")
		bar(x + 4, 2, 1, 6, "8fa1b8")
	# Vidro do andar de cima e sacada.
	window(12, 16, 27, 13, "39424f", false)
	for x in [20, 29]:
		bar(x, 17, 1, 11, "39424f")
		bar(x, 17, 1, 11, "8a5a2c", glow)
	bar(9, 31, 34, 2, "8b94a0")
	bar(9, 31, 34, 1, "c5ccd0")
	# Térreo: porta e vidraça.
	door(11, 35, 10, 18, "6b3a20", "a85e31", "d98f56")
	window(25, 37, 14, 14, "39424f", false)
	bar(32, 38, 1, 12, "39424f")
	bar(32, 38, 1, 12, "8a5a2c", glow)
	window(50, 31, 21, 17, "39424f", false)
	for x in [57, 64]:
		bar(x, 32, 1, 15, "39424f")
		bar(x, 32, 1, 15, "8a5a2c", glow)
	bush(47, 52, 3)
	bush(55, 53, 2)
	bush(74, 52, 3)
	save("casa_moderna")

func flats():
	canvas(92, 108)
	ground(92, 108, 8, 83)
	bricks(8, 16, 76, 85, "b0604a", "874234", "cf8468")
	# Coluna da escada, em concreto claro.
	bar(39, 12, 14, 89, "d8d0c0")
	bar(39, 12, 2, 89, "f4efe4")
	bar(50, 12, 3, 89, "b5ab98")
	# Platibanda, caixa d'água e antena.
	bar(6, 13, 80, 4, "8b8577")
	bar(6, 13, 80, 1, "cfc7b4")
	bar(6, 17, 80, 1, "5b2c22")
	bar(39, 9, 14, 4, "8b8577")
	bar(39, 9, 14, 1, "cfc7b4")
	bar(60, 4, 15, 9, "6d757c")
	bar(60, 4, 15, 1, "c5ccd0")
	bar(61, 5, 2, 8, "98a2a9")
	bar(72, 5, 3, 8, "4a5158")
	bar(17, 2, 1, 11, "4a5158")
	bar(14, 4, 7, 1, "6d757c")
	bar(15, 7, 5, 1, "6d757c")
	for floor in 4:
		var y := 21 + floor * 20
		if floor < 3:
			# Faixa de laje entre os andares.
			bar(8, y + 17, 76, 2, "cfc4ac")
			bar(8, y + 19, 76, 1, "6b3428")
		window(42, y + 2, 8, 10, "4a5158", true, floor != 1)
		if floor == 3:
			continue
		for x in [12, 56]:
			var lit: bool = (floor + x / 40) % 3 != 1
			window(x, y + 1, 11, 11, "efe6d0", true, lit, "cfc4ac")
			window(x + 13, y + 1, 11, 15, "efe6d0", false, true)
			bar(x + 18, y + 2, 1, 13, "efe6d0")
			# Sacada de ferro.
			bar(x + 11, y + 15, 15, 2, "39424f")
			bar(x + 11, y + 10, 15, 1, "39424f")
			for i in range(0, 15, 2):
				bar(x + 11 + i, y + 11, 1, 4, "39424f")
	# Térreo: portaria e duas vitrines.
	bar(8, 80, 31, 21, "6d655a")
	bar(53, 80, 31, 21, "6d655a")
	bar(8, 80, 31, 1, "a09a8a")
	bar(53, 80, 31, 1, "a09a8a")
	window(12, 84, 23, 13, "2b3547", false)
	window(57, 84, 23, 13, "2b3547", false)
	for x in [19, 27, 64, 72]:
		bar(x, 85, 1, 11, "2b3547")
	bar(39, 80, 14, 21, "d8d0c0")
	bar(41, 84, 10, 17, "20140e")
	bar(42, 85, 8, 16, GLASS)
	bar(46, 85, 1, 16, "2b3547")
	bar(42, 85, 8, 16, WARM[1], glow)
	bar(46, 85, 1, 16, "8a5a2c", glow)
	bar(36, 80, 20, 3, "2f6f63")
	bar(36, 80, 20, 1, "58a08d")
	bush(11, 100, 3)
	bush(81, 100, 3)
	save("predio_baixo")

func tower():
	canvas(92, 172)
	ground(92, 172, 8, 83)
	rng.seed = 41
	# Corpo de vidro com quinas de aço e face direita na sombra.
	var x0 := 18
	var x1 := 74
	bar(x0, 24, x1 - x0, 118, "39424f")
	for floor in 14:
		var y := 26 + floor * 8
		for k in 9:
			var x := x0 + 2 + k * 6
			var tone := "4f93ad" if k < 6 else "35708c"
			bar(x, y, 5, 6, tone)
			bar(x, y, 5, 1, "8fd0e0" if k < 6 else "4f93ad")
			# Reflexo do céu em diagonal.
			var band := posmod(k * 6 + floor * 5, 46)
			if band < 9:
				bar(x + 1, y + 1, 3, 4, "b8e6ee" if k < 6 else "6fb2c6")
			if rng.randf() < .5:
				var c: String = WARM[rng.randi() % 3]
				bar(x, y, 5, 6, c, glow)
				bar(x, y + 4, 5, 2, "d99a48", glow)
		bar(x0, y + 6, x1 - x0, 1, "8b98a6" if floor % 2 == 0 else "566272")
	bar(x0, 24, 2, 118, "c5ccd0")
	bar(x1 - 2, 24, 2, 118, "252c37")
	# Coroamento em recuo, casa de máquinas e antena com luz.
	bar(16, 21, 60, 4, "5a6675")
	bar(16, 21, 60, 1, "c5ccd0")
	bar(28, 13, 36, 8, "46515f")
	bar(28, 13, 36, 1, "a9b4bf")
	bar(29, 14, 2, 7, "8b98a6")
	bar(60, 14, 4, 7, "2b3340")
	for x in range(34, 58, 4):
		bar(x, 16, 2, 4, "252c37")
	bar(45, 2, 2, 11, "8b98a6")
	bar(46, 2, 1, 11, "46515f")
	bar(43, 7, 6, 1, "8b98a6")
	bar(45, 0, 2, 2, "d84a3a")
	bar(45, 0, 2, 2, "ff6a52", glow)
	# Base de pedra com saguão envidraçado.
	bar(8, 138, 76, 27, "d8d0c0")
	bar(8, 138, 2, 27, "f4efe4")
	bar(78, 138, 6, 27, "b0a693")
	bar(6, 136, 80, 3, "46515f")
	bar(6, 136, 80, 1, "a9b4bf")
	bar(8, 139, 76, 1, "8f8878")
	for x in [13, 23, 59, 69]:
		window(x, 143, 9, 18, "39424f", false)
	bar(35, 142, 22, 23, "39424f")
	for x in [36, 43, 50]:
		bar(x, 143, 6, 22, GLASS)
		bar(x, 143, 6, 1, SHINE)
		bar(x, 143, 6, 22, WARM[1], glow)
		bar(x, 143, 6, 2, WARM[2], glow)
	bar(32, 139, 28, 3, "c84432")
	bar(32, 139, 28, 1, "f08a6a")
	bush(12, 164, 3)
	bush(80, 164, 3)
	save("predio_alto")

# Andaime repetível de 24x24: montantes, travessa em X e piso de tábuas.
func scaffold():
	canvas(24, 24)
	for i in 20:
		dot(2 + i, 21 - i, "8a5428")
		dot(21 - i, 21 - i, "6a3a1c")
	for x in [0, 22]:
		bar(x, 0, 2, 24, "6a3a1c")
		bar(x, 0, 1, 24, "a8703e")
	bar(0, 21, 24, 1, "f0c684")
	bar(0, 22, 24, 1, "c48952")
	bar(0, 23, 24, 1, "6a3a1c")
	for x in [7, 15]:
		dot(x, 22, "6a3a1c")
	img.save_png(OUT + "andaime.png")

func _initialize():
	wooden_glow()
	brick_house()
	modern_house()
	flats()
	tower()
	scaffold()
	quit()
