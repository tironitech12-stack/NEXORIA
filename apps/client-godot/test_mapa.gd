extends SceneTree
# Mapa de domínios com exemplos injetados só aqui. Precisa de um servidor de teste (NEXORIA_WS);
# NEXORIA_SIZE=<largura>x<altura>, NEXORIA_TOUCH=<pixels por ponto> liga o celular,
# NEXORIA_SHOTS=<pasta> grava capturas.
var game
var failed:=0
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

func until(what:Callable,sec:=20.0):
	for i in int(sec/0.1):
		if what.call():return true
		await wait(0.1)
	return false

func snap(name):
	await wait(.3)
	if shots=="" or DisplayServer.get_name()=="headless":return
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(shots.path_join(tag+"-"+name+".png"))

func finger(index,at,down):
	var e=InputEventScreenTouch.new()
	e.index=index
	e.position=at
	e.pressed=down
	Input.parse_input_event(e)

func slide(index,from,to):
	var e=InputEventScreenDrag.new()
	e.index=index
	e.position=to
	e.relative=to-from
	Input.parse_input_event(e)

# Dois dedos de verdade, pelo mesmo caminho do aparelho; factor<1 afasta o mapa.
func pinch(factor):
	var view=Vector2(root.size)
	var mid=view/2
	var half=view.x*.3
	finger(0,mid-Vector2(half,0),true)
	finger(1,mid+Vector2(half,0),true)
	await process_frame
	var last=half
	for i in range(1,11):
		var now=half*lerpf(1.0,factor,i/10.0)
		slide(0,mid-Vector2(last,0),mid-Vector2(now,0))
		slide(1,mid+Vector2(last,0),mid+Vector2(now,0))
		last=now
		await process_frame
	finger(0,mid-Vector2(last,0),false)
	finger(1,mid+Vector2(last,0),false)
	await wait(.2)

func wheel():
	var e=InputEventMouseButton.new()
	e.button_index=MOUSE_BUTTON_WHEEL_DOWN
	e.pressed=true
	e.position=Vector2(root.size)/2
	e.factor=1
	Input.parse_input_event(e)
	await process_frame

func zoom_out():
	var touch:bool=game.touch!=null
	for i in 40:
		if game.territory.visible:break
		if touch:await pinch(.5)
		else:await wheel()
	await wait(.3)

# Casas (índices de bloco) num disco em volta de um ponto do mundo.
func spots(col:int,row:int,n:int)->Array:
	var out:=[]
	for i in n:out.append(game.tile_id(col+i%5-2,row+i/5-2))
	return out

func province(name,title,leader,people,places)->Dictionary:
	var all:=[]
	for p in places:all.append_array(spots(p[0],p[1],p[2]))
	return {"name":name,"title":title,"leader":{"id":0,"name":leader},"members":people,"spots":all}

func sample()->Dictionary:
	return {"provinces":[
		province("Aurora","rei","Davi",14,[[-4,390,6],[-74,330,4],[-88,450,2],[-8,240,3]]),
		province("Flor Azul","sultana","Nayara",9,[[150,100,5],[74,70,3],[96,200,2]]),
		province("Pedra Alta","cacique","Ubiratã",7,[[136,400,4],[70,330,3]]),
		province("Serra Fria","lider","Cora",4,[[-226,280,3],[-176,190,2]]),
		province("Sal do Leste","prefeito","Luan",5,[[222,450,3],[284,390,3]])],
		"gangs":[
		{"name":"Corvos","boss":"Bia","members":["Caio","Rui"],"spots":spots(-20,100,4)},
		{"name":"Lobos","boss":"Jonas","members":["Téo"],"spots":spots(-4,390,3)+spots(80,480,3)}]}

# O mesmo caminho de um pacote em main._process, sem rede.
func feed(edit:Callable):
	var p=game.data.duplicate()
	p.plots=game.data.plots.duplicate(true)
	p.tick=int(p.tick)+1
	edit.call(p.plots)
	game.track(p)
	game.update_valley(p)
	game.data=p
	game.plots.receive(p)
	game.refresh()

# Quanto custa: o preparo (uma vez), uma releitura sem mudança e um quadro com o mapa aberto.
func cost():
	var map=game.territory
	var t:=Time.get_ticks_usec()
	map.survey()
	var survey:=Time.get_ticks_usec()-t
	t=Time.get_ticks_usec()
	for i in 100:map.refresh()
	var again:=(Time.get_ticks_usec()-t)/100
	t=Time.get_ticks_usec()
	map.shown=""
	map.painted=""
	map.refresh()
	print("preparo %d ms · releitura %.2f ms · mudança %.2f ms"%[survey/1000,again/1000.0,(Time.get_ticks_usec()-t)/1000.0])
	check(again<8000,"releitura sem mudança precisa ser barata")

func region(name)->int:
	for k in game.territory.REGIONS.size():
		if game.territory.REGIONS[k][0]==name:return k
	return -1

func owner_of(name)->String:
	var map=game.territory
	var k:int=map.owners[region(name)]
	return "" if k<0 else map.domains[k].label

# A cor desenhada no miolo da região (só com tela: sem ela não há textura).
func painted(name)->Color:
	if DisplayServer.get_name()=="headless":return Color.BLACK
	await RenderingServer.frame_post_draw
	var map=game.territory
	var img:Image=map.bake.get_texture().get_image()
	var at:Vector2=map.anchors[region(name)]/Vector2(map.W,map.H)*Vector2(img.get_size())
	var sum:=Vector3.ZERO
	for x in range(-12,13,3):
		for y in range(-12,13,3):
			var c:=img.get_pixel(int(at.x)+x,int(at.y)+y)
			sum+=Vector3(c.r,c.g,c.b)
	return Color(sum.x/81,sum.y/81,sum.z/81)

# Com o mapa aberto: um povo toma outro, a liderança muda e surge um líder numa área livre.
func changes():
	var map=game.territory
	check(owner_of("Clareira Antiga")=="Rei Davi","dono inicial")
	check(owner_of("Mata Funda")=="","Mata Funda começa livre")
	var clearing:=await painted("Clareira Antiga")
	var woods:=await painted("Mata Funda")
	feed(func(plots):
		var list:Array=plots.civic.provinces
		# Flor Azul toma a Clareira: as casas de lá agora são dela.
		var taken:Array=spots(-4,390,8)
		list[1].spots.append_array(taken)
		list[0].spots=list[0].spots.slice(6)
		# Ubiratã cai e Iara assume Pedra Alta.
		list[2].leader={"id":1,"name":"Iara"}
		list[2].title="cacica"
		# Alguém funda um domínio na Mata Funda.
		list.append(province("Vau","prefeita","Zuri",3,[[160,250,4]])))
	await wait(1.2) # o próprio mapa relê, sem ninguém pedir
	check(map.visible,"o mapa continua aberto")
	check(owner_of("Clareira Antiga")=="Sultana Nayara","a Clareira mudou de dono: "+owner_of("Clareira Antiga"))
	check(owner_of("Cerrado Claro")=="Cacica Iara","liderança nova: "+owner_of("Cerrado Claro"))
	check(owner_of("Mata Funda")=="Prefeita Zuri","líder novo numa área: "+owner_of("Mata Funda"))
	check(map.flashes.has(region("Clareira Antiga")),"a região que mudou fica marcada")
	check(map.news.any(func(n):return "Iara tomou a liderança" in n),"anuncia a liderança: "+str(map.news))
	check(map.news.any(func(n):return n.begins_with("Clareira Antiga passou para")),"anuncia a tomada: "+str(map.news))
	if DisplayServer.get_name()!="headless":
		await wait(.3)
		check(not (await painted("Clareira Antiga")).is_equal_approx(clearing),"o desenho da Clareira mudou de cor")
		check(not (await painted("Mata Funda")).is_equal_approx(woods),"o desenho da Mata Funda ganhou cor")
	var used:Array=map.domains.map(func(d):return d.color)
	for i in used.size():check(used.find(used[i])==i,"dois domínios com a mesma cor")
	await snap("mudou")
	# Sair: aproximar (pinça ou roda) e Voltar do celular.
	if game.touch!=null:
		await pinch(1.8)
		check(not map.visible,"afastar os dedos fecha")
		await zoom_out()
		check(map.visible,"reabre com a pinça")
		game.touch.go_back()
		check(not map.visible and game.screen=="world","o Voltar fecha o mapa")
		await zoom_out()
		var at:Vector2=root.get_final_transform()*map.exit_box.get_center()
		finger(0,at,true)
		await process_frame
		finger(0,at,false)
		await wait(.2)
		check(not map.visible,"o × fecha")
	else:
		var esc:=InputEventKey.new()
		esc.keycode=KEY_ESCAPE
		esc.pressed=true
		Input.parse_input_event(esc)
		await wait(.2)
		check(not map.visible and game.screen=="world","Esc fecha o mapa")
		await zoom_out()
		var up:=InputEventMouseButton.new()
		up.button_index=MOUSE_BUTTON_WHEEL_UP
		up.pressed=true
		up.position=Vector2(root.size)/2
		Input.parse_input_event(up)
		await wait(.2)
		check(not map.visible,"a roda para aproximar fecha")

func run():
	root.size=Vector2i(int(tag.get_slice("x",0)),int(tag.get_slice("x",1)))
	await process_frame
	game=load("res://main.tscn").instantiate()
	root.add_child(game)
	check(await until(func():return game.ready_ws and not game.data.is_empty()),"sem servidor")
	await until(func():return game.opening.clock>=4.25)
	game.play_from_menu()
	await wait(.3)
	game.draft="Tainá"
	game.build()
	for b in game.ui.get_children():
		if b is Button and b.text=="Começar uma vida" and not b.is_queued_for_deletion():b.pressed.emit()
	check(await until(func():return game.screen=="world" and game.data.me!=null),"não entrou no vale")
	await wait(1.5)
	# Rede desligada: daqui em diante só os exemplos.
	game.retry=INF
	game.ws.close()
	feed(func(plots):
		var s=sample()
		plots.gangs=s.gangs
		var civic:Dictionary=plots.get("civic",{})
		civic.provinces=s.provinces
		plots.civic=civic)
	var began:=Time.get_ticks_usec()
	await zoom_out()
	check(game.territory.visible,"o zoom máximo abre o mapa (%s)"%("pinça" if game.touch!=null else "roda"))
	if not game.territory.visible:
		await snap("sem-mapa")
		game.territory.open()
	await snap("mapa")
	cost()
	await changes()
	print("MAPA OK" if failed==0 else "%d falhas"%failed)
	quit(1 if failed>0 else 0)
