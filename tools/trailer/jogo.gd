extends SceneTree
# Regrava um recorte com o CLIENTE REAL do jogo. Um servidor de eco, neste mesmo processo, devolve ao cliente os
# pacotes que o servidor do mundo mandou na captura, no relógio do vídeo: nenhum quadro se perde e tudo se repete.
# Uso: godot --path apps/client-godot --fixed-fps 60 --script jogo.gd -- recorte.json pacotes.log saida.mkv ffmpeg [foto]
const Delta=preload("res://delta.gd")
const PREROLL=2.0
var clip
var packets=[]
var tcp=TCPServer.new()
var peer
var asked=false
var state={}
var rev=0
var drawn={} # desenhos próprios que passaram pela captura
var clock=-PREROLL
var game
var view
var out
var quadro=Vector2i(1920,1080) # "formato":"v" no recorte grava em pé, com a interface do próprio jogo rearrumada
var started=false
var chase=null
var frame=0
var photo=""

# Roda depois de o jogo receber o pacote e antes de desenhar, senão nomes e balão piscariam a cada pacote.
class Limpa extends Node:
	var dono
	func _process(_dt):
		if dono.clip.get("hud","")=="painel" and is_instance_valid(dono.game.hud):dono.game.hud.balloon.hide()
		if not dono.clip.has("nomes"):return
		# Só estes nomes sobre as cabeças: numa roda de gente eles se empilhariam.
		for p in dono.game.data.get("people",[]):
			if not p[3] in dono.clip.nomes:p[3]=""

func _initialize():
	setup.call_deferred()

func setup():
	var a=OS.get_cmdline_user_args()
	clip=JSON.parse_string(FileAccess.get_file_as_string(a[0]))
	photo=a[4] if a.size()>4 else ""
	var f=FileAccess.open(a[1],FileAccess.READ)
	while not f.eof_reached():
		var line=f.get_line()
		if line=="":continue
		var cut=line.find("\t")
		# "s" é o segundo da captura em que o recorte começa; o que veio antes só monta o estado do vale.
		var when=float(line.substr(0,cut))/1000.0-float(clip.get("s",0.0))
		if when<-PREROLL:take(line.substr(cut+1))
		else:packets.append([when,line.substr(cut+1)])
	var port=int(clip.get("porta",17431))
	assert(tcp.listen(port,"127.0.0.1")==OK,"Porta do eco ocupada")
	OS.set_environment("NEXORIA_WS","ws://127.0.0.1:%d"%port)
	OS.set_environment("NEXORIA_TEST","1")
	root.get_node("Prefs").set("music",0.0)
	if clip.get("formato","h")=="v":quadro=Vector2i(1080,1920)
	out=load(get_script().resource_path.get_base_dir()+"/saida.gd").new()
	out.arma(quadro,1.0)
	root.add_child(out)
	view=SubViewport.new()
	view.size=quadro
	var wide=int(clip.get("largura",quadro.x))
	view.size_2d_override=Vector2i(wide,wide*quadro.y/quadro.x)
	view.size_2d_override_stretch=true
	view.canvas_item_default_texture_filter=Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST
	view.render_target_update_mode=SubViewport.UPDATE_ALWAYS
	root.add_child(view)
	game=load("res://main.tscn").instantiate()
	view.add_child(game)
	var limpa=Limpa.new()
	limpa.dono=self
	limpa.process_priority=1000
	root.add_child(limpa)
	game.demo=clip.get("modo","demo")=="demo"
	game.subject=int(clip.get("pessoa",0))
	var pic=TextureRect.new()
	pic.texture=view.get_texture()
	pic.texture_filter=CanvasItem.TEXTURE_FILTER_LINEAR
	pic.expand_mode=TextureRect.EXPAND_IGNORE_SIZE
	pic.size=Vector2(quadro)
	out.add_child(pic)
	if photo=="":out.open(a[3],a[2],int(clip.get("fps",60)))
	process_frame.connect(step)
	RenderingServer.frame_post_draw.connect(shot)

func serve():
	if tcp.is_connection_available():
		peer=WebSocketPeer.new()
		peer.outbound_buffer_size=1<<26
		peer.accept_stream(tcp.take_connection())
	if peer==null:return
	peer.poll()
	if peer.get_ready_state()!=WebSocketPeer.STATE_OPEN:return
	while peer.get_available_packet_count()>0:
		var req=JSON.parse_string(peer.get_packet().get_string_from_utf8())
		asked=true
		if req.op in ["Hello","Sprites"] or (req.op=="Poll" and int(req.get("have",0))!=rev):
			due()
			full()
	if not asked or packets.is_empty() or packets[0][0]>clock:return
	if packets.size()>1 and packets[1][0]<=clock:
		due()
		full()
	else:
		var text=packets.pop_front()[1]
		take(text)
		peer.send_text(text)
		asked=false

func take(text):
	var raw=JSON.parse_string(text)
	state=Delta.apply(state,raw.delta) if raw.has("delta") else raw
	rev=int(raw.rev)
	for part in [raw,raw.get("delta",{})]:
		if part.get("sprites") is Dictionary:drawn.merge(part.sprites,true)

func due():
	while not packets.is_empty() and (state.is_empty() or packets[0][0]<=clock):take(packets.pop_front()[1])

func full():
	var packet=state.duplicate()
	packet.rev=rev
	packet.sprites=drawn
	peer.send_text(JSON.stringify(packet))
	asked=false

func step():
	serve()
	if not is_instance_valid(game) or game.data.is_empty():return
	if game.screen!="world":
		if not game.demo and game.data.get("me")!=null:game.open_world()
		return
	started=true
	clock+=float(clip.get("velocidade",1.0))/60.0
	var t=maxf(0,frame/60.0)
	camera(t)
	panel(t)

func quintic(u):
	return u*u*u*(u*(u*6-15)+10)

func camera(t):
	var wide=float(clip.get("largura",quadro.x))
	var keys=clip.camera
	var a=keys[0]
	var b=keys[-1]
	for i in keys.size()-1:
		if t>=keys[i][0] and t<=keys[i+1][0]:
			a=keys[i]
			b=keys[i+1]
	if t<=keys[0][0]:b=a
	elif t>=keys[-1][0]:a=b
	var u=0.0 if b[0]==a[0] else (t-a[0])/(b[0]-a[0])
	var soft=clip.get("curva","suave")
	if soft=="suave":u=quintic(u)
	elif soft=="freia":u=1-pow(1-u,3)
	elif soft=="acelera":u=u*u
	var at=Vector2(a[1],a[2]).lerp(Vector2(b[1],b[2]),u)*24
	# O zoom anda em escala logarítmica: a aproximação parece constante.
	var z=exp(lerpf(log(a[3]),log(b[3]),u))*wide/float(quadro.x)
	if clip.has("seguir"):
		var who=int(clip.seguir)
		var goal=game.positions.get(who,game.point(int(game.data.people[who][0])))
		chase=goal if chase==null or clock<-0.5 else chase.lerp(goal,1-exp(-2.6/60.0))
		at+=chase
	game.zoom=z
	if clip.get("dentro",false):
		game.follow=false
		game.cam=game.positions.get(int(game.data.id),game.cam)+at
	else:
		game.follow=false
		game.cam=at

func panel(t):
	var mode=clip.get("hud","nada")
	if not is_instance_valid(game.hud):return
	if mode=="nada":
		game.hud.hide()
		return
	game.hud.show()
	game.hud.alert.self_modulate.a=0
	game.direct_chat=clip.get("direto",false)
	for c in game.hud.get_children():
		# Só o painel e o balão: o resto do HUD fica recolhido para a leitura caber no plano.
		if mode=="painel" and c is CanvasItem and c!=game.hud.sidebar:c.modulate.a=0
	if clip.has("aba") and game.tab!=clip.aba and clock>-1.5:game.show_tab(clip.aba)
	var side=game.hud.sidebar
	if mode=="painel" and is_instance_valid(side):
		if game.hud.folds.side.folded():game.hud.folds.side.set_folded(false)
		game.hud.deadline=-1.0
		side.visible=true
		if clip.has("painel"):
			# [x, y, altura, escala] em pixels do vídeo: só a posição muda; o painel e o texto são os do jogo.
			var r=clip.painel
			var k=float(clip.get("largura",quadro.x))/quadro.x
			var to=game.hud.get_global_transform_with_canvas().affine_inverse()
			if side.has_meta("tween"):side.get_meta("tween").kill()
			side.size=Vector2(game.hud.RIGHT,float(r[2])/float(r[3]))
			side.scale=to.get_scale()*k*float(r[3])
			side.position=to*(Vector2(r[0],r[1])*k)
			side.scroll.scroll_vertical=int(clip.get("rola",0))
	for line in clip.get("digita",[]):
		# Texto entrando letra a letra no campo de conversa, no tempo em que foi enviado de verdade.
		if t>=line[0] and t<=line[1] and is_instance_valid(game.entry):
			var n=int(ceil(line[2].length()*(t-line[0])/maxf(0.01,line[1]-line[0]-0.25)))
			game.entry.text=line[2].substr(0,n)
			game.entry.caret_column=n
		elif t>line[1] and is_instance_valid(game.entry) and game.entry.text==line[2]:game.entry.text=""
	if mode=="balao":
		for c in game.hud.get_children():
			if c!=game.hud.balloon and c is CanvasItem:c.visible=false
		game.hud.deadline=game.elapsed+1

func shot():
	if not started or clock<0:return
	if photo!="":
		var marks=clip.get("fotos",[0.0])
		for m in marks:
			if frame==roundi(m*60):out.still(photo+"_%d.png"%marks.find(m))
	else:out.grab()
	frame+=1
	if frame>=int(round(clip.dura*60)):
		RenderingServer.frame_post_draw.disconnect(shot)
		if photo=="":out.finish()
		quit()
