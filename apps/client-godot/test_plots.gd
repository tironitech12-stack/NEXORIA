extends SceneTree
# Tramas na tela, com acontecimentos de exemplo só aqui. Precisa de um servidor de teste
# (NEXORIA_WS): entra no vale de verdade, desliga a rede e injeta pacotes alterados.
# NEXORIA_SHOTS=<pasta> grava capturas; NEXORIA_SIZE=1688x780 muda a janela.
var game
var failed:=0
var shots:=OS.get_environment("NEXORIA_SHOTS")
var others:=[]

func _initialize():
	run.call_deferred()

func check(ok:bool,what:String):
	if not ok:
		failed+=1
		printerr("FALHOU: ",what)

func snap(name):
	if shots=="" or DisplayServer.get_name()=="headless":return
	await process_frame
	await process_frame
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_png(shots.path_join(name+".png"))

func wait(sec):
	await create_timer(sec).timeout

func until(what:Callable,sec:=12.0):
	for i in int(sec/0.1):
		if what.call():return true
		await wait(0.1)
	return false

func enter(name):
	game.screen="create"
	game.draft=name
	game.build()
	for child in game.ui.get_children():
		if child is Button and child.text=="Começar uma vida":child.pressed.emit()
	return await until(func():return game.screen=="world" and game.data.me!=null and game.data.me.hp>0)

# O mesmo caminho de um pacote em main._process, sem rede.
func feed(edit:Callable):
	var p=game.data.duplicate()
	p.me=game.data.me.duplicate(true)
	p.folk=game.data.folk.duplicate(true)
	p.people=game.data.people.duplicate(true)
	p.plots=game.data.plots.duplicate(true)
	p.tick=int(p.tick)+1
	edit.call(p)
	deliver(p)

func deliver(p):
	var died=(game.data.me.hp>0)!=(p.me.hp>0)
	game.track(p)
	game.update_valley(p)
	game.data=p
	game.plots.receive(p)
	if died:game.build()
	game.refresh()

func event(p,act,who,target,ok,known,text,cell=-1):
	if cell<0:cell=int(p.people[index(p,target)][0])
	p.plots.events.push_front({"at":int(p.tick),"pos":cell,"act":act,"who":who if known else "","target":target,"ok":ok,"known":known,"text":text})

func index(p,name):
	for i in p.folk.size():
		if p.folk[i].name==name:return i
	return -1

func button(root_node,text):
	for b in root_node.find_children("*","Button",true,false):
		if b.text==text or b.accessibility_name==text:return b
	return null

func run():
	game=load("res://main.tscn").instantiate()
	root.add_child(game)
	var size=OS.get_environment("NEXORIA_SIZE")
	root.size=Vector2i(int(size.get_slice("x",0)),int(size.get_slice("x",1))) if size!="" else Vector2i(1280,720)
	check(await until(func():return game.ready_ws and not game.data.is_empty()),"sem servidor")
	check(await enter("Tainá"),"não entrou no vale")
	await wait(1.0)
	check(game.data.plots is Dictionary and game.data.me.life.shade is Dictionary,"o servidor não mandou as tramas")
	# Rede desligada: daqui em diante só os exemplos.
	game.retry=INF
	game.ws.close()
	game.hud.show()
	var me=int(game.data.id)
	var here=int(game.data.me.pos)
	for i in game.data.folk.size():
		if i!=me and game.data.folk[i].alive and game.data.folk[i].adult:others.append(i)
	others=others.slice(0,5)
	var names=others.map(func(i):return str(game.data.folk[i].name))
	game.show_tab("") if game.tab=="" else game.show_tab(game.tab)
	game.plots.reset()

	# 1. O que já tinha acontecido não vira aviso nem efeito ao entrar.
	feed(func(p):
		for k in others.size():
			p.people[others[k]][0]=here+[-3,3,-2,2,64*2][k]
			p.folk[others[k]].pos=p.people[others[k]][0]
		p.plots.gangs=[
			{"name":"Bando do Rio","boss":names[1],"members":[names[1],names[2]],"grip":"madeira","vault":null},
			{"name":"Os da Serra","boss":names[3],"members":[names[3],"Tainá"],"grip":"","vault":34,"stash":{"Tora":3,"Fruta":5}}]
		p.folk[others[1]].gang="Bando do Rio"
		p.folk[others[1]].notoriety=82
		p.folk[others[2]].gang="Bando do Rio"
		p.folk[others[2]].notoriety=20
		p.folk[others[3]].gang="Os da Serra"
		event(p,"boato",names[1],names[2],true,true,"%s espalhou que falta comida no depósito."%names[1])
		event(p,"cobrar",names[1],names[0],true,true,"%s cobrou 4 moedas de %s em troca de proteção."%[names[1],names[0]]))
	check(game.plots.shows.is_empty() and game.hud.bulletin==null and not game.plots.unread,"acontecimento antigo virou novidade ao entrar")
	await wait(1.5)

	# 2. Um de cada efeito, na posição visível, uma vez só.
	var acts=["roubar","brigar","boato","cobrar","reconciliar"]
	for k in acts.size():
		feed(func(p):event(p,acts[k],names[(k+1)%5],names[k],true,k!=0,"Aconteceu %s."%acts[k]))
		check(game.plots.shows.size()>=1 and game.plots.shows[-1].kind==game.plots.KINDS[acts[k]],"faltou o efeito de "+acts[k])
	check(game.plots.shows.size()==5,"efeitos simultâneos")
	check(game.plots.unread and game.hud.dock.news,"faltou o pontinho de novidade")
	await wait(0.45)
	await snap("efeitos")
	var before=game.plots.shows.size()
	feed(func(p):p.plots.events[-1].known=true)
	check(game.plots.shows.size()<=before,"autor descoberto repetiu o efeito")
	await wait(2.2)
	check(game.plots.shows.is_empty(),"efeito não terminou")

	# O remendo do servidor desloca a lista por índice; o cliente precisa reconhecer só o novo.
	var state=game.data.duplicate()
	var list=state.plots.events
	var fresh=[{"at":int(state.tick)+1,"pos":here,"act":"subornar","who":names[1],"target":names[2],"ok":true,"known":true,"text":"%s pagou pelo silêncio de %s."%[names[1],names[2]]}]+list
	var patch={}
	for i in fresh.size():patch[str(i)]=[fresh[i]]
	var next=game.Delta.apply(state,{"tick":[int(state.tick)+1],"plots":{"events":patch}})
	check(next.plots.events==fresh and list.size()==fresh.size()-1,"remendo aplicado errado")
	check(is_same(next.plots.gangs,state.plots.gangs),"remendo refez o que não mudou")
	deliver(next)
	check(game.plots.shows.size()==1,"remendo repetiu acontecimentos")
	await wait(2.0)

	# 3. Longe da vista não há efeito, mas o boato importante avisa.
	feed(func(p):event(p,"golpe",names[2],names[1],true,true,"%s tomou de %s a chefia do Bando do Rio."%[names[2],names[1]],here+64*60))
	check(game.plots.shows.is_empty(),"efeito fora da tela")
	check(is_instance_valid(game.hud.bulletin),"faltou o aviso")

	# 4. Morte: montinho onde caiu; o autor só aparece se o vale souber.
	feed(func(p):
		for k in [0,4]:
			p.folk[others[k]].alive=false
			p.people[others[k]][2]=false
			p.folk[others[k]].slain_by=names[1]
		event(p,"matar",names[1],names[0],true,true,"%s matou %s perto do rio."%[names[1],names[0]])
		event(p,"matar",names[1],names[4],true,false,"Algo aconteceu com %s. Ninguém sabe quem foi."%names[4]))
	check(game.plots.graves.size()==2,"faltou o montinho")
	check(names[1] in game.plots.fate(game.data.folk[others[0]]),"causa conhecida não aparece")
	check(not names[1] in game.plots.fate(game.data.folk[others[4]]),"autor desconhecido vazou")
	await wait(0.35)
	await snap("morte")
	await wait(2.0)
	await snap("montinho")

	# 5. A página, com a cabeça do personagem.
	feed(func(p):
		p.me.life.shade.grudge={names[1]:80,names[2]:22}
		p.me.life.shade.dread={names[3]:45}
		p.me.life.shade.gang="Os da Serra"
		p.me.life.shade.secrets=[{"who":names[1],"act":"roubar","victim":names[2],"at":3}]
		p.plots.mine=[
			{"id":"vingar:"+names[1],"ato":"cobrar","com":names[1],"porque":"%s matou %s, que era meu amigo"%[names[1],names[0]],"inclinacao":61},
			{"id":"roubar:"+names[2],"ato":"pegar","com":names[2],"porque":"Estou com fome e %s tem comida guardada"%names[2],"inclinacao":38},
			{"id":"reconciliar:"+names[3],"ato":"perdoar","com":names[3],"porque":"Sinto falta de conversar","inclinacao":9}])
	game.show_tab("Boatos")
	await wait(0.4)
	var side=game.hud.sidebar
	var text=" ".join(side.book.find_children("*","Label",true,false).map(func(l):return l.text))
	check(not "61" in text and not "%" in text,"inclinação apareceu em número")
	check("a vontade é forte" in text and "Não perdoa "+names[1] in text,"faltou o que passa pela cabeça")
	check(not game.hud.dock.news,"ler a página não apagou o pontinho")
	await snap("boatos")
	var kept=side.book.get_child(0)
	feed(func(p):p.plots.mine[0].inclinacao=63)
	check(side.book.get_child(0)==kept,"a página se refaz sem mudar nada")
	for step in 3:
		side.scroll.scroll_vertical+=int(side.scroll.size.y)-40
		await snap("boatos%d"%(step+2))
	feed(func(p):p.plots.mine=[])
	check(game.plots.thoughts.size()==3,"ideia sumiu debaixo do dedo")

	# 6. Tocar numa ideia escreve o conselho e não envia.
	var talks=game.data.me.life.player_chat.size()
	button(side.book,"Desaconselhar").pressed.emit()
	await wait(0.3)
	check(game.tab=="Conversa" and game.direct_chat and game.entry.text=="Não se vingue de %s."%names[1],"conselho não foi para a conversa")
	check(game.letter.is_empty() and game.data.me.life.player_chat.size()==talks,"conselho enviado sozinho")
	await snap("conselho")

	# Nota em segredo: destacada para o dono, fora da demonstração.
	feed(func(p):p.me.log.push_front("D1 · 02:10   Em segredo · Peguei 2 frutas de %s"%names[2]))
	game.decision_log=false
	game.show_tab("Diário")
	await wait(0.3)
	check("Em segredo" in game.body.get_parsed_text(),"nota em segredo sumiu para o dono")
	await snap("segredo")
	game.demo=true
	game.refresh()
	check(not "Em segredo" in game.body.get_parsed_text(),"nota em segredo vazou")
	game.demo=false

	# 7. Lista de habitantes: bando, fama e causa.
	game.show_tab("Relações")
	side=game.hud.sidebar
	side.look_for(names[1])
	check("Bando do Rio" in side.found.get_child(0).text and "perigo conhecido" in side.found.get_child(0).text,"faltou bando e fama")
	side.look_for(names[0])
	check("por "+names[1] in side.found.get_child(0).text,"faltou a causa na lista")
	side.roster=true
	side.look_for("")
	await snap("pessoas")
	game.show_person(others[1])
	await wait(0.3)
	await snap("habitante")
	game.close_inspect()
	game.recenter()

	# 8. Custo: o que é por quadro e o que é por pacote.
	if DisplayServer.get_name()!="headless":
		var worst=0.0
		var total=0.0
		for k in 5:
			feed(func(p):
				for j in 2:event(p,["brigar","cobrar"][j],names[2],names[k%4],true,true,"Custo %d %d"%[k,j]))
			for f in 40:
				await process_frame
				total+=game.plots.cost
				worst=maxf(worst,game.plots.cost)
		var t0=Time.get_ticks_usec()
		for k in 200:game.plots.receive(game.data)
		print("CUSTO médio %.3f ms, pior %.3f ms por quadro; pacote sem novidade %.3f ms"%[total/200,worst,(Time.get_ticks_usec()-t0)/200000.0])
		await wait(2.2)
		var busy=total/200
		total=0
		for f in 60:
			await process_frame
			total+=game.plots.cost
		print("CUSTO só com 2 montinhos %.3f ms"%(total/60))
		check(busy<0.3 and total/60<0.3,"desenho das tramas caro demais")

	# 9. O próprio personagem morre: despedida com um único botão, que leva à criação.
	feed(func(p):
		p.tick=int(p.tick)+1440*6
		p.me.hp=0
		p.me.life.shade.slain_by=names[1]
		p.folk[me].alive=false
		p.folk[me].slain_by=names[1]
		p.people[me][2]=false
		p.me.born=int(p.tick)-1440*4
		p.me.life.milestones=[[int(p.tick),here,"Fim da vida · Morta"],[int(p.tick)-900,here,"Obra pronta · Casa de madeira perto do rio"],[int(p.tick)-2400,here,"Descobri como firmar amarras com fibra"],[int(p.tick)-3000,here,"Conheci %s"%names[2]],[int(p.tick)-3100,here,"Conversei com %s"%names[3]],[int(p.tick)-5000,here,"Cheguei ao vale"]]
		event(p,"matar",names[1],"Tainá",true,false,"Algo aconteceu com Tainá. Ninguém sabe quem foi."))
	await wait(0.9)
	var bye=game.hud.farewell
	check(is_instance_valid(bye),"faltou a despedida")
	text=" ".join(bye.find_children("*","Label",true,false).map(func(l):return l.text))
	check("Tainá" in text and "5 dias" in text and "Ninguém sabe" in text and not names[1] in text,"despedida errada: "+text)
	check(bye.find_children("*","Button",true,false).size()==1,"a despedida só pode ter um botão")
	await snap("despedida")
	button(bye,"Criar outro personagem").pressed.emit()
	await wait(0.4)
	check(game.screen=="create" and game.draft=="","o botão não levou à criação")
	await snap("criar")
	print("PLOTS OK" if failed==0 else "PLOTS FALHOU")
	quit(failed)
