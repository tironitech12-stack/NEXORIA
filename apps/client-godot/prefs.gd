extends Node
# Preferências do jogador (autoload "Prefs"): brilho, sombras, qualidade, volumes e mudo.
signal changed
const PATH = "user://preferencias.cfg"
const QUALITY = ["Baixa", "Média", "Alta"]
const SHADOWS = ["Desligadas", "Suaves", "Fortes"]
var brightness := 1.0
var shadows := 1
var quality := 2
var music := 0.65
var sfx := 0.8
var muted := false
var reduced := false
var show_fps := false
const PANELS = ["card", "inventory", "clock", "dock", "side"]
var folds := {}
var hide_empty := false
var dark := ColorRect.new()
var light := ColorRect.new()
var meter := Label.new()
var meter_wait := 0.0
var meter_frames := 0

func _ready():
	load_prefs()
	var layer := CanvasLayer.new()
	layer.layer = 128
	add_child(layer)
	for rect in [dark, light]:
		rect.set_anchors_preset(Control.PRESET_FULL_RECT)
		rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
		layer.add_child(rect)
	var add := CanvasItemMaterial.new()
	add.blend_mode = CanvasItemMaterial.BLEND_MODE_ADD
	light.material = add
	meter.set_anchors_preset(Control.PRESET_CENTER_TOP)
	meter.grow_horizontal = Control.GROW_DIRECTION_BOTH
	meter.position.y = 4
	meter.mouse_filter = Control.MOUSE_FILTER_IGNORE
	meter.add_theme_font_size_override("font_size", 16)
	meter.add_theme_color_override("font_color", Color("fff0c5"))
	meter.add_theme_color_override("font_outline_color", Color("102622"))
	meter.add_theme_constant_override("outline_size", 6)
	layer.add_child(meter)
	apply()

# Média de cada meio segundo: um número que dá para ler.
func _process(dt):
	if not show_fps:
		return
	meter_wait += dt
	meter_frames += 1
	if meter_wait >= .5:
		meter.text = "%d FPS" % roundi(meter_frames / meter_wait)
		meter_wait = 0
		meter_frames = 0

func load_prefs():
	var cfg := ConfigFile.new()
	if cfg.load(PATH) != OK:
		return
	brightness = clampf(float(cfg.get_value("video", "brightness", 1.0)), .5, 1.5)
	shadows = clampi(int(cfg.get_value("video", "shadows", 1)), 0, 2)
	quality = clampi(int(cfg.get_value("video", "quality", 2)), 0, 2)
	show_fps = bool(cfg.get_value("video", "show_fps", false))
	music = clampf(float(cfg.get_value("audio", "music", .65)), 0, 1)
	sfx = clampf(float(cfg.get_value("audio", "sfx", .8)), 0, 1)
	muted = bool(cfg.get_value("audio", "muted", false))
	reduced = bool(cfg.get_value("ui", "reduced", false))
	hide_empty = bool(cfg.get_value("hud", "hide_empty", false))
	for id in PANELS:
		folds[id] = bool(cfg.get_value("hud", id, false))

func save_prefs():
	var cfg := ConfigFile.new()
	cfg.set_value("video", "brightness", brightness)
	cfg.set_value("video", "shadows", shadows)
	cfg.set_value("video", "quality", quality)
	cfg.set_value("video", "show_fps", show_fps)
	cfg.set_value("audio", "music", music)
	cfg.set_value("audio", "sfx", sfx)
	cfg.set_value("audio", "muted", muted)
	cfg.set_value("ui", "reduced", reduced)
	cfg.set_value("hud", "hide_empty", hide_empty)
	for id in PANELS:
		cfg.set_value("hud", id, folds.get(id, false))
	cfg.save(PATH)

func apply():
	dark.color = Color(0, 0, 0, clampf((1.0 - brightness) * 1.2, 0, .6))
	light.color = Color(1, 1, 1, clampf((brightness - 1.0) * .5, 0, .3))
	meter.visible = show_fps
	Engine.max_fps = [30, 60, 0][quality]

func set_value(key: String, value):
	set(key, value)
	apply()
	save_prefs()
	changed.emit()

func set_fold(id: String, folded: bool):
	folds[id] = folded
	save_prefs()

func toggle_mute():
	set_value("muted", not muted)

func shadow_alpha() -> float:
	return [0.0, 1.0, 1.7][shadows]

func density() -> float:
	return [0.3, 0.65, 1.0][quality]
