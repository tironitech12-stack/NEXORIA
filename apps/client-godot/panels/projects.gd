extends RefCounted
# Projetos que esperam peças do vale: o que cada um exige e o que já chegou.
const T=preload("res://theme.gd")

static func waiting(a):
	return a.get("business",{}).get("waiting",[])

static func missing(d):
	var left=[]
	for key in d.get("parts",{}):
		var n=int(d.parts[key])-int(d.get("held",{}).get(key,0))
		if n>0:left.append([key,n])
	return left

static func describe(d):
	var text=str(d.name)
	if str(d.get("description",""))!="":text+="\n"+str(d.description)
	for key in d.get("parts",{}):
		var need=int(d.parts[key])
		var have=mini(int(d.get("held",{}).get(key,0)),need)
		var state="pronto" if have>=need else "falta"
		if have<need and key in d.get("unknown",[]):state="ninguém no vale sabe obter ainda"
		text+="\n   %s   %d de %d · %s"%[key,have,need,state]
	if str(d.get("bill",""))!="":text+="\n\nDo que é feito\n"+str(d.bill)
	return text

static func summary(a):
	var parts=[]
	for d in waiting(a):parts.append(describe(d))
	for name in a.get("business",{}).get("refuted",[]):parts.append(str(name)+"\n   Testado e descartado: a natureza não permite.")
	return "\n\n".join(parts)

static func open(game):
	if game.has_node("ProjectsMenu") or game.data.get("me")==null:return
	var a=game.data.me
	var win=Window.new()
	win.name="ProjectsMenu"
	win.title="Projetos"
	win.size=Vector2i(642,500)
	win.transient=true
	win.exclusive=true
	win.theme=T.make()
	win.close_requested.connect(win.queue_free)
	game.add_child(win)
	var bg=T.put(win,Panel.new(),0,0,642,500)
	T.label(bg,"Projetos esperando peças",20,12,600,32,T.GOLD,22)
	T.label(bg,"O vale produz cada peça aos poucos. A vida segue enquanto isso.",20,48,602,26,T.CREAM,15)
	var notes=T.put(bg,RichTextLabel.new(),20,86,602,346)
	notes.name="Notes"
	notes.text=summary(a)
	if notes.text!="" and a.home==null:notes.text="Sem abrigo, a oficina do vale ainda não trabalha para você. Construa um para ela produzir as peças.\n\n"+notes.text
	if notes.text=="":notes.text="Nenhum projeto à espera. Peça qualquer obra em Ações: se ela exigir motor, energia ou outras peças, a lista aparece aqui."
	T.button(bg,"Voltar às ações",20,446,292,38,func():
		win.tree_exited.connect(func():game.hud.show_work.call_deferred())
		win.queue_free())
	T.button(bg,"Fechar",327,446,295,38,win.queue_free)
	win.window_input.connect(func(e):
		if e is InputEventKey and e.pressed and e.keycode==KEY_ESCAPE:win.queue_free())
	win.popup_centered()
