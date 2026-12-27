extends Window
const NAMES=["Força","Resistência","Destreza","Inteligência","Criatividade","Ambição","Coragem","Empatia","Sociabilidade","Agressividade","Memória","Atenção"]
const EFFECT=["Tempo de construção e coleta","Consumo de energia","Precisão na fabricação","Tempo dos experimentos","Sucesso das amarras","Interesse por mineração","Controle do medo","Disposição para ensinar","Trocas de conhecimento","Preferência pela caça","Locais recentes lembrados","Alcance da percepção"]
const VALUES=["Segurança","Liberdade","Riqueza","Solidariedade"]
const GOALS=["Cultivar alimentos","Explorar o vale","Investigar minerais","Aprender a caçar"]
var points=[]
var counters=[]
var total:Label
var confirm=Button.new()
var game
var belief=LineEdit.new()
var value=OptionButton.new()
var goal=OptionButton.new()

func place(c,x,y,w,h=34):
	c.position=Vector2(x,y)
	c.size=Vector2(w,h)
	add_child(c)
	return c

func caption(s,x,y,w=245,color="fff3de",sz=16):
	var l=Label.new()
	l.text=s
	l.add_theme_color_override("font_color",Color(color))
	l.add_theme_font_size_override("font_size",sz)
	return place(l,x,y,w)

func open(c):
	game=c
	points=c.identity.points.duplicate()
	title="Atributos e objetivos"
	size=Vector2i(850,608)
	transient=true
	exclusive=true
	close_requested.connect(queue_free)
	c.add_child(self)
	var bg=ColorRect.new()
	bg.color=Color("102622")
	place(bg,0,0,850,608)
	caption("O que move seu habitante?",26,13,450,"fff3de",24)
	total=caption("",568,13,265,"ffcf79",18)
	for i in 12:
		var x=26+410*int(i/6)
		var y=58+(i%6)*56
		caption(NAMES[i],x,y)
		caption(EFFECT[i],x,y+21,260,"b2d6be",13)
		for sign in [-1,1]:
			var b=place(Button.new(),x+300+sign*49,y+7,38)
			b.text="+" if sign==1 else "−"
			b.pressed.connect(adjust.bind(i,sign))
		counters.append(caption("",x+313,y+7,30,"ffcf79",18))
	for s in VALUES:value.add_item(s)
	for s in GOALS:goal.add_item(s)
	caption("Valor principal",26,395)
	caption("Objetivo inicial",436,395)
	place(value,26,428,380,38)
	place(goal,436,428,380,38)
	value.select(c.identity.value)
	goal.select(c.identity.goal)
	belief.max_length=120
	belief.text=c.identity.belief
	belief.placeholder_text="Crença pessoal, por exemplo: compartilhar o alimento fortalece o grupo."
	place(belief,26,480,790,40)
	place(confirm,600,539,216,44)
	confirm.text="Aplicar atributos"
	confirm.pressed.connect(save)
	caption("De 0 a 5 por atributo. Redistribua os pontos como preferir.",26,543,555,"b2d6be")
	adjust(0,0)
	popup_centered()

# Em pé: as duas colunas de atributos viram uma.
func stand(tall):
	if tall==(size.x<850):return
	for c in get_children():
		if not c is Control:continue
		if not c.has_meta("wide"):c.set_meta("wide",Rect2(c.position,c.size))
		var was=c.get_meta("wide")
		c.position=was.position
		c.size=was.size
		if not tall:continue
		c.position.x-=12
		if was.size.x>=850:
			c.position.x=0
			c.size=Vector2(400,1080)
		elif was.position.y<50:
			c.position=Vector2(14,13 if was.position.x<100 else 46)
			c.size.x=372
		elif was.position.y<390:
			c.position.y+=26
			if was.position.x>=430:c.position+=Vector2(-410,336)
			if c.position.x>=310:c.position.x-=14
		elif was.position.y<470:
			c.position=Vector2(14,was.position.y+(371 if was.position.x<100 else 451))
			c.size.x=372
		elif was.position.y<530:
			c.position=Vector2(14,926)
			c.size=Vector2(372,46)
		elif c==confirm:
			c.position=Vector2(14,1022)
			c.size=Vector2(372,48)
		else:
			c.position=Vector2(14,972)
			c.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
			c.clip_text=true
			c.size=Vector2(372,50)
	size=Vector2i(400,1080) if tall else Vector2i(850,608)

func adjust(i,n):
	points[i]=clampi(points[i]+n,0,5)
	var spent=0
	for j in points.size():
		spent+=points[j]
		counters[j].text=str(points[j])
	total.text="%d / 30 pontos usados"%spent
	confirm.disabled=spent>30

func save():
	if confirm.disabled:return
	game.identity={"points":points.duplicate(),"value":value.selected,"goal":goal.selected,"belief":belief.text}
	queue_free()

static func describe(a):
	var l=a.life
	var id=l.identity
	var s="Objetivo  ·  "+GOALS[int(id.goal)]+"\nValores  ·  "+VALUES[int(id.value)]+"\nCrença  ·  "+id.belief
	s+="\n\nCorpo   ·   %d cm   ·   %d anos\nSono %d%%   ·   Higiene %d%%\nTemperatura %.1f °C   ·   Dor %d%%\nDigestão %d min   ·   Excreção %d%%\nImunidade %d%%   ·   %s"%[l.height,l.age,l.sleep,l.hygiene,l.temperature/10.0,l.pain,l.digestion*4,l.waste,l.immunity,"Infecção" if a.sick else ("Ferimento" if l.wound else "Sem ferimentos")]
	s+="\n\nEmoções\nMedo %d   ·   Alegria %d\nEstresse %d   ·   Confiança %d\nFrustração %d"%[l.fear,l.joy,l.stress,l.confidence,l.frustration]
	s+="\n\nAtributos de nascimento"
	for i in 12:s+="\n%s   %d / 5"%[NAMES[i],id.points[i]]
	return s

static func knowledge(a):
	var book=a.get("journal",{})
	var learned=book.get("learned",{})
	var s="\n\nCaderno de descobertas · %d"%learned.size()
	if learned.is_empty():s+="\nNenhuma transformação observada."
	for key in learned:s+="\n%s › %s"%[key,learned[key]]
	var misses=book.get("misses",[])
	if not misses.is_empty():
		s+="\n\nEnsaios sem transformação"
		for entry in misses.slice(maxi(0,misses.size()-8)):s+="\n"+entry
	s+="\n\nPrática bem-sucedida"
	for k in a.life.skills:s+="\n%s   ·   %d vezes"%[k,a.life.skills[k]]
	if a.life.teacher!=null:s+="\nAmarras ensinadas por "+a.life.teacher
	if a.life.cultivated:s+="\nCultivo observado no abrigo"
	if a.life.specialty!="":s+="\nEspecialidade praticada · "+a.life.specialty
	if a.get("hearth",false) or a.get("fire",false):s+="\n"+("Lareira" if a.get("business",{}).get("sites",[]).size()>=1 else "Fogueira")+(" acesa" if a.get("fire",false) else " apagada")
	if a.get("needle",false):s+="\nAgulha de osso"
	if a.get("furnace")!=null:s+="\n"+("Fornalha acesa" if int(a.get("furnace_fuel",0))>0 else "Fornalha apagada")
	if a.get("clothes",false):s+="\nRoupa de couro"
	var sites=a.get("business",{}).get("sites",[])
	var titles=["Casa de madeira","Bancada","Depósito","Serraria manual","Loja de madeira"]
	for i in sites.size():
		if i<titles.size():s+="\nConstrução · "+titles[i]
	var known=0
	for cell in a.get("atlas",[]):
		if cell.get("seen",false):known+=1
	s+="\nCélulas registradas · %d / 5760"%known
	s+="\nSaldo · %d moedas"%int(a.get("coins",0))
	if sites.size()>=5:
		var price=int(a.get("business",{}).get("price",0))
		s+="\nPreço da tábua · %s"%(("%d moedas"%price) if price>0 else "ainda pensando")
	return s

static func memories(a):
	var s="Experiências marcantes\n"
	for e in a.life.milestones:
		var t=int(e[0])
		var p=int(e[1])
		var cell=["","l","ll","oo","o","n","s","nn","ss"][int(p)/40960]+"%s%d"%[char(97+(int(p)%64)/8),int(p)%40960/512+1]
		s+="\nD%d  %02d:%02d    ·    %s\n%s\n"%[1+t/1440,t/60%24,t%60,cell,e[2]]
	return s
