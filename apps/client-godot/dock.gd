extends Panel
const T=preload("res://theme.gd")
const Touch=preload("res://touch.gd")
const TABS=["Conversa","Diário","Pessoa","Ciência","Relações","Menu"]
const KEYS=[KEY_C,KEY_D,KEY_P,KEY_S,KEY_R,KEY_ESCAPE]
var choices=[]
var titles=TABS
var parts=[]

func setup(game):
	if Touch.on():
		setup_touch(game)
		return
	for i in TABS.size():
		var title=TABS[i]
		var key="Esc" if i==5 else OS.get_keycode_string(KEYS[i])
		var action=game.back if i==5 else game.hud.choose.bind(title)
		var b=T.button(self,"",0,0,90,50,action,title+" ("+key+")")
		b.accessibility_name=title
		var pic=T.picture(b,T.icon(i),0,0,26,26)
		var hint=T.label(b,key,0,2,30,18,T.GOLD,14)
		hint.horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
		hint.visible=not Touch.on() # sem teclado físico, a letra do atalho só atrapalha
		var caption=T.label(b,title,0,0,90,20,T.CREAM,15)
		caption.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
		if Touch.on():caption.add_theme_font_size_override("font_size",13)
		choices.append(b)
		parts.append([pic,hint,caption])
	watch_news()
	resized.connect(fit)

# No celular: também Ações e Buscar, que no computador são as teclas A e F.
func setup_touch(game):
	titles=["Ações"]+TABS.slice(0,5)+["Buscar","Menu"]
	for title in titles:
		var action=game.hud.choose.bind(title)
		if title=="Ações":action=game.hud.show_work
		elif title=="Buscar":action=game.hud.search_people
		elif title=="Menu":action=game.back
		var b=T.button(self,"",0,0,54,44,action)
		b.accessibility_name=title
		b.focus_mode=FOCUS_NONE
		var pic=T.picture(b,game.art.ico_martelo if title=="Ações" else null,0,0,26,26)
		if title in TABS:pic.texture=T.icon(TABS.find(title))
		elif title=="Buscar":pic.draw.connect(draw_lens.bind(pic))
		var caption=T.label(b,title,0,0,54,18,T.CREAM,12)
		caption.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
		choices.append(b)
		parts.append([pic,null,caption])
		if title=="Ações":b.disabled=game.demo or game.data.me==null or game.data.me.hp<=0
	watch_news()
	resized.connect(fit)

# Os boatos ficam dentro de Relações: em vez de mais um botão, um pontinho avisa que há novidade.
var news=false

func watch_news():
	var b=choices[titles.find("Relações")]
	b.draw.connect(func():
		if news:
			b.draw_rect(Rect2(6,6,10,10),Color(T.INK))
			b.draw_rect(Rect2(8,8,6,6),Color("e5533f")))

func mark(value):
	if news==value:return
	news=value
	choices[titles.find("Relações")].queue_redraw()

func draw_lens(pic):
	var s=pic.size.x/16
	pic.draw_line(Vector2(10,10)*s,Vector2(14,14)*s,Color(T.EDGE),3*s)
	pic.draw_arc(Vector2(7,7)*s,4.5*s,0,TAU,24,Color(T.GOLD),2*s)

func fit_touch():
	# Em pé, duas fileiras de quatro.
	var rows=2 if size.y>80 else 1
	var cols=choices.size()/rows
	var w=(size.x-8)/cols
	var h=(size.y-8)/rows
	for i in choices.size():
		var b=choices[i]
		b.position=Vector2(round(5+i%cols*w),5+i/cols*h)
		b.size=Vector2(floorf(w-2),h-2)
		parts[i][0].size=Vector2(24,24)
		parts[i][0].position=Vector2(round((b.size.x-24)/2),2)
		parts[i][2].position=Vector2(0,b.size.y-19)
		parts[i][2].size.x=b.size.x
		parts[i][2].add_theme_font_size_override("font_size",12 if w>=60 else 11)

func fit():
	if Touch.on():
		fit_touch()
		return
	# Os 38 px à direita são do botão de recolher.
	var w=floorf((size.x-44)/6)
	var h=size.y-10
	for i in choices.size():
		choices[i].position=Vector2(5+i*w,5)
		choices[i].size=Vector2(w-3,h)
		var side=clampf(h-22,18,30)
		parts[i][0].position=Vector2(round((w-3-side)/2),2)
		parts[i][0].size=Vector2(side,side)
		parts[i][1].position.x=w-39
		parts[i][2].position.y=h-21
		parts[i][2].size.x=w-3

func highlight(tab):
	for i in choices.size():
		var selected=titles[i]==tab or (titles[i]=="Diário" and tab=="Memórias") or (titles[i]=="Relações" and tab=="Boatos")
		choices[i].add_theme_stylebox_override("normal",T.frame("85432a",T.GOLD) if selected else T.frame())
		if Touch.on():choices[i].add_theme_stylebox_override("hover",choices[i].get_theme_stylebox("normal"))
