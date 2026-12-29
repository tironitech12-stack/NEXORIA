extends Node
# Camada de toque do celular: Android, iOS e navegador do celular. No computador ela não é criada.
# Em pé (`tall`) o HUD, o menu e as janelas usam uma coluna; deitado, o layout de sempre.
# Para testar no computador: NEXORIA_TOUCH=<pixels por ponto>, NEXORIA_SAFE=<esq,topo,dir,base em pixels>.
const T=preload("res://theme.gd")
const Hit=preload("res://touch_button.gd")
const TARGET=44.0 # menor alvo de toque, em pontos (dp no Android, pt no iOS)
const SLOP=10.0 # quanto o dedo pode tremer, em pontos, antes de virar arraste
const FILE="user://servidor.cfg"
const CREATE=Rect2(136,48,670,880) # tela de criação em duas colunas
const ZOOM_MIN=.39
const ZOOM_MAX=5.0
const CLOSER=1.4
const NARROW=400.0 # largura das janelas em pé
static var enabled=null
static var web_edges=PackedFloat64Array()
static var web_edges_at=-9999

var game
var fingers={} # dedos que começaram no mapa: índice -> posição
var press_at=Vector2.ZERO
var moved=false # este gesto já virou arraste ou pinça: soltar não é clique
var past=1.0 # quanto a pinça já insistiu em afastar além do máximo
var pan={} # dedo que rola uma lista ou uma tela maior que a área visível
var stages={}
var shape=[]
var standing=false
var web_check=0.0
var web_mode=""
var web_keyboard=0.0
var check=0.0
var keyboard=-1.0 # altura do teclado em pixels; os testes trocam o valor
var server_button
var leaving=-9999
var notice

# Uma tela feita para 1280x720, ampliada para o dedo e rolável quando não cabe.
class Stage:
	var node
	var content:Rect2
	var zone:Rect2
	var zoom:=1.0
	var scroll:=0.0
	var lift:=0.0
	var thumb:ColorRect
	var bar:Panel

	func room():
		return maxf(0,content.size.y*zoom-zone.size.y)

	func apply():
		scroll=clampf(scroll,0,room())
		var spare=maxf(0,zone.size.y-content.size.y*zoom)/2
		var at=zone.position+Vector2((zone.size.x-content.size.x*zoom)/2,spare-scroll-lift)-content.position*zoom
		if node is Window:node.canvas_transform=Transform2D(0,Vector2.ONE*zoom,0,at.round())
		elif node is CanvasLayer:
			node.scale=Vector2.ONE*zoom
			node.offset=at.round()
		else:
			node.scale=Vector2.ONE*zoom
			node.position=at.round()-node.get_parent().global_position
		thumb.visible=room()>1
		if thumb.visible:
			var tall=zone.size.y*zone.size.y/(zone.size.y+room())
			thumb.size=Vector2(6,tall)
			thumb.position=Vector2(minf(zone.end.x-8,zone.get_center().x+content.size.x*zoom/2+4),zone.position.y+(zone.size.y-tall)*scroll/room())

static func on():
	if enabled==null:enabled=OS.has_feature("mobile") or OS.has_environment("NEXORIA_TOUCH") or web_touch()
	return enabled

# No navegador vale o dedo como ponteiro principal: pega o iPad, que se apresenta como Mac,
# e deixa de fora o notebook com tela de toque.
static func web_touch():
	return OS.has_feature("web") and (OS.has_feature("web_android") or OS.has_feature("web_ios") or bool(JavaScriptBridge.eval("navigator.maxTouchPoints>0&&matchMedia('(pointer:coarse)').matches")))

static func tall(node):
	if not on():return false
	var view=node.get_tree().root.get_visible_rect().size
	return view.y>view.x

# Em pé a tela é estreita: a câmera chega mais perto para gente e botões terem o mesmo tamanho.
static func closer(node):
	return CLOSER if tall(node) else 1.0

# Pixels por ponto. No Android 1 dp são 160 dpi; no iOS a escala da tela já é 2 ou 3.
static func density():
	if OS.has_environment("NEXORIA_TOUCH"):return maxf(.5,OS.get_environment("NEXORIA_TOUCH").to_float())
	if OS.has_feature("android"):return maxf(1,DisplayServer.screen_get_dpi()/160.0)
	return maxf(1,DisplayServer.screen_get_scale())

static func stretch(node):
	return maxf(.01,node.get_tree().root.get_final_transform().get_scale().x)

# Quantas unidades do viewport cabem em um ponto.
static func unit(node):
	return density()/stretch(node)

# Área livre de recorte da câmera e barras, em unidades do viewport.
static func safe(node):
	var view=node.get_tree().root.get_visible_rect()
	if not on():return view
	var edges=[0.0,0.0,0.0,0.0]
	if OS.has_environment("NEXORIA_SAFE"):
		var given=OS.get_environment("NEXORIA_SAFE").split_floats(",")
		for i in mini(4,given.size()):edges[i]=given[i]
	elif OS.has_feature("web"):
		var found=web_safe()
		for i in mini(4,found.size()):edges[i]=found[i]
	elif OS.has_feature("mobile"):
		var area=Rect2(DisplayServer.get_display_safe_area())
		var window=Rect2(DisplayServer.window_get_position(),DisplayServer.window_get_size())
		if area.has_area():edges=[area.position.x-window.position.x,area.position.y-window.position.y,window.end.x-area.end.x,window.end.y-area.end.y]
	for i in 4:edges[i]=maxf(0,edges[i])/stretch(node)
	return view.grow_individual(-edges[0],-edges[1],-edges[2],-edges[3])

# Recorte e barras segundo o navegador, em pixels. A leitura mexe na página, então vale por um instante.
static func web_safe():
	if Time.get_ticks_msec()-web_edges_at>300:
		web_edges_at=Time.get_ticks_msec()
		web_edges=str(JavaScriptBridge.eval("(function(){var d=window.nexoriaSafe;if(!d){d=document.createElement('div');d.style.cssText='position:fixed;left:0;top:0;width:0;height:0;visibility:hidden;pointer-events:none;padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left)';document.body.appendChild(d);window.nexoriaSafe=d}var s=getComputedStyle(d),r=window.devicePixelRatio||1;return [s.paddingLeft,s.paddingTop,s.paddingRight,s.paddingBottom].map(function(v){return parseFloat(v)*r}).join(',')})()")).split_floats(",")
	return web_edges

# --- Tela cheia no navegador ---

# "cheia": já está; "app": aberto pelo ícone; "pode": o navegador permite; "instalar": iPhone, só pelo ícone.
static func web_screen():
	return str(JavaScriptBridge.eval("(function(){var d=document;if(d.fullscreenElement||d.webkitFullscreenElement)return 'cheia';if(navigator.standalone||matchMedia('(display-mode: standalone)').matches||matchMedia('(display-mode: fullscreen)').matches)return 'app';var e=d.documentElement;return e.requestFullscreen||e.webkitRequestFullscreen?'pode':'instalar'})()"))

# A página inteira, e não só o canvas: o campo do teclado virtual fica fora do canvas.
static func toggle_web_screen():
	JavaScriptBridge.eval("(function(){var d=document,e=d.documentElement,p;if(d.fullscreenElement||d.webkitFullscreenElement)p=(d.exitFullscreen||d.webkitExitFullscreen).call(d);else p=(e.requestFullscreen||e.webkitRequestFullscreen).call(e,{navigationUI:'hide'});if(p&&p.catch)p.catch(function(){})})()")

# --- Endereço do servidor ---

static func server():
	var cfg=ConfigFile.new()
	if cfg.load(FILE)!=OK:return ""
	var url=str(cfg.get_value("servidor","endereco",""))
	return url if problem(url)=="" else ""

static func save_server(url):
	var cfg=ConfigFile.new()
	cfg.set_value("servidor","endereco",url)
	return cfg.save(FILE)

static func tidy(text):
	var url=text.strip_edges()
	var cut=url.find("://")
	return url if cut<0 else url.left(cut).to_lower()+url.substr(cut)

# Devolve "" quando o endereço serve, ou o motivo em português.
static func problem(url):
	if url=="":return "Digite o endereço do servidor."
	if not url.begins_with("ws://") and not url.begins_with("wss://"):return "O endereço precisa começar com ws:// ou wss://."
	var parts=RegEx.create_from_string("^wss?://(\\[[0-9A-Fa-f:.]+\\]|[A-Za-z0-9]([A-Za-z0-9.-]*[A-Za-z0-9])?)(:([0-9]{1,5}))?(/[^\\s?#]*)?$").search(url)
	if parts==null:return "Confira o endereço. Exemplo de formato: ws://IP-DO-COMPUTADOR:17342"
	if parts.get_string(3)!="" and (int(parts.get_string(4))<1 or int(parts.get_string(4))>65535):return "A porta vai de 1 a 65535."
	if parts.get_string(1).to_lower() in ["localhost","[::1]"] or parts.get_string(1).begins_with("127."):return "Esse endereço é o próprio celular. Use o IP do computador do servidor."
	return ""

func ask_server():
	if game.has_node("ServerMenu"):return
	var win=Window.new()
	win.name="ServerMenu"
	win.title="Servidor do jogo"
	win.size=Vector2i(620,232)
	win.transient=true
	win.exclusive=true
	win.theme=T.make()
	win.close_requested.connect(win.queue_free)
	game.add_child(win)
	var bg=T.put(win,Panel.new(),0,0,620,232)
	T.label(bg,"Endereço do servidor (ws:// ou wss://)",20,10,580,26,T.GOLD,17)
	var field=T.put(bg,LineEdit.new(),20,42,580,46)
	field.name="Endereco"
	field.max_length=200
	field.virtual_keyboard_type=LineEdit.KEYBOARD_TYPE_URL
	field.placeholder_text="ws://IP-DO-COMPUTADOR:17342"
	field.text=server()
	var note=T.label(bg,"A chave do seu personagem vai para esse servidor. Use só um servidor de confiança.",20,94,580,48,T.CREAM,15)
	note.name="Aviso"
	note.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	var confirm=func():
		var url=tidy(field.text)
		var wrong=problem(url)
		if wrong=="" and save_server(url)!=OK:wrong="Não foi possível salvar o endereço neste aparelho."
		if wrong!="":
			note.text=wrong
			note.add_theme_color_override("font_color",Color("ff9a7a"))
			return
		win.queue_free()
		game.back()
	field.text_submitted.connect(func(_text):confirm.call())
	T.button(bg,"Cancelar",20,164,200,48,win.queue_free)
	T.button(bg,"Salvar e conectar",340,164,260,48,confirm)
	win.popup_centered()

# --- Montagem ---

func setup(c):
	game=c
	name="Touch"
	process_priority=100
	get_tree().quit_on_go_back=false
	get_tree().node_added.connect(adapt)
	# Na primeira vez, o mapa começa livre; depois vale o que a pessoa deixou aberto.
	var cfg=ConfigFile.new()
	cfg.load(Prefs.PATH)
	for id in ["card","inventory","clock"]:
		if not cfg.has_section_key("hud",id):Prefs.folds[id]=true

func dress_menu():
	# Chamado quando o menu já existe: botões grandes em duas colunas e o endereço do servidor.
	var opening=game.opening
	for node in opening.find_children("*","BaseButton",true,false):adapt(node)
	for b in opening.buttons:
		b.size=Vector2(452,84)
		b.add_theme_font_size_override("font_size",30)
	server_button=opening.make_button(opening.choices,"",ask_server)
	server_button.size=Vector2(916,84)
	server_button.clip_text=true
	server_button.add_theme_font_size_override("font_size",26)
	standing=tall(self)
	if standing:game.zoom*=CLOSER
	opening.buttons[0].pressed.connect(func():
		if game.data.is_empty():ask_server())
	var layer=CanvasLayer.new()
	layer.layer=50
	add_child(layer)
	for key in ["menu","create"]:
		var stage=Stage.new()
		stage.node=opening.popup if key=="menu" else game.ui
		stage.thumb=make_thumb(layer)
		stage.content=Rect2(128,40,1024,640)
		stages[key]=stage
	notice=T.label(layer,"Toque em voltar de novo para sair",0,0,340,40,T.GOLD,17)
	notice.add_theme_stylebox_override("normal",T.frame())
	notice.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	notice.hide()

# Criação de personagem: a terceira coluna desce e a tela rola, em vez de encolher tudo.
func stack_create():
	if tall(self):
		stand_create()
		return
	for node in game.ui.get_children():
		if not node is Control or node.is_queued_for_deletion() or node==game.status:continue
		if node is Panel and node.size.x>1000:node.size=CREATE.size
		elif node.position.y>=600:
			node.position.y=842
			if node.position.x<300:node.size.x=110
			elif node.position.x<800:
				node.position.x=295
				node.size.x=226
			else:
				node.position.x=531
				node.size.x=236
		elif node.position.x>=800:node.position+=Vector2(-320,366)
		elif node is TextEdit:node.size=Vector2(270,190)

# Em pé: uma coluna só. Cada campo é o par rótulo + controle da tela original.
const STAND={
	Vector2(485,112):[0,430],Vector2(485,184):[1,430],Vector2(485,256):[0,502],Vector2(485,328):[1,502],
	Vector2(485,400):[0,574],Vector2(805,328):[1,574],Vector2(805,112):[0,646],Vector2(805,184):[1,646],
	Vector2(805,256):[2,718],Vector2(805,400):[2,790]}
const STAND_CREATE=Rect2(150,48,320,1196)
func stand_create():
	for node in game.ui.get_children():
		if not node is Control or node.is_queued_for_deletion() or node==game.status:continue
		var at=node.position
		if node is Panel and node.size.x>1000:
			node.size=STAND_CREATE.size
			node.position.x=STAND_CREATE.position.x
		elif at.y>=600:
			node.position=Vector2(160,1100 if at.x>800 else (1046 if at.x>300 else 1154))
			node.size=Vector2(300,48)
		elif node is TextEdit:
			node.position=Vector2(160,942)
			node.size=Vector2(300,90)
		elif at.x<450 and at.y>=480:node.position=Vector2(160,916)
		elif at.x>=480:
			var row=at if STAND.has(at) else at-Vector2(0,26)
			if not STAND.has(row):continue
			var slot=STAND[row]
			node.position=Vector2(160+(154 if slot[0]==1 else 0),slot[1]+50+at.y-row.y)
			node.size.x=300 if slot[0]==2 else 146
		elif at==Vector2(174,66):node.position.x=164

func make_thumb(parent):
	var thumb=ColorRect.new()
	thumb.color=Color(T.GOLD,.75)
	thumb.mouse_filter=Control.MOUSE_FILTER_IGNORE
	thumb.hide()
	parent.add_child(thumb)
	return thumb

func adapt(node):
	if node is BaseButton and node.get_script()==null:
		node.set_script(Hit)
		if node is OptionButton:node.action_mode=BaseButton.ACTION_MODE_BUTTON_RELEASE # senão rolar sobre a lista a abriria
		node.tooltip_text="" # depois do toque a dica ficaria presa sobre o botão
	elif node is ScrollContainer:node.scroll_deadzone=1000000 # a rolagem por toque é a desta camada
	elif node is RichTextLabel:node.selection_enabled=false
	elif node is AcceptDialog:return
	elif node is PopupMenu:
		node.add_theme_constant_override("v_separation",int(TARGET/1.1-21))
		node.about_to_popup.connect(fit_menu.bind(node),CONNECT_DEFERRED)
	elif node is Window and not node is Popup and game.is_ancestor_of(node):
		node.window_input.connect(window_input.bind(node))
		dress_window.call_deferred(node)

func fit_menu(menu):
	if not is_instance_valid(menu) or not menu.visible:return
	var area=safe(self)
	var size_up=unit(self)*1.1
	menu.content_scale_factor=size_up
	menu.max_size=Vector2i(area.size)
	menu.size=Vector2i(Vector2(menu.size.x,0))
	# Folga para as bordas do tema; sem ela sobra uma barra de rolagem à toa.
	menu.size.y=mini(int(area.size.y),menu.size.y+int(14*size_up))
	var edge=(area.end-Vector2(menu.size)).max(area.position)
	menu.position=Vector2i(Vector2(menu.position).clamp(area.position,edge))

func dress_window(win):
	if not is_instance_valid(win) or win.is_queued_for_deletion() or stages.has(win):return
	forget()
	arrange(win)
	var stage=Stage.new()
	stage.node=win
	stage.content=Rect2(Vector2.ZERO,Vector2(win.size))
	# Faixa própria no lugar da barra de título, que é pequena demais para o dedo.
	win.borderless=true
	var layer=CanvasLayer.new()
	layer.layer=10
	win.add_child(layer)
	stage.bar=T.put(layer,Panel.new(),0,0,100,TARGET)
	stage.bar.theme=T.make()
	stage.bar.name="Faixa"
	T.label(stage.bar,win.title,14,0,400,TARGET,T.GOLD,18)
	T.button(stage.bar,"×",0,2,60,TARGET-4,func():win.close_requested.emit()).add_theme_font_size_override("font_size",24)
	stage.thumb=make_thumb(layer)
	stages[win]=stage
	win.tree_exiting.connect(func():
		stages.erase(win)
		forget())
	fit_window(stage)

# --- Janelas em pé ---

# Refaz a janela em uma coluna, ou devolve o desenho original quando a tela volta a deitar.
func arrange(win):
	if win.has_method("stand"):
		win.stand(tall(self))
		return
	var root=win
	var items=controls(win)
	if items.size()==1 and items[0].get_child_count()>1:
		root=items[0]
		items=controls(root)
	if not win.has_meta("wide"):
		var wide=[Vector2(win.size)]
		for c in items:wide.append([c,Rect2(c.position,c.size),c.autowrap_mode if c is Label else 0])
		win.set_meta("wide",wide)
		if not tall(self):return
	var plan=win.get_meta("wide")
	var full=plan[0]
	if not tall(self):
		for p in plan.slice(1):
			if not is_instance_valid(p[0]):continue
			if p[0] is Label:p[0].autowrap_mode=p[2]
			p[0].position=p[1].position
			p[0].size=p[1].size
		if root!=win:root.size=full
		win.size=Vector2i(full)
		return
	for p in plan.slice(1):
		if not is_instance_valid(p[0]):continue
		# Sem isto o texto comprido impõe a própria largura.
		if p[0] is Label or p[0] is OptionButton:p[0].clip_text=true
		if p[0] is OptionButton:p[0].fit_to_longest_item=false
	var tall_size=Vector2(NARROW,flow(plan.slice(1).filter(func(p):return is_instance_valid(p[0])),full))
	for p in plan.slice(1):
		if p[1].size.x>=full.x-1 and p[1].size.y>=full.y-1:p[0].size=tall_size
	if root!=win:root.size=tall_size
	win.size=Vector2i(tall_size)

func controls(node):
	return node.get_children().filter(func(c):return c is Control and not c.is_queued_for_deletion())

# Distribui as peças em linhas de até NARROW de largura e devolve a altura usada.
func flow(plan,full):
	const PAD=14.0
	const GAP=8.0
	var inner=NARROW-PAD*2
	var parts=plan.filter(func(p):return p[1].size.x<full.x-1 or p[1].size.y<full.y-1)
	parts.sort_custom(func(a,b):return a[1].position.y<b[1].position.y if absf(a[1].position.y-b[1].position.y)>12 else a[1].position.x<b[1].position.x)
	var rows=[]
	for p in parts:
		if rows.is_empty() or p[1].position.y-rows[-1][0][1].position.y>12:rows.append([])
		rows[-1].append(p)
	# Fileiras de botões iguais viram um bloco só, para não sobrar buraco.
	var blocks=[]
	for row in rows:
		var grid=row.size()>2 and row.all(func(p):return p[0] is Button)
		if grid and not blocks.is_empty() and blocks[-1].grid==row.size() and row[0][1].position.y-blocks[-1].items[-1][1].end.y<20:blocks[-1].items.append_array(row)
		else:blocks.append({"grid":row.size() if grid else 0,"items":row.duplicate()})
	var y=PAD
	for block in blocks:
		var items=block.items
		var need=0.0
		for p in items:need=maxf(need,wish(p[0]))
		var cols=clampi(int((inner+GAP)/(need+GAP)),1,items.size())
		if items.size()==2 and wish(items[0][0])+wish(items[1][0])+GAP<=inner:cols=2
		var i=0
		while i<items.size():
			var line=items.slice(i,i+cols)
			i+=cols
			var width=(inner-GAP*(line.size()-1))/line.size()
			var x=PAD
			var high=0.0
			for k in line.size():
				var c=line[k][0]
				var w=width
				if line.size()==2 and need>width:w=maxf(wish(c),inner-GAP-wish(line[1-k][0])) if k==0 else inner-GAP-line[0][0].size.x
				var h=line[k][1].size.y
				if c is Label:
					c.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
					var text=c.get_theme_font("font").get_multiline_string_size(c.text,HORIZONTAL_ALIGNMENT_LEFT,w,c.get_theme_font_size("font_size"))
					h=maxf(h,text.y+6)
				elif c is BaseButton or c is LineEdit:h=maxf(h,46)
				c.position=Vector2(x,y)
				c.size=Vector2(w,h)
				x+=w+GAP
				high=maxf(high,h)
			y+=high+GAP
	return y+PAD-GAP

# Largura mínima para o texto caber; campo e lista aceitam qualquer uma.
func wish(c):
	if c is Label or c is Button and not c is OptionButton:
		return c.get_theme_font("font").get_string_size(c.text,HORIZONTAL_ALIGNMENT_LEFT,-1,c.get_theme_font_size("font_size")).x+(24 if c is Button else 4)
	return 110.0

func fit_window(stage):
	var area=safe(self)
	var u=unit(self)
	var head=TARGET*u
	var wanted=clampf((area.size.y-head)/stage.content.size.y,1.1*u,1.35*u)
	stage.zoom=minf(area.size.x/stage.content.size.x,wanted)
	var win=stage.node
	var box=Vector2(stage.content.size.x*stage.zoom,minf(area.size.y,stage.content.size.y*stage.zoom+head)).floor()
	win.size=Vector2i(box)
	win.position=Vector2i(area.position+(area.size-box)/2)
	win.oversampling_override=stage.zoom*stretch(self)
	stage.zone=Rect2(0,head,box.x,box.y-head)
	stage.bar.scale=Vector2.ONE*u
	stage.bar.size=Vector2(box.x/u,TARGET)
	stage.bar.get_child(0).size.x=stage.bar.size.x-90
	stage.bar.get_child(1).position.x=stage.bar.size.x-62
	stage.apply()

# --- A cada quadro ---

func _process(dt):
	check-=dt
	if check<=0:
		# Girar o aparelho 180° troca o lado do recorte sem mudar o tamanho da janela.
		check=.4
		if OS.has_feature("web"):web_mode=web_screen()
		var now=[safe(self),unit(self)]
		if now!=shape:
			shape=now
			if tall(self)!=standing:turn()
			for key in stages:
				if key is Window:fit_window(stages[key])
			if game.screen=="world" and is_instance_valid(game.hud):game.hud.layout()
	if OS.has_feature("web"):watch_web_keyboard(dt)
	if game.screen=="menu":place_menu()
	var menu=stages.menu
	var create=stages.create
	if game.screen=="create":
		create.content=STAND_CREATE if standing else CREATE
		fit_screen(create)
		if standing:create.zoom=minf(create.zone.size.x/create.content.size.x,1.35*unit(self))
		game.status.position=Vector2(160,1212) if standing else Vector2(175,892)
		game.status.z_index=1 # o aviso de erro fica sobre o painel, que cobre a tela
	else:
		create.scroll=0
		create.thumb.hide()
	var lift=raise()
	var focus_window=top_window()
	for key in stages:
		var stage=stages[key]
		stage.lift=lift if key is Window and key==focus_window or key is String and key=="create" and focus_window==null else 0.0
		if key is Window:stage.apply()
	if game.screen=="create":create.apply()
	else:
		game.ui.scale=Vector2.ONE
		game.ui.offset=Vector2(0,-lift if focus_window==null else 0.0)
	if game.screen=="menu" and game.opening.popup.visible:
		var panel=null
		for child in game.opening.popup.get_children():
			if child is Control and not child.is_queued_for_deletion():panel=child
		if panel!=null:
			var content=Rect2(panel.position,panel.size).grow(6)
			if content!=menu.content:
				menu.content=content
				menu.scroll=0
			fit_screen(menu)
			menu.apply()
	else:menu.thumb.hide()
	place_meter()
	if game.screen!="world":sharpen(create.zoom if game.screen=="create" else menu.zoom if game.opening.popup.visible else 1.0)
	if notice.visible and (game.screen!="menu" or Time.get_ticks_msec()-leaving>2500):notice.hide()

# Contador de FPS dentro da área segura; no vale, no vão entre o cartão e o relógio.
func place_meter():
	var meter=Prefs.meter
	if not meter.visible:return
	var area=safe(self)
	var middle=area.get_center().x
	if standing:middle=area.position.x+area.size.x*.45
	elif game.screen=="world" and is_instance_valid(game.hud):
		var hud=game.hud
		var left=hud.card.position.x+(214.0 if hud.folds.card.folded() else hud.LEFT)
		var right=(hud.folds.clock.tab if hud.folds.clock.folded() else hud.chip).position.x
		middle=hud.position.x+(left+right)/2*hud.scale.x
	meter.scale=Vector2.ONE*unit(self)
	meter.position=Vector2(middle-meter.size.x*meter.scale.x/2,area.position.y+(66*unit(self) if standing and game.screen=="world" else 4.0))

# Letras desenhadas no tamanho final; no vale, quem cuida disso é o HUD.
func sharpen(zoom):
	var root=get_tree().root
	var value=0.0 if zoom==1.0 else zoom*stretch(self)
	if not is_equal_approx(root.oversampling_override,value):root.oversampling_override=value

func fit_screen(stage):
	stage.zone=safe(self)
	stage.zoom=minf(stage.zone.size.x/stage.content.size.x,clampf(stage.zone.size.y/stage.content.size.y,1.1*unit(self),1.35*unit(self)))

# Girou o aparelho com o jogo aberto.
func turn():
	standing=tall(self)
	game.zoom=clampf(game.zoom*(CLOSER if standing else 1/CLOSER),ZOOM_MIN,ZOOM_MAX*closer(self))
	for key in stages:
		if key is Window:
			arrange(key)
			stages[key].content=Rect2(Vector2.ZERO,Vector2(key.size))
			stages[key].scroll=0
			fit_window(stages[key])
	if game.screen=="create":game.build()
	elif game.screen=="menu" and game.opening.popup.visible:game.opening.close_popup()

# Em pé: uma coluna de botões grandes no chão do vale.
func stand_menu():
	var opening=game.opening
	var area=safe(self)
	area.position-=opening.position
	var u=unit(self)
	var shown=opening.buttons.duplicate()
	if not last_button():shown.pop_back()
	if not OS.has_feature("web"):shown.append(server_button)
	server_button.visible=not OS.has_feature("web") and opening.buttons[2].visible
	var wide=minf(300*u,area.size.x-40*u)
	var y=area.end.y-(shown.size()*64+52)*u
	for b in shown:
		b.size=Vector2(wide,56*u)
		b.position=Vector2(area.get_center().x-wide/2,y)
		b.add_theme_font_size_override("font_size",int((14 if b==server_button else 20)*u))
		y+=64*u
	opening.mute_button.scale=Vector2.ONE*u*.86
	opening.mute_button.position=Vector2(area.end.x-60*u,area.position.y+12*u)

# iOS e web não fecham o jogo sozinhos. Na web o lugar de "Sair" vira a tela cheia.
func last_button():
	var b=game.opening.buttons[3]
	if OS.has_feature("web") and web_mode in ["cheia","pode","instalar"]:
		b.text={"cheia":"Sair da tela cheia","pode":"Tela cheia","instalar":"Instalar no celular"}[web_mode]
		return true
	if OS.has_feature("web") or OS.has_feature("ios"):
		b.hide()
		return false
	return true

func place_menu():
	var opening=game.opening
	if standing:
		stand_menu()
		name_server()
		return
	for b in opening.buttons:
		b.size=Vector2(452,84)
		b.add_theme_font_size_override("font_size",30)
	server_button.size=Vector2(916,84)
	server_button.add_theme_font_size_override("font_size",26)
	var area=safe(self)
	area.position-=opening.position
	for i in 4:
		var b=opening.buttons[i]
		var rise=clampf(b.position.y-(380+i*73),0,20)
		b.position=Vector2(182+i%2*464,408+i/2*92+rise)
	if not last_button() and OS.has_feature("web"):opening.buttons[2].position.x=414
	server_button.position=Vector2(182,592)
	server_button.visible=opening.buttons[2].visible and not OS.has_feature("web")
	name_server()
	opening.mute_button.scale=Vector2.ONE*1.45
	opening.mute_button.position=area.end-Vector2(96,96)

func name_server():
	var opening=game.opening
	var last=opening.buttons[3]
	server_button.disabled=last.disabled
	server_button.modulate.a=last.modulate.a
	var url=game.server_url()
	server_button.text="Servidor  ·  "+(url if url!="" else "toque para informar o endereço")
	if game.data.is_empty():opening.buttons[0].text="Informar servidor" if url=="" else "Conectando..."
	if opening.popup.visible:opening.mute_button.hide() # ficaria por cima das opções ampliadas

# Quanto subir a tela para o campo em foco ficar acima do teclado virtual.
func raise():
	var height=raise_height()
	if height<=0:return 0.0
	var field=typing()
	if field==null:return 0.0
	var win=top_window()
	var now=stages[win].lift if stages.has(win) else (stages.create.lift if game.screen=="create" else -game.ui.offset.y)
	var pose=field.get_global_transform_with_canvas()
	var top=pose.origin.y+now+(float(win.position.y) if win!=null else 0.0)
	var bottom=top+field.size.y*pose.get_scale().y
	var free=get_viewport().get_visible_rect().size.y-height/stretch(self)
	return clampf(bottom+8-free,0,maxf(0,top-safe(self).position.y-(stages[win].zone.position.y if stages.has(win) else 0.0)))

# O navegador não informa a altura do teclado: é o que a área visível perdeu.
func watch_web_keyboard(dt):
	web_check-=dt
	if web_check>0:return
	web_check=.15
	if typing()==null:
		web_keyboard=0.0
		return
	var lost=JavaScriptBridge.eval("(function(){var v=window.visualViewport;return v?Math.max(0,window.innerHeight-v.height-v.offsetTop)*(window.devicePixelRatio||1):0})()")
	web_keyboard=float(lost) if lost!=null and float(lost)>80*density() else 0.0

func typing():
	var win=top_window()
	var field=(win if win!=null else get_tree().root).gui_get_focus_owner()
	return field if field is LineEdit or field is TextEdit else null

func top_window():
	var open=get_tree().root.get_embedded_subwindows()
	for i in range(open.size()-1,-1,-1):
		if open[i].visible and not open[i] is Popup and not open[i].is_queued_for_deletion():return open[i]
	return null

# --- Dedos ---

func forget():
	fingers.clear()
	pan={}
	moved=true

func _input(e):
	follow_finger(e,null)

func window_input(e,win):
	follow_finger(e,win)

func follow_finger(e,win):
	if e is InputEventScreenTouch:
		if e.pressed:
			if pan.is_empty():
				var target=scroller(win,e.position)
				if target!=null:pan={"index":e.index,"at":e.position,"target":target,"win":win,"active":false}
		else:
			if not pan.is_empty() and pan.index==e.index:pan={}
			if fingers.has(e.index):lift_finger(e)
			rest.call_deferred(win)
	elif e is InputEventScreenDrag:
		if fingers.has(e.index):drag_map(e)
		elif not pan.is_empty() and pan.index==e.index and pan.win==win:drag_list(e)

# O mouse emulado fica parado onde o dedo saiu e o botão pareceria escolhido: tira ele dali.
func rest(win):
	var view=win if is_instance_valid(win) else get_tree().root
	if not view.gui_get_hovered_control() is BaseButton:return
	var away=InputEventMouseMotion.new()
	away.device=InputEvent.DEVICE_ID_EMULATION
	away.position=Vector2(-9999,-9999)
	view.push_input(away,true)

func drag_list(e):
	var target=pan.target
	if not target is Stage and not is_instance_valid(target):
		pan={}
		return
	if not pan.active:
		if e.position.distance_to(pan.at)<SLOP*unit(self):return
		pan.active=true
		# Desiste do botão que estava sob o dedo: rolar não pode apertar nada.
		(pan.win if pan.win!=null else get_tree().root).propagate_notification(Control.NOTIFICATION_SCROLL_BEGIN)
	var step=e.position.y-pan.at.y
	pan.at=e.position
	if target is Stage:target.scroll-=step
	else:target.get_v_scroll_bar().value-=step/target.get_global_transform_with_canvas().get_scale().y

# O que rola quando o dedo começa em `at`: a lista mais próxima ou a tela inteira.
func scroller(win,at):
	var node=under(win if win!=null else get_tree().root,at)
	while node is Control:
		if node is Range or node is TextEdit or not node.get_signal_connection_list("gui_input").is_empty():return null
		if node is ScrollContainer or node is ItemList or node is RichTextLabel:
			var bar=node.get_v_scroll_bar()
			if bar!=null and bar.max_value>bar.page+1:return node
		node=node.get_parent()
	if win!=null:return stages.get(win)
	if game.screen=="create":return stages.create
	if game.screen=="menu" and game.opening.popup.visible:return stages.menu
	return null

func under(node,at):
	for i in range(node.get_child_count()-1,-1,-1):
		var child=node.get_child(i)
		if child is Window or (child is CanvasItem or child is CanvasLayer) and not child.visible:continue
		var inside=child is Control and Rect2(Vector2.ZERO,child.size).has_point(child.get_global_transform_with_canvas().affine_inverse()*at)
		if child is Control and child.clip_contents and not inside:continue
		var found=under(child,at)
		if found!=null:return found
		if inside and child.mouse_filter!=Control.MOUSE_FILTER_IGNORE:return child
	return null

# Só chega aqui o que nenhum painel usou, ou seja, o mapa.
func _unhandled_input(e):
	if game.screen!="world":return
	if e is InputEventScreenTouch:
		if e.pressed:
			if fingers.is_empty():
				moved=false
				past=1.0
				press_at=e.position
			else:moved=true
			fingers[e.index]=e.position
		get_viewport().set_input_as_handled()
	elif e is InputEventScreenDrag or e is InputEventGesture or e is InputEventMouse and e.device==InputEvent.DEVICE_ID_EMULATION:
		# O toque também gera um mouse emulado; o mapa usa só o toque, para não andar em dobro.
		get_viewport().set_input_as_handled()

func drag_map(e):
	var pair=fingers.keys().slice(0,2)
	if pair.size()<2:
		if not moved and e.position.distance_to(press_at)<=SLOP*unit(self):return
		# Na largada conta só o passo atual, sem o salto da folga do dedo.
		var step=e.position-fingers[e.index] if moved else e.relative
		moved=true
		fingers[e.index]=e.position
		game.follow=false
		look_at_point(game.cam-step/game.zoom)
		return
	if not e.index in pair:return
	var before=[fingers[pair[0]],fingers[pair[1]]]
	fingers[e.index]=e.position
	var after=[fingers[pair[0]],fingers[pair[1]]]
	pinch((before[0]+before[1])/2,(after[0]+after[1])/2,after[0].distance_to(after[1])/maxf(1,before[0].distance_to(before[1])))

func pinch(from,to,factor):
	# Já no máximo afastamento e ainda juntando os dedos: abre o mapa total, como a roda no computador.
	if factor<1 and game.zoom<=ZOOM_MIN+.001:
		past*=factor
		if past<.85:
			past=1.0
			game.territory.open()
			forget()
			return
	else:past=1.0
	var center=get_viewport().get_visible_rect().size/2
	var held=game.cam+(from-center)/game.zoom
	game.zoom=clampf(game.zoom*factor,ZOOM_MIN,ZOOM_MAX*closer(self))
	# Seguindo o habitante, a pinça só aproxima; com a câmera livre, o ponto fica sob os dedos.
	if not game.follow:look_at_point(held-(to-center)/game.zoom)

func look_at_point(at):
	game.cam=at.clamp(game.CAM_MIN,game.CAM_MAX)

func lift_finger(e):
	fingers.erase(e.index)
	if not fingers.is_empty() or moved or e.canceled:
		moved=true
		return
	if game.screen!="world" or not is_instance_valid(game.hud):return
	var field=typing()
	if field!=null and raise_height()>0:field.release_focus() # tocar no mapa fecha o teclado, sem andar
	else:game.inspect_click(e.position)

func raise_height():
	if keyboard>=0:return keyboard
	if OS.has_feature("web"):return web_keyboard
	return float(DisplayServer.virtual_keyboard_get_height()) if DisplayServer.has_feature(DisplayServer.FEATURE_VIRTUAL_KEYBOARD) else 0.0

# --- Sistema ---

func _notification(what):
	if game==null:return
	match what:
		NOTIFICATION_WM_GO_BACK_REQUEST:go_back()
		NOTIFICATION_APPLICATION_FOCUS_OUT:forget()
		NOTIFICATION_APPLICATION_PAUSED:
			# O sistema congela o app: fecha a conexão agora em vez de deixá-la pendurada.
			forget()
			game.ws.close()
			game.ws.poll()
			game.ready_ws=false
			game.retry=INF
		NOTIFICATION_APPLICATION_RESUMED:
			if game.retry==INF:
				game.waiting=false
				game.connect_local()

func go_back():
	var field=typing()
	if field!=null and raise_height()>0:
		field.release_focus()
		return
	var open=get_tree().root.get_embedded_subwindows()
	for i in range(open.size()-1,-1,-1):
		if not open[i].visible or open[i].is_queued_for_deletion():continue
		if open[i] is Popup:open[i].hide()
		else:open[i].close_requested.emit()
		return
	if game.territory.visible:
		game.territory.close()
		return
	match game.screen:
		"create":game.back()
		"world":
			# O mesmo caminho do Esc: fecha a construção, depois o painel, depois volta ao menu.
			if game.hud.visible and game.tab=="" and game.inspect_pos<0 and game.inspect_who<0 and game.hud.fold_open():return
			var esc=InputEventKey.new()
			esc.keycode=KEY_ESCAPE
			esc.pressed=true
			game.hud.shortcut(esc)
		_:
			if game.opening.popup.visible:game.opening.close_popup()
			elif Time.get_ticks_msec()-leaving<2500:get_tree().quit()
			else:
				leaving=Time.get_ticks_msec()
				var area=safe(self)
				notice.scale=Vector2.ONE*unit(self)
				notice.position=area.position+Vector2((area.size.x-340*notice.scale.x)/2,12)
				notice.show()
