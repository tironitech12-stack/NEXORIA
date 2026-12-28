extends Node2D
const Life=preload("res://life.gd")
var identity={"points":[2,2,2,2,2,2,2,2,2,2,2,2],"goal":0,"value":0,"belief":""}

const Custom=preload("res://custom.gd")
var features=[0,0,0,1,1,1]
var gender=0
var wear=[0,0]
var sprite_code=""
var drawings={} # desenhos próprios já recebidos, por número
var model=""
var personality=""

const FX=preload("res://effects.gd")
var moves=preload("res://motion.gd").new() # corpos com física: habitantes e animais
const HUD=preload("res://hud.gd")
var reason: Label
var hud

func track(packet):
	if packet.me==null or data.get("me")==null or data.id!=packet.id:return
	var old=FX.inventory(data.me)
	var new=FX.inventory(packet.me)
	var diff=[]
	for item in old.merged(new):
		var delta=int(new.get(item,0))-int(old.get(item,0))
		if delta!=0:diff.append("%+d %s"%[delta,item])
	for item in packet.me.tools:
		if not data.me.tools.has(item):diff.append("+1 "+item)
	if packet.me.get("needle",false) and not data.me.get("needle",false):diff.append("+1 Agulha de osso")
	if packet.me.get("clothes",false) and not data.me.get("clothes",false):diff.append("+1 Roupa de couro")
	if packet.me.knife and not data.me.knife:diff.append("+1 Faca")
	if packet.me.axe and not data.me.axe:diff.append("+1 Machado")
	if packet.me.home!=null and data.me.home==null:diff.append("Cabana pronta")
	var old_sites=data.me.get("business",{}).get("sites",[])
	var new_sites=packet.me.get("business",{}).get("sites",[])
	if new_sites.size()>old_sites.size():
		var titles=["Casa de madeira","Bancada","Depósito","Serraria manual","Loja de madeira"]
		var stage=new_sites.size()-1
		if stage<titles.size():diff.append(titles[stage]+" pronta")
	if is_instance_valid(hud) and screen=="world":
		for message in diff:hud.toast(message)
		var trial=packet.me.get("journal",{}).get("last","")
		if trial!="" and trial!=data.me.get("journal",{}).get("last",""):hud.toast(trial)
		if not diff.is_empty():Sfx.play("item")

var ws := WebSocketPeer.new()
const Delta=preload("res://delta.gd")
# O mundo anda a cada 0,4 s: espera quase isso e insiste rápido até ver o novo passo.
const POLL_NEXT=0.32
const POLL_SOON=0.1
# Sem foco. Abaixo de 2 s, senão o servidor considera a pessoa ausente e pausa a IA dela.
const POLL_IDLE=1.0
var focused := true
var state := {}
var rev := 0
var repeats := 0
var key := ""
var demo := false
var subject := 0
var data := {}
var art := {}
var positions := {}
var seen_tiles := []
var seen_animals := []
var bursts := []
const SPECIES=["animal1","animal0","animal2","animal3","animal4","animal5","camelo","escorpiao","urso","pinguim","yeti"]
const Extremes=preload("res://extremes.gd")
const TREES=["tree0","tree1","tree2","tree3","tree4","tree5"]
var cam := Vector2(660,780)
var zoom := 2.35
var follow := true
var watched := -1
var letter := {}
var headlines := []
var activity_log := []

func camera_id():
	return watched if watched>=0 else int(data.id)

func watch_person(who):
	if who<0 or who>=data.people.size() or not data.people[who][2]:return
	if watched!=who:activity_log.clear()
	watched=who
	if activity_log.is_empty() and who<data.get("folk",[]).size():record_activity(data.tick,data.folk[who].action)
	follow=true
	cam=positions.get(who,point(int(data.people[who][0])))
	zoom=maxf(zoom,1.8)

func record_activity(tick,action):
	activity_log.push_front("%02d:%02d   %s"%[int(tick)/60%24,int(tick)%60,action])
	if activity_log.size()>5:activity_log.pop_back()

func within_earshot(packet,who):
	# Godot decodifica números JSON como float. Os índices da interface são int.
	for other in packet.get("audible",[]):
		if int(other)==who:return true
	return false

func update_valley(packet):
	var folk=packet.get("folk",[])
	var old=data.get("folk",[])
	for i in mini(old.size(),folk.size()):
		var a=folk[i]
		var b=old[i]
		if a.name!=b.name:continue
		if i==watched and a.action!=b.action:record_activity(packet.tick,a.action)
		var event=""
		if b.alive and not a.alive:event="faleceu"
		elif a.ally!=b.ally:
			if a.ally!="":event="fez um acordo com "+a.ally
			elif b.ally!="":event="encerrou o acordo com "+b.ally
		elif a.get("specialty","")!="" and a.specialty!=b.get("specialty",""):event="se especializou em "+a.specialty
		elif a.get("sales",0)>b.get("sales",0):event="vendeu tábuas"
		if event!="":
			headlines.push_front("D%d · %02d:%02d   %s %s"%[int(packet.tick)/1440+1,int(packet.tick)/60%24,int(packet.tick)%60,a.name,event])
			if headlines.size()>6:headlines.pop_back()
	if watched>=0 and (watched>=packet.people.size() or not packet.people[watched][2]):
		watched=-1
		follow=true
	if letter.is_empty():return
	var who=letter.who
	if packet.id!=letter.owner or who>=packet.people.size() or not packet.people[who][2] or packet.me==null or packet.me.hp<=0 or packet.people[who][3]!=letter.person:
		letter={}
		if is_instance_valid(hud):hud.toast("Mensagem cancelada. Destinatário indisponível.")
	elif packet.get("paused",false) or packet.get("chat_pending",false):
		return
	elif letter.get("direct",false):
		send({"op":"SelfTalk","text":letter.text})
		letter={}
	elif packet.has("queued_for") or within_earshot(packet,who) or not packet.has("audible"):
		send({"op":"Talk","who":who,"text":letter.text})
		letter={}
	elif letter.get("waiting_reply",false):
		letter.waiting_reply=false
		letter.tick=packet.tick
		send({"op":"Hail","who":who})
	elif packet.me.get("hail_who")==who:
		letter.confirmed=true
	elif (letter.get("confirmed",false) or packet.error!="" or packet.tick>letter.tick+12) and not within_earshot(packet,who):
		if is_instance_valid(entry) and entry.text=="" and chat_who==who and not direct_chat:entry.text=letter.text
		letter={}
		if is_instance_valid(hud):hud.toast("Aproximação interrompida. Mensagem não enviada.")

func draw_watch(offset,z):
	var id=watched if watched>=0 else inspect_who
	if id<0 or id>=data.people.size() or not data.people[id][2]:return
	var feet=offset+positions.get(id,point(int(data.people[id][0])))*z
	var gold=Color("ffda70")
	var ink=Color("10282b")
	var radius=clampf(11*z,12,44)+sin(elapsed*4)*2
	draw_arc(feet,radius,0,TAU,48,ink,6,true)
	draw_arc(feet,radius,0,TAU,48,gold,3,true)
	var tip=feet-Vector2(0,39*z+5)
	draw_colored_polygon(PackedVector2Array([tip,tip+Vector2(-7,-9),tip+Vector2(7,-9)]),gold)
	var label=str(data.people[id][3])
	if id<data.get("folk",[]).size():label+="  ·  "+str(data.folk[id].action)
	var font=ThemeDB.fallback_font
	var width=minf(font.get_string_size(label,0,-1,15).x+24,get_viewport_rect().size.x-18)
	var box=Rect2(tip-Vector2(width/2,38),Vector2(width,28))
	draw_rect(box,ink)
	draw_rect(box,gold,false,1)
	draw_string(font,box.position+Vector2(10,19),label,0,width-20,15,gold)

var screen := "menu"
var decision_log := true
var direct_chat := true
var chat_who := -1
var tab := ""
var ui := CanvasLayer.new()
var status: Label
var body: RichTextLabel
var entry: LineEdit
var portrait: TextureRect
var profile := 0
var look := 0
var draft := ""
var timer := 0.0
var retry := 0.0
var ready_ws := false
var waiting := false
var elapsed := 0.0
var smoke := false
var page := 0
var inspect_pos := -1
var inspect_who := -1
var inspect_lock_until := 0
var draw_offset := Vector2.ZERO
var draw_zoom := 2.35
var cam_shift := 0.0 # no celular em pé, quanto a câmera desce para o painel não cobrir o habitante
var person_hits := []
var inspect_title: Label
var inspect_body: RichTextLabel
var press_at := Vector2.ZERO
var panning := false
const GOLD="ffcf79"
const LIGHT="fff4d9"
const PALE="b2d6be"
const PROFILES=["Inventivo","Cauteloso","Coletor"]

var music = preload("res://music.gd").new()
var opening = preload("res://intro.gd").new()
var structures = preload("res://structures.gd").new()
var pointer = preload("res://cursor.gd").new()
const Touch=preload("res://touch.gd")
var touch # camada de toque, só no celular
const Land = preload("res://land.gd")
const Homes = preload("res://homes.gd")
var land = Land.new()
var biomes = preload("res://biomes.gd").new() # BIOMA
var ambient = preload("res://ambient.gd").new() # AMBIENTE
var plots = preload("res://plots.gd").new() # TRAMAS
var territory = preload("res://territory.gd").new() # mapa total
var last_patch = null # AMBIENTE: remendo do servidor que gerou o estado atual

func _ready():
	texture_filter=CanvasItem.TEXTURE_FILTER_NEAREST
	for n in ["vale","tree0","tree1","tree2","tree3","tree4","tree5","stump","fruit","berry","stone","reed","fern","flower","mushroom","bush","hut","house","bench","depot","sawmill","shop","campfire","fireplace","furnace","animal0","animal1","animal2","animal3","animal4","animal5","person0","person1","person2","person3","cave","rock","ore","pool","glowshroom","crystal","ico_fruta","ico_tora","ico_fibra","ico_pedra","ico_tabua","ico_cabo","ico_carne","ico_peixe","ico_couro","ico_lasca","ico_lenha","ico_metal","ico_minerio","ico_osso","ico_faca","ico_machado","ico_picareta","ico_lanca","ico_arco","ico_martelo","ico_agulha","ico_roupa","ico_moeda"]:
		art[n]=load("res://art/"+n+".png")
	for item in preload("res://inventions.gd").ITEMS:
		art[item.key]=load("res://art/"+item.key+".png")
	var sheet=load("res://art/works.png")
	for index in preload("res://works.gd").NAMES.size():
		var texture=AtlasTexture.new()
		texture.atlas=sheet
		var side=24 if index>=preload("res://works.gd").NAMES.size()-3 else 32
		texture.region=Rect2(index%16*32,index/16*32,side,side)
		art["work_"+preload("res://works.gd").NAMES[index].to_lower()]=texture
	biomes.load_art(art) # BIOMA
	Extremes.load_art(art)
	Homes.load_art(art)
	for k in Extremes.hills:art["morro_"+k]=Extremes.hills[k]
	Land.pack(art)
	for k in Extremes.hills:Extremes.hills[k]=art["morro_"+k]
	Extremes.disc_tex=art.get("shadow")
	land.setup(self)
	biomes.setup(self) # BIOMA
	add_child(land)
	add_child(ui)
	if Touch.on():
		touch=Touch.new()
		add_child(touch)
		touch.setup(self)
	if FileAccess.file_exists("user://local.key"):
		key=FileAccess.get_file_as_string("user://local.key").strip_edges()
	if key.length()!=64:
		key=Crypto.new().generate_random_bytes(32).hex_encode()
		var file=FileAccess.open("user://local.key",FileAccess.WRITE)
		file.store_string(key)
	smoke="--smoke" in OS.get_cmdline_user_args()
	demo=smoke
	add_child(music)
	opening.music=music
	opening.art=art
	opening.play_requested.connect(play_from_menu)
	opening.fullscreen_requested.connect(toggle_window)
	add_child(opening)
	add_child(pointer)
	if touch!=null:touch.dress_menu()
	ambient.setup(self) # AMBIENTE
	plots.setup(self) # TRAMAS
	territory.setup(self)
	var top_layer=CanvasLayer.new() # acima da interface, que é refeita a cada tela
	top_layer.layer=20
	add_child(top_layer)
	top_layer.add_child(territory)
	build()
	connect_local()

func server_url():
	if OS.has_feature("web"):
		var override=str(JavaScriptBridge.eval("window.NEXORIA_WS || ''"))
		if override.begins_with("wss://"):
			return override
		var host=str(JavaScriptBridge.eval("window.location.host"))
		var https=str(JavaScriptBridge.eval("window.location.protocol"))=="https:"
		return ("wss://" if https else "ws://")+host
	if OS.has_environment("NEXORIA_WS"):
		return OS.get_environment("NEXORIA_WS")
	if Touch.on():return Touch.server()
	return "ws://127.0.0.1:17343" if OS.has_environment("NEXORIA_TEST") else "ws://127.0.0.1:17342"

func connect_local():
	ws=WebSocketPeer.new()
	ws.inbound_buffer_size=16777216
	var url=server_url()
	if url!="":ws.connect_to_url(url)
	ready_ws=false
	state={}
	rev=0
	retry=2.0

func send(msg:Dictionary):
	if ready_ws:
		ws.send_text(JSON.stringify(msg))
		waiting=true
		timer=0

func receive(raw):
	if not raw is Dictionary:return null
	last_patch=raw.get("delta") # AMBIENTE
	if raw.has("delta"):
		if int(raw.base)!=rev:
			rev=0
			return null
		state=Delta.apply(state,raw.delta)
		if raw.delta.has("tiles"):land.changed(raw.delta.tiles)
	else:
		state=raw
		land.mark_all()
	rev=int(raw.get("rev",0))
	return state.duplicate()

func pace(packet):
	repeats=repeats+1 if packet.tick==data.get("tick") else 0
	if not focused:return POLL_IDLE
	return POLL_SOON if repeats in range(1,6) else POLL_NEXT

func _notification(what):
	if what in [NOTIFICATION_APPLICATION_FOCUS_OUT,NOTIFICATION_APPLICATION_PAUSED]:focused=false
	elif what in [NOTIFICATION_APPLICATION_FOCUS_IN,NOTIFICATION_APPLICATION_RESUMED]:
		focused=true
		if not waiting:timer=0

func _process(dt):
	if screen=="world" and data.get("me")!=null:
		music.select_track(music.world_track(int(data.tick),underground(int(data.me.pos)),data.me,bool(data.get("weather",[false])[0])))
	elapsed+=dt
	timer-=dt
	retry-=dt
	ws.poll()
	if ws.get_ready_state()==WebSocketPeer.STATE_OPEN:
		if not ready_ws:
			ready_ws=true
			send({"op":"Hello","key":key,"demo":demo,"room":"LOCAL"})
		while ws.get_available_packet_count()>0:
			var packet=receive(JSON.parse_string(ws.get_packet().get_string_from_utf8()))
			waiting=false
			if packet is Dictionary and packet.demo==demo:
				if demo:
					packet.me=packet.subjects[subject]
					packet.id=subject
				var changed=data.is_empty() or (data.me==null)!=(packet.me==null) or (packet.me!=null and data.me!=null and (data.me.hp>0)!=(packet.me.hp>0))
				timer=pace(packet)
				track(packet)
				watch_world(packet)
				update_valley(packet)
				ambient.state_changed(data,last_patch,packet) # AMBIENTE
				data=packet
				plots.receive(packet) # TRAMAS
				Custom.sync(self,packet)
				if packet.error!="":
					status.text=packet.error
					if screen=="world" and is_instance_valid(hud):hud.toast(packet.error)
				elif screen=="create" and data.me!=null and data.me.hp>0 or demo and screen=="menu":
					open_world()
				elif changed:
					build()
				refresh()
		if waiting and timer < -8:
			connect_local()
		elif timer<=0 and not waiting:
			send({"op":"Poll","have":rev} if rev>0 else {"op":"Poll"})
	else:
		ready_ws=false
		status.text="Reconectando ao servidor…"
		if retry<=0: connect_local()
	if not data.is_empty():
		moves.step(self,dt) # MOVIMENTO: anda, molas e poeira; atualiza positions
		if screen=="world" and follow and data.id!=null:
			# Quem entra já morto não tem corpo no vale: vale a célula onde caiu.
			cam=positions.get(camera_id(),point(int(data.people[camera_id()][0]))).lerp(cam-Vector2(0,cam_shift/zoom),exp(-dt*7))+Vector2(0,cam_shift/zoom)
		if smoke and elapsed>4 and screen=="world" and (data.me.action=="Testando amarras" or elapsed>17):
			smoke=false
			capture()
	biomes.tick(dt) # BIOMA
	if screen=="world":ambient.tick(dt,Rect2(world_from_screen(Vector2.ZERO),get_viewport_rect().size/zoom)) # AMBIENTE
	queue_redraw()

func capture():
	await RenderingServer.frame_post_draw
	var err=get_viewport().get_texture().get_image().save_png(ProjectSettings.globalize_path("res://../../docs/jogo.png"))
	print("Captura ",err)
	get_tree().quit(err)

func watch_world(packet):
	if packet.get("tiles",[]).size()!=368640:return
	if seen_tiles.size()==368640 and not is_same(seen_tiles,packet.tiles):
		var extent=get_viewport_rect().size/(2*zoom)+Vector2(96,96)
		var left=clampi(floori((cam.x-extent.x)/24),-256,319)
		var top=clampi(floori((cam.y-extent.y)/24),0,639)
		var cols=clampi(ceili((cam.x+extent.x)/24),left,320)-left
		var rows=clampi(ceili((cam.y+extent.y)/24),top,640)-top
		for slot in range(cols*rows):
			var i=tile_id(left+slot%cols,top+slot/cols)
			if int(seen_tiles[i])==3 and int(packet.tiles[i])==0:
				bursts.append({"kind":"fell","pos":point(i),"t":elapsed,"art":tree_name(i,seen_tiles)})
			elif int(seen_tiles[i]) in [14,15,16,17,18,19] and int(packet.tiles[i])==15 and int(seen_tiles[i]) in [17,19]:
				bursts.append({"kind":"mine","pos":point(i),"t":elapsed})
			elif int(seen_tiles[i])==6 and int(packet.tiles[i])==9:
				bursts.append({"kind":"house","pos":point(i),"t":elapsed})
			elif int(seen_tiles[i])==0 and int(packet.tiles[i]) in [10,11,12,13]:
				bursts.append({"kind":"house","pos":point(i),"t":elapsed})
	if seen_animals.size()==packet.get("animals",[]).size():
		for i in packet.animals.size():
			if int(seen_animals[i])<368640 and int(packet.animals[i])==368640:
				bursts.append({"kind":"hunt","pos":point(seen_animals[i]),"t":elapsed,"art":animal_name(i,packet)})
	seen_tiles=packet.tiles
	seen_animals=packet.get("animals",[]).duplicate()
	bursts=bursts.filter(func(b):return elapsed-b.t<1.4)

func tree_name(i,tiles=null):
	if Extremes.far(tile_x(i)):return "pinho_neve" if tile_x(i)<0 else "cacto"
	var map=tiles if tiles!=null else data.tiles
	var x=tile_x(i)
	var y=int(i)%STRIP_SIZE/64
	for d in [Vector2i.UP,Vector2i.DOWN,Vector2i.LEFT,Vector2i.RIGHT]:
		if x+d.x>=-256 and x+d.x<=319 and y+d.y>=0 and y+d.y<640 and int(map[tile_id(x+d.x,y+d.y)])==1:
			return "tree4"
	return biomes.tree(i,x,y) # BIOMA: espécie pelo lugar

func plant_name(i,k):
	if k==2:return "berry" if (i*13)%3==0 else "fruit"
	if k==5 or k==7:return "fern" if (i*7)%2==0 else "reed"
	if k==8:return "fruit"
	return "fruit"

func animal_name(i,packet=null):
	var src=packet if packet!=null else data
	var kinds=src.get("animal_kinds",[])
	var kind=int(kinds[i]) if i<kinds.size() else (0 if i==0 else 1+(i%5))
	return SPECIES[clampi(kind,0,SPECIES.size()-1)]

const STRIP_SIZE = 64*640
# Até onde a câmera livre vai: as nove faixas inteiras, da neve ao deserto.
const CAM_MIN := Vector2(-6144,0)
const CAM_MAX := Vector2(7680,15360)
# Faixas do mapa na ordem em que nasceram: 5 e 7 são neve (oeste), 6 e 8 deserto (leste).
const COLUMN=[4,5,6,2,3,1,7,0,8]
const AT_COLUMN=[7,5,3,4,0,1,2,6,8]

func tile_x(i):
	return (COLUMN[int(i)/STRIP_SIZE]-4)*64+int(i)%64

func tile_id(x,y):
	return AT_COLUMN[(int(x)+256)/64]*STRIP_SIZE+int(y)*64+posmod(int(x),64)

func point(i):
	return Vector2(tile_x(i)*24+12,int(i)%STRIP_SIZE/64*24+12)

func sprite(n,p,s=1.0):
	var tex=art[n]
	var sz=tex.get_size()*s
	var w=sz.x*0.38
	draw_set_transform(((get_viewport_rect().size/2)-cam*zoom).round()+p*zoom,0,Vector2(zoom,zoom*0.35))
	draw_circle(Vector2.ZERO,w,Color(0.035,0.157,0.129,0.396*Prefs.shadow_alpha()))
	draw_set_transform(((get_viewport_rect().size/2)-cam*zoom).round(),0,Vector2(zoom,zoom))
	draw_texture_rect(tex,Rect2((p-Vector2(sz.x/2,sz.y)).round(),sz),false)

func _draw():
	# O mapa dos domínios cobre a tela inteira: o vale por baixo não precisa ser desenhado.
	var covered:bool=screen=="world" and territory.visible
	land.visible=screen!="menu" and not covered
	if screen=="menu" or covered: return
	var z=zoom
	var center=(get_viewport_rect().size/2)
	var offset=(center-cam*z).round()
	draw_offset=offset
	draw_zoom=z
	draw_set_transform(offset,0,Vector2(z,z))
	if data.is_empty() or data.get("tiles",[]).size()!=368640:
		land.clear()
		land.sync(offset,z,Rect2())
		return
	if inside_view():
		land.visible=false
		draw_interior(offset,z)
		draw_watch(offset,z)
		return
	var near=Rect2(-offset/z,get_viewport_rect().size/z).grow(90)
	land.sync(offset,z,near)
	land.draw_moving(elapsed)
	ambient.draw_ground(self) # AMBIENTE: depois do chão, antes das figuras
	structures.gather(self,near)
	structures.draw_floor(self)
	biomes.draw_low(self) # BIOMA: bichos do chão e da água, antes das figuras
	plots.draw_ground(self) # TRAMAS: onde alguém caiu
	draw_mineral_name()
	# MOVIMENTO: sombras e poeira no chão; os corpos entram em movers na ordem de profundidade.
	moves.ground(self,false)
	var movers=[]
	for i in data.animals.size():
		if data.animals[i]==368640:continue
		var p=positions.get(data.people.size()+i,point(data.animals[i]))
		if not near.has_point(p):continue
		movers.append([p.y,p,"fauna",1.0,i])
	for i in data.people.size():
		if not data.people[i][2] or underground(int(data.people[i][0])):continue
		var p=positions.get(i,point(data.people[i][0]))
		if not near.has_point(p):continue
		movers.append([p.y,p,"gente",1.0,i,true])
	movers.append_array(structures.movers())
	for c in data.get("creations",[]):
		if c.design.has("pieces"):continue
		var base=point(int(c.pos))+Vector2(0,4)
		if near.has_point(base):movers.append([base.y,base,creation_art(c),1.0])
	for mark in data.get("civilization",{}).get("landmarks",[]):
		var key=preload("res://inventions.gd").key(mark.name)
		if key=="" or art.get(key)==null:continue
		var base=point(int(mark.pos))+Vector2(0,6)
		if near.has_point(base):movers.append([base.y,base,key,1.0])
	movers.append_array(Extremes.wildlife(near,elapsed,moves.calm,func(col,row):return int(data.tiles[tile_id(col,row)])))
	movers.sort_custom(func(a,b):return a[0]<b[0])
	# Quem está logo atrás de uma árvore ou casa: a linha dela fica transparente ali.
	var behind={}
	for i in data.people.size():
		if not positions.has(i) or not near.has_point(positions[i]):continue
		var at=positions[i]
		for row in range(floori(at.y/24),floori((at.y+67)/24)+1):
			behind.get_or_add(row,[]).append(at)
	var start_row=clampi(floori(near.position.y/24),0,640)
	var end_row=clampi(ceili(near.end.y/24),0,640)
	var next=0
	var band:=-99999
	var strip:=[]
	var site=Homes.site_foot(self)
	var folk=Homes.folk(self)
	for row in range(start_row,end_row):
		while next<movers.size() and movers[next][0]<row*24+12:
			draw_mover(movers[next],behind)
			next+=1
		if floori(site.y/24)==row:Homes.draw_site(self)
		var hidden=behind.get(row,[])
		var covered_row:bool=not hidden.is_empty()
		# Os pedaços de uma faixa são os mesmos por 16 linhas: procura uma vez só.
		if row/Land.SIZE!=band:
			band=row/Land.SIZE
			strip.clear()
			for x in range(land.area.position.x,land.area.end.x):
				var part=land.chunks.get(Vector2i(x,band))
				if part!=null and not part.objects.is_empty():strip.append(part.objects)
		var line:int=row%Land.SIZE
		for objects in strip:
			for o in objects[line]:
				if o[0]==site or structures.hides(o[0]):continue
				if o[6]:
					draw_texture_rect(o[1],o[2],false,Color(1,1,1,0.55) if Homes.covers(o[2],o[0],folk) else Color.WHITE)
					continue
				if covered_row and o[3]:
					if o[4].begins_with("tree") and chopping_tree(o[0]):
						draw_chopped(o)
						continue
					if covers(o[0],hidden):
						draw_texture_rect(o[1],o[2],false,Color(1,1,1,0.20))
						continue
				draw_texture_rect(o[1],o[2],false)
	while next<movers.size():
		draw_mover(movers[next],behind)
		next+=1
	structures.draw_roof(self)
	Homes.draw_smoke(self,near)
	draw_works()
	if worker()==null or not underground(int(worker().pos)):draw_labor()
	draw_action()
	draw_bursts()
	biomes.draw_high(self) # BIOMA: bichos no ar
	ambient.draw_over(self) # AMBIENTE
	Extremes.snowfall(self,Rect2(-offset/z,get_viewport_rect().size/z),elapsed,moves.calm)
	plots.draw_over(self) # TRAMAS
	draw_set_transform(Vector2.ZERO)
	draw_names(offset,z)
	if data.get("weather",[false])[0]:
		for i in int(158*Prefs.density()):
			var drop=Vector2(fposmod(i*237-elapsed*95,get_viewport_rect().size.x),fposmod(i*137+elapsed*435,get_viewport_rect().size.y))
			var depth=0.55+0.22*(i%3)
			draw_line(drop,drop+Vector2(-3,12)*depth,Color(0.71,0.9,0.97,0.46*depth),1)
			if i<38:
				var ripple=fposmod(elapsed*2.1+i*0.37,1)
				var hit=Vector2((i*367)%int(get_viewport_rect().size.x),(i*191)%int(get_viewport_rect().size.y))
				for side in [-1,1]:
					var q=hit+Vector2(side*ripple*5,-sin(ripple*PI)*3)
					draw_line(q,q+Vector2(side,1),Color(0.75,0.92,1,0.52*(1-ripple)),1)
	var night=clampf(-sin((data.tick/1440.0+0.08)*TAU)*0.46,0,0.46)
	draw_rect(get_viewport_rect(),Color(0.035,0.07,0.26,night))
	Homes.draw_lights(self,offset,z,near)
	ambient.draw_glow(self) # AMBIENTE: luz própria, por cima da noite
	biomes.draw_label(self) # BIOMA: nome do bicho ou da flor sob o mouse
	draw_watch(offset,z)

func covers(foot,people):
	for at in people:
		if abs(foot.x-at.x)<22 and foot.y>=at.y and foot.y-at.y<67:return true
	return false

func draw_mover(o,behind):
	if o.size()==3:
		structures.draw_wall(self,o)
	elif o.size()==7: # bicho das áreas do extremo, virado para onde anda
		var pic:Texture2D=art[o[2]]
		var dims:Vector2=pic.get_size()*o[3]
		draw_circle(o[1]+Vector2(0,-1),dims.x*0.28,Color(0.03,0.1,0.15,0.18))
		draw_texture_rect(pic,Rect2((o[1]-Vector2(dims.x/2,dims.y)).round(),Vector2(-dims.x if o[4] else dims.x,dims.y)),false)
	elif o.size()==6:
		if data.get('id')!=o[4] or not FX.busy(worker()):moves.person(self,o[4])
	elif o.size()==5:moves.animal(self,o[4])
	elif o[2].begins_with("work_") and covers(o[1],behind.get(floori(o[1].y/24),[])):
		var tex=art[o[2]]
		var sz=tex.get_size()*o[3]
		draw_texture_rect(tex,Rect2(o[1]-Vector2(sz.x/2,sz.y),sz),false,Color(1,1,1,0.20))
	else:sprite(o[2],o[1],o[3])

func draw_chopped(o):
	var sz=o[2].size
	var age=maxf(0,FX.cycle(elapsed)-0.56)
	var shake=sin(age*36)*4*exp(-age*9)
	draw_texture_rect(o[1],Rect2(o[0]+Vector2(shake-sz.x/2,-sz.y),sz),false,Color(1,1,1,0.78))
	if age>0:
		for j in 5:
			var u=age/0.44
			var leaf=o[0]+Vector2(sin(j*7+u*4)*14,-40+j*3+u*u*25)
			draw_line(leaf,leaf+Vector2.from_angle(j+u*6)*4,Color(0.69,0.85,0.24,1-u),2)

func style(bg,border):
	var s=StyleBoxFlat.new()
	s.bg_color=Color(bg)
	s.border_color=Color(border)
	s.set_border_width_all(1)
	s.set_corner_radius_all(10)
	return s

func panel(x,y,w,h):
	var p=Panel.new()
	p.position=Vector2(x,y)
	p.size=Vector2(w,h)
	p.add_theme_stylebox_override("panel",style("102622f5","71957b"))
	ui.add_child(p)

func label(s,x,y,sz=17,color=LIGHT):
	var l=Label.new()
	l.text=s
	l.position=Vector2(x,y)
	l.add_theme_font_size_override("font_size",sz)
	l.add_theme_color_override("font_color",Color(color))
	ui.add_child(l)
	return l

func button(s,x,y,w,fn,accent=false):
	var b=Button.new()
	b.text=s
	b.position=Vector2(x,y)
	b.size=Vector2(w,43)
	b.add_theme_stylebox_override("normal",style("ffcb76" if accent else "24483f","ebbd77" if accent else "477565"))
	b.add_theme_stylebox_override("hover",style("ffe2a1" if accent else "356052","ffde8b"))
	for k in ["font_color","font_hover_color"]:
		b.add_theme_color_override(k,Color("182c26" if accent else LIGHT))
	b.pressed.connect(fn)
	ui.add_child(b)

func field(x,y,w,hint):
	var e=LineEdit.new()
	e.position=Vector2(x,y)
	e.size=Vector2(w,44)
	e.placeholder_text=hint
	e.max_length=220
	ui.add_child(e)
	return e

func back():
	watched=-1
	chat_who=-1
	letter={}
	headlines.clear()
	plots.reset() # TRAMAS
	inspect_pos=-1
	inspect_who=-1
	screen="menu"
	demo=false
	data={}
	positions.clear()
	cam=Vector2(660,780)
	zoom=2.35*Touch.closer(self)
	connect_local()
	build()

func open_world():
	page=0
	screen="world"
	follow=true
	tab=HUD.last_panel()
	if data.me!=null:cam=point(data.me.pos)
	build()

func partner_name():
	if chat_who>=0 and chat_who<data.get("people",[]).size():
		return str(data.people[chat_who][3])
	var me=data.get("me",{})
	var hail=str(me.get("hail",""))
	if hail!="":return hail
	if me.get("hail_who")!=null:
		var going=int(me.hail_who)
		if going>=0 and going<data.get("people",[]).size():
			return str(data.people[going][3])
	return ""

func show_tab(n):
	var talk_to=inspect_who
	tab="" if tab==n else n
	page=0
	inspect_pos=-1
	inspect_who=-1
	if tab=="Conversa" and talk_to>=0 and data.get("id")!=null and talk_to!=int(data.id) and not demo:
		hail(talk_to)
		return
	if tab=="Conversa" and chat_who>=0:
		direct_chat=false
	var cfg=ConfigFile.new()
	cfg.set_value("hud","panel",tab)
	cfg.save(HUD.SETTINGS)
	hud.open_panel()
	refresh()

func play_from_menu():
	if data.is_empty():return
	if data.get("me")!=null:
		open_world()
	else:
		screen="create"
		build()

func build():
	for c in ui.get_children():c.queue_free()
	status=label("",32,684,15,GOLD)
	opening.set_active(screen=="menu" and not smoke)
	if screen=="menu":
		opening.update_play_button(data)
		return
	elif screen=="create":
		Custom.create(self)
	else:
		status.hide()
		hud=HUD.new()
		ui.add_child(hud)
		hud.setup(self)
		refresh()

func observe(direction):
	watched=-1
	subject=posmod(subject+direction,12)
	data.me=data.subjects[subject]
	data.id=subject
	page=0
	follow=true
	build()

func flip(n):
	var entries=data.me.life.get("decisions",[]) if decision_log else data.me.log
	page=clampi(page+n,0,maxi(0,(entries.size()-1)/12))
	refresh()

func cycle(n):
	look=posmod(look+n,4)
	portrait.texture=Custom.preview(self,look,Custom.looks(self),sprite_code)

func talk(s):
	var text=str(s).strip_edges()
	if text.is_empty():return
	if not ready_ws or data.get("paused",false):
		hud.toast("Conexão indisponível. Seu texto foi mantido.")
		return
	if not letter.is_empty():
		hud.toast("Aguarde a entrega da mensagem anterior.")
		return
	if data.get("queued_for")!=null and not direct_chat:
		hud.toast("Ainda estamos a caminho. Seu texto foi mantido.")
		return
	var who=int(data.id) if direct_chat else chat_who
	if who<0 or who>=data.people.size() or not data.people[who][2]:
		hud.toast("Selecione um habitante vivo para conversar.")
		return
	var busy=bool(data.get("chat_pending",false))
	var far=not direct_chat and data.has("audible") and not within_earshot(data,who)
	if busy or (far and not data.has("queued_for")):
		letter={"who":who,"text":text,"person":data.people[who][3],"owner":data.id,"tick":data.tick,"direct":direct_chat,"waiting_reply":busy}
		if busy:
			hud.toast("Mensagem na fila. Aguardando a resposta anterior.")
		else:
			send({"op":"Hail","who":who})
			hud.toast("Indo até "+partner_name()+" para entregar a mensagem.")
	elif direct_chat:
		send({"op":"SelfTalk","text":text})
	else:
		send({"op":"Talk","text":text,"who":who})
		if far:hud.toast("Indo até "+partner_name()+" para entregar a mensagem.")
	if is_instance_valid(entry):
		entry.clear()
		entry.grab_focus()

func refresh():
	if ready_ws and (status.text.begins_with("Reconectando") or (status.text.begins_with("Simulação pausada") and not data.get("paused",false))):status.text=""
	if screen!="world" or data.get("me")==null:return
	var a=data.me
	var plan=hud.refresh_card()
	var text=""
	match tab:
		"Conversa":
			var partner=partner_name()
			var messages=(a.life.get("player_chat",[]) if direct_chat else a.chat).duplicate()
			if not direct_chat and chat_who>=0 and a.has("chat_peers"):
				var peers=a.get("chat_peers",[])
				var thread=[]
				for k in mini(messages.size(),peers.size()):
					if peers[k]!=null and peers[k]==chat_who:thread.append(messages[k])
				messages=thread
			if data.get("chat_pending",false) and not messages.is_empty():
				messages[0]=messages[0].get_slice("\n",0)+"\nAguardando resposta de "+a.model+"…"
			if demo:
				text="A demo é apenas para observação."
			elif messages.is_empty():
				if direct_chat:
					text="Pergunte como "+str(a.name)+" está ou dê uma dica."
				elif partner!="":
					text="Fale com "+partner+"."
					if str(a.get("action","")).begins_with("Indo até") or a.get("hail_who")!=null:
						text="Indo até "+partner+". Chegue perto e fale."
				else:
					text="Clique em um habitante para conversar."
			else:
				text="\n\n".join(messages)
			if not letter.is_empty() and letter.get("direct",false)==direct_chat and (direct_chat or letter.who==chat_who):
				var label="Na fila" if letter.get("waiting_reply",false) else "Aguardando o encontro"
				text=label+" · "+str(letter.text)+"\n\n"+text
			elif not direct_chat and data.get("queued_for")==chat_who:
				text="A caminho de "+partner+". A mensagem será entregue no encontro.\n\n"+text
		"Memórias":text=Life.memories(a)
		"Diário":
			var entries=a.life.get("decisions",[]) if decision_log else a.log
			text="\n\n".join(entries.slice(page*12,page*12+12))
			if decision_log:
				var mode="Manual · "+str(a.manual) if a.manual!="" else "Automático"
				var active=int(a.life.get("ai_until",0))>int(data.tick) and a.focus==a.life.get("ai_goal","") and a.until==a.life.get("ai_until",0) and a.manual==""
				var goal="\nPlano · "+str(a.focus) if active else ""
				if text.is_empty():text="Ainda não há decisões registradas."
				text=mode+"\nAgora · "+str(a.action)+goal+"\n\n"+text
		"Pessoa":
			text="Nome   ·   "+a.name+"\nSexo   ·   "+("Mulher" if int(a.get("sex",0))==1 else "Homem")+"\nIdade   ·   %d anos\nPerfil   ·   "%a.life.age+PROFILES[int(a.profile)]+"\n\nFazendo · "+plan.doing+"\nObjetivo · "+plan.goal+"\nPor quê · "+plan.why
			if plan.progress!="":text+="\nEstoque · "+plan.progress
			if a.get("parents",[]).size()>=2:text+="\nFamília   ·   filho de "+a.parents[0]+" e "+a.parents[1]
			if a.get("due",null)!=null:text+="\nFamília   ·   esperando um bebê com "+str(a.get("other_parent",""))
			if a.get("tastes",[]).size():text+="\nGostos   ·   "+", ".join(a.tastes)
			text+="\n\n"+Life.describe(a)+"\n"
			for i in 6:text+="\n"+Custom.FIELDS[i]+"   ·   "+Custom.LEVELS[i][int(a.traits[i])]
			text+="\n\n"+data.get("world_ai","IA local")
			if a.model!="":text+="\n"+data.get("ai_status","")
			if a.model!="":text+="\nModelo escolhido · "+a.model
			if a.get("prompt","")!="":text+="\n\nPersonalidade\n"+a.prompt
			if a.get("parents",[]).size()>=2:
				text+="\n\nHistória"
				for line in a.log:
					if "Nasci" in line or "Cresci" in line or "Adulto" in line or "Gostei" in line:text+="\n"+line
		"Ciência":
			var plans=preload("res://panels/projects.gd").summary(a)
			text=(("Projetos\n"+plans+"\n\n") if plans!="" else "")+civilization_text(data.get("civilization",{}))+"Amarração de galhos\n\nTentativas   ·   %d\n\n"%a.tries+("Técnica aprendida por experimentação com madeira e fibra." if a.skill else "Ainda não descobriu como fixar os galhos.")
			text+="\n\nFaca de pedra\n"+("Aprendida por lascamento. Fibras em 3 ciclos." if a.knife else "Ainda sem técnica de corte.")
			text+="\n\nMachado\n"+("Aprendido por encaixe. Madeira em 4 ciclos." if a.axe else "Ainda sem técnica de encaixe.")
			for tool in a.tools:text+="\n\n"+tool+" · fabricação aprendida"
			text+=Life.knowledge(a)
		"Relações":
			text=(("Notícias do vale\n"+"\n".join(headlines)+"\n\n") if not headlines.is_empty() else "")+relations_text(a)
	if tab!="":hud.sidebar.update_page(text,a)
	if inspect_pos>=0 or inspect_who>=0:fill_inspect()

func civilization_text(c):
	if c.is_empty():return ""
	var lines=["VALE  ·  Era "+str(c.era),"%d moradores com abrigo  ·  %d famílias"%[c.members,c.families],str(c.status)]
	if c.get("next")!=null:
		lines.append("Próxima era · "+str(c.next))
		if not c.remaining.is_empty():lines.append("Falta concluir · "+", ".join(c.remaining))
	lines.append("\nProdução coletiva")
	lines.append("%d safras de trigo  ·  %d colheitas de frutas\n%d animais no curral  ·  %d técnicas"%[c.crops,c.harvests,c.herd,c.knowledge])
	lines.append("%d refeições distribuídas  ·  %d vendas\nTesouro · %d moedas"%[c.deliveries,c.trades,c.tax])
	if c.get("colony")!=null:
		var moon=c.colony
		lines.append("\nBase lunar · %d dias de autonomia\nÁgua %d  ·  Ar %d  ·  Comida %d  ·  Energia %d"%[moon.days,moon.water,moon.air,moon.food,moon.power])
	var items=[]
	for key in c.stock:
		if c.stock[key]>0:items.append("%s ×%d"%[key,c.stock[key]])
	if not items.is_empty():lines.append("\nEstoque e instalações\n"+"  ·  ".join(items))
	if not c.roles.is_empty():lines.append("\nOfícios\n"+"\n".join(c.roles))
	if not c.history.is_empty():
		var events=c.history.duplicate()
		events.reverse()
		lines.append("\nMarcos do vale\n"+"\n".join(events))
	return "\n".join(lines)+"\n\nConhecimento pessoal\n\n"

func cell_name(p):
	return ["","l","ll","oo","o","n","s","nn","ss"][int(p)/40960]+"%s%d"%[char(97+(int(p)%64)/8),int(p)%40960/512+1]

func relations_text(a):
	var lines=["Busque por nome, ação, ofício ou setor. Selecione para acompanhar. Use Voltar para retornar ao seu personagem.","","Vínculos no vale",""]
	if a.ties.size():
		lines.append("Encontros e confiança")
		if a.life.partners.size():lines.append("Parcerias · "+", ".join(a.life.partners))
		for n in a.ties:lines.append(n+"    ·    "+str(int(a.ties[n])))
		lines.append("")
	else:
		lines.append("Ainda não encontrou outra pessoa de perto.")
		lines.append("")
	lines.append("Habitantes e setores")
	lines.append(data.get("world_ai","IA local"))
	var folk=data.get("folk",[])
	if folk.is_empty():
		lines.append("Ninguém mais no vale agora.")
	for person in folk:
		if not person.get("alive",true):continue
		var mine=person.name==a.name
		var extra=""
		if mine:extra="  ·  você"
		elif person.get("player",false):extra="  ·  jogador"
		else:
			extra="  ·  IA"
			if str(person.get("lead",""))==a.name:extra+="  ·  seguindo você"
		if not person.get("adult",true):extra+="  ·  %d anos"%int(person.get("age",0))
		if person.get("expecting",false):extra+="  ·  esperando bebê"
		lines.append("%s  ·  setor %s%s"%[person.name,person.get("cell","?"),extra])
		if plots.tags(person)!="":lines.append("   "+plots.tags(person))
		if not person.get("player",false):
			lines.append("   "+str(person.get("action","")))
			if person.get("ambition","")!="":lines.append("   Objetivo · "+person.ambition)
			if person.get("ally","")!="":lines.append("   Combinado · "+person.ally)
			elif person.get("partners",[]) is Array and person.get("partners",[]).size()>0:lines.append("   Parcerias · "+", ".join(person.partners))
			if person.get("dialogue","")!="":lines.append("   "+person.dialogue)
	lines.append("")
	lines.append("Clique no mapa para andar. Clique numa pessoa para ver o que faz, o objetivo, os planos, o combinado e as parcerias. Use Conversar para chamá-la.")
	return "\n".join(lines)

const MINERALS=["Argila","Areia","Calcário","Carvão","Ferro","Bauxita","Cobre","Sal","Enxofre","Petróleo","Quartzo","Estanho","Zinco","Prata","Ouro","Diamante","Níquel","Magnetita","Malaquita","Calcantita","Scheelita","Galena","Cobalto","Mica","Fosfato","Cinábrio","Grafite","Guano","Conchas","Uva","Colmeia","Seringueira","Algodão","Cânhamo","Bambu","Cedro","Carvalho","Balsa","Trigo","Painço","Cana","Beterraba","Soja","Casulo","Girassol","Gás natural","Manganês","Sal-gema","Feldspato","Nascente mineral"]
const VEINS=["d97951","efcb89","e2d9ac","30303e","bc6044","e77535","4ac294","fff4ec","ffdf35","255228","edd5ff","88b2bf","829ab2","d2edff","ffbd24","6affff","adc193","293548","26bc79","339dde","ffbc73","81829d","4186b8","ceb6df","e9dfab","db3b2e","3e4253","947354","fff3e3","9745bb","ffb232","eee9cf","fffdef","8abe4d","bccc57","4a8952","719344","c0da79","f4c963","e5a449","a0d255","ce4566","a4c34e","fff8df","ffce32","7bddf4","626078","edb2af","efbeae","78e2da"]

func draw_deposit(id,p,canvas=null):
	var to=canvas if canvas!=null else self
	var tint=Color(VEINS[id])
	var figure=["stone",0.86]
	if id==49:figure=["pool",0.92]
	elif id in [31,35,36,37]:figure=[TREES[id%6],0.8]
	elif id>=29 and id<=44:figure=["reed" if id in [33,34,38,39,40] else "bush",0.9]
	if canvas!=null:land.stamp(canvas,figure[0],p+Vector2(0,8),figure[1])
	else:sprite(figure[0],p+Vector2(0,8),figure[1])
	for j in 3:
		var q=p+Vector2(j*5-6,-(j%2)*4)
		to.draw_rect(Rect2(q,Vector2(5,5)),tint.darkened(0.38))
		to.draw_rect(Rect2(q,Vector2(4,3)),tint)
		to.draw_rect(Rect2(q,Vector2(2,1)),tint.lightened(0.55))
	if canvas==null:
		if id==49:draw_spring(p)
		mineral_label(id,p)

func draw_spring(p):
	for j in 3:
		draw_circle(p+Vector2(j*4-5,-fposmod(elapsed*8+j*5,16)),1.8,Color("dcffff98"))

func mineral_label(id,p):
	if world_from_screen(get_local_mouse_position()).distance_to(p)<13:
		draw_string(ThemeDB.fallback_font,p+Vector2(-12,-16),MINERALS[id],0,-1,11,LIGHT)

func draw_mineral_name():
	var at=(world_from_screen(get_local_mouse_position())/24).floor()
	if at.x< -256 or at.x>319 or at.y<0 or at.y>639:return
	var i=tile_id(at.x,at.y)
	var k=int(data.tiles[i])
	if k>=30 and k<80:mineral_label(k-30,point(i))

func underground(i):
	if i<0 or i>=368640:return false
	var tile=int(data.tiles[i])
	return (tile>=14 and tile<=19) or tile>=80

func inside_view():
	return screen=="world" and follow and data.get("me")!=null and data.get("id")!=null and data.me.hp>0 and underground(int(data.people[camera_id()][0]))

var cave_shade:GradientTexture2D

func draw_interior(offset,z):
	draw_set_transform(Vector2.ZERO)
	draw_rect(get_viewport_rect(),Color("060911"))
	draw_set_transform(offset,0,Vector2(z,z))
	var here=int(data.people[camera_id()][0])
	var center=positions.get(camera_id(),point(here))
	var things=[]
	for row in range(maxi(0,here/64-9),mini(640,here/64+10)):
		for col in range(maxi(0,here%64-9),mini(64,here%64+10)):
			var i=row*64+col
			if not underground(i):continue
			var p=point(i)
			var k=int(data.tiles[i])
			var seed_id=(i*37+row*11)%17
			var rect=Rect2(p-Vector2(12,12),Vector2(24,24))
			if k==14:
				draw_rect(rect,Color("121a29"))
				if i+64<368640 and int(data.tiles[i+64]) in [15,16,17,18,19]:
					for j in 4:
						var foot=p+Vector2(j*6-12,12)
						var height=12+(seed_id+j*7)%9
						draw_rect(Rect2(foot-Vector2(0,height),Vector2(6,height)),Color("34445b").darkened(0.08*((seed_id+j)%4)))
						draw_rect(Rect2(foot-Vector2(0,height),Vector2(6,2)),Color("58718a"))
						draw_line(foot-Vector2(0,height),foot,Color("202940"),1)
					if seed_id%3==0:things.append([p.y,p+Vector2(0,11),"crystal",0.72])
				continue
			draw_rect(rect,Color("414052").darkened(seed_id*0.005))
			for j in 3:
				var q=p+Vector2((seed_id*5+j*9)%21-10,(seed_id+j*7)%19-9)
				draw_rect(Rect2(q,Vector2(2+j,1)),Color("635e6a") if j==1 else Color("302f40"))
			for delta in [-1,1,-64,64]:
				if not underground(i+delta) or int(data.tiles[i+delta])==14:
					var edge=Vector2(sign(delta),0) if abs(delta)==1 else Vector2(0,sign(delta))
					draw_line(p+edge*10-edge.orthogonal()*12,p+edge*10+edge.orthogonal()*12,Color("141b2b99"),4)
			if k==16:
				draw_rect(rect,Color("f8cc7533"))
				if i==972 or i>=4096:draw_string(ThemeDB.fallback_font,p+Vector2(0,11),"Saída",0,-1,10,GOLD)
			elif k>=80:draw_deposit(k-80,p)
			elif k in [17,18,19]:
				var tint=Color("ffc774") if k==17 else Color("46d7ec") if k==18 else Color("69ffbc")
				for j in 4:draw_circle(p+Vector2(0,-6),9+j*5,Color(tint,0.045+0.012*sin(elapsed*3+i)))
				things.append([p.y,p+Vector2(0,9),{17:"ore",18:"pool",19:"glowshroom"}[k],0.88])
				if k==19:
					for j in 4:
						var u=fposmod(elapsed*0.37+j*0.25,1)
						draw_circle(p+Vector2(sin(i+j+u*4)*9,-u*26),1,Color(tint,sin(u*PI)))
	plots.draw_ground(self,true) # TRAMAS
	moves.ground(self,true)
	for i in data.people.size():
		var cell=int(data.people[i][0])
		if data.people[i][2] and underground(cell):
			var p=positions.get(i,point(cell))
			things.append([p.y,p,"",i])
	things.sort_custom(func(a,b):return a[0]<b[0])
	for obj in things:
		var p=obj[1]
		if obj[2]=="":
			moves.person(self,int(obj[3]))
		else:
			sprite(obj[2],p,obj[3])
			if obj[2]=="pool":
				var u=fposmod(elapsed*0.72+p.x,1)
				draw_arc(p-Vector2(0,8),2+7*u,0,PI,12,Color(0.55,0.94,1,1-u),1)
	draw_bursts(true)
	ambient.draw_over(self) # AMBIENTE
	plots.draw_over(self) # TRAMAS
	draw_set_transform(Vector2.ZERO)
	if cave_shade==null:
		cave_shade=GradientTexture2D.new()
		cave_shade.width=512
		cave_shade.height=512
		cave_shade.fill=GradientTexture2D.FILL_RADIAL
		cave_shade.fill_from=Vector2(0.5,0.5)
		cave_shade.fill_to=Vector2(1,0.5)
		var grad=Gradient.new()
		grad.offsets=PackedFloat32Array([0,0.25,0.58,0.86,1])
		grad.colors=PackedColorArray([Color("ffb25328"),Color("ffbc630e"),Color("09112c4a"),Color("060911da"),Color("060911")])
		cave_shade.gradient=grad
	var radius=(177+sin(elapsed*4)*2+sin(elapsed*9))*z
	var light=center*z+offset-Vector2(0,10*z)
	var area=Rect2(light-Vector2.ONE*radius,Vector2.ONE*radius*2)
	draw_texture_rect(cave_shade,area,false)
	for part in [Rect2(-30000,-30000,60000,30000+area.position.y),Rect2(-30000,area.end.y,60000,30000-area.end.y),Rect2(-30000,area.position.y,30000+area.position.x,area.size.y),Rect2(area.end.x,area.position.y,30000-area.end.x,area.size.y)]:
		draw_rect(part,Color("060911"))

func draw_bursts(inside=false):
	var origin=((get_viewport_rect().size/2)-cam*zoom).round()
	for b in bursts:
		if (b.kind=="mine")!=inside or ambient.owns(b.kind):continue # AMBIENTE: a queda da árvore é física
		var age=clampf((elapsed-b.t)/1.2,0,1)
		var p=b.pos
		if b.kind=="fell":
			var tex=art[b.art]
			var sz=tex.get_size()*0.8
			draw_set_transform(origin+p*zoom,deg_to_rad(82*age),Vector2(zoom,zoom))
			draw_texture_rect(tex,Rect2(Vector2(-sz.x/2,-sz.y),sz),false,Color(1,1,1,1.0-age*0.85))
			draw_set_transform(origin,0,Vector2(zoom,zoom))
			if age<0.7:
				var stump=art.stump
				var ss=stump.get_size()*0.95
				draw_texture_rect(stump,Rect2(p-Vector2(ss.x/2,ss.y),ss),false)
			for j in 12:
				var chip=p+Vector2(sin(j*1.7)*age*30, -22+age*28+cos(j*1.1)*10)
				draw_rect(Rect2(chip,Vector2(3,2)),Color("c48952") if j%2==0 else Color("7dcc68"))
				if j%3==0:draw_rect(Rect2(chip+Vector2(4,-6),Vector2(2,2)),Color("d8f0a0"))
		elif b.kind=="hunt":
			var tex=art[b.art]
			moves.fallen(self,tex,p,age)
			for j in 14:
				var spark=p+Vector2(cos(j*0.85)*age*24, -12+sin(j*1.25)*age*18-age*12)
				draw_circle(spark,2.4*(1.0-age),Color("f3ddb0") if j%2==0 else Color("e08962"))
			draw_arc(p+Vector2(0,-10),7+age*18,0,TAU,18,Color(1,0.93,0.72,1.0-age),2)
			draw_circle(p+Vector2(0,-8),3+age*4,Color(1,0.95,0.8,0.45*(1.0-age)))
		elif b.kind=="house":
			var tex=art.house
			var sz=tex.get_size()*building_scale(9)
			draw_texture_rect(tex,Rect2(p-Vector2(sz.x/2,sz.y-age*4),sz),false,Color(1,1,1,0.35+0.65*(1.0-age)))
			for j in 16:
				var chip=p+Vector2(sin(j*1.3)*age*28,-18+cos(j*0.9)*age*16-age*10)
				draw_rect(Rect2(chip,Vector2(3,2)),Color("e0a05a") if j%2==0 else Color("8a5428"))
			draw_arc(p+Vector2(0,-18),8+age*22,0,TAU,20,Color(1,0.86,0.52,1.0-age),2)
		else:
			for j in 9:
				var dust=p+Vector2(sin(j+age*6)*age*18,-age*20+j)
				draw_rect(Rect2(dust,Vector2(2,2)),Color("e0cc96"))
	bursts=bursts.filter(func(b):return elapsed-b.t<1.35)

func map_view():
	follow=false
	cam=Vector2(768,768)
	zoom=0.39

func recenter():
	watched=-1
	if inspect_who>=0:close_inspect()
	if data.get("me")!=null and underground(int(data.me.pos)):
		cam=positions.get(int(data.id),point(int(data.me.pos)))
	follow=true
	zoom=2.35*Touch.closer(self)

func toggle_window():
	if OS.has_feature("web") and Touch.on():
		Touch.toggle_web_screen()
		return
	get_window().mode=Window.MODE_WINDOWED if get_window().mode==Window.MODE_FULLSCREEN else Window.MODE_FULLSCREEN

const ICONS={"Fruta":"ico_fruta","Tora":"ico_tora","Fibra":"ico_fibra","Pedra":"ico_pedra","Tábua":"ico_tabua","Cabo":"ico_cabo","Carne":"ico_carne","Peixe":"ico_peixe","Couro":"ico_couro","Lasca":"ico_lasca","Lenha":"ico_lenha","Metal":"ico_metal","Minério":"ico_minerio","Osso":"ico_osso","Faca":"ico_faca","Machado":"ico_machado","Picareta":"ico_picareta","Picareta de metal":"ico_picareta","Lança":"ico_lanca","Arco":"ico_arco","Martelo":"ico_martelo","Agulha de osso":"ico_agulha","Roupa de couro":"ico_roupa","Moeda":"ico_moeda"}

func draw_hearths():
	if data.get("me")==null:return
	var people=[data.me]
	if demo:people=data.subjects
	for a in people:
		if a==null:continue
		var house=a.get("business",{}).get("sites",[]).size()>=1
		var act=str(a.get("action",""))
		var mounting=act.begins_with("Montando")
		var lighting=act=="Acendendo fogueira" or act=="Acendendo lareira"
		if a.get("home")!=null and int(a.get("lodge",{}).get("level",0))<3 and (a.get("hearth",false) or a.get("fire",false) or mounting or lighting):
			var spot=point(int(a.home))+Vector2(-24 if house else 20,16 if house else 12)
			var art_name="fireplace" if house else "campfire"
			if art.get(art_name)!=null:
				sprite(art_name,spot,1.2 if house else 1.1)
			else:
				FX.hearth_fire(self,spot,house,a.get("fire",false) or lighting,elapsed)
			var lit=a.get("fire",false) or lighting
			if lit:
				var power=0.45+0.25*sin(elapsed*8)
				if lighting and int(a.get("duration",0))>0:
					power=0.2+0.55*(1.0-float(a.get("wait",0))/float(a.duration))
				if not house or lighting:
					FX.flame(self,spot+Vector2(0,-8),power)
				draw_circle(spot+Vector2(0,-8),8+power*3,Color(1.0,0.55,0.18,0.14+0.08*power))
		if a.get("furnace")!=null and art.get("furnace")!=null:
			var plot=point(int(a.furnace))+Vector2(46,22)
			sprite("furnace",plot,1.05)
			var furnace_lit=int(a.get("furnace_fuel",0))>0 or act=="Acendendo fornalha" or act=="Alimentando fornalha"
			if furnace_lit or act=="Fundindo minério" or act.begins_with("Forjando"):
				FX.flame(self,plot+Vector2(0,-16),0.75+0.25*sin(elapsed*9))
				if act=="Fundindo minério" or act.begins_with("Forjando"):
					FX.sparks(self,plot+Vector2(8,-10),elapsed)
		elif act=="Construindo · Fornalha" and art.get("furnace")!=null:
			var done=0.4
			if int(a.get("duration",0))>0:done=1.0-float(a.get("wait",0))/float(a.duration)
			sprite("furnace",point(int(a.pos)),0.55+0.4*done)

func building_art(k):
	return {6:"hut",9:"house",10:"bench",11:"depot",12:"sawmill",13:"shop",26:"casa_tijolo",27:"casa_moderna",28:"predio_baixo",29:"predio_alto"}.get(int(k),"hut")

func building_scale(k):
	return {6:0.88,9:1.0,10:0.95,11:1.0,12:1.0,13:1.0,26:1.0,27:1.0,28:1.0,29:1.0}.get(int(k),0.88)

func building_title(k):
	if Homes.has(int(k)):return Homes.TITLES[int(k)]
	return {6:"Cabana",9:"Casa de madeira",10:"Bancada",11:"Depósito",12:"Serraria manual",13:"Loja de madeira"}.get(int(k),"Construção")

func world_buildings():
	var list=data.get("buildings",[])
	if data.has("buildings"):return list
	var out=[]
	if data.get("tiles",[]).size()!=368640:return out
	for i in 368640:
		var k=int(data.tiles[i])
		if k==6 or (k>=9 and k<=13) or Homes.has(k):
			out.append({"pos":i,"kind":k,"builder":"","owner":"","work":""})
	return out

# Já no máximo afastamento e ainda afastando: abre o mapa total.
func zoom_by(factor,most=5.0):
	if factor<1 and zoom<=0.391 and screen=="world":
		territory.open()
		return
	zoom=clampf(zoom*factor,0.39,most)

func world_from_screen(screen):
	return (screen-draw_offset)/draw_zoom

func pick_building(world):
	for c in data.get("creations",[]):
		if Rect2(point(int(c.pos))-Vector2(16,28),Vector2(32,32)).has_point(world):return c
	for mark in data.get("civilization",{}).get("landmarks",[]):
		var spec=preload("res://inventions.gd").find(mark.name)
		if spec.is_empty():continue
		var p=point(int(mark.pos))
		var sz=Vector2(spec.w,spec.h)
		if Rect2(p-Vector2(sz.x/2.0,sz.y),sz).grow(4).has_point(world):
			return {"pos":mark.pos,"kind":"landmark","name":mark.name,"detail":spec.detail,"w":spec.w,"h":spec.h}
	var best=null
	for b in world_buildings():
		var p=point(int(b.pos))
		var tex=art[building_art(b.kind)]
		var sz=tex.get_size()*building_scale(b.kind)
		var rect=Rect2(p-Vector2(sz.x/2.0,sz.y),sz).grow(4)
		if rect.has_point(world) and (best==null or p.y>=point(int(best.pos)).y):
			best=b
	return best

func person_brief(person):
	if not person.get("alive",true):
		var last=[plots.fate(person),"","Setor · "+str(person.get("cell","?")),"Idade · %d anos"%int(person.get("age",0))]
		if person.get("specialty","")!="":last.append("Ofício · "+person.specialty)
		if plots.tags(person)!="":last.append(plots.tags(person))
		return "\n".join(last)
	var doing=str(person.get("action","")).strip_edges()
	var goal=str(person.get("focus","")).strip_edges()
	if goal=="":goal=str(person.get("ambition","")).strip_edges()
	if goal=="":goal=str(person.get("cause","")).strip_edges()
	var short=str(person.get("short_plan","")).strip_edges()
	if short=="":short=str(person.get("cause","")).strip_edges()
	var long=str(person.get("ambition","")).strip_edges()
	var strategy=str(person.get("strategy","")).strip_edges()
	var ally=str(person.get("ally","")).strip_edges()
	var pact=str(person.get("pact","")).strip_edges()
	var partners=person.get("partners",[])
	var mind=str(person.get("mind","")).strip_edges()
	var why=str(person.get("cause","")).strip_edges()
	var lines=["Fazendo · "+(doing if doing!="" else "observando o vale")]
	var goods=person.get("goods",{})
	lines.append("Estoque · Peixe %d · Carne %d · Fruta %d"%[int(goods.get("Peixe",0)),int(goods.get("Carne",0)),int(person.get("fruta",0))])
	if person.get("role")!=null:lines.append("Minha parte · "+str(person.role))
	if person.get("specialty","")!="":lines.append("Ofício · "+person.specialty)
	if plots.tags(person)!="":lines.append(plots.tags(person))
	if person.get("cell","")!="":lines.append("Setor · "+str(person.cell))
	lines.append("Objetivo · "+(goal if goal!="" else "ainda escolhendo o próximo passo"))
	if why!="":
		lines.append("Por quê · "+why)
	lines.append("Plano curto · "+(short if short!="" else "decidir o que fazer agora"))
	lines.append("Plano longo · "+(long if long!="" else "viver o dia no vale"))
	lines.append("Estratégia · "+(strategy if strategy!="" else "agir conforme a personalidade e as necessidades"))
	if ally!="":
		lines.append("Combinado · "+ally+((" · "+pact) if pact!="" else ""))
	else:
		lines.append("Combinado · nenhum no momento")
	if partners is Array and partners.size()>0:
		lines.append("Parcerias · "+", ".join(partners))
	else:
		lines.append("Parcerias · nenhuma no momento")
	lines.append("Modelo · "+(mind if mind!="" else "aguardando o modelo"))
	if str(person.get("dialogue",""))!="":
		lines.append("Última fala · "+str(person.dialogue))
	return "\n".join(lines)

func fill_inspect():
	if not is_instance_valid(inspect_title):return
	if inspect_who>=0:
		var folk=data.get("folk",[])
		var person={}
		if inspect_who<folk.size():
			person=folk[inspect_who]
		elif inspect_who<data.get("people",[]).size():
			person={"name":data.people[inspect_who][3],"action":"","mind":""}
		else:
			close_inspect()
			return
		inspect_title.text=str(person.get("name","Habitante"))
		var brief=person_brief(person)
		if watched==inspect_who and not activity_log.is_empty():
			brief+="\n\nAtividades recentes\n"+"\n".join(activity_log)
		if inspect_body.text!=brief:inspect_body.text=brief
		return
	if inspect_pos<0:return
	for mark in data.get("civilization",{}).get("landmarks",[]):
		if int(mark.pos)!=inspect_pos:continue
		var spec=preload("res://inventions.gd").find(mark.name)
		inspect_title.text=str(mark.name)
		inspect_body.text="Obra do vale  ·  %s\nTamanho  ·  %d × %d\n\n%s"%[cell_name(inspect_pos),int(spec.get("w",0)),int(spec.get("h",0)),str(spec.get("detail",""))]
		var civ=data.get("civilization",{})
		if civ.get("stock",{}).has(mark.name):
			inspect_body.text+="\nEstoque  ·  %d"%int(civ.stock[mark.name])
		return
	for c in data.get("creations",[]):
		if int(c.pos)!=inspect_pos:continue
		inspect_title.text=str(c.design.name)
		inspect_body.text="Obra  ·  %s  ·  Dia %d\nPor %s  ·  %d toras\n\nIdeia de quem construiu\n%s\n\nEfeito atual  ·  %s"%[cell_name(inspect_pos),int(c.tick)/1440+1,c.builder,int(c.logs),c.design.description,"Apenas visual" if c.get("effect")==null or str(c.effect) in ["","uso"] else str(c.effect)]
		return
	var found=null
	for b in world_buildings():
		if int(b.pos)==inspect_pos:found=b
	if found==null:
		close_inspect()
		return
	var title=building_title(found.kind)
	if str(found.get("work",""))!="":
		title="Obra · "+("Casa de madeira" if int(found.kind)==6 else title)
	inspect_title.text=title
	var builder=str(found.get("builder",""))
	var owner=str(found.get("owner",""))
	var work=str(found.get("work",""))
	inspect_body.text="Célula   ·   %s\n\nQuem fez   ·   %s\nDono   ·   %s"%[cell_name(inspect_pos),builder if builder!="" else "sem registro",owner if owner!="" else "sem registro"]
	inspect_body.text+=Homes.detail(found)
	if work!="":
		inspect_body.text+="\n\nConstruindo agora   ·   "+work
	if int(found.kind)==6 and work!="":
		inspect_body.text+="\nA cabana está sendo elevada a casa de madeira."

func close_inspect():
	inspect_pos=-1
	inspect_who=-1
	if screen=="world":hud.open_panel()

func tile_at(world):
	var x=clampi(int(floor(world.x/24.0)),-256,319)
	var y=clampi(int(floor(world.y/24.0)),0,639)
	return tile_id(x,y)

func person_screen(i):
	var p=positions.get(i,point(int(data.people[i][0])))
	return draw_offset+p*draw_zoom

func draw_names(offset,z):
	person_hits=[]
	if data.get("people",[]).is_empty():return
	var font=ThemeDB.fallback_font
	var size=clampi(int(round(12.0*clampf(z,0.7,2.4)/1.4)),11,16)
	for i in data.people.size():
		if not data.people[i][2] or underground(int(data.people[i][0])):continue
		var p=positions.get(i,point(int(data.people[i][0])))
		if not Rect2(-offset/z,get_viewport_rect().size/z).grow(40).has_point(p):continue
		var feet=offset+p*z
		person_hits.append([i,feet])
		if i==(watched if watched>=0 else inspect_who):continue
		var name=str(data.people[i][3])
		var width=font.get_string_size(name,HORIZONTAL_ALIGNMENT_LEFT,-1,size).x
		var at=feet+Vector2(-width/2.0,-36.0*z-4.0)
		draw_string(font,at+Vector2(1,1),name,HORIZONTAL_ALIGNMENT_LEFT,-1,size,Color(0.06,0.1,0.08,0.85))
		draw_string(font,at,name,HORIZONTAL_ALIGNMENT_LEFT,-1,size,Color("f4e4b3"))

func pick_person(screen):
	var best=-1
	var best_d=INF
	var z=draw_zoom if draw_zoom>0.01 else zoom
	for hit in person_hits:
		var feet=hit[1]
		var body=feet+Vector2(0,-16.0*z)
		var reach=maxf(52.0,24.0*z)
		var box=Rect2(feet+Vector2(-16.0*z,-42.0*z),Vector2(32.0*z,48.0*z)).grow(22)
		var d=screen.distance_to(body)
		if (box.has_point(screen) or d<=reach) and d<best_d:
			best=int(hit[0])
			best_d=d
	return best

func walk_to(pos):
	if demo or data.get("me")==null or data.me.hp<=0:return
	send({"op":"Walk","pos":int(pos)})

func hail(who):
	if demo or data.get("me")==null or data.me.hp<=0:return
	if data.get("id")!=null and int(who)==int(data.id):return
	chat_who=int(who)
	direct_chat=false
	send({"op":"Hail","who":int(who)})
	tab="Conversa"
	page=0
	inspect_pos=-1
	inspect_who=-1
	var cfg=ConfigFile.new()
	cfg.set_value("hud","panel",tab)
	cfg.save(HUD.SETTINGS)
	hud.open_panel()
	refresh()

func step_dir(dx,dy):
	if demo or data.get("me")==null or data.me.hp<=0:return
	if get_viewport().gui_get_focus_owner() is LineEdit:return
	var pos=int(data.me.pos)
	var x=clampi(tile_x(pos)+dx,-256,319)
	var y=clampi(pos%STRIP_SIZE/64+dy,0,639)
	watched=-1
	walk_to(tile_id(x,y))
	follow=true

func click_candidates(screen):
	if Touch.on():return [screen] # o toque já chega nas unidades certas
	var pts=[screen,get_viewport().get_mouse_position()]
	var view=get_viewport_rect().size
	var win=Vector2(DisplayServer.window_get_size())
	if win.x>1.0 and win.y>1.0 and view.x>1.0 and view.y>1.0:
		if win.distance_to(view)>2.0:
			pts.append(screen*view/win)
			pts.append(screen*win/view)
	return pts

func show_person(who):
	var person=data.people[who]
	if person[2]:watch_person(who)
	else:watched=-1
	inspect_who=who
	inspect_pos=-1
	tab=""
	hud.open_panel()
	fill_inspect()

func inspect_click(screen):
	if inside_view() or not hud.visible:return
	if Time.get_ticks_msec()<inspect_lock_until:return
	var world=world_from_screen(screen)
	var who=-1
	for point in click_candidates(screen):
		who=pick_person(point)
		if who>=0:
			screen=point
			world=world_from_screen(screen)
			break
	if who>=0:
		inspect_lock_until=Time.get_ticks_msec()+900
		watched=-1
		inspect_who=who
		inspect_pos=-1
		if data.get("id")==null or who!=int(data.id):
			chat_who=who
		tab=""
		hud.open_panel()
		fill_inspect()
		return
	var hit=pick_building(world)
	if hit==null:
		if inspect_pos>=0 or inspect_who>=0:close_inspect()
		watched=-1
		walk_to(tile_at(world))
		follow=true
		return
	inspect_who=-1
	inspect_pos=int(hit.pos)
	tab=""
	hud.open_panel()
	fill_inspect()

func worker():
	if data.get("me")==null:return null
	return data.me

func chopping_tree(at):
	var a=worker()
	if a==null or not FX.busy(a):return false
	if str(a.action)!="Coletando":return false
	return at.distance_to(point(int(a.pos)))<8 and int(data.tiles[int(a.pos)])==3

func creation_art(c):
	var key="work_"+str(c.design.name).strip_edges().to_lower()
	if art.has(key):return key
	return {"tower":"work_outra torre","fence":"work_outra cerca"}.get(c.design.shape,"work_outro")

func draw_works():
	if data.get("tiles",[]).size()!=368640:return
	var origin=((get_viewport_rect().size/2)-cam*zoom).round()
	draw_set_transform(origin,0,Vector2(zoom,zoom))
	var a=worker()
	var raising=Homes.site_foot(self)
	if a!=null and point(int(a.pos))!=raising and FX.busy(a) and (str(a.action).begins_with("Construindo") or str(a.action)=="Erguendo abrigo"):
		var site=int(a.pos)
		var plot=a.get("business",{}).get("plot",null)
		if plot!=null and a.action!="Construindo em blocos":site=int(plot)
		var done=0.35
		if int(a.get("duration",0))>0:done=1.0-float(a.get("wait",0))/float(a.duration)
		scaffold(point(site),done,str(a.action))
	for b in world_buildings():
		if str(b.get("work",""))=="" or point(int(b.pos))==raising:continue
		if a!=null and int(b.pos)==int(a.pos):continue
		scaffold(point(int(b.pos)),0.45+0.15*sin(elapsed*3),str(b.work))

func rising_art(title):
	if title.contains("Serraria"):return "sawmill"
	if title.contains("Bancada"):return "bench"
	if title.contains("Depósito"):return "depot"
	if title.contains("Loja"):return "shop"
	if title.contains("Fornalha"):return "furnace"
	if title.contains("Casa") or title=="Erguendo abrigo":return "house" if title.contains("Casa") else "hut"
	return ""

func scaffold(p,done,title):
	done=clampf(done,0.12,1)
	var piece=rising_art(title)
	if piece!="" and art.get(piece)!=null:
		var tex=art[piece]
		var sz=tex.get_size()
		var shown=maxf(8,sz.y*done)
		draw_texture_rect_region(tex,Rect2(p+Vector2(-sz.x/2,-shown-2),Vector2(sz.x,shown)),Rect2(0,sz.y-shown,sz.x,shown),Color(1,1,1,0.55+0.4*done))
	var h=12+28*done
	for x in [-22,20]:
		draw_line(p+Vector2(x,2),p+Vector2(x,-h),Color("6a3a1c"),3)
		draw_line(p+Vector2(x,-h),p+Vector2(x+(-6 if x<0 else 6),-h-8),Color("c48952"),2)
	for j in range(1+int(done*5)):
		var y=-5*j
		draw_line(p+Vector2(-22,y),p+Vector2(22,y),Color("e0b06a") if j%2==0 else Color("8a5428"),2)
	if title.contains("Serraria"):
		var spin=elapsed*8
		draw_circle(p+Vector2(16,-14),8,Color("dfe4e8"))
		draw_line(p+Vector2(16,-14),p+Vector2(16+cos(spin)*8,-14+sin(spin)*8),Color("6d767c"),2)
	var beat=0.5+0.5*sin(elapsed*11)
	draw_circle(p+Vector2(-16,-6-beat*8),2,Color("f0d7a0"))

func draw_labor():
	var a=worker()
	if a==null or not FX.busy(a) or data.get("id")==null:return
	var origin=((get_viewport_rect().size/2)-cam*zoom).round()
	draw_set_transform(origin,0,Vector2(zoom,zoom))
	moves.person(self,int(data.id))

func draw_action():
	draw_hearths()

func _input(e):
	if screen=="world" and is_instance_valid(hud) and hud.shortcut(e):
		get_viewport().set_input_as_handled()

func _unhandled_input(e):
	if e is InputEventKey and e.pressed and not e.echo and e.keycode==KEY_M:
		Prefs.toggle_mute()
		return
	if screen=="menu":return
	if e is InputEventKey and e.pressed:
		if e.keycode==KEY_F11:toggle_window()
		if e.keycode==KEY_ESCAPE and screen=="create":back()
	if screen!="world":return
	if e is InputEventKey and e.pressed and not e.echo:
		match e.keycode:
			KEY_UP:step_dir(0,-1)
			KEY_DOWN:step_dir(0,1)
			KEY_LEFT:step_dir(-1,0)
			KEY_RIGHT:step_dir(1,0)
	if e is InputEventMouseButton and e.button_index==MOUSE_BUTTON_LEFT:
		if e.pressed:
			press_at=e.position
			panning=false
		elif not panning:
			inspect_click(e.position)
	if e is InputEventScreenTouch:
		if e.pressed:
			press_at=e.position
			panning=false
		elif not panning:
			inspect_click(e.position)
	if e is InputEventMouseMotion and e.button_mask&MOUSE_BUTTON_MASK_LEFT:
		if e.position.distance_to(press_at)>8:panning=true
		if panning:
			pointer.grab(e)
			follow=false
			cam=(cam-e.relative/zoom).clamp(CAM_MIN,CAM_MAX)
	if e is InputEventScreenDrag:
		if e.position.distance_to(press_at)>10:panning=true
		if panning:
			follow=false
			cam=(cam-e.relative/zoom).clamp(CAM_MIN,CAM_MAX)
	if e is InputEventMouseButton and e.pressed and e.button_index in [4,5]:
		zoom_by(1.16 if e.button_index==4 else 0.86)
	if e is InputEventMagnifyGesture:
		zoom_by(e.factor)








