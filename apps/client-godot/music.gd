extends Node

const TRACKS = ["menu", "dia", "tarde_calor", "noite", "caverna", "boss_lobo", "boss_forja", "boss_tempestade", "boss_legado", "boss_desafio"]
const URGENT = ["boss_lobo", "boss_legado"]
const BUILD = ["Construindo", "Erguendo", "Levando materiais", "Instalando", "Acendendo", "Fundindo", "Forjando", "Costurando", "Desdobrando", "Talhando", "Fabricando", "Lascando", "Encaixando", "Testando", "Extraindo"]
const HUNT = ["Caçando", "Rastreando", "Preparando caça"]
const MIN_HOLD := 10.0
var changed_at := -100.0
const FADE_SECONDS = 1.6
var players := {}
var gains := {}
var current := ""

func _ready():
	for track in TRACKS:
		var player := AudioStreamPlayer.new()
		var stream: AudioStreamOggVorbis = load("res://audio/music/" + track + ".ogg")
		stream.loop = true
		player.stream = stream
		player.volume_db = -80
		add_child(player)
		players[track] = player
		gains[track] = 0.0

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
	if current == track:
		return
	var now := Time.get_ticks_msec() / 1000.0
	if current != "" and current != "menu" and now - changed_at < MIN_HOLD and not (track in URGENT):
		return
	changed_at = now
	current = track
	if DisplayServer.get_name() == "headless":
		return
	if track != "" and not players[track].playing:
		players[track].play()

func _process(delta):
	for track in TRACKS:
		var player: AudioStreamPlayer = players[track]
		if not player.playing:
			continue
		var target := 1.0 if track == current else 0.0
		var gain := move_toward(gains[track], target, delta / FADE_SECONDS)
		gains[track] = gain
		player.volume_linear = 0.0 if Prefs.muted else Prefs.music * sin(gain * PI / 2)
		if gain == 0.0 and target == 0.0:
			player.stop()

func _exit_tree():
	for player in players.values():
		player.stop()
