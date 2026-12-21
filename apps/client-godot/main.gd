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
var demo := false
var subject := 0
var data := {}
var art := {}
var positions := {}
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
	for n in ["vale","tree0","tree1","tree2","fruit","stone","reed","hut","animal0","animal1","person0","person1","person2","person3"]:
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

func connect_local():
	ws=WebSocketPeer.new()
	ws.inbound_buffer_size=2097152
	ws.connect_to_url("ws://127.0.0.1:17343" if OS.has_environment("NEXORIA_TEST") else "ws://127.0.0.1:17342")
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
			send({"op":"Hello","key":key,"demo":demo})
		while ws.get_available_packet_count()>0:
			var packet=JSON.parse_string(ws.get_packet().get_string_from_utf8())
			waiting=false
			if packet is Dictionary and packet.demo==demo:
				if demo:
					packet.me=packet.subjects[subject]
					packet.id=subject
				var changed=data.is_empty() or (data.me==null)!=(packet.me==null) or (packet.me!=null and data.me!=null and (data.me.hp>0)!=(packet.me.hp>0))
				track(packet)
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
		status.text="Reconectando ao servidor local…"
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
	if data.is_empty():return
	for i in 145:
		var y=fmod(i*63.7+elapsed*4,1536)
		var v=y/24-0.5
		var x=(35.5+6*sin(v/6)+2*cos(v/3.7))*24+sin(i*16.4)*48
		draw_line(Vector2(x,y),Vector2(x+3+sin(i+elapsed)*3,y),Color("bafaff87"),1)
	var near=Rect2(-offset/z,Vector2(1280,720)/z).grow(90)
	var objects=[]
	for i in 4096:
		var k=int(data.tiles[i])
		if k<2:continue
		var p=point(i)
		if not near.has_point(p):continue
		var n=["","","fruit","tree"+str((i*17+i/64)%3),"stone","reed","hut","reed","fruit"][k]
		objects.append([p.y,p,n,0.72+(i%7)*0.05 if k==3 else 0.88])
	for i in data.animals.size():
		if data.animals[i]==4096:continue
		var p=positions.get(data.people.size()+i,point(data.animals[i]))
		objects.append([p.y,p,"animal1" if i==0 else "animal0",1.0 if i==0 else 0.62])
	for i in data.people.size():
		if not data.people[i][2]:continue
		var p=positions.get(i,point(data.people[i][0]))
		var moving=p.distance_to(point(data.people[i][0]))>1
		p.y-=abs(sin(elapsed*12))*2 if moving else sin(elapsed*3)*0.45
		objects.append([p.y,p,"person"+str(int(data.people[i][1])),1.0,i,moving])
	objects.sort_custom(func(a,b):return a[0]<b[0])
	for o in objects:
		var alpha=1.0
		if o[2].begins_with("tree") or o[2]=="hut":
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
	draw_set_transform(Vector2.ZERO)
	if data.get("weather",[false])[0]:
		for i in 158:
			var drop=Vector2(fposmod(i*237-elapsed*95,1280),fposmod(i*137+elapsed*435,720))
			draw_line(drop,drop+Vector2(-3,10),Color("b5e6ee86"),1)
	var night=clampf(-sin((data.tick/1440.0+0.08)*TAU)*0.46,0,0.46)
	draw_rect(Rect2(0,0,1280,720),Color(0.035,0.07,0.26,night))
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
		panel(70,112,402,485)
		label("N E X O R I A     /     01",106,149,15,GOLD)
		label(ProjectSettings.get_setting("application/config/name"),104,183,52)
		label("Vale das Águas",107,258,24,PALE)
		label("Uma vida autônoma. Acompanhe suas\nescolhas e converse pelo caminho.",107,310,16)
		button("Continuar" if data.get("me")!=null else "Criar habitante",106,393,330,func():
			if data.get("me")!=null: open_world()
			else:
				screen="create"
				build(),true)
		button("Sociedade experimental",106,448,330,func():
			demo=true
			data={}
			positions.clear()
			connect_local())
		button("Tela cheia   ·   F11",106,503,330,toggle_window)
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
		panel(125,624,1030,64)
		var x=136
		for n in ["Conversa","Diário","Pessoa","Ciência","Relações"]:
			button(n,x,634,120,show_tab.bind(n),tab==n)
			x+=127
		button("Mapa",x,634,100,map_view)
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
	stats.text="%s   ·   %d anos     ♥  %d%%\nFome %d%%     Sede %d%%     Energia %d%%\n%s"%[a.name,a.life.age,a.hp,a.hunger,a.thirst,a.energy,FX.describe(a,data.tiles) if a.hp>0 else "Fim da vida · "+a.action]
	reason.text=a.life.cause
	clock_label.text="DIA %02d     %02d:%02d      •   Conectado\n%s"%[1+t/1440,t/60%24,t%60,"Demo 2×   ·   12 habitantes sintéticos" if demo else ("Chuva" if data.weather[0] else "Vale das Águas")+"   ·   %d °C"%data.weather[1]]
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

func map_view():
	follow=false
	cam=Vector2(768,768)
	zoom=0.39
	show_tab("")

func recenter():
	follow=true
	zoom=2.35

func toggle_window():
	get_window().mode=Window.MODE_WINDOWED if get_window().mode==Window.MODE_FULLSCREEN else Window.MODE_FULLSCREEN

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
	if e is InputEventMouseButton and e.pressed and e.button_index in [4,5]:
		zoom=clampf(zoom*(1.16 if e.button_index==4 else 0.86),0.39,5)








