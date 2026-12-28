extends SceneTree
func _initialize():
	run.call_deferred()

func run():
	var game=load("res://main.tscn").instantiate()
	root.add_child(game)
	for i in 24:
		await create_timer(0.25).timeout
		if game.ready_ws and not game.data.is_empty():
			break
	assert(game.ready_ws and not game.data.is_empty() and game.data.me==null)
	game.screen="create"
	game.build()
	var choices=game.ui.get_children().filter(func(c):return c is OptionButton)
	for i in 6:
		var pick=[3,2,2,3,2,1][i]
		choices[i].select(pick)
		choices[i].item_selected.emit(pick)
	game.gender=1
	game.build()
	var life=game.Life.new()
	life.open(game)
	life.adjust(0,2)
	life.goal.select(2)
	life.belief.text="O conhecimento é coletivo."
	await create_timer(0.3).timeout
	if DisplayServer.get_name()!="headless":
		await RenderingServer.frame_post_draw
		life.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://../../docs/atributos.png"))
	life.save()
	await process_frame
	game.cycle(1)
	var mind=preload("res://mind.gd").new()
	mind.open(game,false)
	await process_frame
	mind.catalog=["gpt-teste","modelo-teste"]
	mind.search.text="gpt"
	mind.fill()
	assert(mind.items.item_count==2)
	mind.items.item_selected.emit(1)
	assert(mind.selected=="gpt-teste")
	mind.items.item_selected.emit(0)
	mind.editor.text="Sou cautelosa e quero explorar o vale."
	mind.apply_selection()
	await process_frame
	game.entry.text="Tainá"
	game.draft="Tainá"
	if DisplayServer.get_name()!="headless":
		await process_frame
		await RenderingServer.frame_post_draw
		root.get_texture().get_image().save_png(ProjectSettings.globalize_path("res://../../docs/criacao.png"))
	for child in game.ui.get_children():
		if child is Button and child.text=="Começar uma vida":
			child.pressed.emit()
	for i in 24:
		await create_timer(0.25).timeout
		if game.screen=="world" and game.data.me!=null:
			break
	assert(game.screen=="world" and game.data.me.name=="Tainá")
	assert(game.reason.text.contains("Fazendo") and game.reason.text.contains("Objetivo") and game.reason.text.contains("Por quê"))
	assert(game.data.me.traits[0]==3 and game.data.me.look==1)
	assert(int(game.data.me.sex)==1 and game.data.me.player)
	game.hud.show_work()
	await process_frame
	var work=game.get_node("WorkMenu")
	var options=work.find_children("*","Button",true,false)
	assert(options.size()>=25)
	for option in options:
		if option.text=="Parar tarefa":option.pressed.emit()
	for frame in 20:
		await create_timer(0.1).timeout
		if game.data.me.get("manual","")=="parar":break
	assert(game.data.me.manual=="parar")
	game.send({"op":"Work","action":"auto"})
	await create_timer(0.3).timeout
	print("WORK MENU OK")
	game.send({"op":"Work","action":"obra","project":"Foguete"})
	for frame in 30:
		await create_timer(0.1).timeout
		if not game.data.me.business.get("waiting",[]).is_empty():break
	var rocket=game.data.me.business.waiting[0]
	assert(rocket.name=="Foguete" and int(rocket.parts.Foguete)==1 and game.data.me.business.get("idea")==null)
	game.hud.show_work()
	await process_frame
	work=game.get_node("WorkMenu")
	await flow_snap("acoes",work)
	work.find_child("Projects",true,false).pressed.emit()
	for frame in 10:
		await process_frame
		if game.has_node("ProjectsMenu"):break
	var plans=game.get_node("ProjectsMenu")
	var notes=plans.find_child("Notes",true,false)
	assert(notes.text.contains("Motor de foguete") and notes.text.contains("0 de 1"))
	await flow_snap("projetos",plans)
	plans.queue_free()
	await process_frame
	print("PROJECTS OK")
	assert(game.data.me.prompt==game.personality)
	assert(game.data.me.life.identity.points[0]==4 and game.data.me.life.identity.goal==2)
	var edit=preload("res://mind.gd").new()
	edit.open(game,true)
	edit.editor.text="Prefiro não caçar."
	edit.apply_selection()
	for i in 16:
		await create_timer(0.25).timeout
		if game.data.me.prompt=="Prefiro não caçar.":
			break
	assert(game.data.me.prompt=="Prefiro não caçar.")
	var who=-1
	for i in game.data.people.size():
		if i!=int(game.data.id) and game.data.people[i][2] and (game.data.people[i].size()<7 or not game.data.people[i][6]):
			who=i
			break
	assert(who>=0)
	game.show_tab("Relações")
	var panel=game.hud.sidebar
	panel.roster=true
	panel.look_for("")
	assert(panel.found.get_child_count()>0)
	panel.look_for(game.data.folk[who].action)
	assert(panel.found.get_children().any(func(item):return item.get_meta("person",-1)==who))
	panel.look_for(game.data.people[who][3])
	assert(panel.found.visible and panel.found.get_child_count()>0)
	panel.found.get_child(0).pressed.emit()
	await process_frame
	assert(game.watched==who and game.follow and game.inspect_who==who)
	assert(game.camera_id()==who and game.activity_log.size()==1)
	var pos=int(game.data.people[who][0])
	var original=game.data.tiles[pos]
	game.data.tiles[pos]=15
	assert(game.inside_view())
	await process_frame
	game.data.tiles[pos]=original
	game.recenter()
	assert(game.watched==-1 and game.camera_id()==int(game.data.id))
	print("TRACK OK")
	game.hail(who)
	assert(game.tab=="Conversa")
	await process_frame
	game.entry.text="Onde tem água?"
	var seal=game.hud.sidebar.find_children("*","Button",true,false).filter(func(b):return b.accessibility_name=="Enviar")[0]
	print("ENVIAR ",seal.get_global_rect())
	for pressed in [true,false]:
		var event=InputEventMouseButton.new()
		event.position=seal.get_global_rect().get_center()
		event.button_index=MOUSE_BUTTON_LEFT
		event.pressed=pressed
		root.push_input(event,true)
		await process_frame
	print("CLICK ",game.entry.text," ", game.letter)
	assert(game.entry.text.is_empty())
	if not game.data.has("queued_for") and not game.within_earshot(game.data,who):assert(game.letter.who==who)
	for i in 48:
		await create_timer(0.25).timeout
		var chat="\n".join(game.data.me.chat)
		if chat.contains("Onde tem água?"):
			break
	print("DELIVERY ", game.data.tick, " ",game.data.me.action," ", game.data.error)
	assert(game.letter.is_empty())
	assert("\n".join(game.data.me.chat).contains("Onde tem água?"))
	assert(game.body.text.contains("rio"))
	assert(game.data.me.chat_peers[0]==who)
	print("CHAT OK")
	game.entry.grab_focus()
	game.entry.text="como estao as coisas?"
	for pressed in [true,false]:
		var event=InputEventKey.new()
		event.keycode=KEY_ENTER
		event.pressed=pressed
		root.push_input(event,true)
		await process_frame
	for i in 24:
		await create_timer(0.25).timeout
		if game.body.text.contains("como estao as coisas?"):break
	assert(game.body.text.contains("como estao as coisas?"))
	print("ENTER OK ",game.body.text.left(160))
	game.data.chat_pending=true
	game.entry.text="Quais os seus planos?"
	game.hud.sidebar.send_letter()
	assert(game.entry.text.is_empty() and not game.letter.has("waiting_reply"))
	game.data.chat_pending=false
	for i in 28:
		await create_timer(0.25).timeout
		if game.body.text.contains("Quais os seus planos?"):break
	assert(game.body.text.contains("Quais os seus planos?"))
	assert(game.letter.is_empty())
	print("QUEUE OK")
	for tab in ["Pessoa","Ciência","Relações","Diário","Memórias"]:
		game.show_tab(tab)
		await process_frame
		assert(game.body.text!="")
	game.map_view()
	assert(not game.follow)
	game.recenter()
	game.back()
	for i in 24:
		await create_timer(0.25).timeout
		if game.data.get("me")!=null and game.data.me.chat.size()>=1 and game.data.me.prompt=="Prefiro não caçar.":
			break
	assert(game.data.me.chat.size()>=1 and game.data.me.prompt=="Prefiro não caçar.")
	print("FLOW OK")
	quit()



func flow_snap(name,win):
	var shots=OS.get_environment("NEXORIA_SHOTS")
	if shots=="" or DisplayServer.get_name()=="headless":return
	for i in 6:await process_frame
	win.get_texture().get_image().save_png(shots.path_join(name+".png"))
