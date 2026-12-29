extends Panel
const T=preload("res://theme.gd")
const Touch=preload("res://touch.gd")
const Book=preload("res://panels/science.gd")
const Gossip=preload("res://panels/gossip.gd")
const SECRET="Em segredo · "
var game
var tab
var book
var body
var heading
var sheet
var recipient
var signature
var scroll
var footer
var feet=[]
var search
var found
var roster=false
var last_hits=[]
var top=54

func setup(c):
	game=c
	tab=c.tab
	var journal=tab in ["Diário","Memórias"]
	var chat=tab=="Conversa"
	var person=tab=="Pessoa"
	var inspect=c.inspect_pos>=0 or c.inspect_who>=0
	banner=T.put(self,Panel.new(),7,7,250,40)
	banner.add_theme_stylebox_override("panel",T.frame("305841" if person else "663823"))
	heading=T.label(banner,"Habitante" if c.inspect_who>=0 else ("Construção" if inspect else tab),10,0,124 if journal else 160,40,T.GOLD,19)
	c.hud.folds.side.attach(self,banner)
	c.hud.folds.side.corner.position=Vector2(173,4)
	T.button(banner,"×",210,4,35,32,c.close_inspect if inspect else c.show_tab.bind(""),"Fechar (Esc)")
	if Touch.on():
		# Recolher e fechar com 44 de largura, para o dedo.
		c.hud.folds.side.corner.position.x=157
		c.hud.folds.side.corner.size.x=43
		banner.get_child(-1).position.x=204
		banner.get_child(-1).size.x=43
		for b in [banner.get_child(-1),c.hud.folds.side.corner]:
			b.position.y=0
			b.size.y=40
		heading.size.x=70 if tab=="Diário" else 140
		if tab=="Diário":heading.add_theme_font_size_override("font_size",15)
	if tab=="Diário":
		heading.text="Decisões" if c.decision_log else "Diário"
		var toggle=T.button(banner,"Diário" if c.decision_log else "Decisões",95,4,76,32,toggle_log)
		toggle.add_theme_font_size_override("font_size",13)
		if Touch.on():toggle.position.x=78
	elif tab in ["Relações","Boatos"]:
		# Boatos divide a página com Relações, como Diário e Decisões: nenhum botão novo no rodapé.
		var other="Boatos" if tab=="Relações" else "Relações"
		var turn=T.button(banner,other,95,4,76,32,c.show_tab.bind(other))
		turn.add_theme_font_size_override("font_size",13)
		heading.size.x=84
		if Touch.on():
			turn.position.x=78
			heading.size.x=70
			heading.add_theme_font_size_override("font_size",15)
	elif journal:T.picture(banner,T.icon(6),136,3,34,34)
	footer=(107 if Touch.on() else 99) if chat else (54 if person or journal else 10)
	if tab=="Relações":
		top=94
		search=T.put(self,LineEdit.new(),8,52,181,38)
		var all_people=T.button(self,"Todos",192,52,64,38,func():
			roster=not roster
			search.clear()
			look_for(""))
		all_people.add_theme_font_size_override("font_size",14)
		all_people.tooltip_text="Mostrar ou ocultar a lista de habitantes"
		search.placeholder_text="Buscar no vale (F)"
		if Touch.on():
			top=102
			search.placeholder_text="Buscar no vale"
			search.size.y=44
			all_people.size.y=44
		search.max_length=40
		search.clear_button_enabled=true
		search.text_changed.connect(look_for)
		search.text_submitted.connect(func(_t):
			if found.visible and found.get_child_count()>0 and found.get_child(0) is Button:found.get_child(0).pressed.emit())
	right=banner.get_children().filter(func(n):return n is Button)
	sheet=T.put(self,Panel.new(),8,top,248,100)
	sheet.add_theme_stylebox_override("panel",T.frame(T.PAPER,"c59760"))
	if journal:sheet.draw.connect(lines)
	scroll=T.put(sheet,ScrollContainer.new(),8,6,232,88)
	scroll.horizontal_scroll_mode=ScrollContainer.SCROLL_MODE_DISABLED
	stack=VBoxContainer.new()
	stack.custom_minimum_size.x=216
	scroll.add_child(stack)
	if person:
		var pic=T.picture(stack,c.hud.portrait.texture,0,0,52,66)
		pic.custom_minimum_size.y=66
		stack.add_child(preload("res://wardrobe.gd").entry(c))
		foot(T.button(self,"Editar IA e personalidade",10,0,244,38,edit_ai),46).disabled=c.demo
	if search!=null:
		found=VBoxContainer.new()
		found.hide()
		stack.add_child(found)
	if tab=="Ciência":
		book=Book.new()
		stack.add_child(book)
	if tab=="Boatos":
		book=Gossip.new()
		stack.add_child(book)
	body=RichTextLabel.new()
	body.fit_content=true
	body.scroll_active=false
	body.custom_minimum_size.x=216
	body.add_theme_color_override("default_color",Color(T.WOOD))
	body.add_theme_font_size_override("normal_font_size",17)
	body.add_theme_constant_override("line_separation",3)
	body.selection_enabled=true
	stack.add_child(body)
	body.visible=tab!="Boatos"
	c.body=body
	if inspect:
		c.inspect_title=heading
		c.inspect_body=body
		if c.inspect_who>=0 and c.data.people[c.inspect_who][2]:
			var can_talk=c.data.get("id")!=null and c.inspect_who!=int(c.data.id) and not c.demo
			footer=54
			foot(T.button(self,"Acompanhar",10,0,126 if can_talk else 244,38,c.watch_person.bind(c.inspect_who)),46)
			if can_talk:foot(T.button(self,"Conversar",140,0,114,38,c.hail.bind(c.inspect_who)),46)
	if journal:
		var labels=["Recentes","Anteriores","Memórias" if tab=="Diário" else "Diário"]
		for i in 3:
			var action=c.flip.bind(-1 if i==0 else 1) if i<2 else c.show_tab.bind(labels[i])
			var ribbon=foot(T.button(self,labels[i],9+i*83,0,80,38,action),46)
			ribbon.add_theme_font_size_override("font_size",14)
			ribbon.add_theme_stylebox_override("normal",T.frame(T.RED,"c28348"))
			ribbon.disabled=tab=="Memórias" and i<2
	if chat:
		signature=foot(T.label(self,"",127,0,125,30,T.GOLD),96)
		if not c.demo:
			recipient=foot(T.button(self,"",10,0,112,32,toggle_recipient),97)
			recipient.add_theme_font_size_override("font_size",13)
			if Touch.on():
				recipient.size.y=40
				feet[-1][1]=105
				feet[-2][1]=100
		if not c.demo and c.data.me.hp>0:
			c.entry=foot(T.put(self,LineEdit.new(),11,0,183,46),60)
			c.entry.placeholder_text="Fale com "+c.partner_name() if c.partner_name()!="" else "Fale com quem você chamou…"
			c.entry.max_length=220
			c.entry.text_submitted.connect(c.talk)
			var seal=foot(T.button(self,"",199,0,53,48,send_letter,"Enviar"),61)
			seal.accessibility_name="Enviar"
			T.picture(seal,T.icon(7),3,0,47,47)
			# No celular o foco abriria o teclado sozinho, por cima do jogo.
			if not c.hud.folds.side.folded() and not Touch.on():c.entry.grab_focus()
	resized.connect(fit)
	fit()

func foot(node,up):
	feet.append([node,up])
	return node

# Largura além da original: no celular em pé o painel ocupa a tela toda.
var stretched=0.0
var banner
var stack
var right=[]
func widen():
	var extra=maxf(0,size.x-game.hud.RIGHT)
	var step=extra-stretched
	if step==0:return
	stretched=extra
	banner.size.x+=step
	heading.size.x+=step
	for b in right:b.position.x+=step
	if search!=null:
		search.size.x+=step
		search.get_parent().get_child(search.get_index()+1).position.x+=step
	sheet.size.x+=step
	scroll.size.x+=step
	stack.custom_minimum_size.x+=step
	body.custom_minimum_size.x+=step
	if tab=="Ciência":book.columns=int(stack.custom_minimum_size.x/72)
	var k=size.x/game.hud.RIGHT
	for f in feet:
		if not f[0].has_meta("wide"):f[0].set_meta("wide",Vector2(f[0].position.x,f[0].size.x))
		var was=f[0].get_meta("wide")
		f[0].position.x=round(was.x*k)
		f[0].size.x=round(was.y*k)
		if f[0].get_child_count()>0 and f[0] is Button and f[0].accessibility_name=="Enviar":f[0].get_child(0).position.x=round((f[0].size.x-47)/2)

func fit():
	widen()
	# Acompanha a altura do painel: a folha estica e o rodapé fica embaixo.
	sheet.size.y=maxf(40,size.y-top-footer)
	scroll.size.y=sheet.size.y-12
	for f in feet:f[0].position.y=size.y-f[1]
	queue_redraw()

static func plain(text):
	var s=str(text).strip_edges().to_lower()
	var with="áàâãäéèêëíìîïóòôõöúùûüçñ"
	var bare="aaaaaeeeeiiiiooooouuuucn"
	for i in with.length():s=s.replace(with[i],bare[i])
	return s

func look_for(text):
	var wanted=plain(text)
	if wanted!="":roster=false
	found.visible=wanted!="" or roster
	body.visible=not found.visible
	if not found.visible:
		last_hits=[]
		scroll.scroll_vertical=0
		return
	var people=game.data.get("people",[])
	var folk=game.data.get("folk",[])
	var hits=[]
	for i in people.size():
		var name=plain(people[i][3])
		if roster and not people[i][2]:continue
		if wanted=="" or wanted in name:hits.append([0 if name.begins_with(wanted) else 1,name,i])
		elif i<folk.size() and people[i][2] and wanted in plain("%s setor %s %s"%[folk[i].action,folk[i].cell,folk[i].get("specialty","")]):hits.append([2,name,i])
	hits.sort()
	if last_hits==[wanted,hits]:return
	var reset=last_hits.is_empty() or last_hits[0]!=wanted
	last_hits=[wanted,hits]
	if reset:scroll.scroll_vertical=0
	for old in found.get_children():
		found.remove_child(old)
		old.queue_free()
	for hit in hits:
		var i=hit[2]
		var alive=bool(people[i][2])
		var b=Button.new()
		b.set_meta("person",i)
		b.alignment=HORIZONTAL_ALIGNMENT_LEFT
		b.clip_text=true
		b.icon=game.Custom.avatar(game,people[i][1],people[i][4],int(people[i][5]) if people[i].size()>5 else 0)
		b.custom_minimum_size=Vector2(216,52)
		game.plots.dress_row(b,i)
		b.tooltip_text="Acompanhar no mapa" if alive else "Ver quem foi"
		b.pressed.connect(game.show_person.bind(i))
		found.add_child(b)
	if hits.is_empty():
		var none=Label.new()
		none.text="Nenhum resultado."
		none.add_theme_color_override("font_color",Color(T.WOOD))
		found.add_child(none)

func toggle_log():
	game.decision_log=not game.decision_log
	game.page=0
	game.hud.open_panel()
	game.refresh()

func toggle_recipient():
	if game.data.get("chat_pending",false):return
	game.direct_chat=not game.direct_chat
	if not game.direct_chat and game.chat_who>=0:
		game.hail(game.chat_who)
		return
	game.refresh()
	if is_instance_valid(game.entry):game.entry.grab_focus()

func send_letter():
	game.talk(game.entry.text)

func edit_ai():
	preload("res://mind.gd").new().open(game,true)

func lines():
	for y in range(30,int(sheet.size.y),26):
		sheet.draw_line(Vector2(5,y),Vector2(sheet.size.x-5,y),Color("98563635"),1)

func _draw():
	if tab in ["Diário","Memórias"]:
		for y in range(8,int(size.y)-6,10):
			for x in [4,size.x-5]:
				draw_rect(Rect2(x,y,2,5),Color(T.GOLD))

func update_page(text,a):
	if is_instance_valid(search) and found.visible:
		look_for(search.text)
		for item in found.get_children():
			if not item.has_meta("person"):continue
			game.plots.dress_row(item,item.get_meta("person"))
	if tab=="Conversa":
		signature.text=a.model if a.model in game.data.get("models",[]) else "IA local"
		signature.tooltip_text=game.data.get("ai_status","IA local")
		if is_instance_valid(recipient):
			var partner=game.partner_name()
			recipient.text=("Para "+str(a.name).left(10)) if game.direct_chat else (("Para "+partner.left(10)) if partner!="" else "Para vizinho")
			recipient.tooltip_text="Clique para alternar entre seu personagem e o habitante escolhido"
			if is_instance_valid(game.entry):
				game.entry.placeholder_text="Fale com "+str(a.name) if game.direct_chat else ("Fale com "+partner if partner!="" else "Fale com o vizinho")
		var partner_title=game.partner_name()
		text=("Você e "+str(a.name) if game.direct_chat else ("Você e "+partner_title if partner_title!="" else "Conversas no vale"))+"\n\n"+text
	if tab in ["Ciência","Boatos"]:book.populate(game,a)
	if tab in ["Diário","Memórias"]:
		body.bbcode_enabled=true
		var entries=[]
		for line in text.split("\n"):
			# Segredo é só do dono: na demonstração, em que se observa outra pessoa, some.
			if SECRET in line and game.demo:continue
			var clean=line.replace("[","[lb]")
			if line.begins_with("D") and line.substr(1,1).is_valid_int():
				var date=clean.get_slice("   ",0)
				clean="[color=#952f26]"+date+"[/color]\n"+clean.substr(date.length()).strip_edges()
			entries.append(clean.replace(SECRET,"[color=#6b3f86][i]Em segredo[/i][/color]  ·  "))
		text="\n".join(entries)
	if body.text!=text:
		body.text=text
		if tab=="Conversa":scroll.scroll_vertical=0
