extends Window
var game
var playing:bool
var search:=LineEdit.new()
var secret:=LineEdit.new()
var items:=ItemList.new()
var note:=Label.new()
var editor:=TextEdit.new()
var selected:=""
var catalog=[]
var previous_status:=""
var used_online=false

func add(control,x,y,w,h):
	control.position=Vector2(x,y)
	control.size=Vector2(w,h)
	add_child(control)
	return control

func text_label(value,x,y):
	var l=Label.new()
	l.text=value
	add(l,x,y,700,26)

func button(value,x,y,w,fn):
	var b=Button.new()
	b.text=value
	b.pressed.connect(fn)
	add(b,x,y,w,40)

func open(c,in_world):
	game=c
	playing=in_world
	title="Modelo e personalidade"
	size=Vector2i(740,610)
	transient=true
	exclusive=true
	close_requested.connect(queue_free)
	c.add_child(self)
	var bg=ColorRect.new()
	bg.color=Color("102622")
	add(bg,0,0,740,610)
	if OS.has_feature("web"):
		text_label("IA local no navegador",24,16)
		text_label("Para conectar a OpenAI, abra a versão para computador.",24,52)
	else:
		text_label("OpenAI   ·   A chave fica apenas nesta sessão.",24,16)
		secret.secret=true
		secret.max_length=512
		secret.placeholder_text="Chave da API OpenAI"
		add(secret,24,48,507,40)
		button("Consultar modelos",542,48,175,connect_key)
		secret.text_submitted.connect(func(_s):connect_key())
	add(note,24,93,691,27)
	search.placeholder_text="Buscar por nome, por exemplo GPT"
	search.text_changed.connect(func(_s):fill())
	add(search,24,126,692,38)
	add(items,24,170,692,144)
	items.item_selected.connect(func(i):selected=items.get_item_metadata(i))
	text_label("Prompt de personalidade   ·   até 1.500 caracteres",24,323)
	editor.wrap_mode=TextEdit.LINE_WRAPPING_BOUNDARY
	editor.placeholder_text="Ex.: Sou cauteloso, gosto de explorar e prefiro não caçar."
	editor.text=c.data.me.get("prompt","") if playing else c.personality
	add(editor,24,353,692,107)
	text_label("Online, a conversa, o prompt e o estado vão à OpenAI e podem gerar custos.",24,468)
	text_label("Modelos sem suporte a texto acionam a IA local.",24,495)
	button("Cancelar",24,547,130,queue_free)
	button("Aplicar",542,547,175,apply_selection)
	selected=c.data.me.model if playing else c.model
	refresh()
	popup_centered()

func connect_key():
	var value=secret.text.strip_edges()
	secret.clear()
	if value.length()<12 or " " in value:
		note.text="Confira a chave e tente novamente."
		return
	if not game.ready_ws:
		note.text="Aguarde a conexão com o servidor do jogo."
		return
	used_online=true
	game.send({"op":"Connect","token":value})
	note.text="Consultando modelos…"

func fill():
	items.clear()
	var options=[""]
	options.append_array(catalog)
	for id in options:
		if id!="" and not search.text.strip_edges().is_empty() and not id.to_lower().contains(search.text.strip_edges().to_lower()):continue
		var i=items.add_item("IA local" if id=="" else id)
		items.set_item_metadata(i,id)
		if id==selected:items.select(i)

func refresh():
	catalog=game.data.get("models",[])
	previous_status=game.data.get("ai_status","")
	if OS.has_feature("web"):
		note.text="Descreva a personalidade abaixo."
	else:
		note.text=("%d modelos na conta   ·   "%catalog.size()+previous_status) if catalog.size() else (previous_status if previous_status!="" else "Use IA local ou conecte sua conta para listar modelos.")
	fill()

func _process(_delta):
	if game!=null and (previous_status!=game.data.get("ai_status","") or catalog!=game.data.get("models",[])):
		refresh()

func apply_selection():
	if editor.text.length()>1500:
		note.text="Reduza o prompt para 1.500 caracteres."
		return
	if selected!="" and not catalog.has(selected):
		note.text="Conecte a conta ou selecione IA local."
		return
	if playing:
		game.send({"op":"Personality","prompt":editor.text})
		game.send({"op":"Model","model":selected})
	else:
		game.model=selected
		game.personality=editor.text
		game.build()
	queue_free()
