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
	# Dois de mãos dadas se aproximam e as mãos se encontram; acabado o gesto, cada um volta ao lugar.
	var pair=Motion.new()
	for x in [0.0,24.0]:
		var p=Motion.Body.new()
		pair.target(p,Vector2(x,0))
		pair.people.append(p)
	for i in 2:
		pair.people[i].social="hands"
		pair.people[i].mate=1-i
	var play=func(seconds):
		for f in int(seconds*60):
			pair.clock+=1.0/60
			pair.blend(1.0/60)
			for i in 2:pair.human(pair.people[i],i,1.0/60,0)
	play.call(2.0)
	var a=pair.people[0]
	var z=pair.people[1]
	var hand_a=a.pos.x+a.pull.x+3+a.hands[0].x
	var hand_z=z.pos.x+z.pull.x-(3+z.hands[0].x)
	print("mãos dadas: distância entre as mãos %.1f px"%absf(hand_a-hand_z))
	assert(absf(hand_a-hand_z)<3.0)
	for kind in ["fight","hug","angry","afraid","gossip","secret"]:
		for i in 2:pair.people[i].social=kind
		play.call(2.0)
		for p in pair.people:assert(absf(p.lean)<0.6 and p.pull.length()<20 and absf(p.squash)<=0.2,kind)
	for i in 2:pair.people[i].social=""
	play.call(2.0)
	for p in pair.people:assert(p.pull==Vector2.ZERO and p.feel==0,"o gesto precisa sumir")
	# Cada cena mexe os braços sem estourar a física, e termina devolvendo o corpo ao lugar.
	var Scenes=load("res://scenes.gd")
	var solo=Motion.new()
	var s=Motion.Body.new()
	solo.target(s,Vector2.ZERO)
	for scene in ["fish","eat","drink","wash","shelter","stretch","yawn","wave","juggle","dance","gaze","kick","flower","hop"]:
		var moved=0.0
		s.forced=scene
		for f in 600:
			solo.clock+=1.0/60
			solo.blend(1.0/60)
			solo.human(s,0,1.0/60,0)
			for k in 2:moved=maxf(moved,s.hands[k].distance_to(Vector2(1-2*k,4)))
			assert(absf(s.lean)<0.6 and s.hands[0].length()<12,scene)
		assert(s.scene==scene and moved>1.5,"cena parada: "+scene)
	s.forced=""
	s.kind=Motion.OTHER
	for f in 120:
		solo.clock+=1.0/60
		solo.human(s,0,1.0/60,0)
	assert(s.play==0 and Scenes.of_action("Pescando")=="fish" and Scenes.of_action("Comendo fruta")=="eat")
	var free={}
	for n in 400:free[Scenes.idle(n%9,n*1.7,n%3==0,false)]=true
	assert(free.size()>=8,"poucos momentos livres")
	print("MOTION OK")
	quit()
