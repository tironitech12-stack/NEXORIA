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
var paste_cb
var sync_cb
var submit_cb
var paste_box:=""

func local_connection():
	# No celular o servidor é outra máquina: a chave paga passaria pela rede.
	if load("res://touch.gd").on():return false
	if not OS.has_feature("web"):
		return true
	var host=str(JavaScriptBridge.eval("window.location.hostname"))
	var origin=str(JavaScriptBridge.eval("window.location.origin"))
	var url=game.server_url()
	return host in ["127.0.0.1","localhost"] and origin.begins_with("http://"+host+":") and url.begins_with("ws://")

# O código só sai do aparelho por HTTPS (ou fica neste computador).
func needs_code():
	var url=str(game.server_url())
	var safe=url.begins_with("wss://") or url.begins_with("ws://127.0.0.1:") or url.begins_with("ws://localhost:")
	return safe and game.data.get("ai_unlock",false) and game.data.get("models",[]).is_empty()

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
	hosted=game.data.get("ai_public",false) or game.server_url().begins_with("wss://")
	if not local_connection() and not hosted:
		text_label("Modelos do servidor",24,16)
		text_label("O acesso ao GPT requer HTTPS e configuração da OpenAI no servidor.",24,52)
	elif hosted and not needs_code():
		text_label("Escolha o modelo quando quiser. Todos no vale pensam com um modelo.",24,16)
	else:
		text_label("OpenAI · Use o código privado do servidor. Nunca digite sua chave API." if hosted else "IA do computador ou OpenAI   ·   a chave paga fica só nesta sessão.",24,16)
		secret.secret=true
		secret.max_length=512
		secret.editable=true
		secret.shortcut_keys_enabled=true
		secret.context_menu_enabled=true
		secret.middle_mouse_paste_enabled=true
		secret.select_all_on_focus=true
		secret.placeholder_text="Código privado do servidor" if hosted else "Chave da API OpenAI, se for usar GPT"
		add(secret,24,48,400,40)
		button("Colar",430,48,104,paste_code)
		button("Desbloquear" if hosted else "Consultar modelos",542,48,175,connect_key)
		secret.text_submitted.connect(func(_s):connect_key())
		secret.grab_focus.call_deferred()
		install_web_paste()
		if load("res://touch.gd").on() and OS.has_feature("web"):
			# No celular quem abre o teclado é keyboard.gd; sobra só o "Colar".
			JavaScriptBridge.eval("var i=document.getElementById('nexoria-code');if(i)i.remove();",true)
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
	text_label("Escolha um modelo e clique em Aplicar. Pode trocar quando quiser." if hosted else "Ollama no computador não gera cobrança. GPT online pode gerar custos.",24,468)
	text_label("Todos no vale pensam e agem com um modelo. O seu personagem usa o que você escolher." if hosted else "O modelo atende o vale. Decisões em rodízio e conversas.",24,495)
	button("Cancelar",24,547,130,queue_free)
	button("Aplicar",542,547,175,apply_selection)
	selected=c.data.me.model if playing else c.model
	if hosted and game.ready_ws:
		game.send({"op":"Poll"})
	refresh()
	popup_centered()

func apply_paste(raw,target="secret"):
	var text=str(raw).replace("\r","").replace("\n","")
	if target=="search":
		search.text=text.strip_edges()
		fill()
		return
	if target=="editor":
		editor.insert_text_at_caret(str(raw))
		return
	var value=text.strip_edges()
	if value=="":
		note.text="A área de transferência está vazia."
		return
	secret.text=value.left(secret.max_length)
	secret.caret_column=secret.text.length()
	if OS.has_feature("web"):
		JavaScriptBridge.eval("var i=document.getElementById('nexoria-code');if(i)i.value="+JSON.stringify(secret.text)+";",true)
	note.text="Código colado. Clique em Desbloquear." if hosted else "Chave colada. Clique em Consultar modelos."

func paste_target():
	var focus=get_viewport().gui_get_focus_owner()
	if focus==search:return "search"
	if focus==editor:return "editor"
	return "secret"

func paste_code():
	if OS.has_feature("web"):
		JavaScriptBridge.eval("""
		(function(){
			function apply(t){if(t&&window.nexoriaPasteCode)window.nexoriaPasteCode(String(t));}
			var field=document.getElementById('nexoria-code');
			if(field){field.focus();field.select();}
			if(navigator.clipboard&&navigator.clipboard.readText){
				navigator.clipboard.readText().then(apply).catch(function(){
					if(field){field.focus();field.select();}
				});
				return;
			}
			if(field){field.focus();field.select();}
		})();
		""",true)
		note.text="Cole com Ctrl+V no campo do código."
		return
	var clip=DisplayServer.clipboard_get()
	if clip!="":
		apply_paste(clip,paste_target())
	else:
		secret.paste()

func install_web_paste():
	if not OS.has_feature("web"):
		return
	paste_cb=JavaScriptBridge.create_callback(func(args):
		if not is_instance_valid(self):return
		apply_paste(args[0] if args.size()>0 else "",paste_target()))
	sync_cb=JavaScriptBridge.create_callback(func(args):
		if not is_instance_valid(self):return
		secret.text=str(args[0] if args.size()>0 else "").left(secret.max_length))
	submit_cb=JavaScriptBridge.create_callback(func(_args):
		if not is_instance_valid(self):return
		connect_key())
	var window=JavaScriptBridge.get_interface("window")
	window.nexoriaPasteCode=paste_cb
	window.nexoriaSecretSync=sync_cb
	window.nexoriaSecretSubmit=submit_cb
	JavaScriptBridge.eval("""
	(function(){
		var old=document.getElementById('nexoria-code');
		if(old)old.remove();
		var input=document.createElement('input');
		input.id='nexoria-code';
		input.type='password';
		input.autocomplete='off';
		input.spellcheck=false;
		input.maxLength=512;
		input.placeholder='Código privado do servidor';
		input.style.cssText='position:fixed;z-index:40;box-sizing:border-box;border:2px solid #8a5a2b;background:#3a2a1c;color:#fff1d0;padding:0 9px;font:15px sans-serif;outline:none;';
		input.addEventListener('input',function(){if(window.nexoriaSecretSync)window.nexoriaSecretSync(input.value);});
		input.addEventListener('paste',function(){setTimeout(function(){if(window.nexoriaSecretSync)window.nexoriaSecretSync(input.value);},0);});
		input.addEventListener('keydown',function(e){if(e.key==='Enter'){e.preventDefault();if(window.nexoriaSecretSubmit)window.nexoriaSecretSubmit();}});
		document.body.appendChild(input);
		if(!window.nexoriaPasteReady){
			window.nexoriaPasteReady=true;
			document.addEventListener('paste',function(e){
				if(e.target&&e.target.id==='nexoria-code')return;
				if(!window.nexoriaPasteCode||!document.getElementById('nexoria-code'))return;
				var text='';
				if(e.clipboardData)text=e.clipboardData.getData('text');
				if(!text)return;
				e.preventDefault();
				window.nexoriaPasteCode(text);
			},true);
		}
		input.focus();
	})();
	""",true)
	place_web_field()

func place_web_field():
	if not OS.has_feature("web") or not secret.is_inside_tree():
		return
	var canvas=str(JavaScriptBridge.eval("(function(){var c=document.getElementById('canvas');if(!c)return '';var r=c.getBoundingClientRect();return [r.left,r.top,r.width,r.height].join(',');})()"))
	var parts=canvas.split(",")
	if parts.size()!=4:
		return
	var view=get_tree().root.get_visible_rect().size
	if view.x<=0 or view.y<=0:
		return
	var origin=secret.get_screen_position()
	var scale=secret.get_screen_transform().get_scale()
	var left=float(parts[0])+origin.x*float(parts[2])/view.x
	var top=float(parts[1])+origin.y*float(parts[3])/view.y
	var width=secret.size.x*scale.x*float(parts[2])/view.x
	var height=secret.size.y*scale.y*float(parts[3])/view.y
	var box="%s,%s,%s,%s"%[left,top,width,height]
	if box==paste_box:
		return
	paste_box=box
	JavaScriptBridge.eval("(function(){var i=document.getElementById('nexoria-code');if(!i)return;i.style.left='%spx';i.style.top='%spx';i.style.width='%spx';i.style.height='%spx';})();"%[left,top,width,height],true)

func _exit_tree():
	if not OS.has_feature("web"):
		return
	JavaScriptBridge.eval("(function(){var i=document.getElementById('nexoria-code');if(i)i.remove();window.nexoriaPasteCode=null;window.nexoriaSecretSync=null;window.nexoriaSecretSubmit=null;})();",true)

func connect_key():
	if not local_connection() and not hosted:
		return
	if OS.has_feature("web"):
		var typed=str(JavaScriptBridge.eval("(function(){var i=document.getElementById('nexoria-code');return i?i.value:'';})()"))
		if typed!="":
			secret.text=typed
	var value=secret.text.strip_edges()
	secret.clear()
	if OS.has_feature("web"):
		JavaScriptBridge.eval("var i=document.getElementById('nexoria-code');if(i)i.value='';",true)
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
		var i=items.add_item("IA local" if id=="" else (id+"   ·   escolhe as ações (não conversa)" if id.begins_with("jev-") else id))
		if id!="" and not catalog.has(id):
			items.set_item_text(i,id+"   ·   indisponível")
			items.set_item_disabled(i,true)
		items.set_item_metadata(i,id)
		if id==selected:items.select(i)

func refresh():
	preview=game.data.get("model_preview",[])
	catalog=game.data.get("models",[])
	previous_status=game.data.get("ai_status","")
	if hosted and catalog.is_empty():
		note.text=previous_status if previous_status!="" else "Carregando os modelos do servidor."
	elif not local_connection() and not hosted and catalog.is_empty():
		note.text="IA local disponível nesta sessão."
	else:
		note.text=("%d modelos   ·   "%catalog.size()+previous_status) if catalog.size() else (previous_status if previous_status!="" else "Instale o Ollama para IA grátis no computador, ou conecte uma conta paga.")
	fill()

func _process(_delta):
	place_web_field()
	if request_deadline>0 and game.data.get("ai_denied",false):
		request_deadline=0
		note.text="Não foi possível consultar os modelos agora."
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
		note.text="Aguarde os modelos do servidor e escolha um." if hosted else "Conecte a conta ou selecione IA local."
		return
	if playing:
		game.send({"op":"Personality","prompt":editor.text})
		game.send({"op":"Model","model":selected})
	else:
		game.model=selected
		game.personality=editor.text
		game.build()
	queue_free()
