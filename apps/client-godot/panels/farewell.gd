extends Control
# Despedida de quem morreu: última página do diário e um único caminho, criar outra pessoa.
const T=preload("res://theme.gd")
const PAGE=Vector2(520,0)
const WEIGHTS=[["Família",6],["Nasci",6],["Casa de madeira",5],["Obra",5],["Projeto",4],["Descobri",5],["Aprendi",4],["abrigo",4],["Abrigo",4],["parceria",4],["Combinamos",3],["Conheci",3],["Forjei",3],["Fundi",3],["Colheita",2],["caverna",2],["Ensinei",2]]
var dim
var page
var stack
var scroll
var go

func setup(game,next):
	mouse_filter=MOUSE_FILTER_STOP
	dim=T.put(self,ColorRect.new(),0,0,10,10)
	dim.color=Color("0b0f12cc")
	dim.mouse_filter=MOUSE_FILTER_IGNORE
	page=T.put(self,Panel.new(),0,0,520,440)
	page.add_theme_stylebox_override("panel",T.frame(T.PAPER,"c59760"))
	page.draw.connect(margin_line)
	scroll=T.put(page,ScrollContainer.new(),34,14,460,360)
	scroll.horizontal_scroll_mode=ScrollContainer.SCROLL_MODE_DISABLED
	stack=VBoxContainer.new()
	stack.size_flags_horizontal=SIZE_EXPAND_FILL
	stack.add_theme_constant_override("separation",4)
	scroll.add_child(stack)
	var a=game.data.me
	var top=HBoxContainer.new()
	top.add_theme_constant_override("separation",14)
	stack.add_child(top)
	var pic=T.picture(top,game.hud.portrait.texture,0,0,44,58)
	pic.custom_minimum_size=Vector2(44,58)
	pic.modulate=Color(.86,.8,.74)
	var names=VBoxContainer.new()
	names.size_flags_horizontal=SIZE_EXPAND_FILL
	names.alignment=BoxContainer.ALIGNMENT_CENTER
	names.add_theme_constant_override("separation",0)
	top.add_child(names)
	line(names,str(a.name),26,T.RED)
	line(names,lived(a,game.data),16,"7a5a3a")
	gap(stack)
	line(stack,cause(a,game),18,T.WOOD)
	var marks=milestones(a,game)
	if not marks.is_empty():
		gap(stack)
		line(stack,"O que ficou no diário",17,T.RED)
		for m in marks:line(stack,"Dia %d  ·  %s"%[int(m[0])/1440+1,brief(str(m[2]))],16,T.WOOD)
	gap(stack)
	line(stack,"O vale segue. Esta vida não volta.",15,"7a5a3a")
	go=T.button(page,"Criar outro personagem",0,0,300,46,next)
	go.add_theme_font_size_override("font_size",17)
	if not Prefs.reduced:
		modulate.a=0
		create_tween().tween_property(self,"modulate:a",1.0,.6)

func line(parent,text,sz,color):
	var l=Label.new()
	l.text=text
	l.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal=SIZE_EXPAND_FILL
	l.add_theme_font_size_override("font_size",sz)
	l.add_theme_color_override("font_color",Color(color))
	parent.add_child(l)

static func brief(text):
	text=text.get_slice(". ",0).get_slice("\n",0).trim_suffix(".")
	return text if text.length()<=90 else text.left(88).strip_edges()+"…"

func gap(parent):
	var g=Control.new()
	g.set_meta("gap",true)
	parent.add_child(g)

func margin_line():
	page.draw_rect(Rect2(22,3,1,page.size.y-6),Color("952f2670"))
	for y in range(20,int(page.size.y)-12,26):page.draw_rect(Rect2(8,y,6,6),Color("c59760"))

func fit(room):
	size=room
	# O escuro vai além da área segura do celular.
	dim.position=-room
	dim.size=room*3
	# Em tela baixa o texto fica mais junto, para caber sem rolar.
	var low=room.y<480
	stack.add_theme_constant_override("separation",0 if low else 4)
	for g in stack.get_children():
		if g.has_meta("gap"):g.custom_minimum_size.y=3 if low else 8
	var wide=minf(PAGE.x,room.x-24)
	scroll.size.x=wide-60
	stack.size.x=wide-60
	var tall=minf(stack.get_combined_minimum_size().y+94,minf(560,room.y-20))
	page.size=Vector2(wide,tall)
	page.position=((room-page.size)/2).round()
	scroll.size=Vector2(wide-60,tall-84)
	go.position=Vector2(round((wide-300)/2),tall-60)
	if not get_tree().process_frame.is_connected(settle):get_tree().process_frame.connect(settle,CONNECT_ONE_SHOT)

# Texto com quebra só sabe a própria altura depois de um quadro na largura certa.
var settled=Vector2.ZERO
func settle():
	if not is_inside_tree() or settled==size:return
	settled=size
	fit(size)

static func death_tick(a,data):
	for m in a.life.get("milestones",[]):
		if "Fim da vida" in str(m[2]):return int(m[0])
	for e in data.get("plots",{}).get("events",[]):
		if e.target==a.name and e.ok and e.act in ["matar","vingar"]:return int(e.at)
	return int(data.get("tick",0))

static func lived(a,data):
	var days=maxi(0,death_tick(a,data)-int(a.get("born",0)))/1440+1
	return "Viveu %d dia%s no vale."%[days,"" if days==1 else "s"]

static func cause(a,game):
	var f=game.data.folk[int(game.data.id)]
	var gone="Foi morta" if int(a.get("sex",0))==1 else "Foi morto"
	if game.plots.killer(f)!="":return "%s por %s."%[gone,game.plots.killer(f)]
	if game.plots.veiled.has(a.name) or str(a.action)=="Morte violenta":return gone+". Ninguém sabe por quem."
	return {"Doença":"Morreu de uma infecção que não sarou.","Desidratação":"Morreu de sede.","Inanição":"Morreu de fome.","Velhice":"Morreu de velhice."}.get(str(a.action),"A causa não ficou registrada.")

# Até quatro marcos, dos mais importantes, em ordem de data. Não revela autor desconhecido.
static func milestones(a,game):
	var hidden=str(a.life.get("shade",{}).get("slain_by","")) if game.plots.veiled.has(a.name) else ""
	var best=[]
	var known={}
	for m in a.life.get("milestones",[]):
		var text=str(m[2])
		if "Fim da vida" in text or known.has(text) or hidden!="" and hidden in text:continue
		known[text]=true
		var weight=1
		var talk=text.begins_with("Conversei") or text.begins_with("Falei") # a conversa inteira não cabe aqui
		for w in WEIGHTS:
			if not talk and w[0] in text:weight=maxi(weight,w[1])
		best.append([weight,m])
	best.sort_custom(func(x,y):return x[0]>y[0] if x[0]!=y[0] else x[1][0]<y[1][0])
	var out=best.slice(0,4).map(func(b):return b[1])
	out.sort_custom(func(x,y):return x[0]<y[0])
	return out
