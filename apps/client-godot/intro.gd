extends Node2D

const GLYPHS = [
	["10001","11001","11001","10101","10011","10011","10001"],
	["11111","10000","10000","11110","10000","10000","11111"],
	["10001","10001","01010","00100","01010","10001","10001"],
	["01110","10001","10001","10001","10001","10001","01110"],
	["11110","10001","10001","11110","10100","10010","10001"],
	["11111","00100","00100","00100","00100","00100","11111"],
	["01110","10001","10001","11111","10001","10001","10001"]
]
signal play_requested
signal fullscreen_requested

const END = 4.25
var art: Dictionary
var clock := 0.0
var elapsed := 0.0
var active := false
var started := false
var reduced: bool:
	get: return Prefs.reduced
	set(v): Prefs.set_value("reduced",v)
var mute_button: Button
var music: Node
var choices := Control.new()
var popup := Control.new()
var buttons: Array[Button] = []
var skins := {}
var back_view: Texture2D

func _ready():
	add_child(choices)
	add_child(popup)
	popup.hide()
	for state in ["normal","hover","pressed","focus"]:
		skins[state]=wood(state)
	var names=["Conectando...","Como jogar","Configurações","Sair"]
	var actions=[play_requested.emit,show_help,settings,leave]
	for i in 4:
		var b=make_button(choices,names[i],actions[i])
		b.position=Vector2(460,380+i*73)
		b.hide()
		buttons.append(b)
	for i in 4:
		buttons[i].focus_neighbor_top=buttons[i].get_path_to(buttons[posmod(i-1,4)])
		buttons[i].focus_neighbor_bottom=buttons[i].get_path_to(buttons[(i+1)%4])
	build_mute_button()
	var img:Image=art.person0.get_image()
	img.convert(Image.FORMAT_RGBA8)
	# Cover the face with the back of the hair and a folded travelling cloak.
	for y in range(10,16):
		for x in range(4,16):
			if img.get_pixel(x,y).a>0:
				img.set_pixel(x,y,Color("432837") if y<14 else Color("301f2a"))
	img.fill_rect(Rect2i(7,17,7,5),Color("a64232"))
	img.fill_rect(Rect2i(7,17,7,1),Color("ffb451"))
	back_view=ImageTexture.create_from_image(img)
	set_process(false)
	set_process_input(false)
	hide()

func set_active(value):
	if active==value: return
	active=value
	visible=value
	set_process(value)
	set_process_input(value)
	if value:
		close_popup()
		if started: clock=END
		layout_menu()

func _input(event):
	var key=event is InputEventKey and event.pressed and not event.echo
	var click=event is InputEventMouseButton and event.pressed
	var touch=event is InputEventScreenTouch and event.pressed
	if clock<END and (key or click or touch):
		get_viewport().set_input_as_handled()
		clock=END
		layout_menu()
	elif key and event.keycode==KEY_ESCAPE and popup.visible:
		close_popup()
		get_viewport().set_input_as_handled()
	elif key and event.keycode==KEY_F11:
		fullscreen_requested.emit()
		get_viewport().set_input_as_handled()

# No celular em pé a cena cresce e ganha mais céu e mais chão, em vez de virar uma faixa.
const Touch=preload("res://touch.gd")
const GROW=1.72
var tall=false
var up=0.0 # quanto de cena existe acima de y=0 e abaixo de y=720
var down=0.0
func frame_scene():
	tall=Touch.tall(self)
	up=position.y
	down=position.y
	if not tall:return Transform2D.IDENTITY
	var view=get_viewport_rect().size
	var top=round(view.y*.12)
	up=top/GROW
	down=(view.y-top)/GROW-720
	return Transform2D(Vector2(GROW,0),Vector2(0,GROW),Vector2(640-640*GROW,top-position.y))

func _process(delta):
	position=((get_viewport_rect().size-Vector2(1280,720))*.5).round()
	elapsed+=delta
	clock=minf(END,clock+delta)
	layout_menu()
	queue_redraw()

func update_play_button(data):
	buttons[0].text="Conectando..." if data.is_empty() else ("Continuar" if data.get("me")!=null else "Criar personagem")

func layout_menu():
	for i in 4:
		var amount=smoothstep(3.22+i*.17,3.71+i*.17,clock)
		var b=buttons[i]
		b.visible=amount>0
		b.disabled=clock<END
		b.modulate.a=amount
		b.position.y=380+i*73+round(20*(1-amount))
	var fade=smoothstep(3.7,4.2,clock)
	mute_button.visible=fade>0
	mute_button.modulate.a=fade
	mute_button.disabled=clock<END
	if clock>=END and music.current!="menu":
		music.select_track("menu")
	if clock>=END and not started:
		started=true
		buttons[0].grab_focus()

func wood(state):
	var image=Image.create(120,20,false,Image.FORMAT_RGBA8)
	var rng=RandomNumberGenerator.new()
	rng.seed=22
	var down=state=="pressed"
	var base=Color("ac5a31") if state=="hover" else Color("774027")
	if down: base=Color("5d3726")
	image.fill(Color("291f25"))
	image.fill_rect(Rect2i(1,1,118,18),Color("502f24") if down else Color("e69d56"))
	image.fill_rect(Rect2i(2,2,117,17),Color("e69d56") if down else Color("502c26"))
	image.fill_rect(Rect2i(2,2,116,16),base)
	for i in 74:
		var x=rng.randi_range(2,111)
		image.fill_rect(Rect2i(x,rng.randi_range(2,17),mini(118-x,rng.randi_range(2,15)),1),base.lightened(.06) if i%2 else base.darkened(.12))
	for x in [5,113]:
		for y in [5,13]:
			image.fill_rect(Rect2i(x,y,2,2),Color("39272a"))
			image.set_pixel(x,y,Color("ffcf80"))
	var box=StyleBoxTexture.new()
	box.texture=ImageTexture.create_from_image(image)
	box.set_texture_margin_all(3)
	if state=="focus":
		var ring=StyleBoxFlat.new()
		ring.draw_center=false
		ring.set_border_width_all(2)
		ring.set_expand_margin_all(2)
		ring.border_color=Color("ffdc89")
		return ring
	return box

func make_button(parent,caption,action):
	var b=Button.new()
	b.text=caption
	b.size=Vector2(360,60)
	for state in skins: b.add_theme_stylebox_override(state,skins[state])
	b.add_theme_font_size_override("font_size",23)
	b.add_theme_color_override("font_color",Color("fff0c5"))
	b.add_theme_color_override("font_outline_color",Color("382126"))
	b.add_theme_constant_override("outline_size",6)
	b.pressed.connect(action)
	b.pressed.connect(func(): Sfx.play("click"))
	b.mouse_entered.connect(func():
		if not b.has_focus(): Sfx.play("hover",.6)
		b.grab_focus())
	parent.add_child(b)
	return b

func close_popup():
	popup.hide()
	for item in popup.get_children(): item.queue_free()
	choices.show()
	if started: buttons[0].grab_focus()

const NARROW=430.0
func narrow():
	return Touch.tall(self)

func block(caption,w=580,h=339,y=347):
	choices.hide()
	popup.show()
	if Touch.tall(self):w=minf(w,NARROW)
	var panel=Panel.new()
	panel.position=Vector2((1280-w)/2,y)
	panel.size=Vector2(w,h)
	var style=StyleBoxFlat.new()
	style.bg_color=Color("0f2926")
	style.border_color=Color("db9955")
	style.set_border_width_all(4)
	panel.add_theme_stylebox_override("panel",style)
	popup.add_child(panel)
	var heading=Label.new()
	heading.text=caption
	heading.position=Vector2(32,22)
	heading.add_theme_font_size_override("font_size",25)
	heading.add_theme_color_override("font_color",Color("ffda84"))
	panel.add_child(heading)
	var close=make_button(panel,"Voltar",close_popup)
	close.size.x=minf(360,w-64)
	close.position=Vector2((w-close.size.x)/2,h-85)
	close.grab_focus()
	return panel

const GUIDE="""[color=#ffcf79]O que é o jogo[/color]
NEXORIA (Terra Viva) é uma simulação de vida. Você cria um personagem jogável e entra num vale com habitantes de IA. Eles sentem fome, sede, cansaço e medo, e decidem o próprio trabalho. Você anda, chama a atenção deles, conversa, influencia e, se ganharem confiança, pode liderá-los.

[color=#ffcf79]Como começar[/color]
1. Selecione Criar personagem na primeira partida ou Continuar para voltar ao vale.
2. Digite o nome, escolha sexo, aparência e o perfil: Inventivo, Cauteloso ou Coletor.
3. Em Atributos e objetivos, distribua até 30 pontos (no máximo 5 por atributo), escolha um valor e um objetivo. Se quiser, escreva uma crença e a personalidade. Os atributos não mudam durante a vida.
4. Confirme, ande pelo vale e chame alguém para conversar.

[color=#ffcf79]O que você vê na tela[/color]
Cartão do habitante: vida, fome, sede e energia. Balão sobre o personagem: o que ele faz agora e o progresso. Barra de recursos: o que ele carrega. Relógio: dia, hora e clima.

[color=#ffcf79]Como andar e conversar[/color]
Clique no chão para caminhar, ou use as setas. Clique num habitante para ir até ele e chamar a atenção. Abra a Conversa (C) e fale: "Onde tem água?", "Como vai o abrigo?", "Explore o vale". A resposta e o conselho valem para quem está perto e prestando atenção. Ninguém recebe itens nem técnicas por mensagem. Se a confiança subir, peça "Siga-me". "Espere aqui" encerra a liderança.

[color=#ffcf79]O que ele faz sozinho[/color]
Primeiro sobrevive: bebe água, come frutas e descansa. Depois testa amarras, ergue um abrigo e fabrica faca e machado. Trabalha a madeira, faz picareta, lança e arco, caça, explora a caverna, planta e evolui com projetos: fogueira, casa de madeira, bancada, depósito, serraria e loja. Também troca recursos com outros habitantes.

[color=#ffcf79]Dia, noite e perigos[/color]
Um dia dura cerca de 9 min 36 s. Às vezes chove, e à noite esfria. Lobos ferem, e feridas podem infeccionar. A morte é permanente: depois dela você começa uma Nova vida.

[color=#ffcf79]Abas e atalhos[/color]
C Conversa · D Diário · P Pessoa · S Ciência · R Relações · Esc Menu · H esconde ou mostra o painel · M silencia música e efeitos · F11 tela cheia. Setas ou clique no chão para andar. Arraste o mapa com o botão esquerdo e use a roda do mouse ou + e − para aproximar.

[color=#ffcf79]Salas e salvamento[/color]
Crie uma sala com amigos e compartilhe o código (até 16 pessoas por sala). O jogo grava sozinho, e o mundo só avança enquanto o servidor está ligado."""

func show_help():
	var panel=block("Como jogar",760,740 if narrow() else 510,165)
	var text=RichTextLabel.new()
	text.position=Vector2(28,68)
	text.size=Vector2(NARROW-46,585) if narrow() else Vector2(704,355)
	text.bbcode_enabled=true
	text.scroll_active=true
	text.focus_mode=Control.FOCUS_ALL
	text.add_theme_font_size_override("normal_font_size",18)
	text.text=GUIDE
	panel.add_child(text)

func row_label(panel,caption,y):
	var l=Label.new()
	l.text=caption
	l.position=Vector2(32,y+4)
	l.size=Vector2(150,30)
	l.add_theme_font_size_override("font_size",18)
	panel.add_child(l)

func slider_row(panel,caption,y,value,low,high,on_change):
	row_label(panel,caption,y)
	var s=HSlider.new()
	s.min_value=low
	s.max_value=high
	s.step=5
	s.value=value
	s.position=Vector2(130 if narrow() else 190,y+2)
	s.size=Vector2(220 if narrow() else 340,34)
	var v=Label.new()
	v.position=Vector2(362 if narrow() else 545,y+4)
	v.size=Vector2(80,30)
	v.text="%d%%"%value
	s.value_changed.connect(func(x):
		v.text="%d%%"%x
		on_change.call(x))
	panel.add_child(s)
	panel.add_child(v)
	return s

func choice_row(panel,caption,y,options,current,on_pick):
	row_label(panel,caption,y)
	var group=ButtonGroup.new()
	for i in options.size():
		var b=make_button(panel,options[i],func(): on_pick.call(i))
		b.toggle_mode=true
		b.button_group=group
		b.button_pressed=i==current
		b.add_theme_stylebox_override("hover_pressed",skins["pressed"])
		b.add_theme_font_size_override("font_size",15 if narrow() else 17)
		b.add_theme_constant_override("outline_size",4)
		b.size=Vector2(92 if narrow() else 112,36)
		b.position=Vector2(130+i*96 if narrow() else 190+i*118,y)
		b.toggled.connect(func(_on): mark_choice(group))
	mark_choice(group)

func mark_choice(group):
	for b in group.get_buttons():
		var on=b.button_pressed
		b.add_theme_color_override("font_color",Color("ffe08a") if on else Color("b9a98a"))
		b.add_theme_color_override("font_hover_color",Color("ffe08a") if on else Color("fff0c5"))
		b.add_theme_color_override("font_pressed_color",Color("ffe08a"))
		b.add_theme_color_override("font_hover_pressed_color",Color("ffe08a"))
		b.modulate=Color.WHITE if on else Color(.68,.68,.68)

func check_row(panel,caption,y,value,on_toggle):
	var c=CheckButton.new()
	c.text=caption
	c.position=Vector2(26,y)
	c.size=Vector2(NARROW-52 if narrow() else 620,40)
	c.add_theme_font_size_override("font_size",18)
	c.button_pressed=value
	c.toggled.connect(on_toggle)
	panel.add_child(c)
	return c

func settings():
	var panel=block("Configurações",680,552,144)
	var first=slider_row(panel,"Brilho",64,roundf(Prefs.brightness*100),50,150,func(v): Prefs.set_value("brightness",v/100.0))
	choice_row(panel,"Sombras",106,Prefs.SHADOWS,Prefs.shadows,func(i): Prefs.set_value("shadows",i))
	choice_row(panel,"Qualidade",148,Prefs.QUALITY,Prefs.quality,func(i): Prefs.set_value("quality",i))
	slider_row(panel,"Música",190,roundf(Prefs.music*100),0,100,func(v): Prefs.set_value("music",v/100.0))
	var fx=slider_row(panel,"Efeitos",232,roundf(Prefs.sfx*100),0,100,func(v): Prefs.set_value("sfx",v/100.0))
	fx.drag_ended.connect(func(_changed): Sfx.play("click"))
	check_row(panel,"Silenciar música e efeitos (M)",274,Prefs.muted,func(v): Prefs.set_value("muted",v))
	var web_full=Touch.web_screen() if OS.has_feature("web") and Touch.on() else ""
	var full=check_row(panel,"Tela cheia (F11)",316,web_full in ["cheia","app"] or get_window().mode==Window.MODE_FULLSCREEN,func(_v): fullscreen_requested.emit())
	full.disabled=web_full in ["app","instalar"]
	check_row(panel,"Reduzir animações do HUD",358,reduced,func(v): reduced=v)
	check_row(panel,"Mostrar FPS",400,Prefs.show_fps,func(v): Prefs.set_value("show_fps",v))
	first.grab_focus()

func build_mute_button():
	mute_button=make_button(self,"",func(): Prefs.toggle_mute())
	mute_button.size=Vector2(56,56)
	mute_button.position=Vector2(1196,640)
	mute_button.tooltip_text="Silenciar música e efeitos (M)"
	mute_button.hide()
	var icon=Control.new()
	icon.size=Vector2(56,56)
	icon.mouse_filter=Control.MOUSE_FILTER_IGNORE
	mute_button.add_child(icon)
	icon.draw.connect(func():
		var c=Color("fff0c5")
		icon.draw_rect(Rect2(14,22,8,12),c)
		icon.draw_colored_polygon(PackedVector2Array([Vector2(22,22),Vector2(32,14),Vector2(32,42),Vector2(22,34)]),c)
		if Prefs.muted:
			icon.draw_line(Vector2(37,20),Vector2(49,36),Color("ff6a5a"),3)
			icon.draw_line(Vector2(49,20),Vector2(37,36),Color("ff6a5a"),3)
		else:
			for r in [6,11]: icon.draw_arc(Vector2(33,28),r,-0.8,0.8,8,c,2))
	Prefs.changed.connect(icon.queue_redraw)

func leave():
	if OS.has_feature("web") and Touch.on():
		if Touch.web_screen()!="instalar":
			Touch.toggle_web_screen()
			return
		var panel=block("Instalar no celular",580,420,250)
		var text=Label.new()
		text.position=Vector2(32,84)
		text.size=Vector2(panel.size.x-64,200)
		text.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		text.text="No Safari, toque em Compartilhar e depois em “Adicionar à Tela de Início”. Pelo ícone, o jogo abre em tela cheia.\n\nInstale antes de criar o personagem: o ícone não enxerga quem foi criado no Safari."
		panel.add_child(text)
	elif OS.has_feature("web"):
		var panel=block("Sair")
		var text=Label.new()
		text.position=Vector2(32,100)
		text.text="Feche esta aba para sair do jogo."
		panel.add_child(text)
	else:
		get_tree().quit()

func sprite(tex,x,y,scale_px,tint=Color.WHITE):
	var dims=tex.get_size()*scale_px
	draw_texture_rect(tex,Rect2(Vector2(x-dims.x/2,y-dims.y).round(),dims),false,tint)

func lettering():
	var rise=1-pow(1-clampf((clock-.86)/2.32,0,1),3)
	var top=round(356-292*rise)
	for layer in 4:
		for i in GLYPHS.size():
			for y in 7:
				for x in 5:
					if GLYPHS[i][y][x]=="0":continue
					var rect=Rect2(312+(6*i+x)*16,top+y*16,16,16)
					match layer:
						0:draw_rect(rect.grow(12),Color("ffcd6110"))
						1:draw_rect(Rect2(rect.position+Vector2(0,6),rect.size).grow(5),Color("192e31"))
						2:draw_rect(rect.grow(4),Color("452c31"))
						3:draw_rect(rect,Color("fffbd6").lerp(Color("ffad4c"),y/6.0))

func _draw():
	var scene=frame_scene()
	draw_set_transform_matrix(scene)
	var extra=ceil(get_viewport_rect().size.x/2)
	var drift=sin(elapsed*.23)
	draw_rect(Rect2(640-extra,-up,extra*2,up+1),Color("0f2926"))
	var fade=up if tall else 0.0 # em pé o degradê começa no alto da tela
	for i in 61:
		var c=Color("0f2926").lerp(Color("86545c"),i/30.0) if i<=30 else Color("86545c").lerp(Color("ffad5d"),(i-30)/30.0)
		draw_rect(Rect2(640-extra,i*(366+fade)/61-fade,extra*2,(366+fade)/61+1),c)
	for i in int((110 if tall else 64)*Prefs.density()):
		var x=fposmod(i*173.0,1280)
		draw_rect(Rect2(x,fposmod(i*43,173+fade)-fade,3,3),Color(1,.93,.68,.42+.32*sin(i+elapsed*1.5)))
	for i in 10:
		var x=round(fposmod(i*193+elapsed*2,1540))-180
		var y=184+i*39%121
		draw_rect(Rect2(x,y,155,6),Color("ffc58e65"))
		draw_rect(Rect2(x+28,y-6,71,6),Color("ffc58e54"))
	if clock>.86:
		var reveal=smoothstep(.86,1.8,clock)
		var zoom=.24+.76*reveal
		draw_set_transform_matrix(scene*Transform2D(Vector2(zoom,0),Vector2(0,zoom),Vector2(640,340)*(1-zoom)))
		lettering()
		draw_set_transform_matrix(scene)
	for ring in range(5,-1,-1):
		var radius=112+ring*10
		for y in range(-radius,radius,4):
			var half=round(sqrt(radius*radius-y*y)/4)*4
			var color=Color(1,.76,.30,.055+.012*sin(elapsed*2)) if ring else Color("fffbd2").lerp(Color("ffbd54"),(y+112)/142.0)
			draw_rect(Rect2(640-half,340+y,half*2,4),color)
	for layer in 4:
		var shade=[Color("a65e52"),Color("704750"),Color("385051"),Color("1c413a")][layer]
		for x in range(int(640-extra),int(640+extra),6):
			var u=x+drift*(layer+1)*3
			var hill=370+layer*46-minf(1,absf(u-640)/450)*(87+sin(u*.013+layer)*32+sin(u*.033)*11)
			var y=round(hill/5)*5
			draw_rect(Rect2(x,y,6,730+down-y),shade)
	for i in 38:
		var x=i*36
		var y=453+sin(i*.64)*10-minf(66,absf(x-640)*.15)
		draw_rect(Rect2(x-20,y-8,44,130),Color("28443e"))
		sprite(art["tree"+str(i%6)],x+drift*5,y,.68,Color("5c6461"))
	for side in [-1,1]:
		for i in 6:
			sprite(art["tree"+str((i+2)%6)],640+side*(270+i*75)+drift*9,512+i*13,1.5+i*.28,Color("b29579"))
	for x in range(int(640-extra),int(640+extra),8):
		var y=round((545+sin(x*.012)*19+sin(x*.037)*5)/4)*4
		draw_rect(Rect2(x,y,8,190+down),Color("315840"))
		draw_rect(Rect2(x,y,8,7),Color("829248"))
		draw_rect(Rect2(x,y+64,8,160+down),Color("153a32"))
	for i in [0,1,3,4,10,12,13,14]:
		sprite(art.bush,i*95+drift*12,590+sin(i*5)*14,3+i%3,Color("b8ae76"))
	sprite(art.animal0,970+sin(elapsed*.6)*22,606-abs(sin(elapsed*3))*4,2.7)
	sprite(art.animal2,1095+sin(elapsed*.5)*16,640-abs(sin(elapsed*2))*3,2)
	sprite(art.stump,220,646,3)
	sprite(back_view,350,649,6)
	for i in 16:
		sprite(art.fern,i*86+drift*15+sin(i*13.7)*27,723+sin(i)*19,2+i%3,Color("739566"))
		if i in [1,3,10,13]: sprite(art.flower,i*86+32,695+sin(i)*12,2)
	if tall:
		# Mais mato pelo chão que apareceu.
		for i in 60:
			var p=Vector2(270+fposmod(i*211.0,740),760+fposmod(i*97.0,maxf(60,down-20)))
			if i%5==0:sprite(art.flower,p.x,p.y,2)
			elif i%7==0:sprite(art.bush,p.x+drift*3,p.y,2.4,Color("8fa07a"))
			else:sprite(art.fern,p.x+drift*4,p.y,1.6+i%3*.5,Color("739566"))
	for i in int(29*Prefs.density()):
		var y=fposmod(i*133+elapsed*19,415)+268
		var x=fposmod(i*389+elapsed*12+sin(elapsed+i)*11,1280)
		if absf(x-640)>205: draw_rect(Rect2(x,y,6,3),Color("ffcb68ae"))
	var mark=smoothstep(3.7,4.2,clock)
	draw_set_transform_matrix(Transform2D.IDENTITY)
	if mark>0:
		var font=ThemeDB.fallback_font
		var credit="Pork Belly Studios · estúdio de games da TironiTech"
		var spot=Vector2(0,720+position.y-46 if tall else 702)
		var letter=int(12*Touch.unit(self)) if tall else 17
		draw_string_outline(font,spot,credit,HORIZONTAL_ALIGNMENT_CENTER,1280,letter,5,Color(.16,.09,.11,.9*mark))
		draw_string(font,spot,credit,HORIZONTAL_ALIGNMENT_CENTER,1280,letter,Color(1,.9,.7,.85*mark))
