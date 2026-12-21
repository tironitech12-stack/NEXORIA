extends Node2D
const Life=preload("res://life.gd")
var identity={"points":[2,2,2,2,2,2,2,2,2,2,2,2],"goal":0,"value":0,"belief":""}
var reason:Label

const Custom=preload("res://custom.gd")
var features=[0,0,0,1,1,1]
var model=""
var personality=""

const FX=preload("res://effects.gd")
var stock: Label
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
	if not diff.is_empty():
		feedback_text="   ".join(diff)
		feedback_until=elapsed+3.5

var ws := WebSocketPeer.new()
var key := ""
var room := "LOCAL"
var join_code := ""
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
const GOLD="ffcf79"
const LIGHT="fff4d9"
const PALE="b2d6be"
const PROFILES=["Inventivo","Cauteloso","Coletor"]

func _ready():
	texture_filter=CanvasItem.TEXTURE_FILTER_NEAREST
	for n in ["vale","tree0","tree1","tree2","tree3","tree4","tree5","stump","fruit","berry","stone","reed","fern","flower","mushroom","bush","hut","animal0","animal1","animal2","animal3","animal4","animal5","person0","person1","person2","person3","cave","rock","ore","pool","glowshroom","crystal"]:
		art[n]=load("res://art/"+n+".png")
	add_child(ui)
	if FileAccess.file_exists("user://local.key"):
		key=FileAccess.get_file_as_string("user://local.key").strip_edges()
	if key.length()!=64:
		key=Crypto.new().generate_random_bytes(32).hex_encode()
		var file=FileAccess.open("user://local.key",FileAccess.WRITE)
		file.store_string(key)
	if FileAccess.file_exists("user://room.code"):
		room=FileAccess.get_file_as_string("user://room.code").strip_edges().to_upper()
	if room.is_empty():
		room="LOCAL"
	smoke="--smoke" in OS.get_cmdline_user_args()
	if smoke or OS.has_environment("NEXORIA_TEST"):
		room="LOCAL"
	demo=smoke
	build()
	connect_local()

func server_url():
	if OS.has_feature("web"):
		var override=str(JavaScriptBridge.eval("new URLSearchParams(window.location.search).get('server')||''"))
		if override!="":
			return override
		var host=str(JavaScriptBridge.eval("window.location.host"))
		var https=str(JavaScriptBridge.eval("window.location.protocol"))=="https:"
		return ("wss://" if https else "ws://")+host
	if OS.has_environment("NEXORIA_WS"):
		return OS.get_environment("NEXORIA_WS")
	return "ws://127.0.0.1:17343" if OS.has_environment("NEXORIA_TEST") else "ws://127.0.0.1:17342"

func remember_room(code):
	room=code.strip_edges().to_upper()
	if room.is_empty():
		room="LOCAL"
	var file=FileAccess.open("user://room.code",FileAccess.WRITE)
	file.store_string(room)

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
			send({"op":"Hello","key":key,"demo":demo,"room":room})
		while ws.get_available_packet_count()>0:
			var packet=JSON.parse_string(ws.get_packet().get_string_from_utf8())
			waiting=false
			if packet is Dictionary and packet.demo==demo:
				if packet.get("created","")!="":
					remember_room(str(packet.created))
					data={}
					positions.clear()
					send({"op":"Hello","key":key,"demo":false,"room":room})
					screen="create"
					build()
					continue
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
	draw_atlas()
	for i in 145:
		var y=fmod(i*63.7+elapsed*4,1536)
		var v=y/24-0.5
		var x=(35.5+6*sin(v/6)+2*cos(v/3.7))*24+sin(i*16.4)*48
		draw_line(Vector2(x,y),Vector2(x+3+sin(i+elapsed)*3,y),Color("bafaff87"),1)
	var near=Rect2(-offset/z,Vector2(1280,720)/z).grow(90)
	draw_ground(near)
	var objects=[]
	for i in 4096:
		var k=int(data.tiles[i])
		var p=point(i)
		if not near.has_point(p):continue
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
		elif k==14:n="rock";s=0.95
		elif k==16:n="cave";s=1.15
		elif k==17:n="ore";s=0.9
		elif k==18:n="pool";s=1.0
		elif k==19:n="glowshroom";s=0.85
		elif k==15:
			if (i*11)%5==0:n="crystal";s=0.7
			else:continue
		elif k>=6:n="hut";s=1.05 if k>=9 else 0.88
		objects.append([p.y,p,n,s])
	for i in data.animals.size():
		if data.animals[i]==4096:continue
		var p=positions.get(data.people.size()+i,point(data.animals[i]))
		p.y-=abs(sin(elapsed*8+i))*1.4
		var n=animal_name(i)
		objects.append([p.y,p,n,1.05 if n=="animal1" else (0.95 if n=="animal2" else 0.82)])
	for i in data.people.size():
		if not data.people[i][2]:continue
		var p=positions.get(i,point(data.people[i][0]))
		var moving=p.distance_to(point(data.people[i][0]))>1
		p.y-=abs(sin(elapsed*12))*2 if moving else sin(elapsed*3)*0.45
		objects.append([p.y,p,"person"+str(int(data.people[i][1])),1.0,i,moving])
	objects.sort_custom(func(a,b):return a[0]<b[0])
	for o in objects:
		var alpha=1.0
		if o[2].begins_with("tree") or o[2]=="hut" or o[2]=="cave":
			for i in data.people.size():
				var diff=o[1]-positions.get(i,Vector2.ZERO)
				if abs(diff.x)<22 and diff.y>=0 and diff.y<67:alpha=0.20
		if o.size()==6:
			FX.person(self,o[1],o[4],o[5])
		elif alpha<1:
			var tex=art[o[2]]
			var sz=tex.get_size()*o[3]
			draw_texture_rect(tex,Rect2(o[1]-Vector2(sz.x/2,sz.y),sz),false,Color(1,1,1,alpha))
		else:sprite(o[2],o[1],o[3])
	draw_bursts()
	draw_set_transform(Vector2.ZERO)
	if data.get("weather",[false])[0]:
		for i in 158:
			var drop=Vector2(fposmod(i*237-elapsed*95,1280),fposmod(i*137+elapsed*435,720))
			draw_line(drop,drop+Vector2(-3,10),Color("b5e6ee86"),1)
	var night=clampf(-sin((data.tick/1440.0+0.08)*TAU)*0.46,0,0.46)
	draw_rect(Rect2(0,0,1280,720),Color(0.035,0.07,0.26,night))
	draw_cave_light(offset,z)
	if screen=="world" and data.me!=null and data.me.hp>0:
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

func enter_room(code):
	remember_room(code)
	demo=false
	data={}
	positions.clear()
	screen="menu"
	connect_local()
	build()

func leave_room():
	enter_room("LOCAL")

func open_world():
	screen="world"
	follow=true
	tab=""
	if data.me!=null:cam=point(data.me.pos)
	build()

func show_tab(n):
	tab="" if tab==n else n
	page=0
	build()

func build():
	for c in ui.get_children():c.queue_free()
	status=label("",32,684,15,GOLD)
	if screen=="menu":
		panel(70,48,520,624)
		label("N E X O R I A     /     01",106,72,15,GOLD)
		label(ProjectSettings.get_setting("application/config/name"),104,104,48)
		label("Vale das Águas",107,168,24,PALE)
		label("Jogue no navegador ou no celular.\nCrie uma sala e mande o código aos amigos.",107,214,16)
		label("Sala atual   ·   "+("mundo local" if room=="LOCAL" else room),107,278,16,GOLD)
		button("Continuar" if data.get("me")!=null else "Criar habitante",106,318,448,func():
			if data.get("me")!=null: open_world()
			else:
				screen="create"
				build(),true)
		button("Criar sala com amigos",106,370,448,func():
			send({"op":"CreateRoom"}))
		entry=field(106,424,250,"Código da sala")
		entry.max_length=8
		entry.text=join_code
		entry.text_changed.connect(func(s):join_code=s)
		entry.text_submitted.connect(func(s):enter_room(s))
		button("Entrar",366,424,188,func():enter_room(join_code),true)
		button("Sociedade experimental",106,478,448,func():
			demo=true
			data={}
			positions.clear()
			connect_local())
		if room!="LOCAL":
			button("Voltar ao mundo local",106,530,448,leave_room)
		else:
			button("Tela cheia   ·   F11",106,530,448,toggle_window)
		label("No celular, gire a tela e use o dedo para mover o mapa.",107,590,14,PALE)
	elif screen=="create":
		Custom.create(self)
	else:
		panel(20,18,409,126)
		stats=label("",40,26,17)
		reason=label("",40,113,14,PALE)
		panel(20,154,300,453)
		label("RECURSOS  /  EQUIPAMENTO",40,170,15,GOLD)
		var inventory_scroll=ScrollContainer.new()
		inventory_scroll.position=Vector2(40,203)
		inventory_scroll.size=Vector2(265,238)
		ui.add_child(inventory_scroll)
		stock=Label.new()
		stock.custom_minimum_size.x=237
		stock.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		stock.add_theme_color_override("font_color",Color(LIGHT))
		inventory_scroll.add_child(stock)
		project_label=label("",40,457,16,PALE)
		feedback=label("",40,522,15,GOLD)
		feedback.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		feedback.size=Vector2(255,75)
		panel(943,18,317,80)
		clock_label=label("",963,32,16,GOLD)
		button("+",1210,110,50,func():
			zoom=clampf(zoom*1.16,0.39,5))
		button("−",1210,160,50,func():
			zoom=clampf(zoom*0.86,0.39,5))
		if data.get("invite",null)!=null:
			button("Copiar código "+str(data.invite),943,214,317,copy_invite)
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
			scroll.size=Vector2(375,334)
			ui.add_child(scroll)
			body=Label.new()
			body.custom_minimum_size.x=350
			body.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
			body.add_theme_color_override("font_color",Color(LIGHT))
			scroll.add_child(body)
			if tab=="Conversa" and not demo and data.me.hp>0:
				entry=field(858,543,279,"Escreva um conselho…")
				entry.text_submitted.connect(talk)
				button("Enviar",1144,543,96,func():talk(entry.text),true)
				entry.grab_focus()
			if tab=="Pessoa" and not demo:
				Custom.models(self,858,544,360,true)
			if tab=="Memórias":
				button("Voltar ao diário",858,544,362,show_tab.bind("Diário"))
			if tab=="Diário":
				button("Memórias",1038,124,140,show_tab.bind("Memórias"))
				button("Recentes",858,544,160,flip.bind(-1))
				button("Anteriores",1030,544,200,flip.bind(1))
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
		entry.clear()

func refresh():
	if ready_ws and (status.text.begins_with("Reconectando") or (status.text.begins_with("Simulação pausada") and not data.get("paused",false))):status.text=""
	if screen!="world" or data.get("me")==null:return
	var a=data.me
	var t=int(data.tick)
	var inventory=FX.inventory(a)
	var rows=[]
	for item in inventory:rows.append("%d   %s"%[inventory[item],item])
	var equipment=FX.gear(a)
	rows.append("\nFerramentas  ·  %d"%equipment.size())
	rows.append("  /  ".join(equipment) if equipment.size() else "Nenhuma descoberta")
	stock.text="\n".join(rows)
	var project=FX.project(a)
	project_label.text=project[0]+"\n"+project[1]
	feedback.text=feedback_text if elapsed<feedback_until else ("Cabana construída" if a.home!=null else "Sem abrigo")
	if a.floor and elapsed>=feedback_until:feedback.text="Cabana com assoalho"
	var cell="%s%d"%[char(97+(int(a.pos)%64)/8),(int(a.pos)/64)/8+1]
	stats.text="%s   ·   %d anos     ♥  %d%%\nFome %d%%     Sede %d%%     Energia %d%%\n%s   ·   célula %s"%[a.name,a.life.age,a.hp,a.hunger,a.thirst,a.energy,FX.describe(a,data.tiles) if a.hp>0 else "Fim da vida · "+a.action,cell]
	reason.text=a.life.cause
	clock_label.text="DIA %02d     %02d:%02d      •   Conectado\n%s"%[1+t/1440,t/60%24,t%60,"Demo 2×   ·   12 habitantes sintéticos" if demo else (("Sala "+str(data.get("invite",room))+"   ·   ") if data.get("invite",null)!=null else "")+("Chuva" if data.weather[0] else "Vale das Águas")+"   ·   %d °C"%data.weather[1]]
	match tab:
		"Conversa":
			var info="IA local"
			if a.model!="":
				info=a.model+"   ·   "+data.get("ai_status","Sem chave nesta sessão. Conecte em Pessoa → Editar IA.")
			body.text=info+"\n\n"
			var messages=a.chat.duplicate()
			if data.get("chat_pending",false) and not messages.is_empty():
				messages[0]=messages[0].get_slice("\n",0)+"\nAguardando resposta de "+a.model+"…"
			body.text+="A demo é apenas para observação." if demo else ("Pergunte sobre fome, água ou abrigo." if messages.is_empty() else "\n\n".join(messages))
		"Memórias":body.text=Life.memories(a)
		"Diário":body.text="\n\n".join(a.log.slice(page*12,page*12+12))
		"Pessoa":
			body.text="Perfil   ·   "+PROFILES[int(a.profile)]+"\n\n"+a.action+"\n"
			body.text+="\n"+Life.describe(a)+"\n"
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
			body.text="Encontros e confiança\n\n" if a.ties.size() else "Ainda não encontrou outra pessoa."
			if a.life.partners.size():body.text+="Parcerias · "+", ".join(a.life.partners)+"\n"
			for n in a.ties:body.text+=n+"    ·    "+str(int(a.ties[n]))+"\n"
		"Mapa":
			body.text=atlas_text(a)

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
	return "\n".join(lines)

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

func draw_ground(near):
	for i in 4096:
		var k=int(data.tiles[i])
		if k<14:continue
		var p=point(i)
		if not near.has_point(p):continue
		var col=Color("1a1d22") if k==14 else Color("2a2420") if k==18 else Color("3a342c")
		draw_rect(Rect2(p-Vector2(12,12),Vector2(24,24)),col)
		if k==15 or k==16:
			draw_rect(Rect2(p-Vector2(10,10),Vector2(20,20)),Color("4a4338"))

func draw_bursts():
	var origin=(Vector2(640,360)-cam*zoom).round()
	for b in bursts:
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
		else:
			for j in 9:
				var dust=p+Vector2(sin(j+age*6)*age*18,-age*20+j)
				draw_rect(Rect2(dust,Vector2(2,2)),Color("e0cc96"))
	bursts=bursts.filter(func(b):return elapsed-b.t<1.35)

func draw_cave_light(offset,z):
	if data.get("me")==null:return
	var tile=int(data.tiles[int(data.me.pos)])
	if tile<14:return
	var pos=positions.get(int(data.id),point(data.me.pos))*z+offset
	draw_rect(Rect2(0,0,1280,720),Color(0.02,0.02,0.04,0.55))
	draw_circle(pos+Vector2(0,-10*z),78*z,Color(1.0,0.82,0.45,0.10))
	draw_circle(pos+Vector2(0,-10*z),42*z,Color(1.0,0.88,0.55,0.08))

func map_view():
	follow=false
	cam=Vector2(768,768)
	zoom=0.39

func recenter():
	follow=true
	zoom=2.35

func toggle_window():
	get_window().mode=Window.MODE_WINDOWED if get_window().mode==Window.MODE_FULLSCREEN else Window.MODE_FULLSCREEN

func copy_invite():
	var code=str(data.get("invite",room))
	DisplayServer.clipboard_set(code)
	if OS.has_feature("web"):
		JavaScriptBridge.eval("navigator.clipboard&&navigator.clipboard.writeText(%s)"%JSON.stringify(code))
	status.text="Código copiado · "+code

func _unhandled_input(e):
	if e is InputEventKey and e.pressed:
		if e.keycode==KEY_F11:toggle_window()
		if e.keycode==KEY_ESCAPE:
			if tab!="" and screen=="world":show_tab("")
			else:back()
	if screen!="world":return
	if e is InputEventMouseMotion and e.button_mask&MOUSE_BUTTON_MASK_LEFT:
		follow=false
		cam=(cam-e.relative/zoom).clamp(Vector2.ZERO,Vector2(1536,1536))
	if e is InputEventScreenDrag:
		follow=false
		cam=(cam-e.relative/zoom).clamp(Vector2.ZERO,Vector2(1536,1536))
	if e is InputEventMouseButton and e.pressed and e.button_index in [4,5]:
		zoom=clampf(zoom*(1.16 if e.button_index==4 else 0.86),0.39,5)
	if e is InputEventMagnifyGesture:
		zoom=clampf(zoom*e.factor,0.39,5)








