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
	game.hail(who)
	for i in 24:
		await create_timer(0.25).timeout
		if str(game.data.me.get("hail",""))!="":
			break
	if game.tab!="Conversa":
		game.show_tab("Conversa")
	game.talk("Onde tem água?")
	for i in 16:
		await create_timer(0.25).timeout
		var chat="\n".join(game.data.me.chat)
		if chat.contains("rio"):
			break
	assert("\n".join(game.data.me.chat).contains("rio"))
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


