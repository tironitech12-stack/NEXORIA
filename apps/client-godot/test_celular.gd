extends SceneTree
# Tela de celular, em pé e deitada, com o toque ligado. Precisa de um servidor de teste (NEXORIA_WS),
# NEXORIA_TOUCH=<pixels por ponto> e NEXORIA_SIZE=<largura>x<altura>. NEXORIA_SHOTS=<pasta> grava capturas.
var Touch
var game
var failed:=0
var Prefs
var shots:=OS.get_environment("NEXORIA_SHOTS")
var tag:=OS.get_environment("NEXORIA_SIZE")

func _initialize():
	run.call_deferred()

func check(ok:bool,what:String):
	if not ok:
		failed+=1
		printerr("FALHOU: ",what)

func wait(sec):
	await create_timer(sec).timeout

func snap(name):
	await wait(.35)
	if shots=="" or DisplayServer.get_name()=="headless":return
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(shots.path_join(tag+"-"+name+".png"))

# Tudo o que se toca precisa caber na tela e ter um tamanho mínimo.
func inside(node,what):
	var area=Touch.safe(game.touch).grow(2)
	for b in node.find_children("*","BaseButton",true,false):
		if not b.is_visible_in_tree() or b.get_viewport()!=root:continue
		var pose=b.get_global_transform_with_canvas()
		var box=Rect2(pose.origin,b.size*pose.get_scale())
		var deep=false
		var up=b.get_parent()
		while up!=null and up!=node:
			if up is ScrollContainer:deep=true
			up=up.get_parent()
		if deep:continue
		check(area.encloses(box),"%s · %s fora da tela %s"%[what,b.text if b.text!="" else b.accessibility_name,box])

func window(name,what):
	await wait(.3)
	var win=game.get_node_or_null(name) if name!="" else game.touch.top_window()
	check(win!=null,what+" abriu")
	if win==null:return
	var stage=game.touch.stages.get(win)
	check(stage!=null,what+" tem palco")
	if stage!=null:
		check(Vector2(win.position).x>=-1 and win.position.x+win.size.x<=root.get_visible_rect().size.x+1,what+" cabe na largura")
		if Touch.tall(game):check(stage.zoom/Touch.unit(game.touch)>=.85,what+" legível em pé (%.2f)"%(stage.zoom/Touch.unit(game.touch)))
		for c in game.touch.controls(win):
			check(c.position.x+c.size.x<=stage.content.size.x+1,what+" · peça para fora")
	await snap(what)
	if stage!=null and stage.room()>1:
		stage.scroll=stage.room()
		await snap(what+"-fim")
	win.queue_free()
	await wait(.1)

func run():
	root.size=Vector2i(int(tag.get_slice("x",0)),int(tag.get_slice("x",1)))
	await process_frame
	Touch=load("res://touch.gd")
	Prefs=root.get_node("Prefs")
	Prefs.folds={}
	game=load("res://main.gd").new()
	root.add_child(game)
	for i in 100:
		await wait(.1)
		if not game.data.is_empty() and game.opening.clock>=4.25:break
	check(Touch.on() and game.touch!=null,"toque ligado")
	await snap("menu")
	inside(game.opening.choices,"menu")
	for page in ["settings","show_help"]:
		game.opening.call(page)
		await snap(page)
		game.opening.close_popup()
	game.play_from_menu()
	await wait(.3)
	check(game.screen=="create","tela de criação")
	await snap("criar")
	game.touch.stages.create.scroll=9999
	await snap("criar-fim")
	load("res://life.gd").new().open(game)
	await window("","atributos")
	load("res://mind.gd").new().open(game,false)
	await window("","ia")
	load("res://custom.gd").draw(game)
	await window("","desenho")
	game.draft="Celular"
	game.build()
	for b in game.ui.get_children():
		if b is Button and b.text=="Começar uma vida" and not b.is_queued_for_deletion():b.pressed.emit()
	for i in 100:
		await wait(.1)
		if game.screen=="world" and game.data.me!=null:break
	check(game.screen=="world","entrou no vale")
	for id in ["card","inventory","clock"]:Prefs.folds[id]=true
	game.show_tab("")
	await wait(1.2)
	await snap("vale")
	inside(game.hud,"vale")
	for tab in ["Conversa","Diário","Pessoa","Ciência","Relações"]:
		game.show_tab(tab)
		await wait(.3)
		await snap(tab)
		inside(game.hud,tab)
	game.show_tab("")
	for id in ["card","inventory","clock"]:
		game.hud.folds[id].set_folded(false)
		await wait(.4)
		await snap(id)
		inside(game.hud,id)
		game.hud.folds[id].set_folded(true)
	game.hud.notice("Teste de aviso: alguém anda falando demais perto do moinho, e a história já chegou à vila.")
	game.hud.toast("+2 Madeira")
	await snap("aviso")
	game.hud.show_work()
	await window("WorkMenu","acoes")
	game.hud.show_lab()
	await window("LabMenu","experimentos")
	load("res://panels/projects.gd").open(game)
	await window("ProjectsMenu","projetos")
	load("res://wardrobe.gd").new().open(game)
	await window("","aparencia")
	# Girar com uma janela aberta: ela se refaz e volta ao que era.
	game.hud.show_work()
	await wait(.4)
	var was=Vector2(game.get_node("WorkMenu").size)
	var small=root.size
	root.size=Vector2i(small.y,small.x)
	await wait(.8)
	await snap("girado")
	root.size=small
	await wait(.8)
	check(Vector2(game.get_node("WorkMenu").size).distance_to(was)<3,"a janela volta ao tamanho depois de girar")
	game.get_node("WorkMenu").queue_free()
	await wait(.3)
	inside(game.hud,"depois de girar")
	print("CELULAR OK" if failed==0 else "%d falhas"%failed)
	quit(1 if failed>0 else 0)
