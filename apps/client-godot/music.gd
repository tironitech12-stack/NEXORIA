extends Node

# Uma faixa por vez: a atual some por completo, há um respiro, e só então a próxima entra.
const TRACKS = ["menu", "dia", "tarde_calor", "noite", "caverna", "boss_lobo", "boss_forja", "boss_tempestade", "boss_legado", "boss_desafio"]
const URGENT = ["boss_lobo", "boss_legado"]
const BUILD = ["Construindo", "Erguendo", "Levando materiais", "Instalando", "Acendendo", "Fundindo", "Forjando", "Costurando", "Desdobrando", "Talhando", "Fabricando", "Lascando", "Encaixando", "Testando", "Extraindo"]
const HUNT = ["Caçando", "Rastreando", "Preparando caça"]
const MIN_HOLD := 60.0
const URGENT_HOLD := 20.0
const STABLE := 5.0
const FADE_SECONDS := 1.6
const URGENT_FADE := 0.5
const GAP_SECONDS := 0.5
# Segundo em que o laço recomeça: a introdução toca só na primeira vez (valores de tools/music/mix.py).
const LOOPS := {
	"menu": 8.2759, "dia": 10.9091, "tarde_calor": 12.6316, "noite": 15.4839, "caverna": 13.7143,
	"boss_lobo": 6.3158, "boss_tempestade": 7.619, "boss_desafio": 6.6667, "boss_forja": 8.8889, "boss_legado": 14.5455,
}
var players := {}
var positions := {}
var current := ""
var sounding := ""
var gain := 0.0
var gap := 0.0
var clock := 0.0
var changed_at := -100.0
var wanted := ""
var wanted_at := 0.0

func _ready():
	for track in TRACKS:
		var player := AudioStreamPlayer.new()
		var stream: AudioStreamOggVorbis = load("res://audio/music/" + track + ".ogg")
		stream.loop = true
		stream.loop_offset = LOOPS.get(track, 0.0)
		player.stream = stream
		player.volume_db = -80
		add_child(player)
		players[track] = player

func world_track(tick: int, in_cave: bool, me: Dictionary = {}, rain: bool = false) -> String:
	var action := str(me.get("action", ""))
	var life: Dictionary = me.get("life", {})
	if not me.is_empty() and int(me.get("hp", 1)) <= 0:
		return "boss_legado"
	if action.begins_with("Fugindo") or (life.get("danger") != null and int(life.get("fear", 0)) > 40):
		return "boss_lobo"
	if in_cave:
		return "caverna"
	var pressed := int(me.get("hp", 100)) < 40 or int(me.get("hunger", 0)) >= 85 or int(me.get("thirst", 0)) >= 85 or int(me.get("energy", 100)) < 15
	if pressed and not me.is_empty():
		return "boss_desafio"
	for prefix in HUNT:
		if action.begins_with(prefix):
			return "boss_desafio"
	if rain:
		return "boss_tempestade"
	var minute := posmod(tick, 1440)
	var night := minute < 360 or minute >= 1080
	if not night:
		for prefix in BUILD:
			if action.begins_with(prefix):
				return "boss_forja"
	if night:
		return "noite"
	return "dia" if minute < 840 else "tarde_calor"

func select_track(track: String):
	if track != wanted:
		wanted = track
		wanted_at = clock
	if current == track:
		return
	# Entrar no mundo, voltar ao menu e perigo trocam na hora; o resto precisa se firmar.
	var immediate := current in ["", "menu"] or track in ["", "menu"] or track in URGENT
	if not immediate:
		var hold := URGENT_HOLD if current in URGENT else MIN_HOLD
		if clock - changed_at < hold or clock - wanted_at < STABLE:
			return
	changed_at = clock
	current = track

func _process(delta):
	clock += delta
	if sounding != current:
		var fade := URGENT_FADE if current in URGENT else FADE_SECONDS
		gain = move_toward(gain, 0.0, delta / fade)
		if gain > 0.0:
			set_volume()
			return
		if sounding != "":
			# Guarda o ponto para a faixa continuar de onde parou, sem repetir sempre o começo.
			positions[sounding] = players[sounding].get_playback_position()
			players[sounding].stop()
			gap = 0.0 if current in URGENT else GAP_SECONDS
			sounding = ""
		gap -= delta
		if gap > 0.0 or current == "":
			return
		sounding = current
		if DisplayServer.get_name() != "headless":
			players[sounding].volume_linear = 0.0
			players[sounding].play(0.0 if sounding in URGENT else positions.get(sounding, 0.0))
	elif sounding != "":
		gain = move_toward(gain, 1.0, delta / FADE_SECONDS)
	set_volume()

func set_volume():
	if sounding != "":
		players[sounding].volume_linear = 0.0 if Prefs.muted else Prefs.music * sin(gain * PI / 2)

func _exit_tree():
	for player in players.values():
		player.stop()
