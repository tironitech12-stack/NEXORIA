extends Node2D
const Life=preload("res://life.gd")
var identity={"points":[2,2,2,2,2,2,2,2,2,2,2,2],"goal":0,"value":0,"belief":""}
var reason:Label

const Custom=preload("res://custom.gd")
var features=[0,0,0,1,1,1]
var model=""
var personality=""

const FX=preload("res://effects.gd")
var stock: VBoxContainer
var stock_sig=""
var project_label: Label
var tools_label: Label
var feedback: Label
var feedback_until=0.0
var feedback_text=""

func track(packet):
	if packet.me==null or data.get("me")==null or data.id!=packet.id:return
	var old=FX.inventory(data.me)
	var new=FX.inventory(packet.me)
	var diff=[]
	for item in new:
		if old.get(item,0)!=new[item]:diff.append("%+d %s"%[new[item]-old.get(item,0),item])
	for item in packet.me.tools:
		if not data.me.tools.has(item):diff.append("+1 "+item)
	if packet.me.knife and not data.me.knife:diff.append("+1 Faca")
	if packet.me.axe and not data.me.axe:diff.append("+1 Machado")
	if packet.me.home!=null and data.me.home==null:diff.append("Cabana pronta")
	var old_sites=data.me.get("business",{}).get("sites",[])
	var new_sites=packet.me.get("business",{}).get("sites",[])
	if new_sites.size()>old_sites.size():
		var titles=["Casa de madeira","Bancada","Depósito","Serraria manual","Loja de madeira"]
		var stage=new_sites.size()-1
		if stage<titles.size():diff.append(titles[stage]+" pronta")
	if not diff.is_empty():
		feedback_text="   ".join(diff)
		feedback_until=elapsed+3.5

var ws := WebSocketPeer.new()
var key := ""
var demo := false
var subject := 0
var data := {}
var art := {}
var positions := {}
var seen_tiles := []
var seen_animals := []
var bursts := []
const SPECIES=["animal1","animal0","animal2","animal3","animal4","animal5"]
const TREES=["tree0","tree1","tree2","tree3","tree4","tree5"]
var cam := Vector2(660,780)
var zoom := 2.35
var follow := true
var screen := "menu"
var tab := ""
var ui := CanvasLayer.new()
var status: Label
var stats: Label
var clock_label: Label
var body: Label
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
var inspect_title: Label
var inspect_body: Label
var press_at := Vector2.ZERO
var panning := false
const GOLD="ffcf79"
const LIGHT="fff4d9"
const PALE="b2d6be"
const PROFILES=["Inventivo","Cauteloso","Coletor"]

func _ready():
	texture_filter=CanvasItem.TEXTURE_FILTER_NEAREST
	for n in ["vale","tree0","tree1","tree2","tree3","tree4","tree5","stump","fruit","berry","stone","reed","fern","flower","mushroom","bush","hut","house","bench","depot","sawmill","shop","campfire","fireplace","furnace","animal0","animal1","animal2","animal3","animal4","animal5","person0","person1","person2","person3","cave","rock","ore","pool","glowshroom","crystal","ico_fruta","ico_tora","ico_fibra","ico_pedra","ico_tabua","ico_cabo","ico_carne","ico_couro","ico_lasca","ico_lenha","ico_metal","ico_minerio","ico_osso","ico_faca","ico_machado","ico_picareta","ico_lanca","ico_arco","ico_martelo","ico_agulha","ico_roupa","ico_moeda"]:
		art[n]=load("res://art/"+n+".png")
	add_child(ui)
	if FileAccess.file_exists("user://local.key"):
		key=FileAccess.get_file_as_string("user://local.key").strip_edges()
	if key.length()!=64:
		key=Crypto.new().generate_random_bytes(32).hex_encode()
		var file=FileAccess.open("user://local.key",FileAccess.WRITE)
		file.store_string(key)
	smoke="--smoke" in OS.get_cmdline_user_args()
	demo=smoke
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
	return "ws://127.0.0.1:17343" if OS.has_environment("NEXORIA_TEST") else "ws://127.0.0.1:17342"

func connect_local():
	ws=WebSocketPeer.new()
	ws.inbound_buffer_size=2097152
	ws.connect_to_url(server_url())
	ready_ws=false
	retry=2.0

func send(msg:Dictionary):
	if ready_ws:
		ws.send_text(JSON.stringify(msg))
		waiting=true
		timer=0.16

func _process(dt):
	elapsed+=dt
	timer-=dt
	retry-=dt
	ws.poll()
	if ws.get_ready_state()==WebSocketPeer.STATE_OPEN:
		if not ready_ws:
			ready_ws=true
			send({"op":"Hello","key":key,"demo":demo,"room":"LOCAL"})
		while ws.get_available_packet_count()>0:
			var packet=JSON.parse_string(ws.get_packet().get_string_from_utf8())
			waiting=false
			if packet is Dictionary and packet.demo==demo:
				if demo:
					packet.me=packet.subjects[subject]
					packet.id=subject
				var changed=data.is_empty() or (data.me==null)!=(packet.me==null) or (packet.me!=null and data.me!=null and (data.me.hp>0)!=(packet.me.hp>0))
				track(packet)
				watch_world(packet)
				data=packet
				if packet.error!="":
					status.text=packet.error
				elif screen=="create" and data.me!=null and data.me.hp>0 or demo and screen=="menu":
					open_world()
				elif changed:
					build()
				refresh()
		if waiting and timer < -8:
			connect_local()
		elif timer<=0 and not waiting:
			send({"op":"Poll"})
	else:
		ready_ws=false
		status.text="Reconectando ao servidor…"
		if screen=="world" and is_instance_valid(clock_label):
			clock_label.text="Sem conexão\nSimulação indisponível"
		if retry<=0: connect_local()
	if not data.is_empty():
		for i in data.people.size()+data.animals.size():
			if i>=data.people.size() and data.animals[i-data.people.size()]==4096:
				positions.erase(i)
				continue
			var p=point(data.people[i][0] if i<data.people.size() else data.animals[i-data.people.size()])
			positions[i]=positions.get(i,p).lerp(p,minf(1,dt*9))
		if screen=="world" and follow and data.id!=null:
			cam=positions[int(data.id)].lerp(cam,exp(-dt*7))
		if smoke and elapsed>4 and screen=="world" and (data.me.action=="Testando amarras" or elapsed>17):
			smoke=false
			capture()
	queue_redraw()

func capture():
	await RenderingServer.frame_post_draw
	var err=get_viewport().get_texture().get_image().save_png(ProjectSettings.globalize_path("res://../../docs/jogo.png"))
	print("Captura ",err)
	get_tree().quit(err)

func watch_world(packet):
	if packet.get("tiles",[]).size()!=4096:return
	if seen_tiles.size()==4096:
		for i in 4096:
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
			if int(seen_animals[i])<4096 and int(packet.animals[i])==4096:
				bursts.append({"kind":"hunt","pos":point(seen_animals[i]),"t":elapsed,"art":animal_name(i,packet)})
	seen_tiles=packet.tiles.duplicate()
	seen_animals=packet.get("animals",[]).duplicate()
	bursts=bursts.filter(func(b):return elapsed-b.t<1.4)

func tree_name(i,tiles=null):
	var map=tiles if tiles!=null else data.tiles
	var x=int(i)%64
	for q in [i-1,i+1,i-64,i+64]:
		if q>=0 and q<4096 and abs((q%64)-x)<=1 and int(map[q])==1:
			return "tree4"
	return TREES[(i*17+i/64)%6]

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

func point(i):
	return Vector2(int(i)%64*24+12,floori(i/64.0)*24+12)

func sprite(n,p,s=1.0):
	var tex=art[n]
	var sz=tex.get_size()*s
	var w=sz.x*0.38
	draw_set_transform((Vector2(640,360)-cam*zoom).round()+p*zoom,0,Vector2(zoom,zoom*0.35))
	draw_circle(Vector2.ZERO,w,Color("09282165"))
	draw_set_transform((Vector2(640,360)-cam*zoom).round(),0,Vector2(zoom,zoom))
	draw_texture_rect(tex,Rect2((p-Vector2(sz.x/2,sz.y)).round(),sz),false)

func _draw():
	var z=zoom
	var center=Vector2(640,360)
	var offset=(center-cam*z).round()
	draw_set_transform(offset,0,Vector2(z,z))
	draw_texture(art.vale,Vector2.ZERO)
	if data.is_empty() or data.get("tiles",[]).size()!=4096:return
	if inside_view():
		draw_interior(offset,z)
		return
	draw_atlas()
	for i in 145:
		var y=fmod(i*63.7+elapsed*4,1536)
		var v=y/24-0.5
		var x=(35.5+6*sin(v/6)+2*cos(v/3.7))*24+sin(i*16.4)*48
		draw_line(Vector2(x,y),Vector2(x+3+sin(i+elapsed)*3,y),Color("bafaff87"),1)
	var near=Rect2(-offset/z,Vector2(1280,720)/z).grow(90)

	var objects=[]
	for i in 4096:
		var k=int(data.tiles[i])
		var p=point(i)
		if not near.has_point(p):continue
		if k>=14:
			if k==16 and i==1036:
				objects.append([p.y,p+Vector2(12,6),"cave",1.65])
			elif k!=16 and ((i*73)^(i>>2)^(i*7>>3))%5==0:
				objects.append([p.y,p,tree_name(i),0.78+(i%5)*0.06])
			continue
		if k==0 and (i*19+i/64)%7==0:
			var deco=["flower","fern","bush","mushroom"][(i*5)%4]
			objects.append([p.y-2,p+Vector2((i%5)-2,2),deco,0.7])
			continue
		if k<2:continue
		var n="fruit"
		var s=0.88
		if k==3:
			n=tree_name(i)
			s=0.72+(i%7)*0.05
		elif k==2 or k==8:n=plant_name(i,k)
		elif k==4:n="stone"
		elif k==5 or k==7:n=plant_name(i,k)
		elif k==6 or (k>=9 and k<=13):
			n=building_art(k)
			s=building_scale(k)
		objects.append([p.y,p,n,s])
	for i in data.animals.size():
		if data.animals[i]==4096:continue
		var p=positions.get(data.people.size()+i,point(data.animals[i]))
		p.y-=abs(sin(elapsed*8+i))*1.4
		var n=animal_name(i)
		objects.append([p.y,p,n,1.05 if n=="animal1" else (0.95 if n=="animal2" else 0.82)])
	for i in data.people.size():
		if not data.people[i][2] or underground(int(data.people[i][0])):continue
		var p=positions.get(i,point(data.people[i][0]))
		var moving=p.distance_to(point(data.people[i][0]))>1
		p.y-=abs(sin(elapsed*12))*2 if moving else sin(elapsed*3)*0.45
		objects.append([p.y,p,"person"+str(int(data.people[i][1])),1.0,i,moving])
	objects.sort_custom(func(a,b):return a[0]<b[0])
	for o in objects:
		var alpha=1.0
		if o[2].begins_with("tree") or o[2] in ["hut","house","depot","sawmill","shop","cave"]:
			for i in data.people.size():
				var diff=o[1]-positions.get(i,Vector2.ZERO)
				if abs(diff.x)<22 and diff.y>=0 and diff.y<67:alpha=0.20
		if o.size()==6:
			if data.get('id')!=o[4] or not FX.busy(worker()):FX.person(self,o[1],o[4],o[5])
		elif o[2].begins_with("tree") and chopping_tree(o[1]):
			var tex=art[o[2]]
			var sz=tex.get_size()*o[3]
			var age=maxf(0,FX.cycle(elapsed)-0.56)
			var shake=sin(age*36)*4*exp(-age*9)
			draw_texture_rect(tex,Rect2(o[1]+Vector2(shake-sz.x/2,-sz.y),sz),false,Color(1,1,1,0.78))
			if age>0:
				for j in 5:
					var u=age/0.44
					var leaf=o[1]+Vector2(sin(j*7+u*4)*14,-40+j*3+u*u*25)
					draw_line(leaf,leaf+Vector2.from_angle(j+u*6)*4,Color(0.69,0.85,0.24,1-u),2)
		elif alpha<1:
			var tex=art[o[2]]
			var sz=tex.get_size()*o[3]
			draw_texture_rect(tex,Rect2(o[1]-Vector2(sz.x/2,sz.y),sz),false,Color(1,1,1,alpha))
		else:sprite(o[2],o[1],o[3])
	draw_works()
	if worker()==null or not underground(int(worker().pos)):draw_labor()
	draw_action()
	draw_bursts()
	draw_set_transform(Vector2.ZERO)
	if data.get("weather",[false])[0]:
		for i in 158:
			var drop=Vector2(fposmod(i*237-elapsed*95,1280),fposmod(i*137+elapsed*435,720))
			var depth=0.55+0.22*(i%3)
			draw_line(drop,drop+Vector2(-3,12)*depth,Color(0.71,0.9,0.97,0.46*depth),1)
			if i<38:
				var ripple=fposmod(elapsed*2.1+i*0.37,1)
				var hit=Vector2((i*367)%1280,(i*191)%720)
				for side in [-1,1]:
					var q=hit+Vector2(side*ripple*5,-sin(ripple*PI)*3)
					draw_line(q,q+Vector2(side,1),Color(0.75,0.92,1,0.52*(1-ripple)),1)
	var night=clampf(-sin((data.tick/1440.0+0.08)*TAU)*0.46,0,0.46)
	draw_rect(Rect2(0,0,1280,720),Color(0.035,0.07,0.26,night))
	if screen=="world" and data.me!=null and data.me.hp>0 and not underground(int(data.me.pos)):
		var pos=positions.get(int(data.id),point(data.me.pos))*z+offset
		pos.y-=30*z+8+sin(elapsed*3)*3
		if zoom>0.8:FX.caption(self,data.me,pos)
		draw_colored_polygon(PackedVector2Array([pos+Vector2(-7,-6),pos+Vector2(7,-6),pos+Vector2(0,3)]),Color(GOLD))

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
	screen="menu"
	feedback_until=0.0
	demo=false
	data={}
	positions.clear()
	cam=Vector2(660,780)
	zoom=2.35
	connect_local()
	build()

func open_world():
	screen="world"
	follow=true
	tab=""
	if data.me!=null:cam=point(data.me.pos)
	build()

func show_tab(n):
	tab="" if tab==n else n
	page=0
	inspect_pos=-1
	build()

func build():
	for c in ui.get_children():c.queue_free()
	status=label("",32,684,15,GOLD)
	if screen=="menu":
		panel(70,48,520,624)
		label("N E X O R I A     /     01",106,72,15,GOLD)
		label(ProjectSettings.get_setting("application/config/name"),104,104,48)
		label("Vale das Águas",107,168,24,PALE)
		label("Todos jogam no mesmo vale.\nNão há salas: encontre o setor dos amigos.",107,214,16)
		label("Vale compartilhado   ·   setores a1–h8",107,278,16,GOLD)
		button("Continuar" if data.get("me")!=null else "Criar habitante",106,330,448,func():
			if data.get("me")!=null: open_world()
			else:
				screen="create"
				build(),true)
		button("Sociedade experimental",106,390,448,func():
			demo=true
			data={}
			positions.clear()
			connect_local())
		button("Tela cheia   ·   F11",106,450,448,toggle_window)
		label("Peça ao personagem para ir até o amigo e interagir de perto.",107,530,14,PALE)
		label("No celular, gire a tela e use o dedo para mover o mapa.",107,590,14,PALE)
	elif screen=="create":
		Custom.create(self)
	else:
		panel(20,18,409,206)
		stats=label("",40,24,16)
		stats.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		stats.size=Vector2(370,50)
		stats.clip_text=true
		reason=label("",40,76,14,PALE)
		reason.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		reason.size=Vector2(370,140)
		reason.clip_text=true
		panel(20,232,340,380)
		label("RECURSOS  /  EQUIPAMENTO",40,244,15,GOLD)
		var inventory_clip=Control.new()
		inventory_clip.position=Vector2(32,270)
		inventory_clip.size=Vector2(316,220)
		inventory_clip.clip_contents=true
		inventory_clip.mouse_filter=Control.MOUSE_FILTER_STOP
		ui.add_child(inventory_clip)
		var inventory_scroll=ScrollContainer.new()
		inventory_scroll.position=Vector2.ZERO
		inventory_scroll.size=Vector2(316,220)
		inventory_scroll.custom_minimum_size=Vector2(316,220)
		inventory_scroll.clip_contents=true
		inventory_clip.add_child(inventory_scroll)
		stock=VBoxContainer.new()
		stock.custom_minimum_size.x=292
		stock.add_theme_constant_override("separation",3)
		inventory_scroll.add_child(stock)
		stock_sig=""
		project_label=label("",40,500,14,PALE)
		project_label.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		project_label.size=Vector2(300,36)
		project_label.clip_text=true
		feedback=label("",40,544,13,GOLD)
		feedback.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		feedback.size=Vector2(300,58)
		feedback.clip_text=true
		panel(943,18,317,80)
		clock_label=label("",963,32,16,GOLD)
		button("+",1210,110,50,func():
			zoom=clampf(zoom*1.16,0.39,5))
		button("−",1210,160,50,func():
			zoom=clampf(zoom*0.86,0.39,5))
		panel(125,624,1030,64)
		var x=136
		for n in ["Conversa","Diário","Pessoa","Ciência","Relações"]:
			button(n,x,634,120,show_tab.bind(n),tab==n)
			x+=127
		button("Mapa",x,634,100,func():
			map_view()
			show_tab("Mapa"),tab=="Mapa")
		button("Seguir",x+107,634,110,recenter)
		button("Menu",x+224,634,143,back)
		if tab!="":
			panel(838,113,422,497)
			label(tab,860,130,23,GOLD)
			button("×",1194,124,47,show_tab.bind(tab))
			var scroll=ScrollContainer.new()
			scroll.position=Vector2(860,187)
			scroll.size=Vector2(375,250 if tab=="Relações" else 334)
			ui.add_child(scroll)
			body=Label.new()
			body.custom_minimum_size.x=350
			body.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
			body.add_theme_color_override("font_color",Color(LIGHT))
			scroll.add_child(body)
			if tab=="Conversa" and not demo and data.me.hp>0:
				entry=field(858,543,279,"Vá até um amigo ou setor…")
				entry.text_submitted.connect(talk)
				button("Enviar",1144,543,96,func():talk(entry.text),true)
				entry.grab_focus()
			if tab=="Relações" and not demo and data.me.hp>0:
				fill_seek_buttons()
			if tab=="Pessoa" and not demo:
				Custom.models(self,858,544,360,true)
			if tab=="Memórias":
				button("Voltar ao diário",858,544,362,show_tab.bind("Diário"))
			if tab=="Diário":
				button("Memórias",1038,124,140,show_tab.bind("Memórias"))
				button("Recentes",858,544,160,flip.bind(-1))
				button("Anteriores",1030,544,200,flip.bind(1))
		if inspect_pos>=0:
			panel(838,113,422,248)
			inspect_title=label("",860,130,23,GOLD)
			button("×",1194,124,47,close_inspect)
			inspect_body=label("",860,178,16)
			inspect_body.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
			inspect_body.size=Vector2(375,160)
			fill_inspect()
		if demo:
			button("‹",449,36,48,observe.bind(-1))
			button("Habitante %02d / 12   ›"%(subject+1),505,36,185,observe.bind(1))
		elif data.me.hp<=0:
			button("Nova vida",445,37,180,func():
				screen="create"
				draft=""
				build())
		refresh()

func observe(direction):
	feedback_until=0.0
	subject=posmod(subject+direction,12)
	data.me=data.subjects[subject]
	data.id=subject
	page=0
	follow=true
	build()

func flip(n):
	page=clampi(page+n,0,maxi(0,(data.me.log.size()-1)/12))
	refresh()

func cycle(n):
	look=posmod(look+n,4)
	portrait.texture=Custom.avatar(self,look,features)

func talk(s):
	if ready_ws and not data.get("chat_pending",false) and not data.get("paused",false) and not s.strip_edges().is_empty():
		send({"op":"Talk","text":s})
		if entry!=null:
			entry.clear()

func refresh():
	if ready_ws and (status.text.begins_with("Reconectando") or (status.text.begins_with("Simulação pausada") and not data.get("paused",false))):status.text=""
	if screen!="world" or data.get("me")==null:return
	var a=data.me
	var t=int(data.tick)
	fill_stock(a)
	var plan=FX.outlook(a,data.tiles)
	var project=FX.project(a)
	project_label.text=project[0]+"\n"+project[1]
	var sites=a.get("business",{}).get("sites",[])
	feedback.text=feedback_text if elapsed<feedback_until else ("Cabana construída" if a.home!=null else "Sem abrigo")
	if a.floor and elapsed>=feedback_until:feedback.text="Cabana com assoalho"
	if sites.size()>=1 and elapsed>=feedback_until:feedback.text="Casa de madeira"
	var cell=str(data.get("sector",cell_name(a.pos)))
	stats.text="%s   ·   %d anos     ♥  %d%%\nFome %d%%  Sede %d%%  Energia %d%%  ·  %d moedas"%[a.name,a.life.age,a.hp,a.hunger,a.thirst,a.energy,int(a.get("coins",0))]
	reason.text="Fazendo · %s   ·   setor %s\nObjetivo · %s\nPor quê · %s"%[plan.doing,cell,plan.goal,plan.why]
	if plan.progress!="":
		reason.text+="\nEstoque · "+plan.progress
	clock_label.text="DIA %02d     %02d:%02d      •   Conectado\n%s"%[1+t/1440,t/60%24,t%60,"Demo 2×   ·   12 habitantes sintéticos" if demo else (("Setor "+cell+"   ·   ") if cell!="" else "")+("Chuva" if data.weather[0] else "Vale das Águas")+"   ·   %d °C"%data.weather[1]]
	match tab:
		"Conversa":
			var info="IA local"
			if a.model!="":
				info=a.model+"   ·   "+data.get("ai_status","Sem chave nesta sessão. Conecte em Pessoa → Editar IA.")
			body.text=info+"\n\n"
			var messages=a.chat.duplicate()
			if data.get("chat_pending",false) and not messages.is_empty():
				messages[0]=messages[0].get_slice("\n",0)+"\nAguardando resposta de "+a.model+"…"
			body.text+="A demo é apenas para observação." if demo else ("Peça para ir até um amigo ou um setor, por exemplo “Vá até Lia” ou “Vá para c3”. Perto dela, os personagens podem conversar, ensinar ou trocar." if messages.is_empty() else "\n\n".join(messages))
		"Memórias":body.text=Life.memories(a)
		"Diário":body.text="\n\n".join(a.log.slice(page*12,page*12+12))
		"Pessoa":
			body.text="Perfil   ·   "+PROFILES[int(a.profile)]+"\n\nFazendo · "+plan.doing+"\nObjetivo · "+plan.goal+"\nPor quê · "+plan.why
			if plan.progress!="":body.text+="\nEstoque · "+plan.progress
			body.text+="\n\n"+Life.describe(a)+"\n"
			for i in 6:body.text+="\n"+Custom.FIELDS[i]+"   ·   "+Custom.LEVELS[i][int(a.traits[i])]
			body.text+="\n\n"+(data.get("ai_status","IA local") if a.model!="" else "IA local")
			if a.model!="":body.text+="\nModelo escolhido · "+a.model
			if a.get("prompt","")!="":body.text+="\n\nPersonalidade\n"+a.prompt
		"Ciência":
			body.text="Amarração de galhos\n\nTentativas   ·   %d\n\n"%a.tries+("Técnica aprendida por experimentação com madeira e fibra." if a.skill else "Ainda não descobriu como fixar os galhos.")
			body.text+="\n\nFaca de pedra\n"+("Aprendida por lascamento. Fibras em 3 ciclos." if a.knife else "Ainda sem técnica de corte.")
			body.text+="\n\nMachado\n"+("Aprendido por encaixe. Madeira em 4 ciclos." if a.axe else "Ainda sem técnica de encaixe.")
			for tool in a.tools:body.text+="\n\n"+tool+" · fabricação aprendida"
			body.text+=Life.knowledge(a)
		"Relações":
			body.text=relations_text(a)
		"Mapa":
			body.text=atlas_text(a)
	if inspect_pos>=0:fill_inspect()

func cell_name(p):
	return "%s%d"%[char(97+(int(p)%64)/8),(int(p)/64)/8+1]

func atlas_text(a):
	var here=cell_name(a.pos)
	var lines=["Célula atual · %s"%here,"Colunas a–h, linhas 1–8. Cada célula cobre 8 × 8 casas.",""]
	var atlas=a.get("atlas",[])
	var known=0
	for i in atlas.size():
		var cell=atlas[i]
		if not cell.get("seen",false):continue
		known+=1
		var bits=[]
		if int(cell.get("wood",0)):bits.append("%d árvores"%int(cell.wood))
		if int(cell.get("stone",0)):bits.append("%d pedras"%int(cell.stone))
		if int(cell.get("fruit",0)):bits.append("%d frutas"%int(cell.fruit))
		if int(cell.get("fiber",0)):bits.append("%d fibras"%int(cell.fiber))
		if int(cell.get("water",0)):bits.append("rio")
		if int(cell.get("homes",0)):bits.append("abrigo")
		if int(cell.get("cave",0)):bits.append("caverna")
		if bits.is_empty():bits.append("clareira")
		lines.append("%s  ·  %d passagens  ·  %s"%[("%s%d"%[char(97+i%8),i/8+1]),int(cell.get("visits",0)),", ".join(bits)])
	lines.insert(2,"Registradas · %d / 64"%known)
	if known==0:lines.append("Ainda não registrou nenhuma célula.")
	lines.append("")
	lines.append("Pessoas no vale")
	var folk=data.get("folk",[])
	if folk.is_empty():
		lines.append("Ninguém mais está visível agora.")
	for person in folk:
		if not person.get("alive",true):continue
		var mark="você" if person.name==a.name else "habitante"
		lines.append("%s  ·  setor %s  ·  %s"%[person.name,person.get("cell","?"),mark])
	return "\n".join(lines)

func relations_text(a):
	var lines=["Todos estão no mesmo vale. Vá até o setor do amigo para interagir.",""]
	if a.ties.size():
		lines.append("Encontros e confiança")
		if a.life.partners.size():lines.append("Parcerias · "+", ".join(a.life.partners))
		for n in a.ties:lines.append(n+"    ·    "+str(int(a.ties[n])))
		lines.append("")
	else:
		lines.append("Ainda não encontrou outra pessoa de perto.")
		lines.append("")
	lines.append("Habitantes e setores")
	var folk=data.get("folk",[])
	if folk.is_empty():
		lines.append("Ninguém mais no vale agora.")
	for person in folk:
		if not person.get("alive",true):continue
		var mine=person.name==a.name
		lines.append("%s  ·  setor %s%s"%[person.name,person.get("cell","?"),"  ·  você" if mine else ""])
	return "\n".join(lines)

func fill_seek_buttons():
	var folk=data.get("folk",[])
	var y=448
	var shown=0
	for person in folk:
		if person.name==data.me.name or not person.get("alive",true):continue
		var who=str(person.name)
		button("Ir até %s  ·  %s"%[who,person.get("cell","?")],858,y,362,talk.bind("Vá até "+who),true)
		y+=46
		shown+=1
		if shown>=3:break
	if shown==0:
		label("Quando um amigo criar um habitante, o setor dele aparece aqui.",860,500,14,PALE)

func draw_atlas():
	if screen!="world" or data.get("me")==null:return
	var atlas=data.me.get("atlas",[])
	var font=ThemeDB.fallback_font
	for i in 9:
		draw_line(Vector2(i*192,0),Vector2(i*192,1536),Color("d7f0c433"),1)
		draw_line(Vector2(0,i*192),Vector2(1536,i*192),Color("d7f0c433"),1)
	for i in 64:
		var origin=Vector2((i%8)*192+8,(i/8)*192+18)
		var seen=i<atlas.size() and atlas[i].get("seen",false)
		if seen:
			draw_rect(Rect2((i%8)*192,(i/8)*192,192,192),Color("7dcea033"),true)
		if zoom<=1.15 or tab=="Mapa":
			draw_string(font,origin,"%s%d"%[char(97+i%8),i/8+1],0,-1,16,Color("fff4d9cc" if seen else "fff4d966"))
	var here=int(data.me.pos)
	draw_rect(Rect2(((here%64)/8)*192,((here/64)/8)*192,192,192),Color("ffcf7944"),false,2)
	if zoom<=1.15 or tab=="Mapa":
		for person in data.get("folk",[]):
			if not person.get("alive",true):continue
			var pos=int(person.pos)
			if underground(pos):continue
			var origin=Vector2(((pos%64)/8)*192+8,((pos/64)/8)*192+40)
			draw_string(font,origin,str(person.name),0,-1,14,Color("ffcf79ee" if person.name==data.me.name else "d7f0c4ee"))

func underground(i):
	if i<0 or i>=4096:return false
	var tile=int(data.tiles[i])
	return tile>=14 and tile<=19

func inside_view():
	return screen=="world" and follow and data.get("me")!=null and data.get("id")!=null and data.me.hp>0 and underground(int(data.me.pos))

var cave_shade:GradientTexture2D

func draw_interior(offset,z):
	draw_set_transform(Vector2.ZERO)
	draw_rect(Rect2(0,0,1280,720),Color("060911"))
	draw_set_transform(offset,0,Vector2(z,z))
	var here=int(data.me.pos)
	var center=positions.get(int(data.id),point(here))
	var things=[]
	for row in range(maxi(0,here/64-9),mini(64,here/64+10)):
		for col in range(maxi(0,here%64-9),mini(64,here%64+10)):
			var i=row*64+col
			if not underground(i):continue
			var p=point(i)
			var k=int(data.tiles[i])
			var seed_id=(i*37+row*11)%17
			var rect=Rect2(p-Vector2(12,12),Vector2(24,24))
			if k==14:
				draw_rect(rect,Color("121a29"))
				if i+64<4096 and int(data.tiles[i+64]) in [15,16,17,18,19]:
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
				if i==972:draw_string(ThemeDB.fallback_font,p+Vector2(0,11),"Saída",0,-1,10,GOLD)
			elif k in [17,18,19]:
				var tint=Color("ffc774") if k==17 else Color("46d7ec") if k==18 else Color("69ffbc")
				for j in 4:draw_circle(p+Vector2(0,-6),9+j*5,Color(tint,0.045+0.012*sin(elapsed*3+i)))
				things.append([p.y,p+Vector2(0,9),{17:"ore",18:"pool",19:"glowshroom"}[k],0.88])
				if k==19:
					for j in 4:
						var u=fposmod(elapsed*0.37+j*0.25,1)
						draw_circle(p+Vector2(sin(i+j+u*4)*9,-u*26),1,Color(tint,sin(u*PI)))
	for i in data.people.size():
		var cell=int(data.people[i][0])
		if data.people[i][2] and underground(cell):
			var p=positions.get(i,point(cell))
			things.append([p.y,p,"",i])
	things.sort_custom(func(a,b):return a[0]<b[0])
	for obj in things:
		var p=obj[1]
		if obj[2]=="":
			var id=int(obj[3])
			FX.person(self,p,id,p.distance_to(point(int(data.people[id][0])))>1)
		else:
			sprite(obj[2],p,obj[3])
			if obj[2]=="pool":
				var u=fposmod(elapsed*0.72+p.x,1)
				draw_arc(p-Vector2(0,8),2+7*u,0,PI,12,Color(0.55,0.94,1,1-u),1)
	draw_bursts(true)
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
	if z>0.8:FX.caption(self,data.me,light-Vector2(0,20*z+8))

func draw_bursts(inside=false):
	var origin=(Vector2(640,360)-cam*zoom).round()
	for b in bursts:
		if (b.kind=="mine")!=inside:continue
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
			var sz=tex.get_size()*0.85
			draw_texture_rect(tex,Rect2(p-Vector2(sz.x/2,sz.y-age*6),sz),false,Color(1,0.9,0.82,1.0-age))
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
	if data.get("me")!=null and underground(int(data.me.pos)):
		cam=positions.get(int(data.id),point(int(data.me.pos)))
	follow=true
	zoom=2.35

func toggle_window():
	get_window().mode=Window.MODE_WINDOWED if get_window().mode==Window.MODE_FULLSCREEN else Window.MODE_FULLSCREEN

const ICONS={"Fruta":"ico_fruta","Tora":"ico_tora","Fibra":"ico_fibra","Pedra":"ico_pedra","Tábua":"ico_tabua","Cabo":"ico_cabo","Carne":"ico_carne","Couro":"ico_couro","Lasca":"ico_lasca","Lenha":"ico_lenha","Metal":"ico_metal","Minério":"ico_minerio","Osso":"ico_osso","Faca":"ico_faca","Machado":"ico_machado","Picareta":"ico_picareta","Picareta de metal":"ico_picareta","Lança":"ico_lanca","Arco":"ico_arco","Martelo":"ico_martelo","Agulha de osso":"ico_agulha","Roupa de couro":"ico_roupa","Moeda":"ico_moeda"}

func stock_row(icon,title,qty,tint="fff4d9"):
	var box=PanelContainer.new()
	var style=StyleBoxFlat.new()
	style.bg_color=Color("16352e")
	style.set_corner_radius_all(4)
	style.content_margin_left=6
	style.content_margin_right=6
	style.content_margin_top=2
	style.content_margin_bottom=2
	box.add_theme_stylebox_override("panel",style)
	var row=HBoxContainer.new()
	row.add_theme_constant_override("separation",8)
	box.add_child(row)
	var pic=TextureRect.new()
	pic.texture=art.get(icon)
	pic.custom_minimum_size=Vector2(22,22)
	pic.expand_mode=TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode=TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	pic.texture_filter=CanvasItem.TEXTURE_FILTER_NEAREST
	row.add_child(pic)
	var name=Label.new()
	name.text=title
	name.size_flags_horizontal=Control.SIZE_EXPAND_FILL
	name.add_theme_font_size_override("font_size",14)
	name.add_theme_color_override("font_color",Color(tint))
	row.add_child(name)
	if str(qty)!="":
		var n=Label.new()
		n.text=str(qty)
		n.custom_minimum_size.x=28
		n.horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
		n.add_theme_font_size_override("font_size",14)
		n.add_theme_color_override("font_color",Color(GOLD if str(qty)!="0" else PALE))
		row.add_child(n)
	return box

func stock_head(text):
	var l=Label.new()
	l.text=text
	l.add_theme_font_size_override("font_size",12)
	l.add_theme_color_override("font_color",Color(GOLD))
	return l

func fill_stock(a):
	if stock==null:return
	var inventory=FX.inventory(a)
	var gear=FX.gear(a)
	if a.get("needle",false):gear.append("Agulha de osso")
	if a.get("clothes",false):gear.append("Roupa de couro")
	var house=a.get("business",{}).get("sites",[]).size()>=1
	var price=int(a.get("business",{}).get("price",0))
	var sig="%s|%s|%s|%s|%s|%s|%s|%s|%s"%[inventory,gear,a.get("hearth",false),a.get("fire",false),a.get("fire_fuel",0),a.get("furnace"),a.get("furnace_fuel",0),int(a.get("coins",0)),price]
	if sig==stock_sig and stock.get_child_count()>0:return
	stock_sig=sig
	for child in stock.get_children():child.queue_free()
	stock.add_child(stock_head("Bolso"))
	stock.add_child(stock_row("ico_moeda","Moeda",int(a.get("coins",0)),GOLD))
	if a.get("business",{}).get("sites",[]).size()>=5:
		stock.add_child(stock_row("ico_tabua","Preço da tábua",price if price>0 else "…",LIGHT if price>0 else PALE))
	var groups=[
		["Alimento",["Fruta","Carne"]],
		["Madeira e fibra",["Tora","Tábua","Cabo","Lenha","Lasca","Fibra"]],
		["Pedra e metal",["Pedra","Minério","Metal"]],
		["Caça",["Couro","Osso"]]
	]
	for group in groups:
		stock.add_child(stock_head(group[0]))
		for item in group[1]:
			var qty=int(inventory.get(item,0))
			stock.add_child(stock_row(ICONS.get(item,"ico_pedra"),item,qty,LIGHT if qty>0 else PALE))
	stock.add_child(stock_head("Equipamento"))
	if gear.is_empty():
		stock.add_child(stock_row("ico_faca","Nenhuma ferramenta","",PALE))
	for item in gear:
		stock.add_child(stock_row(ICONS.get(item,"ico_martelo"),item,""))
	stock.add_child(stock_head("Abrigo e oficina"))
	if a.get("hearth",false) or a.get("fire",false):
		var title="Lareira acesa" if house and a.get("fire",false) else ("Lareira apagada" if house else ("Fogueira acesa" if a.get("fire",false) else "Fogueira apagada"))
		var fuel=""
		if a.get("fire",false) and a.get("fire_fuel")!=null and int(a.get("fire_fuel"))>0:
			var left=int(a.get("fire_fuel"))
			fuel="%dh"%maxi(1,left/60) if left>=60 else "%d min"%left
		stock.add_child(stock_row("fireplace" if house else "campfire",title,fuel))
	else:
		stock.add_child(stock_row("campfire","Sem fogo","",PALE))
	if a.get("furnace")!=null:
		var lit=int(a.get("furnace_fuel",0))>0
		var furnace_fuel=""
		if lit:
			var furnace_left=int(a.get("furnace_fuel",0))
			furnace_fuel="%dh"%maxi(1,furnace_left/60) if furnace_left>=60 else "%d min"%furnace_left
		stock.add_child(stock_row("furnace","Fornalha acesa" if lit else "Fornalha apagada",furnace_fuel,LIGHT if lit else PALE))
	else:
		stock.add_child(stock_row("furnace","Sem fornalha","",PALE))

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
		if a.get("home")!=null and (a.get("hearth",false) or a.get("fire",false) or mounting or lighting):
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
	return {6:"hut",9:"house",10:"bench",11:"depot",12:"sawmill",13:"shop"}.get(int(k),"hut")

func building_scale(k):
	return {6:0.88,9:1.0,10:0.95,11:1.0,12:1.0,13:1.0}.get(int(k),0.88)

func building_title(k):
	return {6:"Cabana",9:"Casa de madeira",10:"Bancada",11:"Depósito",12:"Serraria manual",13:"Loja de madeira"}.get(int(k),"Construção")

func world_buildings():
	var list=data.get("buildings",[])
	if list.size():return list
	var out=[]
	if data.get("tiles",[]).size()!=4096:return out
	for i in 4096:
		var k=int(data.tiles[i])
		if k==6 or (k>=9 and k<=13):
			out.append({"pos":i,"kind":k,"builder":"","owner":"","work":""})
	return out

func world_from_screen(screen):
	var offset=(Vector2(640,360)-cam*zoom).round()
	return (screen-offset)/zoom

func pick_building(world):
	var best=null
	for b in world_buildings():
		var p=point(int(b.pos))
		var tex=art[building_art(b.kind)]
		var sz=tex.get_size()*building_scale(b.kind)
		var rect=Rect2(p-Vector2(sz.x/2.0,sz.y),sz).grow(4)
		if rect.has_point(world) and (best==null or p.y>=point(int(best.pos)).y):
			best=b
	return best

func fill_inspect():
	if inspect_pos<0 or not is_instance_valid(inspect_title):return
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
	if work!="":
		inspect_body.text+="\n\nConstruindo agora   ·   "+work
	if int(found.kind)==6 and work!="":
		inspect_body.text+="\nA cabana está sendo elevada a casa de madeira."

func close_inspect():
	inspect_pos=-1
	if screen=="world":build()

func inspect_click(screen):
	if inside_view():return
	var hit=pick_building(world_from_screen(screen))
	if hit==null:
		if inspect_pos>=0:close_inspect()
		return
	inspect_pos=int(hit.pos)
	tab=""
	build()

func worker():
	if data.get("me")==null:return null
	return data.me

func chopping_tree(at):
	var a=worker()
	if a==null or not FX.busy(a):return false
	if str(a.action)!="Coletando":return false
	return at.distance_to(point(int(a.pos)))<8 and int(data.tiles[int(a.pos)])==3

func draw_works():
	if data.get("tiles",[]).size()!=4096:return
	var origin=(Vector2(640,360)-cam*zoom).round()
	draw_set_transform(origin,0,Vector2(zoom,zoom))
	var a=worker()
	if a!=null and FX.busy(a) and (str(a.action).begins_with("Construindo") or str(a.action)=="Erguendo abrigo"):
		var site=int(a.pos)
		var plot=a.get("business",{}).get("plot",null)
		if plot!=null:site=int(plot)
		var done=0.35
		if int(a.get("duration",0))>0:done=1.0-float(a.get("wait",0))/float(a.duration)
		scaffold(point(site),done,str(a.action))
	for b in world_buildings():
		if str(b.get("work",""))=="":continue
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
	var origin=(Vector2(640,360)-cam*zoom).round()
	draw_set_transform(origin,0,Vector2(zoom,zoom))
	var i=int(data.id)
	var p=positions.get(i,point(int(a.pos)))
	p.y-=sin(elapsed*3)*0.45
	FX.person(self,p,i,false)

func draw_action():
	draw_hearths()

func _unhandled_input(e):
	if e is InputEventKey and e.pressed:
		if e.keycode==KEY_F11:toggle_window()
		if e.keycode==KEY_ESCAPE:
			if inspect_pos>=0 and screen=="world":close_inspect()
			elif tab!="" and screen=="world":show_tab("")
			else:back()
	if screen!="world":return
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
			follow=false
			cam=(cam-e.relative/zoom).clamp(Vector2.ZERO,Vector2(1536,1536))
	if e is InputEventScreenDrag:
		if e.position.distance_to(press_at)>10:panning=true
		if panning:
			follow=false
			cam=(cam-e.relative/zoom).clamp(Vector2.ZERO,Vector2(1536,1536))
	if e is InputEventMouseButton and e.pressed and e.button_index in [4,5]:
		zoom=clampf(zoom*(1.16 if e.button_index==4 else 0.86),0.39,5)
	if e is InputEventMagnifyGesture:
		zoom=clampf(zoom*e.factor,0.39,5)








