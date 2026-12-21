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
var reduced=false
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
	var names=["Jogar","Como jogar","Configurações","Sair"]
	var actions=[play_requested.emit,show_help,settings,leave]
	for i in 4:
		var b=make_button(choices,names[i],actions[i])
		b.position=Vector2(460,380+i*73)
		b.hide()
		buttons.append(b)
	for i in 4:
		buttons[i].focus_neighbor_top=buttons[i].get_path_to(buttons[posmod(i-1,4)])
		buttons[i].focus_neighbor_bottom=buttons[i].get_path_to(buttons[(i+1)%4])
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

func _process(delta):
	position=((get_viewport_rect().size-Vector2(1280,720))*.5).round()
	elapsed+=delta
	clock=minf(END,clock+delta)
	layout_menu()
	queue_redraw()

func layout_menu():
	for i in 4:
		var amount=smoothstep(3.22+i*.17,3.71+i*.17,clock)
		var b=buttons[i]
		b.visible=amount>0
		b.disabled=clock<END
		b.modulate.a=amount
		b.position.y=380+i*73+round(20*(1-amount))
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
	b.mouse_entered.connect(b.grab_focus)
	parent.add_child(b)
	return b

func close_popup():
	popup.hide()
	for item in popup.get_children(): item.queue_free()
	choices.show()
	if started: buttons[0].grab_focus()

func block(caption):
	choices.hide()
	popup.show()
	var panel=Panel.new()
	panel.position=Vector2(350,347)
	panel.size=Vector2(580,339)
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
	close.position=Vector2(110,254)
	close.grab_focus()
	return panel

func show_help():
	var panel=block("Como jogar")
	var text=Label.new()
	text.position=Vector2(32,78)
	text.size=Vector2(516,160)
	text.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	text.add_theme_font_size_override("font_size",20)
	text.text="Crie seu habitante e acompanhe suas escolhas. Arraste o mapa e use + ou − para ajustar a visão.\n\nAbra Conversa para perguntar onde há água ou sugerir um destino. Consulte o Diário para rever as descobertas."
	panel.add_child(text)

func settings():
	var panel=block("Configurações")
	var label=Label.new()
	label.position=Vector2(32,75)
	label.text="Música"
	panel.add_child(label)
	var slider=HSlider.new()
	slider.position=Vector2(145,65)
	slider.size=Vector2(392,46)
	slider.value=music.volume*100
	slider.value_changed.connect(func(v): music.volume=v/100.0)
	panel.add_child(slider)
	slider.grab_focus()
	var mute=CheckButton.new()
	mute.text="Mudo"
	mute.position=Vector2(26,121)
	mute.size=Vector2(520,48)
	mute.button_pressed=music.muted
	mute.toggled.connect(func(v): music.muted=v)
	panel.add_child(mute)
	var full=CheckButton.new()
	full.position=Vector2(26,163)
	full.size=Vector2(520,48)
	full.text="Tela cheia"
	full.button_pressed=get_window().mode==Window.MODE_FULLSCREEN
	full.pressed.connect(fullscreen_requested.emit)
	panel.add_child(full)
	var motion=CheckButton.new()
	motion.position=Vector2(26,205)
	motion.size=Vector2(520,42)
	motion.text="Reduzir animações do HUD"
	motion.button_pressed=reduced
	motion.toggled.connect(func(v): reduced=v)
	panel.add_child(motion)

func leave():
	if OS.has_feature("web"):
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
	var extra=ceil(get_viewport_rect().size.x/2)
	var drift=sin(elapsed*.23)
	draw_rect(Rect2(640-extra,-position.y,extra*2,position.y+1),Color("0f2926"))
	for i in 61:
		var c=Color("0f2926").lerp(Color("86545c"),i/30.0) if i<=30 else Color("86545c").lerp(Color("ffad5d"),(i-30)/30.0)
		draw_rect(Rect2(640-extra,i*6,extra*2,6),c)
	for i in 64:
		var x=fposmod(i*173.0,1280)
		draw_rect(Rect2(x,i*43%173,3,3),Color(1,.93,.68,.42+.32*sin(i+elapsed*1.5)))
	for i in 10:
		var x=round(fposmod(i*193+elapsed*2,1540))-180
		var y=184+i*39%121
		draw_rect(Rect2(x,y,155,6),Color("ffc58e65"))
		draw_rect(Rect2(x+28,y-6,71,6),Color("ffc58e54"))
	if clock>.86:
		var reveal=smoothstep(.86,1.8,clock)
		var zoom=.24+.76*reveal
		draw_set_transform(Vector2(640,340)*(1-zoom),0,Vector2(zoom,zoom))
		lettering()
		draw_set_transform(Vector2.ZERO,0,Vector2.ONE)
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
			draw_rect(Rect2(x,y,6,730+position.y-y),shade)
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
		draw_rect(Rect2(x,y,8,190+position.y),Color("315840"))
		draw_rect(Rect2(x,y,8,7),Color("829248"))
		draw_rect(Rect2(x,y+64,8,160+position.y),Color("153a32"))
	for i in [0,1,3,4,10,12,13,14]:
		sprite(art.bush,i*95+drift*12,590+sin(i*5)*14,3+i%3,Color("b8ae76"))
	sprite(art.animal0,970+sin(elapsed*.6)*22,606-abs(sin(elapsed*3))*4,2.7)
	sprite(art.animal2,1095+sin(elapsed*.5)*16,640-abs(sin(elapsed*2))*3,2)
	sprite(art.stump,220,646,3)
	sprite(back_view,350,649,6)
	for i in 16:
		sprite(art.fern,i*86+drift*15+sin(i*13.7)*27,723+sin(i)*19,2+i%3,Color("739566"))
		if i in [1,3,10,13]: sprite(art.flower,i*86+32,695+sin(i)*12,2)
	for i in 29:
		var y=fposmod(i*133+elapsed*19,415)+268
		var x=fposmod(i*389+elapsed*12+sin(elapsed+i)*11,1280)
		if absf(x-640)>205: draw_rect(Rect2(x,y,6,3),Color("ffcb68ae"))
