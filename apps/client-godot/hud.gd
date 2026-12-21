extends Control
const T=preload("res://theme.gd")
const Dock=preload("res://dock.gd")
const Bar=preload("res://hotbar.gd")
const Sidebar=preload("res://panels/sidebar.gd")
const SETTINGS="user://observacao.cfg"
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
var bar=Bar.new()
var sidebar
var balloon
var activity
var hand
var progress
var last_action=""
var portrait_key=""
var deadline=0.0
var notices=[]
var reduced=false
var card
var seen_items={}

static func last_panel():
	var cfg=ConfigFile.new()
	if cfg.load(SETTINGS)!=OK:return ""
	var tab=cfg.get_value("hud","panel","")
	return tab if tab in Dock.TABS.slice(0,5) or tab=="Memórias" else ""

func setup(c):
	game=c
	mouse_filter=Control.MOUSE_FILTER_IGNORE
	theme=T.make()
	size=get_viewport_rect().size
	reduced=c.opening.reduced
	card=T.put(self,Panel.new(),12,12,252,250)
	T.put(card,Panel.new(),10,10,48,62)
	portrait=T.picture(card,null,12,10,44,60)
	identity=T.label(card,"",68,7,176,25,T.GOLD,18)
	details=T.label(card,"",68,32,180,22,T.CREAM,15)
	T.picture(card,c.art.ico_moeda,68,54,18,18)
	values.append(T.label(card,"",90,52,142,22,T.GOLD,15))
	for i in 4:
		var y=80+23*i
		T.label(card,["Vida","Fome","Sede","Energia"][i],11,y,66,20,T.CREAM,15)
		var track=T.put(card,ColorRect.new(),76,y+4,111,13)
		track.color=Color(T.INK)
		var fill=T.put(track,ColorRect.new(),2,2,107,9)
		fill.color=Color(["e7544b","f29a3c","51aff7","a2d94e"][i])
		bars.append(fill)
		values.append(T.label(card,"",193,y,54,20,T.CREAM,15))
	goal=T.label(card,"",11,174,232,24,T.GOLD,16)
	stock=T.label(card,"",11,200,231,43,T.CREAM,15)
	stock.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	alert=T.picture(self,T.icon(8),271,14,36,36)
	alert.mouse_filter=Control.MOUSE_FILTER_STOP
	chip=T.put(self,Panel.new(),0,12,264,66)
	sky=T.picture(chip,T.icon(9),10,11,38,38)
	clock=T.label(chip,"",56,3,202,58,T.CREAM,16)
	dot=T.put(chip,ColorRect.new(),241,14,10,10)
	T.button(chip,"+",0,74,55,42,adjust_zoom.bind(1.16),"Aproximar")
	T.button(chip,"−",61,74,55,42,adjust_zoom.bind(.86),"Afastar")
	T.button(chip,"Seguir",123,74,141,42,c.recenter)
	T.put(self,bar,0,0,584,60)
	bar.setup(c)
	T.put(self,dock,0,0,348,60)
	dock.setup(c)
	balloon=T.put(self,Panel.new(),0,0,254,86)
	balloon.mouse_filter=Control.MOUSE_FILTER_IGNORE
	balloon.draw.connect(draw_pointer)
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
	if c.demo:
		T.button(card,"‹",0,258,48,40,c.observe.bind(-1))
		T.button(card,"Habitante %d / 12  ›"%(c.subject+1),55,258,196,40,c.observe.bind(1))
	elif c.data.me.hp<=0:
		T.button(card,"Nova vida",0,258,252,42,new_life)
	c.reason=T.label(self,"",12,270,252,124,T.CREAM,15)
	c.reason.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	c.reason.add_theme_stylebox_override("normal",T.frame())
	c.reason.hide()
	card.mouse_entered.connect(c.reason.show)
	card.mouse_exited.connect(c.reason.hide)
	get_viewport().size_changed.connect(layout)
	layout()
	refresh_card()
	open_panel()

func draw_pointer():
	for i in 4:
		balloon.draw_rect(Rect2(117+i*2,86+i*2,20-i*4,2),Color(T.EDGE))

func new_life():
	game.screen="create"
	game.draft=""
	game.build()

func adjust_zoom(factor):
	game.zoom=clampf(game.zoom*factor,.39,5)

func layout():
	var viewport_size=get_viewport_rect().size
	var factor=clampf(viewport_size.x/1280.0,1.0,1.2)
	scale=Vector2.ONE*factor
	size=viewport_size/factor
	chip.position.x=size.x-276
	bar.position=Vector2(round(size.x/2)-472,size.y-75)
	dock.position=bar.position+Vector2(596,0)
	if is_instance_valid(sidebar):
		var draft=game.entry.text if is_instance_valid(game.entry) else ""
		open_panel()
		if is_instance_valid(game.entry):game.entry.text=draft
		game.refresh()

func open_panel():
	if is_instance_valid(sidebar):
		sidebar.hide()
		sidebar.queue_free()
		sidebar=null
	game.entry=null
	game.body=null
	dock.highlight(game.tab)
	if game.tab=="" and game.inspect_pos<0:return
	sidebar=T.put(self,Sidebar.new(),chip.position.x,140,264,size.y-229)
	sidebar.setup(game)
	if not reduced:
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
		bars[i].size.x=round(107*clampf(needs[i]/100.0,0,1))
	goal.text=plan.goal
	stock.text=plan.progress
	game.reason.text="Fazendo · "+plan.doing+"\nObjetivo · "+plan.goal+"\nPor quê · "+plan.why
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
	var region="Caverna" if game.underground(int(a.pos)) else "Vale das Águas"
	clock.text="Dia %02d   ·   %02d:%02d\n%s   %d °C"%[1+tick/1440,tick/60%24,tick%60,region,game.data.weather[1]]
	var inventory=game.FX.inventory(a)
	for item in inventory:
		if inventory[item]>0:seen_items[item]=true
	bar.update_counts(inventory)
	if last_action!=plan.doing:
		last_action=plan.doing
		deadline=game.elapsed+4
	activity.text=plan.doing+"\n→ "+plan.goal
	hand.text="Na mão: "+game.FX.hand_item(a,game.data.tiles)
	progress.get_parent().visible=a.duration>0 and a.wait>0
	progress.size.x=234*clampf(1.0-float(a.wait)/maxf(1,a.duration),0,1)
	return plan

func toast(message):
	var label=T.label(self,message,12,0,212,32,T.GOLD,16)
	label.add_theme_stylebox_override("normal",T.frame())
	label.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	notices.push_front(label)
	var tween=label.create_tween()
	tween.tween_interval(3 if reduced else 2.84)
	if not reduced:tween.tween_property(label,"modulate:a",0,.16)
	tween.tween_callback(func():
		notices.erase(label)
		label.queue_free())

func _process(_delta):
	if not visible or game.screen!="world" or game.data.get("me")==null:return
	var connected=game.ready_ws and not game.data.get("paused",false) and game.status.text==""
	dot.color=Color("a2d94e" if connected else "ef5349")
	dot.tooltip_text="Conectado" if connected else (game.status.text if game.status.text!="" else "Sem conexão ou simulação pausada")
	alert.modulate.a=1 if reduced else .75+.25*sin(game.elapsed*6)
	for i in notices.size():
		notices[i].position.y=size.y-116-i*36
	var a=game.data.me
	balloon.visible=game.elapsed<deadline and a.hp>0 and game.zoom>.8
	if balloon.visible:
		var p=game.positions.get(int(game.data.id),game.point(a.pos))
		if a.wait>0 and (a.action=="Extraindo minério" or (a.action=="Coletando" and int(game.data.tiles[int(a.pos)]) in [3,4,17])):
			p=game.point(int(a.pos))+Vector2(-23,0)
		balloon.position=(size/2+(p-game.cam)*game.zoom/scale.x-Vector2(127,30*game.zoom/scale.x+96)).round()
		balloon.modulate.a=1 if reduced else clampf((deadline-game.elapsed)/.16,0,1)

func shortcut(event):
	if not event is InputEventKey or not event.pressed or event.echo:return false
	if event.keycode==KEY_ESCAPE:
		if not visible:show()
		elif game.inspect_pos>=0:game.close_inspect()
		elif game.tab!="":game.show_tab("")
		else:game.back()
		return true
	if get_viewport().gui_get_focus_owner() is LineEdit:return false
	if event.keycode==KEY_H:
		visible=not visible
		return true
	var index=Dock.KEYS.find(event.keycode)
	if index<0:return false
	show()
	game.show_tab(Dock.TABS[index])
	return true
