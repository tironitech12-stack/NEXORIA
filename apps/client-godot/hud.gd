extends Control
const T=preload("res://theme.gd")
const Touch=preload("res://touch.gd")
const Dock=preload("res://dock.gd")
const Inventory=preload("res://inventory.gd")
const Fold=preload("res://panels/fold.gd")
const Sidebar=preload("res://panels/sidebar.gd")
const SETTINGS="user://observacao.cfg"
const LEFT=268.0
const RIGHT=264.0
const GAP=8.0
var game
var portrait
var identity
var details
var goal
var stock
var bars=[]
var values=[]
var alert
var chip
var clock
var sky
var dot
var dock=Dock.new()
var inventory=Inventory.new()
var sidebar
var balloon
var activity
var hand
var progress
var last_action=""
var portrait_key=""
var deadline=0.0
var notices=[]
var reduced:
	get:return Prefs.reduced
var card
var frame
var coin
var gauges=[]
var extras=[]
var cameras=[]
var folds={}
var compact=false
var card_height=0.0
var covered=false # em pé, com um painel aberto, não sobra lugar para o balão
var span=LEFT # largura do cartão: a tela inteira no celular em pé
var toast_at=Vector2.ZERO
var seen_items={}
var farewell # página de despedida, só quando o habitante morreu
var bulletin # aviso curto de um boato importante
var locate # no celular: devolve a câmera ao habitante com o relógio recolhido

static func last_panel():
	var cfg=ConfigFile.new()
	if cfg.load(SETTINGS)!=OK:return ""
	var tab=cfg.get_value("hud","panel","")
	return tab if tab in Dock.TABS.slice(0,5) or tab in ["Memórias","Boatos"] else ""

func setup(c):
	game=c
	mouse_filter=Control.MOUSE_FILTER_IGNORE
	theme=T.make()
	size=get_viewport_rect().size
	folds={
		"card":Fold.new(self,"card","Habitante",Vector2.LEFT),
		"inventory":Fold.new(self,"inventory","Inventário",Vector2.LEFT),
		"clock":Fold.new(self,"clock","Relógio e câmera",Vector2.RIGHT),
		"dock":Fold.new(self,"dock","Atalhos",Vector2.DOWN),
		"side":Fold.new(self,"side","Painel",Vector2.RIGHT)}
	card=T.put(self,Panel.new(),12,12,LEFT,220)
	frame=T.put(card,Panel.new(),9,9,48,62)
	portrait=T.picture(frame,null,2,1,44,60)
	identity=T.label(card,"",66,6,162,25,T.GOLD,18)
	details=T.label(card,"",66,31,166,22,T.CREAM,15)
	for l in [identity,details]:l.text_overrun_behavior=TextServer.OVERRUN_TRIM_ELLIPSIS
	coin=T.picture(card,c.art.ico_moeda,66,54,18,18)
	values.append(T.label(card,"",88,52,142,22,T.GOLD,15))
	for i in 4:
		var name=T.label(card,["Vida","Fome","Sede","Energia"][i],0,0,60,20,T.CREAM,15)
		var track=T.put(card,ColorRect.new(),0,0,111,13)
		track.color=Color(T.INK)
		card.move_child(track,name.get_index())
		var fill=T.put(track,ColorRect.new(),2,2,107,9)
		fill.color=Color(["e7544b","f29a3c","51aff7","a2d94e"][i])
		bars.append(fill)
		gauges.append([name,track])
		values.append(T.label(card,"",0,0,46,20,T.CREAM,15))
		for l in [name,values[-1]]:l.add_theme_color_override("font_outline_color",Color(T.INK))
		values[-1].horizontal_alignment=HORIZONTAL_ALIGNMENT_RIGHT
	goal=T.label(card,"",10,0,LEFT-20,22,T.GOLD,16)
	goal.text_overrun_behavior=TextServer.OVERRUN_TRIM_ELLIPSIS
	stock=T.label(card,"",10,0,LEFT-20,20,T.CREAM,14)
	stock.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	stock.vertical_alignment=VERTICAL_ALIGNMENT_TOP
	if c.demo:
		extras.append(T.button(card,"‹",8,0,48,38,c.observe.bind(-1)))
		extras.append(T.button(card,"Habitante %d / 12  ›"%(c.subject+1),60,0,LEFT-68,38,c.observe.bind(1)))
	elif c.data.me.hp>0:
		extras.append(T.button(card,"Ações" if Touch.on() else "Ações   [A]",8,0,LEFT-16,38,show_work,"Escolher atividade ou iniciar uma obra"))
	folds.card.attach(card)
	T.put(self,inventory,12,240,LEFT,300)
	inventory.setup(c)
	folds.inventory.attach(inventory)
	chip=T.put(self,Panel.new(),0,12,RIGHT,112)
	sky=T.picture(chip,T.icon(9),9,11,38,38)
	clock=T.label(chip,"",54,3,172,58,T.CREAM,16)
	dot=T.put(chip,ColorRect.new(),8,8,10,10)
	cameras=[T.button(chip,"+",0,0,52,40,adjust_zoom.bind(1.16),"Aproximar"),T.button(chip,"−",0,0,52,40,adjust_zoom.bind(.86),"Afastar"),T.button(chip,"Seguir",0,0,136,40,c.recenter,"Voltar a câmera ao habitante")]
	for b in cameras.slice(0,2):b.add_theme_font_size_override("font_size",20)
	folds.clock.attach(chip)
	T.put(self,dock,0,0,600,60)
	dock.setup(c)
	folds.dock.attach(dock)
	if Touch.on():
		locate=T.button(self,"Seguir",0,0,104,44,c.recenter)
		folds.card.tab.draw.connect(draw_needs)
	alert=T.picture(self,T.icon(8),0,0,30,30)
	alert.mouse_filter=Control.MOUSE_FILTER_STOP
	balloon=T.put(self,Panel.new(),0,0,254,86)
	balloon.mouse_filter=Control.MOUSE_FILTER_IGNORE
	balloon.draw.connect(draw_pointer)
	if Touch.on():move_child(balloon,0) # o balão passa por trás dos painéis
	activity=T.label(balloon,"",9,3,236,44,T.CREAM,15)
	activity.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	var track=T.put(balloon,ColorRect.new(),10,48,234,6)
	track.color=Color(T.INK)
	track.mouse_filter=Control.MOUSE_FILTER_IGNORE
	progress=T.put(track,ColorRect.new(),0,0,0,6)
	progress.color=Color(T.GOLD)
	progress.mouse_filter=Control.MOUSE_FILTER_IGNORE
	hand=T.label(balloon,"",8,56,238,24,T.GOLD,15)
	hand.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	# No celular o balão é pequeno: só o que o habitante faz e o andamento, sem tapar o mapa.
	if Touch.on():
		balloon.size=Vector2(208,48)
		activity.position=Vector2(6,6)
		activity.size=Vector2(196,26)
		activity.clip_text=true
		activity.text_overrun_behavior=TextServer.OVERRUN_TRIM_ELLIPSIS
		track.position=Vector2(8,36)
		track.size=Vector2(192,5)
		progress.size.y=5
		hand.hide()
	c.reason=T.label(self,"",12,12,252,124,T.CREAM,15)
	c.reason.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	var box=T.frame()
	box.set_content_margin_all(8)
	c.reason.add_theme_stylebox_override("normal",box)
	c.reason.clip_text=false
	c.reason.hide()
	card.mouse_entered.connect(c.reason.show)
	card.mouse_exited.connect(c.reason.hide)
	get_viewport().size_changed.connect(layout)
	refresh_card()
	open_panel(false)
	dock.mark(c.plots.unread)
	if not c.demo and c.data.me.hp<=0:say_goodbye()

# A morte é definitiva: a despedida cobre o vale e só leva à criação de outra pessoa.
func say_goodbye():
	for name in ["WorkMenu","LabMenu","ProjectsMenu"]:
		if game.has_node(name):game.get_node(name).queue_free()
	farewell=preload("res://panels/farewell.gd").new()
	add_child(farewell)
	farewell.setup(game,new_life)
	layout()

func draw_pointer():
	for i in 4:
		balloon.draw_rect(Rect2(balloon.size.x/2-10+i*2,balloon.size.y+i*2,20-i*4,2),Color(T.EDGE))

func new_life():
	game.watched=-1
	game.chat_who=-1
	game.direct_chat=true
	game.letter={}
	game.inspect_pos=-1
	game.inspect_who=-1
	game.screen="create"
	game.draft=""
	game.build()

func _exit_tree():
	get_viewport().size_changed.disconnect(layout)
	if game.hud==self:get_viewport().oversampling_override=0

func sharpen(value):
	# Mudar a amostragem emite size_changed; desliga o sinal para o layout não se repetir.
	var view=get_viewport()
	if is_equal_approx(view.oversampling_override,value):return
	var linked=view.size_changed.is_connected(layout)
	if linked:view.size_changed.disconnect(layout)
	view.oversampling_override=value
	if linked:view.size_changed.connect(layout)

func adjust_zoom(factor):
	game.zoom_by(factor,5*Touch.closer(self))

func layout(animate=false):
	# O viewport é esticado: escala o HUD para que 1 px do layout nunca seja menor que
	# 1 px real da janela (em 900x420 o viewport vira 1543x720 e o texto sumiria).
	# No celular o HUD fica dentro da área segura (recorte da câmera e barras).
	var area=Touch.safe(self)
	var viewport_size=area.size
	position=area.position
	var real=get_viewport().get_final_transform().get_scale().x
	if Touch.on():real/=Touch.density()
	elif OS.has_feature("web"):real/=maxf(1,DisplayServer.screen_get_scale())
	var factor=maxf(clampf(viewport_size.x/1280.0,1.0,1.2),1.0/maxf(real,.01))
	var tall=Touch.tall(self)
	var least=Vector2(350,500) if tall else Vector2(750,370) if Touch.on() else Vector2(860,400)
	factor=minf(factor,minf(viewport_size.x/least.x,viewport_size.y/least.y))
	scale=Vector2.ONE*factor
	size=viewport_size/factor
	# Letras desenhadas no tamanho real da tela, senão ficam borradas ao ampliar.
	sharpen(get_viewport().get_final_transform().get_scale().x*factor)
	compact=size.y<560
	if is_instance_valid(farewell):farewell.fit(size)
	game.cam_shift=0.0
	covered=false
	span=size.x-GAP*2 if tall else LEFT
	if Touch.on():
		if tall:layout_tall(animate,factor)
		else:layout_touch(animate)
		place_bulletin()
		return
	var m=GAP if compact else 12.0
	var column=m+LEFT+GAP
	var low=size.y-m
	fit_card()
	fit_clock()
	folds.card.place(Rect2(m,m,LEFT,card_height),Rect2(m,m,150,36),animate)
	var y=m+(36.0 if folds.card.folded() else card_height)+GAP
	var room=inventory.arrange(low-y,compact)
	inventory.fit()
	folds.inventory.corner.position=Vector2(LEFT-37,5)
	folds.inventory.place(Rect2(m,y,LEFT,room),Rect2(m,y,150,36),animate)
	alert.position=Vector2(m+156,m+3) if folds.card.folded() else (Vector2(m+LEFT-70,m+6) if compact else Vector2(m+LEFT-37,m+42))
	var chip_size=Vector2(396,52) if compact else Vector2(RIGHT,112)
	folds.clock.place(Rect2(Vector2(size.x-m-chip_size.x,m),chip_size),Rect2(size.x-m-176,m,176,36),animate)
	# O dock fica no centro; sem largura para os rótulos, avança sob o painel lateral.
	var side_x=size.x-m-RIGHT
	var under=side_x-GAP-column<540
	var free=(size.x-m if under else side_x-GAP)-column
	var bar=Vector2(minf(free,660),50 if compact else 62)
	folds.dock.corner.size=Vector2(34,bar.y-10)
	folds.dock.corner.position=Vector2(bar.x-39,5)
	folds.dock.place(Rect2(Vector2(round(column+(free-bar.x)/2),low-bar.y),bar),Rect2(round(column+(free-130)/2),low-36,130,36),animate)
	var top=m+(36.0 if folds.clock.folded() else chip_size.y)+GAP
	var foot=low
	if under:foot-=(36.0 if folds.dock.folded() else bar.y)+GAP
	if is_instance_valid(sidebar):
		folds.side.place(Rect2(side_x,top,RIGHT,foot-top),Rect2(size.x-m-150,top,150,36),animate)
	else:folds.side.tab.hide()
	toast_at=Vector2(column,low-bar.y-GAP-32)
	game.reason.position=Vector2(column,m)
	game.reason.size=Vector2(minf(252,size.x-m-chip_size.x-GAP-column),0)
	place_bulletin()

# Aviso de boato: uma tira de papel no alto, no vão entre o cartão e o relógio. Some sozinha;
# tocar nela abre a página. Só existe uma por vez.
func notice(text):
	if game.tab=="Boatos" and not folds.side.folded() or is_instance_valid(farewell):return
	if is_instance_valid(bulletin):
		bulletin.hide()
		bulletin.queue_free()
	bulletin=T.button(self,text if text.length()<=120 else text.left(118).strip_edges()+"…",0,0,300,44,func():
		bulletin.hide()
		if game.tab!="Boatos" or folds.side.folded():choose("Boatos"))
	bulletin.focus_mode=FOCUS_NONE
	bulletin.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	bulletin.add_theme_font_size_override("font_size",15)
	for state in ["normal","hover","pressed"]:
		var paper=T.frame(T.PAPER if state=="normal" else "ffedc8","c59760")
		paper.set_content_margin_all(8)
		bulletin.add_theme_stylebox_override(state,paper)
	for state in ["font_color","font_hover_color","font_pressed_color"]:bulletin.add_theme_color_override(state,Color(T.WOOD))
	place_bulletin()
	var tween=bulletin.create_tween()
	tween.tween_interval(6)
	if not reduced:tween.tween_property(bulletin,"modulate:a",0,.3)
	tween.tween_callback(bulletin.queue_free)

func place_bulletin():
	if not is_instance_valid(bulletin) or not bulletin.visible:return
	if Touch.tall(self):
		var tall_lines=bulletin.get_theme_font("font").get_multiline_string_size(bulletin.text,HORIZONTAL_ALIGNMENT_CENTER,span-18,15)
		bulletin.size=Vector2(span,maxf(44,tall_lines.y+20))
		bulletin.position=Vector2(GAP,(GAP+44)*2+GAP)
		return
	var side=is_instance_valid(sidebar) and not folds.side.folded()
	var from=(folds.card.tab if folds.card.folded() else card).get_rect().end.x+GAP
	if folds.card.folded() and not folds.inventory.folded():from=maxf(from,inventory.position.x+LEFT+GAP)
	if folds.card.folded():from+=36 # o sinal de alerta fica ao lado da aba
	var watch=folds.clock.tab if folds.clock.folded() else chip
	var to=watch.position.x-GAP
	var y=watch.position.y
	if to-from<250:
		# Sem vão no alto: desce para baixo do relógio.
		to=(size.x-GAP-RIGHT if side else size.x-GAP)-GAP
		if side and Touch.on():to=minf(to,watch.position.x+watch.size.x)
		y+=watch.size.y+GAP
	var wide=clampf(to-from,150,360)
	var lines=bulletin.get_theme_font("font").get_multiline_string_size(bulletin.text,HORIZONTAL_ALIGNMENT_CENTER,wide-18,15)
	bulletin.size=Vector2(wide,maxf(44,lines.y+20))
	bulletin.position=Vector2(round((from+to-wide)/2),y)

# No celular o mapa fica livre: cartão, inventário e relógio viram abas, um painel abre por vez,
# os atalhos ficam embaixo à esquerda e o painel lateral usa toda a altura.
func layout_touch(animate):
	const TAB=44.0
	var m=GAP
	var low=size.y-m
	fit_card()
	fit_clock()
	folds.card.corner.position=Vector2(LEFT-49,5)
	folds.card.corner.size=Vector2(44,38)
	folds.card.place(Rect2(m,m,LEFT,card_height),Rect2(m,m,176,TAB),animate)
	folds.card.caption.size.y=TAB-14
	alert.position=Vector2(m+182,m+7) if folds.card.folded() else Vector2(m+LEFT-82,m+7)
	var side_x=size.x-m-RIGHT
	var open=is_instance_valid(sidebar) and not folds.side.folded()
	var free=side_x-GAP-m
	var bar=Vector2(minf(free,dock.choices.size()*68.0),62)
	folds.dock.corner.hide()
	folds.dock.tab.hide()
	dock.position=Vector2(m,low-bar.y)
	dock.size=bar
	dock.show()
	var y=m+(TAB if folds.card.folded() else card_height)+GAP
	var room=inventory.arrange(low-bar.y-GAP-y,true)
	inventory.fit()
	inventory.toggle.position.x=LEFT-172
	inventory.toggle.size.x=118
	folds.inventory.corner.position=Vector2(LEFT-49,5)
	folds.inventory.corner.size=Vector2(44,34)
	folds.inventory.place(Rect2(m,y,LEFT,room),Rect2(m,y,176,TAB),animate)
	var chip_size=Vector2(436,54) if compact else Vector2(RIGHT,112)
	var right=(side_x-GAP if open else size.x-m)
	folds.clock.place(Rect2(Vector2(size.x-m-chip_size.x,m),chip_size),Rect2(right-176,m,176,TAB),animate)
	if is_instance_valid(sidebar):
		var below=m+(TAB if folds.clock.folded() else chip_size.y)+GAP
		folds.side.place(Rect2(side_x,m,RIGHT,low-m),Rect2(size.x-m-176,below,176,TAB),animate)
	else:folds.side.tab.hide()
	covered=open # com o painel aberto o balão sairia por trás dele
	locate.position=Vector2(m+bar.x-locate.size.x,low-bar.y-GAP-locate.size.y)
	toast_at=Vector2(m+LEFT+GAP,locate.position.y-GAP-32)
	game.reason.position=Vector2(m+LEFT+GAP,m+TAB+GAP)
	game.reason.size=Vector2(minf(252,size.x-m*2-LEFT-GAP),0)

# Em pé: estado no alto, mapa livre no meio, atalhos em duas fileiras embaixo. O painel aberto
# sobe do rodapé na largura toda, e a câmera desce para o habitante continuar à vista.
func layout_tall(animate,factor):
	const TAB=44.0
	var m=GAP
	var half=(span-GAP)/2
	var second=m+TAB+GAP
	var bar=124.0 # duas fileiras de 56 pt
	var dock_top=size.y-m-bar
	var room=minf(size.y*.52,dock_top-GAP*2-second-TAB)
	var sheet=func(height):return Rect2(m,dock_top-GAP-height,span,height)
	fit_card()
	fit_clock()
	folds.card.corner.position=Vector2(span-49,5)
	folds.card.corner.size=Vector2(44,38)
	folds.card.place(sheet.call(card_height),Rect2(m,m,half,TAB),animate)
	folds.card.caption.size.y=TAB-14
	folds.card.tab.queue_redraw()
	folds.dock.corner.hide()
	folds.dock.tab.hide()
	dock.position=Vector2(m,dock_top)
	dock.size=Vector2(span,bar)
	dock.show()
	var goods=inventory.arrange(room,true)
	inventory.fit()
	inventory.toggle.position.x=span-172
	inventory.toggle.size.x=118
	folds.inventory.corner.position=Vector2(span-49,5)
	folds.inventory.corner.size=Vector2(44,34)
	folds.inventory.place(sheet.call(goods),Rect2(m,second,132,TAB),animate)
	alert.position=Vector2(m+140,second+7)
	folds.clock.place(Rect2(size.x-m-RIGHT,m,RIGHT,112),Rect2(m+half+GAP,m,half,TAB),animate)
	if not folds.clock.folded():
		folds.card.tab.hide()
		folds.inventory.tab.hide()
		alert.position=Vector2(m+4,m+7)
	var open=0.0
	if is_instance_valid(sidebar):
		folds.side.place(sheet.call(room),Rect2(size.x-m-150,second,150,TAB),animate)
		if not folds.clock.folded():folds.side.tab.hide()
		if not folds.side.folded():open=room
	else:folds.side.tab.hide()
	if not folds.card.folded():open=maxf(open,card_height)
	if not folds.inventory.folded():open=maxf(open,goods)
	var base=dock_top-GAP-(open+GAP if open>0 else 0.0)
	covered=open>0
	# O habitante fica no meio do que sobrou do mapa.
	if open>0:game.cam_shift=(size.y/2-(second+base)/2-20)*factor
	locate.position=Vector2(size.x-m-locate.size.x,base-locate.size.y)
	toast_at=Vector2(m,base-32)
	game.reason.position=Vector2(m,second+TAB+GAP)
	game.reason.size=Vector2(minf(252,span),0)

# Vida, fome, sede e energia na aba do cartão recolhido.
func draw_needs():
	var a=game.data.get("me")
	if a==null:return
	var tab=folds.card.tab
	var needs=[a.hp,a.hunger,a.thirst,a.energy]
	var step=minf(35,(tab.size.x-38)/4)
	for i in 4:
		tab.draw_rect(Rect2(32+i*step,31,step-3,7),Color(T.INK))
		tab.draw_rect(Rect2(33+i*step,32,round((step-5)*clampf(needs[i]/100.0,0,1)),5),bars[i].color)

# No celular, abrir um painel recolhe os outros.
func only(id):
	if not Touch.on():return
	for other in ["card","inventory","clock"]:
		if other!=id:Prefs.folds[other]=true
	if id=="side" or not is_instance_valid(sidebar) or folds.side.folded():return
	if game.inspect_pos>=0 or game.inspect_who>=0:game.close_inspect()
	else:game.show_tab("")

# Voltar do Android: recolhe o painel aberto da esquerda ou o relógio.
func fold_open():
	for id in ["card","inventory","clock"]:
		if not folds[id].folded():
			folds[id].set_folded(true)
			return true
	return false

func search_people():
	show()
	if game.tab!="Relações" or folds.side.folded():choose("Relações")
	if not is_instance_valid(sidebar) or sidebar.search==null:return
	if Touch.on():
		sidebar.roster=true
		sidebar.look_for("")
	sidebar.search.grab_focus.call_deferred()

func fit_card():
	var y=58.0 if compact else 78.0
	var step=20 if compact else 22
	frame.position=Vector2(7,7) if compact else Vector2(9,9)
	frame.size=Vector2(38,48) if compact else Vector2(48,62)
	portrait.size=frame.size-Vector2(4,2)
	var x=52.0 if compact else 66.0
	identity.position=Vector2(x,2 if compact else 6)
	identity.size.x=142 if compact else span-106
	details.size.x=span-102
	details.position=Vector2(x,22 if compact else 31)
	coin.position=Vector2(x,39 if compact else 54)
	values[0].position=Vector2(x+22,37 if compact else 52)
	for i in 4:
		# No celular as barras formam uma grade 2x2, com o texto por cima.
		var at=Vector2(9+(126*(i%2) if compact else 0),y+step*(i/2 if compact else i))
		var name=gauges[i][0]
		var track=gauges[i][1]
		name.position=at+(Vector2(6,-1) if compact else Vector2(1,0))
		track.position=at+(Vector2(0,1) if compact else Vector2(65,4))
		track.size=Vector2(123,18) if compact else Vector2(span-134,13)
		bars[i].size.y=track.size.y-4
		values[i+1].position=at+(Vector2(72,-1) if compact else Vector2(span-65,0))
		for l in [name,values[i+1]]:l.add_theme_constant_override("outline_size",5 if compact else 0)
	y+=step*(2 if compact else 4)+2
	goal.position.y=y
	goal.size.x=span-20
	y+=22
	stock.position.y=y
	stock.visible=stock.text!=""
	if stock.visible:
		stock.size.x=span-20
		stock.max_lines_visible=1 if compact else 3
		stock.text_overrun_behavior=TextServer.OVERRUN_TRIM_ELLIPSIS
		stock.size.y=(stock.get_line_height()+3)*clampi(stock.get_line_count(),1,stock.max_lines_visible)
		y+=stock.size.y
	y+=4
	for b in extras:
		b.position.y=y
	if extras.size()==1:extras[0].size.x=span-16
	if not extras.is_empty():y+=44
	folds.card.corner.position=Vector2(span-(49 if Touch.on() else 37),5)
	card_height=y+3
	fill_bars()

func fill_bars():
	var a=game.data.get("me")
	if a==null:return
	var needs=[a.hp,a.hunger,a.thirst,a.energy]
	for i in 4:bars[i].size.x=round((gauges[i][1].size.x-4)*clampf(needs[i]/100.0,0,1))

func fit_clock():
	sky.position=Vector2(8,8) if compact else Vector2(9,11)
	sky.size=Vector2.ONE*(36 if compact else 38)
	clock.position=Vector2(50,0) if compact else Vector2(54,3)
	clock.size=Vector2(162,50) if compact else Vector2(172,58)
	clock.add_theme_font_size_override("font_size",15 if compact else 16)
	var places=[[210,46],[260,46],[310,70]] if compact and Touch.on() else [[214,40],[257,40],[300,56]] if compact else [[8,52],[64,52],[120,136]]
	for i in 3:
		cameras[i].position=Vector2(places[i][0],6 if compact else 65)
		cameras[i].size=Vector2(places[i][1],40)
	folds.clock.corner.position=Vector2(359,6) if compact else Vector2(RIGHT-37,5)
	folds.clock.corner.size.y=40 if compact else 32
	if Touch.on():
		folds.clock.corner.size.x=44
		folds.clock.corner.position.x=386 if compact else RIGHT-49

func choose(title):
	# Atalho de um painel já aberto e recolhido o restaura em vez de fechar.
	if folds.side.folded() and game.tab==title:folds.side.set_folded(false)
	else:game.show_tab(title)

func open_panel(asked=true):
	if is_instance_valid(sidebar):
		sidebar.hide()
		sidebar.queue_free()
		sidebar=null
	if game.tab=="Boatos" and is_instance_valid(bulletin):bulletin.queue_free()
	game.entry=null
	game.body=null
	dock.highlight(game.tab)
	if game.tab=="" and game.inspect_pos<0 and game.inspect_who<0:
		layout()
		return
	if asked and folds.side.folded():Prefs.set_fold("side",false)
	if not folds.side.folded():only("side")
	folds.side.caption.text="Habitante" if game.inspect_who>=0 else ("Construção" if game.inspect_pos>=0 else game.tab)
	sidebar=T.put(self,Sidebar.new(),0,0,RIGHT,300)
	sidebar.setup(game)
	layout()
	if not reduced and not folds.side.folded():
		sidebar.modulate.a=0
		sidebar.create_tween().tween_property(sidebar,"modulate:a",1.0,.16)

func refresh_card():
	var a=game.data.me
	var plan=game.FX.outlook(a,game.data.tiles)
	var person=game.data.people[int(game.data.id)]
	var sex=int(person[5]) if person.size()>5 else int(a.get("sex",0))
	var key=str([person[1],person[4],sex])
	if portrait_key!=key:
		portrait_key=key
		portrait.texture=game.Custom.avatar(game,person[1],person[4],sex)
	identity.text=a.name
	details.text="%d anos  ·  Setor %s"%[a.life.age,game.data.get("sector",game.cell_name(a.pos))]
	values[0].text="%d moedas"%a.get("coins",0)
	var needs=[a.hp,a.hunger,a.thirst,a.energy]
	for i in 4:
		values[i+1].text="%d%%"%needs[i]
	goal.text=plan.goal
	stock.text=plan.progress
	if a.get("manual","")!="":
		goal.text="Manual · "+str(a.action)
		stock.text="Tarefa · "+str(a.manual)+"   /   A para trocar"
	folds.card.caption.text=a.name
	folds.card.tab.queue_redraw()
	game.reason.text="Fazendo · "+plan.doing+"\nObjetivo · "+plan.goal+"\nPor quê · "+plan.why
	game.reason.size.y=0
	var warnings=[]
	for i in range(1,4):
		if needs[i]>85:warnings.append(["","Fome","Sede","Energia"][i])
	if a.life.wound:warnings.append("Ferimento")
	if a.sick:warnings.append("Infecção")
	if "Fugindo" in a.action or "perigo" in plan.why.to_lower():warnings.append("Perigo")
	if not warnings.is_empty() and not alert.visible:Sfx.play("alert")
	alert.visible=not warnings.is_empty()
	alert.tooltip_text=" · ".join(warnings)
	var tick=int(game.data.tick)
	var night=tick%1440<360 or tick%1440>=1080
	sky.texture=T.icon(10 if night else 9)
	var region="Caverna · nível %d"%int(game.data.get("depth",1)) if game.underground(int(a.pos)) else "Vale das Águas"
	if int(game.data.tiles[int(a.pos)])==23:region="Mar aberto"
	clock.text="Dia %02d   ·   %02d:%02d\n%s   %d °C"%[1+tick/1440,tick/60%24,tick%60,region,game.data.weather[1]]
	folds.clock.caption.text="Dia %02d · %02d:%02d"%[1+tick/1440,tick/60%24,tick%60]
	var goods=game.FX.inventory(a)
	for item in goods:
		if goods[item]>0:seen_items[item]=true
	# Só refaz o layout quando o cartão ou a lista mudam de altura.
	var height=card_height
	fit_card()
	if inventory.update_counts(goods) or height!=card_height:layout()
	if last_action!=plan.doing:
		last_action=plan.doing
		deadline=game.elapsed+4
	activity.text=plan.doing if Touch.on() else plan.doing+"\n› "+plan.goal
	hand.text="Na mão: "+game.FX.hand_item(a,game.data.tiles)
	progress.get_parent().visible=a.duration>0 and a.wait>0
	progress.size.x=progress.get_parent().size.x*clampf(1.0-float(a.wait)/maxf(1,a.duration),0,1)
	return plan

func toast(message):
	var label=T.label(self,message,toast_at.x,toast_at.y,212,32,T.GOLD,16)
	label.add_theme_stylebox_override("normal",T.frame())
	label.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	notices.push_front(label)
	if Touch.on():
		while notices.size()>2:notices.pop_back().hide() # pilha alta tapa o mapa no celular
	var tween=label.create_tween()
	tween.tween_interval(3 if reduced else 2.84)
	if not reduced:tween.tween_property(label,"modulate:a",0,.16)
	tween.tween_callback(func():
		notices.erase(label)
		label.queue_free())

func _process(_delta):
	if not visible or game.screen!="world" or game.data.get("me")==null:return
	cameras[2].text="Voltar" if game.watched>=0 else "Seguir"
	if locate!=null:
		locate.text=cameras[2].text
		locate.visible=(game.watched>=0 or not game.follow) and folds.clock.folded()
	var connected=game.ready_ws and not game.data.get("paused",false) and game.status.text==""
	dot.color=Color("a2d94e" if connected else "ef5349")
	dot.tooltip_text="Conectado" if connected else (game.status.text if game.status.text!="" else "Sem conexão ou simulação pausada")
	alert.modulate.a=1 if reduced else .75+.25*sin(game.elapsed*6)
	for i in notices.size():
		notices[i].position=toast_at-Vector2(0,i*36)
	var a=game.data.me
	balloon.visible=game.elapsed<deadline and a.hp>0 and not covered and game.zoom>.8 and not game.reason.visible
	if balloon.visible:
		var p=game.positions.get(int(game.data.id),game.point(a.pos))
		if a.wait>0 and (a.action=="Extraindo minério" or (a.action=="Coletando" and int(game.data.tiles[int(a.pos)]) in [3,4,17])):
			p=game.point(int(a.pos))+Vector2(-23,0)
		balloon.position=((get_viewport_rect().size/2-position)/scale.x+(p-game.cam)*game.zoom/scale.x-Vector2(balloon.size.x/2,30*game.zoom/scale.x+balloon.size.y+10)).round()
		balloon.modulate.a=1 if reduced else clampf((deadline-game.elapsed)/.16,0,1)

func shortcut(event):
	if not event is InputEventKey or not event.pressed or event.echo:return false
	if is_instance_valid(farewell):
		# Depois da despedida só restam criar outra pessoa ou voltar ao menu.
		if event.keycode==KEY_ESCAPE:game.back()
		return event.keycode in [KEY_ESCAPE,KEY_H] or event.keycode in Dock.KEYS
	if event.keycode==KEY_ESCAPE:
		if not visible:show()
		elif game.inspect_pos>=0 or game.inspect_who>=0:game.close_inspect()
		elif game.tab!="":game.show_tab("")
		else:game.back()
		return true
	if get_viewport().gui_get_focus_owner() is LineEdit:return false
	if event.keycode==KEY_A and not game.demo and game.data.me!=null and game.data.me.hp>0:
		show_work()
		return true
	if event.keycode==KEY_F:
		search_people()
		return true
	if event.keycode==KEY_B:
		show()
		choose("Boatos")
		return true
	if event.keycode==KEY_H:
		visible=not visible
		return true
	var index=Dock.KEYS.find(event.keycode)
	if index<0:return false
	show()
	choose(Dock.TABS[index])
	return true

func show_work():
	if game.has_node("WorkMenu"):return
	var win=Window.new()
	win.name="WorkMenu"
	win.title="Ações de "+str(game.data.me.name)
	win.size=Vector2i(690,632)
	win.transient=true
	win.exclusive=true
	win.theme=T.make()
	win.close_requested.connect(win.queue_free)
	game.add_child(win)
	var bg=T.put(win,Panel.new(),0,0,690,632)
	T.label(bg,"O que vamos fazer?",20,12,380,32,T.GOLD,22)
	T.button(bg,"Experimentar",454,8,212,36,func():
		win.queue_free()
		show_lab.call_deferred())
	T.label(bg,"As necessidades urgentes vêm primeiro. Troque de tarefa a qualquer momento.",20,44,656,25,T.CREAM,14)
	var rows=[
		[["Explorar","explorar"],["Pescar","pescar"],["Caçar","caçar"],["Caverna","caverna"],["Minerar","minerar"]],
		[["Frutas","frutas"],["Madeira","madeira"],["Fibras","fibras"],["Pedras","pedras"],["Comprar","comprar"]],
		[["Comer","comer"],["Beber","beber"],["Lavar","lavar"],["Descansar","descansar"],["Abrigo","abrigo"]],
		[["Picareta","Picareta"],["Lança","Lança"],["Arco","Arco"],["Lenha","lenha"],["Assoalho","assoalho"]],
		[["Plantar","plantar"],["Colher","colher"],["Tábuas","tábuas"],["Cabos","cabos"],["Artesanato","fabricar"]]]
	for row in rows.size():
		for col in 5:
			var entry=rows[row][col]
			T.button(bg,entry[0],20+col*131,76+row*46,125,40,order_work.bind(win,entry[1],""))
	var idea=game.data.me.business.get("idea")
	T.label(bg,"Construir" if idea==null else "Em andamento · "+str(idea.name),20,312,646,30,T.GOLD,18)
	var projects=["Fazenda","Serraria","Loja","Moinho","Ponte"]
	for i in projects.size():
		T.button(bg,projects[i],20+i*131,348,125,40,order_work.bind(win,"obra",projects[i])).disabled=idea!=null
	var field=T.put(bg,LineEdit.new(),20,398,388,40)
	field.max_length=36
	field.placeholder_text="Nome de outra obra"
	T.button(bg,"Iniciar" if idea==null else "Iniciar ou retomar",414,398,252,40,func():order_work(win,"obra",field.text.strip_edges()))
	T.label(bg,"Qualquer ideia vale. Cada uma custa o que custaria de verdade.",20,442,646,26,T.CREAM,14)
	var Projects=preload("res://panels/projects.gd")
	var queue=Projects.waiting(game.data.me).size()
	T.button(bg,"Projetos esperando peças · %d"%queue,20,470,646,38,func():
		win.tree_exited.connect(func():Projects.open.call_deferred(game))
		win.queue_free()).name="Projects"
	T.button(bg,"Modelo de IA",20,516,208,42,func():
		win.queue_free()
		preload("res://mind.gd").new().open.call_deferred(game,true))
	T.button(bg,"Parar tarefa",236,516,208,42,order_work.bind(win,"parar",""))
	T.button(bg,"Modo automático",452,516,214,42,order_work.bind(win,"auto",""))
	T.button(bg,"Vender na loja",20,572,208,42,order_work.bind(win,"vender",""))
	T.button(bg,"Rever preço",236,572,208,42,order_work.bind(win,"preço",""))
	T.button(bg,"Voltar ao vale",452,572,214,42,win.queue_free)
	win.window_input.connect(func(e):
		if e is InputEventKey and e.pressed and e.keycode==KEY_ESCAPE:win.queue_free())
	win.popup_centered()

func order_work(win,action,project):
	game.send({"op":"Work","action":action,"project":project})
	win.queue_free()

func show_lab():
	if game.has_node("LabMenu") or game.data.get("me")==null:return
	var win=Window.new()
	win.name="LabMenu"
	win.title="Caderno de campo"
	win.size=Vector2i(642,500)
	win.transient=true
	win.exclusive=true
	win.theme=T.make()
	win.close_requested.connect(win.queue_free)
	game.add_child(win)
	var bg=T.put(win,Panel.new(),0,0,642,500)
	T.label(bg,"Experimentos",20,12,400,32,T.GOLD,22)
	T.label(bg,"Escolha uma ou duas amostras. Cada tentativa custa 1 de energia.",20,48,602,26,T.CREAM,15)
	var a=game.data.me
	var choices=[]
	for key in a.goods:
		if int(a.goods[key])>0 and key!="Moeda":choices.append(key)
	choices.sort()
	var left=T.put(bg,OptionButton.new(),20,86,295,40)
	var right=T.put(bg,OptionButton.new(),327,86,295,40)
	right.add_item("Sem segunda amostra")
	for key in choices:
		var caption="%s  × %d"%[key,int(a.goods[key])]
		left.add_item(caption)
		right.add_item(caption)
	if choices.is_empty():
		left.add_item("Nenhuma amostra")
		left.disabled=true
		right.disabled=true
	for i in 2:
		var method=["Misturar","Aquecer"][i]
		var btn=T.button(bg,method,20+i*307,138,295,40,func():
			var other="" if right.selected==0 else choices[right.selected-1]
			order_work(win,"ensaio",method+"|"+choices[left.selected]+"|"+other))
		btn.disabled=choices.is_empty()
	var book=a.get("journal",{})
	var learned=book.get("learned",{})
	T.label(bg,"Descobertas · %d"%learned.size(),20,197,600,30,T.GOLD,18)
	var notes=T.put(bg,RichTextLabel.new(),20,234,602,202)
	notes.text=book.get("last","")
	if notes.text=="":notes.text="Colete amostras pelo vale. Aqui ficam os resultados dos seus testes."
	for key in learned:notes.text+="\n%s › %s"%[key,learned[key]]
	T.button(bg,"Voltar às ações",20,446,292,38,func():
		win.queue_free()
		show_work.call_deferred())
	T.button(bg,"Fechar",327,446,295,38,win.queue_free)
	win.window_input.connect(func(e):
		if e is InputEventKey and e.pressed and e.keycode==KEY_ESCAPE:win.queue_free())
	win.popup_centered()
