extends Node

const TRACKS = ["menu", "dia", "tarde_calor", "noite", "caverna"]
const FADE_SECONDS = 1.6
var players := {}
var gains := {}
var current := ""
var volume := 0.65
var muted := false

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

func world_track(tick: int, in_cave: bool) -> String:
	if in_cave:
		return "caverna"
	var minute := posmod(tick, 1440)
	if minute < 360 or minute >= 1080:
		return "noite"
	return "dia" if minute < 840 else "tarde_calor"

func select_track(track: String):
	if current == track:
		return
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
		player.volume_linear = 0.0 if muted else volume * sin(gain * PI / 2)
		if gain == 0.0 and target == 0.0:
			player.stop()

func _exit_tree():
	for player in players.values():
		player.stop()
