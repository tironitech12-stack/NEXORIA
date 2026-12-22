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
var hosted=false
var preview=[]
var request_deadline:=0

func local_connection():
	if not OS.has_feature("web"):
		return true
	var host=str(JavaScriptBridge.eval("window.location.hostname"))
	var origin=str(JavaScriptBridge.eval("window.location.origin"))
	var url=game.server_url()
	return host in ["127.0.0.1","localhost"] and origin.begins_with("http://"+host+":") and url.begins_with("ws://")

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
	hosted=game.data.get("ai_unlock",false) and game.server_url().begins_with("wss://")
	if not local_connection() and not hosted:
		text_label("Modelos do servidor",24,16)
		text_label("O acesso ao GPT requer HTTPS e configuração da OpenAI no servidor.",24,52)
	else:
		text_label("OpenAI · Use o código privado do servidor. Nunca digite sua chave API." if hosted else "IA do computador ou OpenAI   ·   a chave paga fica só nesta sessão.",24,16)
		secret.secret=true
		secret.max_length=512
		secret.placeholder_text="Código privado do servidor" if hosted else "Chave da API OpenAI, se for usar GPT"
		add(secret,24,48,507,40)
		button("Desbloquear" if hosted else "Consultar modelos",542,48,175,connect_key)
		secret.text_submitted.connect(func(_s):connect_key())
	add(note,24,93,691,27)
	search.placeholder_text="Buscar modelo GPT" if hosted else "Buscar por nome, por exemplo llama ou GPT"
	search.text_changed.connect(func(_s):fill())
	add(search,24,126,692,38)
	add(items,24,170,692,144)
	items.item_selected.connect(func(i):selected=items.get_item_metadata(i))
	text_label("Prompt de personalidade   ·   até 1.500 caracteres",24,323)
	editor.wrap_mode=TextEdit.LINE_WRAPPING_BOUNDARY
	editor.placeholder_text="Ex.: Sou cauteloso, gosto de explorar e prefiro não caçar."
	editor.text=c.data.me.get("prompt","") if playing else c.personality
	add(editor,24,353,692,107)
	text_label("O código libera o uso pago. Nunca informe uma chave de API." if hosted else "Ollama no computador não gera cobrança. GPT online pode gerar custos.",24,468)
	text_label("O modelo pessoal atende suas conversas. O vale usa um modelo separado." if hosted else "O modelo atende o vale. Decisões em rodízio e conversas.",24,495)
	button("Cancelar",24,547,130,queue_free)
	button("Aplicar",542,547,175,apply_selection)
	selected=c.data.me.model if playing else c.model
	refresh()
	popup_centered()

func connect_key():
	if not local_connection() and not hosted:
		return
	var value=secret.text.strip_edges()
	secret.clear()
	if value.length()<12 or " " in value:
		note.text="Informe o código privado do servidor." if hosted else "Confira a chave e tente novamente."
		return
	if not game.ready_ws:
		note.text="Aguarde a conexão com o servidor do jogo."
		return
	if hosted and (value.begins_with("sk-") or value.length()<24):
		note.text="Use o código privado do servidor."
		return
	request_deadline=Time.get_ticks_msec()+20000
	game.send({"op":"Unlock" if hosted else "Connect","token":value})
	note.text="Consultando modelos…"

func fill():
	items.clear()
	var options=[""]
	if hosted and catalog.is_empty():options.append_array(preview)
	if "gpt-6-luna" in catalog:options.append("gpt-6-luna")
	for model_id in catalog:
		if model_id!="gpt-6-luna":options.append(model_id)
	for id in options:
		if id!="" and not search.text.strip_edges().is_empty() and not id.to_lower().contains(search.text.strip_edges().to_lower()):continue
		var i=items.add_item("IA local" if id=="" else id)
		if id!="" and not catalog.has(id):
			items.set_item_text(i,id+"   ·   requer código")
			items.set_item_disabled(i,true)
		items.set_item_metadata(i,id)
		if id==selected:items.select(i)

func refresh():
	preview=game.data.get("model_preview",[])
	catalog=game.data.get("models",[])
	previous_status=game.data.get("ai_status","")
	if hosted and catalog.is_empty():
		note.text=previous_status if previous_status!="" else "Digite o código para liberar os modelos pessoais."
	elif not local_connection() and not hosted and catalog.is_empty():
		note.text="IA local disponível nesta sessão."
	else:
		note.text=("%d modelos   ·   "%catalog.size()+previous_status) if catalog.size() else (previous_status if previous_status!="" else "Instale o Ollama para IA grátis no computador, ou conecte uma conta paga.")
	fill()

func _process(_delta):
	if request_deadline>0 and game.data.get("ai_denied",false):
		request_deadline=0
		note.text="Acesso negado. Confira o código e as sessões disponíveis."
	if request_deadline>0 and Time.get_ticks_msec()>request_deadline:
		request_deadline=0
		if catalog.is_empty() and game.data.get("ai_status","")=="":
			note.text="Servidor ocupado. Tente novamente."
	if game!=null and (previous_status!=game.data.get("ai_status","") or preview!=game.data.get("model_preview",[]) or catalog!=game.data.get("models",[])):
		refresh()

func apply_selection():
	if editor.text.length()>1500:
		note.text="Reduza o prompt para 1.500 caracteres."
		return
	if selected!="" and not catalog.has(selected):
		note.text="Desbloqueie o modelo com o código privado." if hosted else "Conecte a conta ou selecione IA local."
		return
	if playing:
		game.send({"op":"Personality","prompt":editor.text})
		game.send({"op":"Model","model":selected})
	else:
		game.model=selected
		game.personality=editor.text
		game.build()
	queue_free()
