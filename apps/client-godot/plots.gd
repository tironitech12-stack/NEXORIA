extends RefCounted
# Tramas na tela: acontecimentos novos viram um efeito curto no vale, e quem morreu ganha um
# montinho com flor por um dia. Tudo sai de data.plots e data.folk; nada é inventado aqui.
# O trabalho pesado fica em receive(), que só roda com pacote novo; o desenho lê listas prontas.

const Touch=preload("res://touch.gd")
const STALE=30       # acontecimento mais velho que isso não ganha efeito nem aviso
const GRAVE=1440     # um dia do vale
const LINGER=60      # por quanto tempo uma ideia fica à vista depois de sair do pacote
const LIFE=1.9       # duração de um efeito, em segundos
const FLAGS=["d8493f","e08a2c","d9b52e","6faa3c","2f9c84","3f8fd0","6a68d6","b255c4","d65a93","d9cdb8"]
const KINDS={"roubar":"sack","ameacar":"shout","chantagear":"shout","brigar":"blow","vingar":"blow","matar":"blow","golpe":"blow",
	"denunciar":"whisper","boato":"whisper","recrutar":"whisper","romper":"whisper","cobrar":"coin","subornar":"coin","monopolizar":"coin",
	"proteger":"heart","reconciliar":"heart",
	"guerrear":"shout","batalha":"blow","conquista":"star","paz":"heart"}
const GRAVEST=["matar","vingar","golpe","monopolizar","guerrear","conquista","paz"] # aviso mesmo quando é com os outros
const DEADLY=["matar","vingar","brigar","golpe"]
const NATURAL=["Doença","Desidratação","Inanição","Velhice"]
# Cada ato: o que passa pela cabeça, a pergunta e o conselho contrário. %s é a outra pessoa.
const IDEAS={
	"guerrear":["Declarar guerra a %s","O que você acha de declarar guerra a %s?","Não declare guerra a %s."],
	"alistar":["Lutar na guerra ao lado de %s","O que você acha de lutar na guerra ao lado de %s?","Não lute nessa guerra por %s."],
	"desertar":["Deixar a guerra de %s","O que você acha de sair da guerra de %s?","Não saia da guerra de %s."],
	"render":["Render-se a %s","O que você acha de se render a %s?","Não se renda a %s."],
	"recuar":["Desistir do ataque contra %s","O que você acha de desistir da guerra contra %s?","Não desista da guerra contra %s."],
	"pazear":["Fazer a paz com %s","O que você acha de propor paz a %s?","Não faça a paz com %s."],
	"roubar":["Pegar algo de %s às escondidas","O que você acha de roubar de %s?","Não roube nada de %s."],
	"ameacar":["Ameaçar %s","O que você acha de ameaçar %s?","Não ameace %s."],
	"brigar":["Partir para a briga com %s","O que você acha de brigar com %s?","Não brigue com %s."],
	"matar":["Acabar com a vida de %s","O que você acha de matar %s?","Não mate %s. Há outro caminho."],
	"vingar":["Cobrar de %s o mal que sofreu","O que você acha de se vingar de %s?","Não se vingue de %s."],
	"denunciar":["Contar ao vale o que %s fez","O que você acha de denunciar %s?","Não denuncie %s."],
	"proteger":["Ficar do lado de %s","O que você acha de proteger %s?","Não se meta para proteger %s."],
	"reconciliar":["Fazer as pazes com %s","O que você acha de fazer as pazes com %s?","Não faça as pazes com %s agora."],
	"monopolizar":["Tomar conta de um recurso, passando por cima de %s","O que você acha de monopolizar um recurso contra %s?","Não monopolize nada contra %s."],
	"recrutar":["Chamar %s para o bando","O que você acha de recrutar %s?","Não recrute %s."],
	"cobrar":["Cobrar proteção de %s","O que você acha de cobrar tributo de %s?","Não cobre tributo de %s."],
	"boato":["Espalhar uma história por meio de %s","O que você acha de espalhar um boato com %s?","Não espalhe boato com %s."],
	"chantagear":["Usar um segredo de %s","O que você acha de chantagear %s?","Não chantageie %s."],
	"subornar":["Comprar a lealdade de %s","O que você acha de subornar %s?","Não suborne %s."],
	"golpe":["Tomar de %s a chefia do bando","O que você acha de dar um golpe em %s?","Não dê um golpe em %s."],
	"romper":["Largar o bando de %s","O que você acha de sair do bando de %s?","Não saia do bando de %s."]}
const DEEDS={"roubar":"roubou","ameacar":"ameaçou","brigar":"brigou com","matar":"matou","vingar":"se vingou de","denunciar":"denunciou","chantagear":"chantageou","subornar":"subornou","cobrar":"cobrou tributo de","boato":"espalhou boato sobre","golpe":"deu um golpe em","monopolizar":"passou por cima de"}

var game
var seen={}            # acontecimentos já mostrados
var last_tick=-1       # -1: ainda não entrou; o primeiro pacote só memoriza
var last_events=null
var living={}          # quem estava vivo no pacote anterior
var shows=[]           # efeitos em andamento
var graves={}          # nome -> {pos, at, cell}
var veiled={}          # mortos cujo autor o vale não conhece
var thoughts=[]
var thoughts_at=0
var thinker=""
var unread=false
var cost=0.0           # ms do último quadro, para medição
var tex={}

func setup(c):
	game=c
	tex={
		"grave":pix(["......rr......",".....ryyr.....","......rr......","......gg......","....g.gg......",".....ggg.g....","......ggg.....","....bbbbbb....","..bblllbbbbb..",".bblllbbbbbbd.","bbbbbbbbbbddd.","dddddddddddddd"],{"r":"f2a0b4","y":"ffdf6b","g":"5f9a3a","b":"8a5e36","l":"a97a4a","d":"5a3a20"}),
		"star":pix(["...k...","..kyk..","kkyyykk","kyywyyk",".kyyyk.","kyykyyk","kkk.kkk"],{"k":"6b3d12","y":"ffd44f","w":"fffbe0"}),
		"sack":pix(["...kkkk...","...krrk...","....kk....","..kkbbkk..",".kbblbbbk.","kbblbbbbdk","kbbbbbbbdk","kbbbbbbddk",".kbbbbddk.","..kkkkkk.."],{"k":"3a2413","r":"c9483c","b":"c99a5b","l":"ecc98a","d":"96683a"}),
		"whisper":pix([".kkkkkkkkkkk.","kwwwwwwwwwwwk","kwwwwwwwwwwwk","kwggwwggwwggk","kwggwwggwwggk","kwwwwwwwwwwwk",".kkkwwkkkkkk.","...kwk.......","...kk........"],{"k":"3a2a1c","w":"fff4d9","g":"8a6a4a"}),
		"shout":pix([".kkkkkkkkkkk.","kwwwwwrwwwwwk","kwwwwwrwwwwwk","kwwwwwrwwwwwk","kwwwwwwwwwwwk","kwwwwwrwwwwwk",".kkkwwkkkkkk.","...kwk.......","...kk........"],{"k":"3a2a1c","w":"fff4d9","r":"c23a2c"}),
		"coin":pix([".kkkkk.","kyyyyok","kywyyok","kywyyok","kyyyyok","kyooook",".kkkkk."],{"k":"6b3d12","y":"ffd44f","w":"fffbe0","o":"d99a2b"}),
		"heart":pix([".kk.kk.","krrkrrk","krwrrrk","krrrrrk",".krrrk.","..krk..","...k..."],{"k":"4a1f28","r":"e8647a","w":"ffd9de"}),
		"jail":pix(["kkkkkkkkk","kwkwkwkwk","kwkwkwkwk","kwkwkwkwk","kwkwkwkwk","kwkwkwkwk","kkkkkkkkk"],{"k":"1d130b","w":"c9ced6"}),
		"dagger":pix(["....kk","...kwk","k.kwk.","kkwk..",".kkk..","kk.kk."],{"k":"e5533f","w":"fff4d9"})}

static func pix(rows,colors):
	var img=Image.create_empty(rows[0].length(),rows.size(),false,Image.FORMAT_RGBA8)
	for y in rows.size():
		for x in rows[y].length():
			if colors.has(rows[y][x]):img.set_pixel(x,y,Color(colors[rows[y][x]]))
	return ImageTexture.create_from_image(img)

func reset():
	seen={}
	last_tick=-1
	last_events=null
	living={}
	shows=[]
	graves={}
	veiled={}
	thoughts=[]
	thinker=""
	unread=false

static func event_key(e):
	# Sem o autor: ele pode ser descoberto depois, e o acontecimento continua sendo o mesmo.
	return "%d|%s|%s|%d"%[int(e.at),e.act,e.target,int(e.pos)]

# Chamado com o pacote já em game.data.
func receive(packet):
	var tick=int(packet.get("tick",0))
	if tick<last_tick:reset() # outra partida
	var first=last_tick<0
	var plots=packet.get("plots")
	if not plots is Dictionary:plots={}
	think(packet,plots,tick)
	var folk=packet.get("folk",[])
	var fallen=[]
	var now={}
	for i in folk.size():
		var p=folk[i]
		now[p.name]=bool(p.alive)
		if not p.alive and living.get(p.name,false) and p.get("slain_by","")!="":fallen.append([p.name,int(packet.people[i][0])])
	living=now
	var events=plots.get("events")
	if not events is Array:events=[]
	if not is_same(events,last_events):
		last_events=events
		var index={}
		for i in folk.size():index[folk[i].name]=i
		var keys={}
		# Do mais antigo ao mais novo: o último aviso é o mais recente.
		for k in range(events.size()-1,-1,-1):
			var e=events[k]
			var key=event_key(e)
			keys[key]=true
			# Briga antiga não explica quem morreu de sede depois: sem "matar", exige slain_by.
			if e.ok and e.act in DEADLY and not now.get(e.target,true) and (e.act=="matar" or folk[index[e.target]].get("slain_by","")!=""):
				if e.known:veiled.erase(e.target)
				else:veiled[e.target]=true
				if tick-int(e.at)<GRAVE:bury(e.target,int(e.pos),int(e.at))
			if first or seen.has(key) or tick-int(e.at)>STALE:continue
			happen(e,index.get(e.target,-1),packet)
		seen=keys
	for f in fallen:
		if not graves.has(f[0]):bury(f[0],f[1],tick)
	for name in graves.keys():
		if tick-graves[name].at>=GRAVE:graves.erase(name)
	last_tick=tick

func bury(name,cell,at):
	graves[name]={"pos":game.point(cell),"at":at,"cell":cell}

# O servidor só manda as ideias quando a pessoa está à toa; elas ficam mais um pouco na página
# para não sumirem debaixo do dedo.
func think(packet,plots,tick):
	var me=packet.get("me")
	if me==null:
		thoughts=[]
		return
	if thinker!=str(me.name):
		thinker=str(me.name)
		thoughts=[]
	var mine=plots.get("mine")
	if mine is Array and not mine.is_empty():
		thoughts=mine
		thoughts_at=tick
	elif tick-thoughts_at>LINGER or me.hp<=0 or shade(me).get("scheme")!=null:thoughts=[]

static func shade(a):
	var s=a.get("life",{}).get("shade")
	return s if s is Dictionary else {}

func happen(e,who,packet):
	if game.screen!="world" or not is_instance_valid(game.hud):return
	var me=packet.get("me")
	var mine=me!=null and (e.target==me.name or e.who==me.name)
	var cell=int(e.pos)
	var at=game.point(cell)
	if game.underground(cell)==game.inside_view() and frame().has_point(at):
		var kind=KINDS.get(e.act,"whisper")
		shows.append({"kind":kind,"pos":at,"who":who,"t":game.elapsed,"ok":e.ok,"side":1 if cell%2==0 else -1})
		if shows.size()>5:shows.pop_front()
		if kind=="blow":
			Sfx.play("alert",.4)
			if who>=0 and who<game.moves.people.size() and not Prefs.reduced:
				var b=game.moves.people[who]
				b.lean_v+=5.0*shows[-1].side
				b.squash_v-=2.5
				b.still=false
		elif kind=="coin":Sfx.play("item",.5)
	unread=true
	if mine or e.act in GRAVEST:game.hud.notice(str(e.text))
	game.hud.dock.mark(unread)

func read_all():
	unread=false
	if is_instance_valid(game.hud):game.hud.dock.mark(false)

func frame():
	return Rect2(-game.draw_offset/game.draw_zoom,game.get_viewport_rect().size/game.draw_zoom)

# --- No vale ---

func draw_ground(c,inside=false):
	cost=0.0
	if graves.is_empty():return
	var t0=Time.get_ticks_usec()
	var near=frame().grow(24)
	c.draw_set_transform(c.draw_offset,0,Vector2.ONE*c.draw_zoom)
	var mouse=c.world_from_screen(c.get_local_mouse_position())
	for name in graves:
		var g=graves[name]
		if not near.has_point(g.pos) or c.underground(g.cell)!=inside:continue
		c.draw_texture_rect(tex.grave,Rect2(g.pos+Vector2(-10,-9),Vector2(20,17)),false,Color(1,1,1,clampf((GRAVE-last_tick+g.at)/120.0,0,1)))
		if mouse.distance_to(g.pos)<13:
			var label="Aqui jaz "+name
			var width=ThemeDB.fallback_font.get_string_size(label,0,-1,9).x
			c.draw_string_outline(ThemeDB.fallback_font,g.pos+Vector2(-width/2,-14),label,0,-1,9,3,Color("1d130b"))
			c.draw_string(ThemeDB.fallback_font,g.pos+Vector2(-width/2,-14),label,0,-1,9,Color("fff4d9"))
	cost=(Time.get_ticks_usec()-t0)/1000.0

func draw_over(c):
	var held=jailed(c)
	if shows.is_empty() and held.is_empty():return
	var t0=Time.get_ticks_usec()
	while not shows.is_empty() and c.elapsed-shows[0].t>LIFE:shows.pop_front()
	pen=c
	view=Transform2D(Vector2(c.draw_zoom,0),Vector2(0,c.draw_zoom),c.draw_offset)
	pen.draw_set_transform_matrix(view)
	var rows:Array=c.data.people
	for i in held:
		if c.positions.has(i):stamp(tex.jail,c.positions[i]+Vector2(-13,-24),1)
	for s in shows:
		var u:float=clampf((c.elapsed-s.t)/LIFE,0,1)
		var p:Vector2=s.pos
		if s.who>=0 and s.who<rows.size() and rows[s.who][2]:p=c.positions.get(s.who,p)
		draw_show(s.kind,s.side,s.ok,p,0.35 if Prefs.reduced else u,minf(1,(1-u)*4))
	cost+=(Time.get_ticks_usec()-t0)/1000.0

# Quem está preso e no mesmo lugar (vale ou caverna) que a câmera.
func jailed(c):
	var civic=c.data.get("plots",{}).get("civic")
	var list=civic.get("jailed") if civic is Dictionary else null
	if not list is Array or list.is_empty():return []
	var names=list.map(func(p):return str(p.get("name","")) if p is Dictionary else "")
	var rows:Array=c.data.people
	return range(rows.size()).filter(func(i):return rows[i][2] and str(rows[i][3]) in names and c.underground(int(rows[i][0]))==c.inside_view())

var pen:Node2D # quem desenha, tipado: a chamada nativa direta é bem mais barata
var view:=Transform2D()

func stamp(t:Texture2D,p:Vector2,alpha:float):
	pen.draw_texture(t,(p-t.get_size()/2).round(),Color(1,1,1,alpha))

# Ao lado da cabeça, para não brigar com o nome escrito em cima dela.
func draw_show(kind:String,side:int,ok:bool,p:Vector2,u:float,alpha:float):
	var out:=1-pow(1-u,3)
	match kind:
		"blow":
			for i in 3:
				var at:=p+Vector2(0,-18)+Vector2.from_angle(-PI*(0.15+0.35*i))*(8+14*out)
				pen.draw_set_transform_matrix(view*Transform2D(u*3*side,at))
				pen.draw_texture(tex.star,Vector2(-3.5,-3.5),Color(1,1,1,alpha))
			pen.draw_set_transform_matrix(view)
			for i in 3:
				pen.draw_rect(Rect2((p+Vector2((i-1)*8*(0.6+out),-2-4*sin(u*PI))).round(),Vector2(3,2)),Color(0.87,0.78,0.58,alpha*(1-u)))
		"sack":
			# O saco pula para longe do dono; se a tentativa falhou, volta.
			var way:=out if ok else sin(u*PI)*0.5
			stamp(tex.sack,p+Vector2(side*(6+20*way),-10-14*absf(sin(way*PI))),alpha)
			if not ok:stamp(tex.shout,p+Vector2(16,-27),alpha)
		"coin":
			for i in 3:
				var v:=clampf(u*1.5-i*0.16,0,1)
				if v>0:stamp(tex.coin,p+Vector2(side*(8+i*7)*v,-10-22*sin(v*PI*0.75)),alpha)
		"heart":stamp(tex.heart,p+Vector2(13+sin(u*5)*2,-22-8*out),alpha)
		_:stamp(tex[kind],p+Vector2(16,-27-3*out),alpha)

# --- Textos e marcas para os painéis ---

static func flag(name):
	return Color(FLAGS[absi(str(name).hash())%FLAGS.size()])

static func draw_flag(node,at,name):
	var ink=Color("1d130b")
	var tint=flag(name)
	node.draw_rect(Rect2(at,Vector2(3,18)),ink)
	node.draw_rect(Rect2(at+Vector2(2,0),Vector2(14,10)),ink)
	node.draw_rect(Rect2(at+Vector2(3,1),Vector2(12,8)),tint)
	node.draw_rect(Rect2(at+Vector2(3,1),Vector2(12,2)),tint.lightened(.35))

static func fame(person):
	var n=int(person.get("notoriety",0))
	return "perigo conhecido" if n>=70 else ("má fama" if n>=40 else ("dá o que falar" if n>=15 else ""))

static func tags(person,between=" · "):
	var parts=[]
	if str(person.get("gang",""))!="":parts.append(gang_name(person.gang))
	if fame(person)!="":parts.append(fame(person))
	return between.join(parts)

# "Bando do Rio" e "Os da Serra" já dizem o que são; um nome solto ganha o "Bando".
static func gang_name(gang):
	return str(gang) if " " in str(gang) else "Bando "+str(gang)

func killer(person):
	return "" if veiled.has(person.get("name","")) else str(person.get("slain_by",""))

func fate(person):
	var end="a" if int(person.get("sex",0))==1 else "o"
	# Também usado na despedida; por isso fala só do que o vale sabe.
	if killer(person)!="":return "Mort%s por %s"%[end,killer(person)]
	if veiled.has(person.get("name","")) or str(person.get("action",""))=="Morte violenta":return "Mort%s · ninguém sabe por quem"%end
	var how=str(person.get("action",""))
	return "Falecid%s"%end+(" · "+how if how in NATURAL else "")

# Linha da lista de habitantes: nome, setor, o que faz, bando e fama.
func dress_row(b,i):
	var row=game.data.people[i]
	var folk=game.data.get("folk",[])
	var p=folk[i] if i<folk.size() else {}
	var text="%s · No vale"%row[3]
	var extra=""
	if not row[2]:text="%s\n%s"%[row[3],fate(p) if not p.is_empty() else "Falecido"]
	elif not p.is_empty():
		text="%s · Setor %s\n%s"%[row[3],p.get("cell","?"),p.action]
		extra=tags(p,"\n")
		if extra!="":text+="\n"+extra
	if b.text!=text:
		b.text=text
		b.custom_minimum_size.y=52+(extra.count("\n")+1)*22 if extra!="" else 52
	var mark=[str(p.get("gang","")),int(p.get("notoriety",0))>=40 and row[2]]
	if not b.has_meta("mark") or b.get_meta("mark")!=mark:
		if not b.has_meta("mark"):b.draw.connect(draw_marks.bind(b))
		b.set_meta("mark",mark)
		b.queue_redraw()

func draw_marks(b):
	var mark=b.get_meta("mark")
	var x=b.size.x-22
	if mark[0]!="":
		draw_flag(b,Vector2(x,6),mark[0])
		x-=20
	if mark[1]:b.draw_texture_rect(tex.dagger,Rect2(x,7,15,15),false)

static func urge(n):
	n=int(n)
	return "não sai da cabeça" if n>=75 else ("a vontade é forte" if n>=55 else ("tem pensado nisso" if n>=35 else ("uma ideia solta" if n>=15 else "mal passou pela cabeça")))

static func idea(act,with,slot):
	return IDEAS[act][slot]%with if IDEAS.has(act) else ["Fazer algo com %s","O que você acha de falar com %s?","Deixe %s em paz."][slot]%with

static func stamp_time(tick):
	return "D%d · %02d:%02d"%[int(tick)/1440+1,int(tick)/60%24,int(tick)%60]

# Leva um conselho editável para a conversa com o próprio personagem. Nunca envia.
func advise(text):
	if game.demo or game.data.get("me")==null or game.data.me.hp<=0:return
	if game.tab!="Conversa":game.show_tab("Conversa")
	game.direct_chat=true
	game.refresh()
	if not is_instance_valid(game.entry):return
	game.entry.text=text
	game.entry.caret_column=text.length()
	if not Touch.on():game.entry.grab_focus()
