extends Node

# Uma faixa por vez: a atual some por completo, há um respiro, e só então a próxima entra.
const TRACKS = ["menu", "dia", "trilha", "vila", "riacho", "tarde_calor", "noite", "abismo", "teia", "boss_lobo", "boss_forja", "boss_tempestade", "boss_legado", "boss_desafio"]
# O dia calmo é um rodízio: cada faixa toca até o fim e passa a vez à próxima, sem repetir a mesma.
const DAY = ["dia", "trilha", "vila", "riacho", "tarde_calor"]
# Guardada para lugares raros e estranhos (embaixo d'água, grutas escondidas): audio/music/misterio.ogg.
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
	"menu": 8.2759, "dia": 10.9091, "tarde_calor": 12.6316, "noite": 15.4839, "abismo": 14.5455, "teia": 7.7419,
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
var started := false
var day_track := ""
var loading := "" # faixa que está sendo baixada na web
var retry_at := 0.0

func _ready():
	for track in TRACKS:
		var player := AudioStreamPlayer.new()
		player.volume_db = -80
		add_child(player)
		# Na web o padrão é decodificar a faixa inteira antes de tocar: o jogo parava 1 s.
		if OS.has_feature("web"):
			player.playback_type = AudioServer.PLAYBACK_TYPE_STREAM
		players[track] = player
		# O pacote web vem sem as músicas: cada uma é baixada quando for tocar.
		if ResourceLoader.exists(path_of(track)):
			set_stream(track, load(path_of(track)))

func path_of(track: String) -> String:
	return "res://audio/music/" + track + ".ogg"

func set_stream(track: String, stream: AudioStreamOggVorbis):
	stream.loop = not (track in DAY)
	stream.loop_offset = LOOPS.get(track, 0.0)
	players[track].stream = stream

func fetch(track: String):
	if loading != "" or clock < retry_at or not OS.has_feature("web") or Prefs.muted or Prefs.music <= 0:
		return
	loading = track
	var http := HTTPRequest.new()
	add_child(http)
	http.request_completed.connect(func(result, code, _headers, body):
		http.queue_free()
		loading = ""
		var stream: AudioStreamOggVorbis = AudioStreamOggVorbis.load_from_buffer(body) if result == HTTPRequest.RESULT_SUCCESS and code == 200 else null
		if stream != null:
			set_stream(track, stream)
		else:
			retry_at = clock + 10.0)
	var url := str(JavaScriptBridge.eval("new URL('index.musica-%s.ogg', location.href).href" % track))
	if http.request(url) != OK:
		http.queue_free()
		loading = ""
		retry_at = clock + 10.0

# Começa a faixa da vez assim que ela existir; até lá fica o silêncio.
func cue() -> bool:
	if started or DisplayServer.get_name() == "headless":
		return true
	if players[sounding].stream == null:
		fetch(sounding)
		return false
	players[sounding].volume_linear = 0.0
	players[sounding].play(0.0 if sounding in URGENT else positions.get(sounding, 0.0))
	started = true
	return true

func world_track(tick: int, in_cave: bool, me: Dictionary = {}, rain: bool = false) -> String:
	var action := str(me.get("action", ""))
	var life: Dictionary = me.get("life", {})
	if not me.is_empty() and int(me.get("hp", 1)) <= 0:
		return "boss_legado"
	if action.begins_with("Fugindo") or (life.get("danger") != null and int(life.get("fear", 0)) > 40):
		return "boss_lobo"
	if in_cave:
		return "abismo"
	var pressed := int(me.get("hp", 100)) < 40 or int(me.get("hunger", 0)) >= 85 or int(me.get("thirst", 0)) >= 85 or int(me.get("energy", 100)) < 15
	if pressed and not me.is_empty():
		return "boss_desafio"
	for prefix in HUNT:
		if action.begins_with(prefix):
			return "teia"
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
	if current == track or (track in DAY and current in DAY):
		return
	# Entrar no mundo, voltar ao menu e perigo trocam na hora; o resto precisa se firmar.
	var immediate := current in ["", "menu"] or track in ["", "menu"] or track in URGENT
	if not immediate:
		var hold := URGENT_HOLD if current in URGENT else MIN_HOLD
		if clock - changed_at < hold or clock - wanted_at < STABLE:
			return
	changed_at = clock
	# Depois da noite ou de um perigo, o rodízio continua na faixa em que parou.
	current = day_track if track in DAY and day_track != "" else track
	if current in DAY:
		day_track = current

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
		started = false
		cue()
	elif started and sounding in DAY and not players[sounding].playing:
		# Acabou: a próxima do rodízio entra depois do respiro.
		positions[sounding] = 0.0
		started = false
		current = DAY[(DAY.find(sounding) + 1) % DAY.size()]
		day_track = current
		changed_at = clock
		gain = 0.0
	elif sounding != "" and cue():
		gain = move_toward(gain, 1.0, delta / FADE_SECONDS)
	set_volume()

func set_volume():
	if sounding != "":
		players[sounding].volume_linear = 0.0 if Prefs.muted else Prefs.music * sin(gain * PI / 2)

func _exit_tree():
	for player in players.values():
		player.stop()
