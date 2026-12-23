extends SceneTree
# Física dos movimentos, sem servidor: godot --headless --path apps/client-godot --script res://test_motion.gd
var Motion # carregado depois dos autoloads (motion.gd usa Prefs)

func _initialize():run.call_deferred()

# Um corpo andando 6 células para a direita, 3 para baixo, com a rede atrasando de forma irregular.
# O servidor move gente a cada 0,4 s e bichos a cada 1,6 s.
func walk(fps:int,species:int):
	var m=Motion.new()
	var b=Motion.Body.new()
	b.species=species
	var at=Vector2(12,12)
	m.target(b,at)
	var times=[0.3]
	for k in 8:times.append(times[-1]+(0.4 if species<0 else 1.6)+[0.0,0.08,-0.07,0.05,-0.04][k%5])
	m.blend(1.0/fps/maxi(1,ceili(60.0/fps-0.05)))
	var out={"stops":0,"peak":0.0,"jump":0.0,"marks":[],"back":0.0}
	var n=0
	var moving=false
	for f in int((6 if species<0 else 16)*fps):
		var t=f/float(fps)
		if n<times.size() and t>=times[n]:
			at+=Vector2(24,0) if n<6 else Vector2(0,24)
			m.target(b,at)
			n+=1
		var old=b.pos
		var steps=maxi(1,ceili(60.0/fps-0.05))
		for k in steps:
			if species<0:m.human(b,0,1.0/fps/steps,0)
			else:m.beast(b,0,1.0/fps/steps)
		var d=b.pos-old
		var v=d.length()*fps
		out.peak=maxf(out.peak,v)
		out.jump=maxf(out.jump,d.length())
		out.back=minf(out.back,d.x)
		if t>0.8 and t<times[-1] and v<4:
			if moving:out.stops+=1
			moving=false
		elif v>20:moving=true
		if f%(fps/10)==0:out.marks.append(b.pos)
		assert(absf(b.lean)<0.6 and absf(b.squash)<=0.2 and absf(b.hair)<=0.55)
	out.end=b.pos.distance_to(at)
	out.calm=absf(b.lean)+absf(b.squash)+absf(b.hair)
	return out

func run():
	Motion=load("res://motion.gd")
	var ref=walk(240,-1)
	for fps in [30,60,120,240]:
		var r=walk(fps,-1)
		var drift=0.0
		for k in r.marks.size():drift=maxf(drift,r.marks[k].distance_to(ref.marks[k]))
		print("pessoa %d fps: pico %.0f px/s, paradas no caminho %d, diferença para 240 fps %.1f px, sobra %.3f"%[fps,r.peak,r.stops,drift,r.calm])
		assert(r.end<0.05 and r.stops==0 and r.peak<110 and r.back>-0.05 and r.calm<0.02)
		assert(drift<4.0)
	for kind in 6:
		for fps in [30,60,240]:
			var r=walk(fps,kind)
			assert(r.end<0.05 and r.calm<0.05,"animal %d a %d fps"%[kind,fps])
	# Reposição pelo servidor (bem longe) não vira corrida pelo mapa.
	var m=Motion.new()
	var b=Motion.Body.new()
	m.target(b,Vector2.ZERO)
	m.target(b,Vector2(2000,0))
	assert(b.pos==Vector2(2000,0) and b.path.is_empty())
	# Toda ação conhecida cai numa pose; a desconhecida fica em repouso.
	assert(Motion.classify("Buscando madeira",0)==Motion.REST and Motion.classify("Coletando",3)==Motion.HIT)
	assert(Motion.classify("Descansando",0)==Motion.SLEEP and Motion.classify("Fugindo do lobo",0)==Motion.FLEE)
	print("MOTION OK")
	quit()
