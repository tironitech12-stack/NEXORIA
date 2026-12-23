extends RefCounted
# Texturas pequenas do ambiente, geradas uma vez por código: nada é baixado nem copiado.
const RING_FRAMES := 8
const RING := Vector2(30, 16)
const PUDDLE := Vector2(28, 14)
var ring: ImageTexture
var puddle: ImageTexture
var glow: ImageTexture
var fog: ImageTexture
var tufts: Array[ImageTexture] = []

func _init():
	ring = make(int(RING.x) * RING_FRAMES, int(RING.y), ring_pixel)
	puddle = make(int(PUDDLE.x) * 3, int(PUDDLE.y), puddle_pixel)
	glow = make(48, 48, glow_pixel)
	var noise := FastNoiseLite.new()
	noise.seed = 7
	noise.frequency = 0.045
	fog = make(96, 40, fog_pixel.bind(noise))
	tufts = [tuft(["...#...", ".#.#..#", ".#.#.#.", ".##.##.", "..###.."]), tuft(["....#..", "#...#..", ".#.#..#", ".#.#.#.", "..###.."])]

func make(w: int, h: int, pixel: Callable) -> ImageTexture:
	var image := Image.create_empty(w, h, false, Image.FORMAT_RGBA8)
	for y in h:
		for x in w:
			image.set_pixel(x, y, pixel.call(x, y))
	return ImageTexture.create_from_image(image)

# Anel de água que abre em oito quadros; a borda de baixo pega mais luz.
func ring_pixel(x: int, y: int) -> Color:
	var f := x / int(RING.x)
	var r := 2.5 + f * 1.55
	var d := Vector2(x % int(RING.x) - 14.5, (y - 7.5) * 2.0)
	if absf(d.length() - r) > 0.75:
		return Color(1, 1, 1, 0)
	return Color(1, 1, 1, 1.0 if d.y > 0 else 0.55)

func puddle_pixel(x: int, y: int) -> Color:
	var v := x / int(PUDDLE.x)
	var u := x % int(PUDDLE.x)
	var d := Vector2((u - 13.5) / 13.0, (y - 6.5) / 6.0)
	var turn := d.angle()
	var r := d.length() / (0.80 + 0.12 * sin(turn * 2 + v * 2.1) + 0.08 * sin(turn * 5 + v * 4.0))
	if r > 1:
		return Color(0, 0, 0, 0)
	if r > 0.80:
		return Color("1d4a45b0") if d.y < 0 else Color("7fb9a890")
	# Um risco claro por poça: o céu visto de lado.
	if y == 5 + v % 2 and u > 8 + v * 2 and u < 15 + v * 2 or y == 8 and u > 14 - v and u < 18 - v:
		return Color("d9fbf6b0")
	return Color("3f8a92a8")

func glow_pixel(x: int, y: int) -> Color:
	var r := 1.0 - Vector2(x - 23.5, y - 23.5).length() / 24.0
	return Color(1, 1, 1, pow(clampf(r, 0, 1), 1.7))

func fog_pixel(x: int, y: int, noise: FastNoiseLite) -> Color:
	var d := Vector2((x - 47.5) / 48.0, (y - 19.5) / 20.0).length()
	var a := clampf((1.0 - d) * 1.5, 0, 1) * clampf(0.62 + noise.get_noise_2d(x, y * 2.2) * 1.3, 0, 1)
	return Color(1, 1, 1, snappedf(a, 0.125))

func tuft(rows: Array) -> ImageTexture:
	return make(7, rows.size(), func(x: int, y: int) -> Color:
		var tone: float = 1.0 - 0.09 * y
		return Color(tone, tone, tone, 1.0 if rows[y][x] == "#" else 0.0))
