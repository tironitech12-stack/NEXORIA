extends VBoxContainer
# "Boatos do vale": folhetim com o que se comenta, os bandos e o que passa pela cabeça do
# habitante. O jogador só lê e aconselha: tocar numa ideia escreve na conversa, sem enviar.
const T=preload("res://theme.gd")
const Touch=preload("res://touch.gd")
const Plots=preload("res://plots.gd")
const WIDE=216
const FADED="7a5a3a"
var game
var plots
var signature=""

func populate(c,a):
	game=c
	plots=c.plots
	plots.read_all()
	var stamp=str(content(a))
	if stamp==signature or pressing(self):return
	signature=stamp
	for child in get_children():
		remove_child(child)
		child.queue_free()
	add_theme_constant_override("separation",5)
	write(a)

# Só o que aparece na página: a inclinação entra em palavras, senão a página se refaria a cada passo.
func content(a):
	var data=game.data.get("plots",{})
	var s=Plots.shade(a)
	var minds=[]
	for t in plots.thoughts.slice(0,4):minds.append([t.id,t.porque,Plots.urge(t.inclinacao)])
	return [int(game.data.tick)/1440,data.get("events"),data.get("gangs"),data.get("wars"),civics(data.get("civic")),minds,s.get("scheme"),feelings(s),s.get("gang"),s.get("secrets"),a.name]

func pressing(node):
	for child in node.get_children():
		if child is BaseButton and child.button_pressed or pressing(child):return true
	return false

func write(a):
	var data=game.data.get("plots",{})
	var events=data.get("events",[])
	var s=Plots.shade(a)
	var head=line("BOATOS DO VALE",20,T.RED)
	head.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	var sub=line("Dia %d  ·  de boca em boca"%(int(game.data.tick)/1440+1),13,FADED)
	sub.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	rule(true)
	var wars=listed(data.get("wars"))
	if not wars.is_empty():
		section("Guerra")
		for x in wars:line("%s (%s, %d em armas) contra %s (%s, %d em armas)."%[x.attacker,x.chief,int(x.troops),x.defender,x.foe,int(x.guards)],15)
	for block in civics(data.get("civic")):
		section(block[0])
		for text in block.slice(1):line(text,15)
	if events.is_empty():line("Vale tranquilo. Ninguém tem o que cochichar hoje.",15)
	for e in events.slice(0,4):event(e)
	if not game.demo and a.hp>0:
		section("Na cabeça de "+a.name)
		mind(a,s)
		var felt=feelings(s)
		if not felt.is_empty() or not s.get("secrets",[]).is_empty():section("Rancores e medos" if s.get("secrets",[]).is_empty() else "Rancores, medos e segredos")
		for f in felt:line(f,15)
		for x in s.get("secrets",[]).slice(0,3):
			line("Sabe que %s %s %s."%[x.who,Plots.DEEDS.get(x.act,"aprontou com"),x.victim],15)
	section("Bandos")
	var gangs=data.get("gangs",[])
	if gangs.is_empty():line("Nenhum bando formado.",15)
	for g in gangs:gang(g,a)
	if events.size()>4:
		section("Mais cedo")
		for e in events.slice(4):event(e)

const LAWS={"roubo":"Roubo","violencia":"Violência","extorsao":"Extorsão","monopolio":"Monopólio","imposto":"Imposto"}
const PENALTIES={"multa":"multa","prisao":"prisão"}

# A sociedade já em texto, um bloco [título, linhas...] por assunto; servidor antigo não manda nada.
# Os relógios vão em minutos para a página não se refazer a cada segundo.
static func civics(civic):
	if not civic is Dictionary:return []
	var out=[["Quem cuida do vale","Prefeito · "+who(civic.get("mayor"),"ninguém"),"Delegado · "+who(civic.get("sheriff"),"ninguém")]]
	var deputies=listed(civic.get("deputies"))
	if not deputies.is_empty():out[0].append("Polícia · "+", ".join(deputies.map(func(p):return who(p))))
	var election=civic.get("election")
	if election is Dictionary:
		var vote=["Eleição","Fecha em "+left(election.get("ends_in",0))]
		var names=listed(election.get("candidates"))
		for c in names:vote.append("%s · %s"%[who(c),count(c.get("votes",0),"voto","votos")])
		if names.is_empty():vote.append("Ninguém se candidatou ainda.")
		out.append(vote)
	var laws=["Leis"]
	for l in listed(civic.get("laws")):laws.append("%s · %s"%[law(l),PENALTIES.get(l.get("penalty"),str(l.get("penalty","")))])
	if laws.size()==1:laws.append("Nenhuma lei em vigor.")
	var proposal=civic.get("proposal")
	if proposal is Dictionary:laws.append("Em votação: %s, proposta de %s (%d a favor, %d contra)"%[law(proposal),who(proposal.get("by")),int(proposal.get("yes",0)),int(proposal.get("no",0))])
	out.append(laws)
	var places=listed(civic.get("provinces"))
	if not places.is_empty():out.append(["Províncias"]+places.map(func(p):return "%s · %s %s · %s"%[str(p.get("name","")),str(p.get("title","líder")),who(p.get("leader")),count(p.get("members",0),"pessoa","pessoas")]))
	var jailed=listed(civic.get("jailed"))
	if not jailed.is_empty():out.append(["Presos"]+jailed.map(func(p):return "%s · sai em %s"%[who(p),left(p.get("left",0))]))
	return out

static func listed(value):
	return value.filter(func(x):return x is Dictionary) if value is Array else []

static func who(p,none="alguém"):
	return str(p.get("name",none)) if p is Dictionary else none

static func law(l):
	return LAWS.get(l.get("kind"),str(l.get("kind","")))

static func count(n,one,many):
	return "%d %s"%[int(n),one if int(n)==1 else many]

static func left(seconds):
	var s=int(seconds)
	return "menos de 1 min" if s<60 else "%d min"%ceili(s/60.0)

func line(text,sz=15,color=T.WOOD,parent=self):
	var l=Label.new()
	l.text=text
	l.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	l.mouse_filter=MOUSE_FILTER_IGNORE
	l.size_flags_horizontal=SIZE_EXPAND_FILL
	l.add_theme_color_override("font_color",Color(color))
	l.add_theme_font_size_override("font_size",sz)
	l.add_theme_constant_override("line_spacing",1)
	parent.add_child(l)
	return l

func rule(double=false):
	var r=Control.new()
	r.custom_minimum_size.y=6
	r.mouse_filter=MOUSE_FILTER_IGNORE
	r.draw.connect(func():
		r.draw_rect(Rect2(0,1,r.size.x,2 if double else 1),Color(T.WOOD))
		if double:r.draw_rect(Rect2(0,5,r.size.x,1),Color(T.WOOD)))
	add_child(r)

func section(title):
	var gap=Control.new()
	gap.custom_minimum_size.y=4
	gap.mouse_filter=MOUSE_FILTER_IGNORE
	add_child(gap)
	line(title,17,T.RED)
	rule()

func event(e):
	var row=HBoxContainer.new()
	row.mouse_filter=MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation",7)
	add_child(row)
	var kind=Plots.KINDS.get(e.act,"whisper")
	var fatal=e.act=="matar" and e.ok
	var pic=T.picture(row,plots.tex["grave" if fatal else ("star" if kind=="blow" else kind)],0,0,24,24)
	pic.custom_minimum_size=Vector2(24,24)
	pic.size_flags_vertical=SIZE_SHRINK_BEGIN
	var text=VBoxContainer.new()
	text.mouse_filter=MOUSE_FILTER_IGNORE
	text.size_flags_horizontal=SIZE_EXPAND_FILL
	text.add_theme_constant_override("separation",-2)
	row.add_child(text)
	line(Plots.stamp_time(e.at)+("" if e.known else "  ·  autor incerto"),13,T.RED,text)
	line(str(e.text),15,T.WOOD,text)

func mind(a,s):
	var plan=s.get("scheme")
	if plan!=null:
		line("Ouviu seu conselho e resolveu:" if plan.by=="jogador" else "Resolveu por conta própria:",14,FADED)
		note(plan.act,plan.target,plan.why,"a caminho")
		return
	if plots.thoughts.is_empty():
		line("Nada de mais. Por ora, só quer tocar a vida.",15)
		return
	line("São só vontades, nada foi feito. Quem decide é "+a.name+".",14,FADED)
	for t in plots.thoughts.slice(0,4):
		note(str(t.id).get_slice(":",0),str(t.com),str(t.porque),Plots.urge(t.inclinacao))
	line("Toque numa ideia para puxar assunto, ou em Não para desaconselhar.",13,FADED)

func note(act,with,why,urge):
	var row=HBoxContainer.new()
	row.mouse_filter=MOUSE_FILTER_PASS
	row.add_theme_constant_override("separation",4)
	add_child(row)
	var card=PanelContainer.new()
	card.mouse_filter=MOUSE_FILTER_PASS
	card.size_flags_horizontal=SIZE_EXPAND_FILL
	card.add_theme_stylebox_override("panel",StyleBoxEmpty.new())
	row.add_child(card)
	press(card,"","fbecc9",Plots.idea(act,with,1)).accessibility_name=Plots.idea(act,with,0)
	var pad=MarginContainer.new()
	pad.mouse_filter=MOUSE_FILTER_IGNORE
	for side in ["left","right","top","bottom"]:pad.add_theme_constant_override("margin_"+side,6)
	card.add_child(pad)
	var text=VBoxContainer.new()
	text.mouse_filter=MOUSE_FILTER_IGNORE
	text.add_theme_constant_override("separation",0)
	pad.add_child(text)
	line(Plots.idea(act,with,0),15,T.WOOD,text)
	if why!="":line("“"+why.trim_suffix(".")+"”",14,FADED,text)
	line(urge,13,T.RED,text)
	var no=press(row,"Não","f0cfa0",Plots.idea(act,with,2))
	no.custom_minimum_size.x=44
	no.accessibility_name="Desaconselhar"

func press(parent,text,color,advice):
	var b=Button.new()
	b.text=text
	b.mouse_filter=MOUSE_FILTER_PASS # a roda do mouse continua rolando a página
	b.focus_mode=FOCUS_NONE
	b.tooltip_text="Escreve na conversa: "+advice
	b.add_theme_font_size_override("font_size",14)
	for state in ["normal","hover","pressed"]:
		var box=T.frame(color if state=="normal" else "ffe3a0","c59760")
		box.shadow_size=0
		box.set_border_width_all(1)
		b.add_theme_stylebox_override(state,box)
	for state in ["font_color","font_hover_color","font_pressed_color"]:b.add_theme_color_override(state,Color(T.RED))
	b.pressed.connect(func():
		Sfx.play("click")
		plots.advise.call_deferred(advice)) # a página fecha: espera o botão terminar
	parent.add_child(b)
	return b

static func feelings(s):
	var out=[]
	for pair in [["grudge",["Não perdoa %s.","Guarda mágoa de %s.","Anda de birra com %s."]],["dread",["Morre de medo de %s.","Tem medo de %s.","Fica alerta perto de %s."]]]:
		var who=s.get(pair[0],{})
		var names=who.keys().filter(func(n):return int(who[n])>=10)
		names.sort_custom(func(x,y):return who[x]>who[y] if who[x]!=who[y] else x<y)
		for n in names.slice(0,4):
			out.append(pair[1][0 if int(who[n])>=66 else (1 if int(who[n])>=33 else 2)]%n)
	return out

func gang(g,a):
	var row=HBoxContainer.new()
	row.mouse_filter=MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation",7)
	add_child(row)
	var mark=Control.new()
	mark.custom_minimum_size=Vector2(18,20)
	mark.mouse_filter=MOUSE_FILTER_IGNORE
	mark.draw.connect(func():Plots.draw_flag(mark,Vector2(0,2),g.name))
	row.add_child(mark)
	var text=VBoxContainer.new()
	text.mouse_filter=MOUSE_FILTER_IGNORE
	text.size_flags_horizontal=SIZE_EXPAND_FILL
	text.add_theme_constant_override("separation",-1)
	row.add_child(text)
	line(Plots.gang_name(g.name),16,T.WOOD,text)
	var others=g.members.filter(func(n):return n!=g.boss)
	line("Quem manda · "+str(g.boss)+(" (você)" if g.boss==a.name else ""),14,T.WOOD,text)
	if not others.is_empty():line("Com "+", ".join(others.slice(0,6))+(" e mais %d"%(others.size()-6) if others.size()>6 else ""),14,T.WOOD,text)
	line("Domina · "+str(g.grip) if str(g.grip)!="" else "Ainda não domina nada",14,FADED,text)
	# Só quem é do bando recebe o cofre.
	if g.get("vault")!=null:
		var kept=["%d moedas"%int(g.vault)]
		var stash=g.get("stash")
		if stash is Dictionary:
			for item in stash:
				if int(stash[item])>0:kept.append("%s ×%d"%[item,int(stash[item])])
		line("Cofre · "+", ".join(kept),14,FADED,text)
	if a.name in g.members and g.boss!=a.name:line(a.name+" faz parte.",14,T.RED,text)
