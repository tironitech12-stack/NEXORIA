extends Panel
const T=preload("res://theme.gd")
const Touch=preload("res://touch.gd")
const TABS=["Conversa","Diário","Pessoa","Ciência","Relações","Menu"]
const KEYS=[KEY_C,KEY_D,KEY_P,KEY_S,KEY_R,KEY_ESCAPE]
var choices=[]
var parts=[]

func setup(game):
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
	resized.connect(fit)

func fit():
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
		var selected=TABS[i]==tab or (i==1 and tab=="Memórias")
		choices[i].add_theme_stylebox_override("normal",T.frame("85432a",T.GOLD) if selected else T.frame())
