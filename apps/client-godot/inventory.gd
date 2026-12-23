extends Panel
# Coluna do inventário: ícone, nome e quantidade, por tipo. Itens alterados piscam.
const T=preload("res://theme.gd")
const GROUPS=[["Alimento",3],["Madeira e fibra",4],["Pedra e fogo",3],["Metal, couro e osso",4]]
const ITEMS=["Fruta","Carne","Peixe","Tora","Tábua","Cabo","Fibra","Pedra","Lasca","Lenha","Minério","Metal","Couro","Osso"]
const USE=["Alimentação","Alimentação","Alimentação","Desdobrar em tábuas","Construções e cabos","Ferramentas","Amarras","Lâminas e fogo","Acender o fogo","Combustível","Fundição","Forja e moedas","Roupa","Agulha"]
const HEAD=42
const TITLE=22
var rows=[]
var counts=[]
var glows=[]
var sections=[]
var known=[]
var toggle
var scroll
var list
var none

func setup(game):
	T.label(self,"Inventário",11,4,88,34,T.GOLD,17)
	toggle=T.button(self,"",0,5,122,32,switch_empty,"Mostrar ou ocultar os itens que o habitante não tem")
	scroll=T.put(self,ScrollContainer.new(),6,HEAD,100,100)
	scroll.horizontal_scroll_mode=ScrollContainer.SCROLL_MODE_DISABLED
	list=VBoxContainer.new()
	list.size_flags_horizontal=SIZE_EXPAND_FILL
	list.mouse_filter=MOUSE_FILTER_PASS
	list.add_theme_constant_override("separation",0)
	scroll.add_child(list)
	var index=0
	for group in GROUPS:
		var title=T.label(list,group[0],0,0,100,TITLE,T.GOLD,14)
		title.custom_minimum_size.y=TITLE
		var grid=GridContainer.new()
		grid.mouse_filter=MOUSE_FILTER_PASS
		grid.add_theme_constant_override("h_separation",4)
		grid.add_theme_constant_override("v_separation",2)
		list.add_child(grid)
		sections.append([title,grid,index,index+group[1]])
		for i in group[1]:
			add_row(grid,game,index)
			index+=1
	none=T.label(list,"Nada guardado ainda.",0,0,100,28,T.CREAM,15)
	none.custom_minimum_size.y=28
	resized.connect(fit)
	show_filter()

func add_row(grid,game,i):
	var row=PanelContainer.new()
	var box=StyleBoxFlat.new()
	box.bg_color=Color(T.INK,.55)
	box.content_margin_left=5
	box.content_margin_right=7
	row.add_theme_stylebox_override("panel",box)
	row.size_flags_horizontal=SIZE_EXPAND_FILL
	row.mouse_filter=MOUSE_FILTER_PASS
	row.tooltip_text=ITEMS[i]+" · "+USE[i]
	grid.add_child(row)
	var glow=ColorRect.new()
	glow.color=Color(T.GOLD)
	glow.modulate.a=0
	glow.mouse_filter=MOUSE_FILTER_IGNORE
	row.add_child(glow)
	var line=HBoxContainer.new()
	line.mouse_filter=MOUSE_FILTER_IGNORE
	line.add_theme_constant_override("separation",7)
	row.add_child(line)
	T.picture(line,game.art[game.ICONS[ITEMS[i]]],0,0,22,22).custom_minimum_size=Vector2(22,22)
	T.label(line,ITEMS[i],0,0,60,22,T.CREAM,15).size_flags_horizontal=SIZE_EXPAND_FILL
	var count=T.label(line,"0",0,0,34,22,T.GOLD,16)
	count.clip_text=false
	count.horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
	rows.append(row)
	counts.append(count)
	glows.append(glow)

func columns():
	return sections[0][1].columns

func lines():
	# Linhas visíveis e títulos visíveis, para calcular a altura do conteúdo.
	var total=0
	var titles=0
	for s in sections:
		var shown=0
		for i in range(s[2],s[3]):
			if not Prefs.hide_empty or (i<known.size() and known[i]>0):shown+=1
		if shown>0:
			titles+=1
			total+=ceili(shown/float(columns()))
	return Vector2i(total,titles)

func arrange(room,two):
	# Escolhe colunas e altura das linhas; devolve a altura usada, até o limite `room`.
	for s in sections:s[1].columns=2 if two else 1
	var n=lines()
	if n.x==0:return minf(room,HEAD+28+8)
	var row=24 if two else clampi(int((room-HEAD-8-n.y*TITLE)/n.x)-2,24,30)
	for r in rows:r.custom_minimum_size.y=row
	return minf(room,HEAD+8+n.y*TITLE+n.x*(row+2))

func fit():
	toggle.position.x=size.x-162
	scroll.size=Vector2(size.x-12,maxf(0,size.y-HEAD-6))

func switch_empty():
	Prefs.set_value("hide_empty",not Prefs.hide_empty)
	show_filter()
	get_parent().layout()

func show_filter():
	toggle.text="Mostrar vazios" if Prefs.hide_empty else "Ocultar vazios"
	for i in rows.size():
		var has=i<known.size() and known[i]>0
		rows[i].visible=has or not Prefs.hide_empty
		rows[i].modulate.a=1.0 if has else .55
	for s in sections:
		var shown=range(s[2],s[3]).any(func(i):return rows[i].visible)
		s[0].visible=shown
		s[1].visible=shown
	none.visible=not rows.any(func(r):return r.visible)

func update_counts(inventory):
	# Devolve true quando a lista visível mudou de tamanho.
	var now=[]
	for item in ITEMS:now.append(int(inventory.get(item,0)))
	if now==known:return false
	var before=lines()
	var changed=[]
	for i in now.size():
		counts[i].text=str(now[i])
		if not known.is_empty() and known[i]!=now[i]:changed.append(i)
	known=now
	show_filter()
	for i in changed:flash(glows[i])
	return before!=lines()

func flash(glow):
	if glow.has_meta("tween"):glow.get_meta("tween").kill()
	glow.modulate.a=.35 if Prefs.reduced else .75
	var tween=glow.create_tween()
	glow.set_meta("tween",tween)
	if Prefs.reduced:
		tween.tween_interval(1.2)
		tween.tween_property(glow,"modulate:a",0.0,0)
		return
	for level in [.1,.75,0.0]:tween.tween_property(glow,"modulate:a",level,.22)
