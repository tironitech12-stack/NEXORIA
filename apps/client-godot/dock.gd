extends Panel
const T=preload("res://theme.gd")
const TABS=["Conversa","Diário","Pessoa","Ciência","Relações","Menu"]
const KEYS=[KEY_C,KEY_D,KEY_P,KEY_S,KEY_R,KEY_ESCAPE]
var choices=[]

func setup(game):
	for i in TABS.size():
		var title=TABS[i]
		var key=OS.get_keycode_string(KEYS[i])
		var action=game.back if i==5 else game.show_tab.bind(title)
		var b=T.button(self,"",6+i*56,5,52,49,action,title+" ("+key+")")
		b.accessibility_name=title
		T.picture(b,T.icon(i),11,3,30,28)
		var caption=T.label(b,"Esc" if i==5 else key,0,29,52,19,T.GOLD,15)
		caption.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
		choices.append(b)

func highlight(tab):
	for i in choices.size():
		var selected=TABS[i]==tab or (i==1 and tab=="Memórias")
		choices[i].add_theme_stylebox_override("normal",T.frame("85432a",T.GOLD) if selected else T.frame())
