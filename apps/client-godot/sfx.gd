extends Node
# Efeitos sonoros (autoload "Sfx"). Respeita o volume de efeitos e o mudo de Prefs.
const NAMES = ["click", "hover", "item", "alert"]
var streams := {}
var pool: Array[AudioStreamPlayer] = []
var next := 0

func _ready():
	for n in NAMES:
		var path: String = "res://audio/sfx/" + str(n) + ".wav"
		if ResourceLoader.exists(path):
			streams[n] = load(path)
	for i in 6:
		var p := AudioStreamPlayer.new()
		add_child(p)
		pool.append(p)

func play(sound: String, gain := 1.0):
	if Prefs.muted or Prefs.sfx <= 0.0 or not streams.has(sound):
		return
	if DisplayServer.get_name() == "headless":
		return
	var p := pool[next]
	next = (next + 1) % pool.size()
	p.stream = streams[sound]
	p.volume_linear = Prefs.sfx * gain
	p.play()
