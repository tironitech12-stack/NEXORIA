extends RefCounted
# Movimento de habitantes e animais: um corpo com física por criatura, independente do quadro.
# O servidor manda células a cada ~0,4 s; aqui elas viram um trajeto percorrido com aceleração e
# frenagem, e o passo é medido em distância andada (o pé apoiado não escorrega).
# As poses saem só do texto da ação que o servidor informa: sem ação conhecida, nada é inventado.

const FX=preload("res://effects.gd")
const Rig=preload("res://rig.gd")
const Arms=preload("res://arms.gd")
const Scenes=preload("res://scenes.gd")
enum {REST,WALK,TALK,SLEEP,FLEE,CARRY,HIT,CUT,HUNT,CARE,SEW,FISH,OTHER}

const CELL=24.0
const FAR=170.0        # acima disso o servidor reposicionou alguém: não há caminho a mostrar
const MARGIN=110.0     # quem está fora da tela só acompanha a posição
const STEP=9.0         # distância de um passo humano
const CORNER=0.06      # arredonda as curvas do caminho em grade
const FEATHER=[Color("355c93"),Color("5f93c8")]
const DUST_MAX=90
const SIDE=[1.0,-1.0]

class Body:
	var ready:=false
	var on:=false             # visível neste quadro
	var pos:=Vector2.ZERO     # onde é desenhado
	var lead:=Vector2.ZERO    # ponto que percorre o caminho; pos o segue de perto
	var vel:=Vector2.ZERO
	var goal:=Vector2.ZERO
	var path:Array[Vector2]=[]
	var speed:=0.0
	var pace:=60.0
	var since:=0.0            # tempo desde a última célula nova
	var hold:=0.0             # antecipação antes de arrancar
	var phase:=0.0            # passos dados
	var go:=0.0               # 0 parado .. 1 andando
	var side:=1.0             # lado para onde olha
	var face:=1.0             # o mesmo, suavizado
	var lean:=0.0
	var lean_v:=0.0
	var squash:=0.0
	var squash_v:=0.0
	var hair:=0.0
	var hair_v:=0.0
	var hands:=[Arms.HANG[0],Arms.HANG[1]] # mão em relação ao ombro, com mola
	var hand_v:=[Vector2.ZERO,Vector2.ZERO]
	var want:=[Vector2.ZERO,Vector2.ZERO]  # onde o trabalho pede as mãos (effects.gd)
	var act:=""
	var kind:=REST
	var base:=REST            # pose pelo texto da ação, antes de olhar a espera
	var tile:=-1
	var still:=false
	var away:=false           # fora da tela e já no lugar
	var probe:=Vector2.INF
	var tool:=""
	var shift:=0.0            # recuo ao lado da árvore/rocha
	var work:=0.0
	var rest:=0.0             # 0 em pé .. 0,45 sentado .. 1 deitado
	var sit:=0.0
	var fear:=0.0
	var load:=0.0
	var tired:=0.0
	var talk:=0.0
	var partner:=-1
	var turn:=0               # quem começa falando
	var beat:=0.0             # fase do ciclo do golpe
	var info:={}
	var skin:Rig.Person       # aparência já resolvida
	var worn=null             # linha de people de que ela veio
	var worn_looks:=[]
	var fixed:=false          # falta algo (desenho a caminho)? então confere de novo
	var water:=false
	# animais
	var species:=0
	var social:=""            # o que o corpo mostra: fight, hug, hands, angry, afraid, gossip, secret
	var shown:=""             # o gesto que ainda está sumindo
	var mate:=-1
	var feel:=0.0             # 0..1: o gesto entra e sai aos poucos
	var pull:=Vector2.ZERO    # aproximação do outro, com massa e mola
	var pull_v:=Vector2.ZERO
	var hit:=0.0              # fase do soco
	var scene:=""             # cena do dia a dia em andamento (scenes.gd)
	var forced:=""            # cena pedida de fora (testes e fotos)
	var play:=0.0             # 0..1
	var pose_of:={"lean":0.0,"drop":0.0,"nod":0.0,"lift":0.0}
	var run:=0.0              # 0 caminhando .. 1 correndo
	var child:=false
	var air:=-1.0             # 0..1 durante o salto; negativo no chão
	var hop:=0.0
	var hop_time:=0.3
	var pause:=0.0
	var height:=0.0
	var prowl:=0.0
	var stalking:=false

var people:Array[Body]=[]
var fauna:Array[Body]=[]
var last={}
var world_key=""
var dust:=[]
var shade:ImageTexture
var clock:=0.0
var wet:=false
var calm:=false
var planks:ArrayMesh
var blend_pos:=1.0
var blend_vel:=1.0
var pen:Node2D               # quem desenha, tipado: chamada nativa direta é bem mais barata
var view:=Transform2D()
var zoom:=1.0
var cost_step:=0.0            # custo em ms, para medição
var cost_draw:=0.0

func _init():
	# Sombra em elipse de pixels, com a borda mais leve.
	var img=Image.create(32,12,false,Image.FORMAT_RGBA8)
	for y in 12:
		for x in 32:
			var d=Vector2((x-15.5)/16.0,(y-5.5)/6.0).length()
			if d<1:img.set_pixel(x,y,Color(1,1,1,1.0 if d<0.8 else 0.55))
	shade=ImageTexture.create_from_image(img)

# ---------------------------------------------------------------- estado do servidor

static func classify(act:String,tile:int)->int:
	if act.begins_with("Conversando"):return TALK
	if act=="Descansando":return SLEEP
	if act.begins_with("Fugindo"):return FLEE
	if act.begins_with("Levando"):return CARRY
	if act=="Coletando":return HIT if tile in [3,4,17] else CUT if tile in [5,7,8] else CARE
	if act.begins_with("Caçando"):return HUNT
	if act=="Pescando":return FISH
	if act=="Testando amarras" or act.begins_with("Costurando") or act.begins_with("Fazendo"):return SEW
	if act in ["Rachando lenha","Extraindo minério","Lascando pedras","Plantando sementes","Erguendo abrigo","Desmontando cabana","Instalando assoalho","Encaixando lâmina","Cunhando moedas","Fundindo minério"]:return HIT
	if act.begins_with("Construindo") or act.begins_with("Montando") or act.begins_with("Forjando"):return HIT
	if act in ["Desdobrando tora","Talhando cabos"] or act.begins_with("Preparando") or act.begins_with("Fabricando"):return CUT
	if act.begins_with("Bebendo") or act=="Lavando-se" or act.begins_with("Acendendo") or act.begins_with("Alimentando") or act.begins_with("Comendo"):return CARE
	if act in ["Atendendo na loja","Abastecendo loja","Definindo preço","Negociando tábuas"]:return CARE
	return REST

static func burden(a)->float:
	var goods=a.get("goods",{})
	var w=3.0*int(a.bag[1])+1.5*int(a.stone)+0.4*int(a.bag[2])+0.3*int(a.bag[0])
	for item in ["Tábua","Metal","Minério"]:w+=1.2*int(goods.get(item,0))
	return clampf((w-8.0)/36.0,0,1)

func sync(c):
	var data=c.data
	var key=str(data.get("seed"),data.get("room"),data.get("demo"))
	if key!=world_key or people.size()>data.people.size():
		world_key=key
		people.clear()
		fauna.clear()
		dust.clear()
		c.positions.clear()
	while people.size()<data.people.size():people.append(Body.new())
	while fauna.size()<data.animals.size():fauna.append(Body.new())
	wet=bool(data.get("weather",[false])[0])
	var folk=data.get("folk",[])
	var subjects=data.get("subjects")
	var me=int(data.id) if data.get("id")!=null else -1
	var hoe=int(data.get("civilization",{}).get("stock",{}).get("Enxada",0))>0
	var names={}
	for i in people.size():names[str(data.people[i][3])]=i
	for i in people.size():
		var b:=people[i]
		var row=data.people[i]
		var cell=int(row[0])
		var a=null
		if i==me and data.get("me")!=null:a=data.me
		elif subjects!=null and i<subjects.size():a=subjects[i]
		var act=str(a.action) if a!=null else (str(folk[i].action) if i<folk.size() else "")
		var tile=int(data.tiles[cell]) if cell<data.tiles.size() else 0
		var same:bool=act==b.act and tile==b.tile
		var kind:int=b.base if same else classify(act,tile)
		b.base=kind
		b.tile=tile
		if kind==REST and a!=null and FX.busy(a):kind=OTHER
		if act!=b.act or kind!=b.kind:
			b.still=false
			if act!=b.act and kind!=TALK:b.beat=0.0
			b.act=act
			b.kind=kind
		if not same:b.tool=FX.tool_of(act,tile if act=="Coletando" else -1) if kind==HIT else ""
		b.shift=-23.0 if act=="Extraindo minério" or (act=="Coletando" and tile in [3,4,17]) else 0.0
		b.child=i<folk.size() and not bool(folk[i].get("adult",true))
		var social=folk[i].get("social") if i<folk.size() else null
		if social is Dictionary:
			b.social=str(social.get("kind",""))
			b.mate=int(social.get("with")) if social.get("with")!=null else -1
			b.still=false
		else:b.social=""
		b.partner=-1
		if kind==TALK:
			b.partner=names.get(act.trim_prefix("Conversando com "),-1)
			if b.partner<0:b.partner=near_talker(data,i)
			b.turn=0 if i<b.partner else 1
		if a!=null:
			b.load=maxf(burden(a),0.7 if kind==CARRY else 0.0)
			b.tired=clampf(maxf((34.0-float(a.energy))/34.0,(float(a.life.get("sleep",0))-70.0)/30.0),0,1)
			b.fear=1.0 if kind==FLEE else clampf((float(a.life.get("fear",0))-45.0)/50.0,0,0.6)
			b.info=a
			if hoe and kind==HIT and b.tool=="hoe":
				b.info=a.duplicate()
				b.info["hoe"]=true
		else:
			# Dos outros o servidor informa só a ação e a posição.
			b.load=0.7 if kind==CARRY else 0.0
			b.tired=0.0
			b.fear=1.0 if kind==FLEE else 0.0
			if not same or b.info.get("pos")!=cell:b.info={"action":act,"pos":cell,"wait":0,"axe":true,"knife":true,"tools":[],"hoe":hoe}
		target(b,c.point(cell)+Vector2(b.shift,0))
	var threatened=[]
	for i in people.size():
		if data.people[i][2]:threatened.append(c.point(int(data.people[i][0])))
	var kinds=data.get("animal_kinds",[])
	for i in fauna.size():
		var b:=fauna[i]
		var cell=int(data.animals[i])
		if cell>=368640:
			b.ready=false
			continue
		b.species=int(kinds[i]) if i<kinds.size() else (0 if i==0 else 1+i%5)
		target(b,c.point(cell))
		b.stalking=false
		if b.species==0:
			b.still=false
			for p in threatened:
				if absf(p.x-b.goal.x)+absf(p.y-b.goal.y)<CELL*7:
					b.stalking=true
					break

func near_talker(data,i):
	var best=-1
	var folk=data.get("folk",[])
	var at=int(data.people[i][0])
	for j in mini(folk.size(),people.size()):
		if j==i or not str(folk[j].action).begins_with("Conversando"):continue
		var d=absi(int(data.people[j][0])-at)
		if d%64 in [0,1,2,62,63] and d<200:best=j
	return best

# Nova célula informada: entra no fim do trajeto, para andar por ela em vez de cortar caminho.
func target(b:Body,p:Vector2):
	if not b.ready or b.pos.distance_squared_to(p)>FAR*FAR or b.path.size()>7:
		b.ready=true
		b.pos=p
		b.lead=p
		b.goal=p
		b.path.clear()
		b.vel=Vector2.ZERO
		b.speed=0.0
		b.since=9.0
		b.go=0.0
		b.still=false
		return
	if p==b.goal:return
	b.still=false
	if b.since<1.3 and b.since>0.12:
		b.pace=lerpf(b.pace,clampf(b.goal.distance_to(p)/b.since,45,110),0.35)
	elif b.path.is_empty():
		b.pace=60.0
		b.hold=0.07
	b.since=0.0
	b.goal=p
	b.path.append(p)

# ---------------------------------------------------------------- física

func step(c,dt:float):
	if c.data.get("people")==null or c.data.get("animals")==null:return
	var t0=Time.get_ticks_usec()
	if not is_same(c.data,last):
		last=c.data
		sync(c)
	calm=Prefs.reduced or c.zoom<0.7 # de muito longe, molas e poeira não se veem
	clock=c.elapsed
	dt=clampf(dt,0,0.1)
	# Passos curtos e iguais: a mola dá o mesmo resultado a 30 ou a 240 quadros.
	var n:=maxi(1,ceili(dt*60-0.05))
	var h:=dt/n
	blend(h)
	var half:Vector2=c.get_viewport_rect().size/(2*c.zoom)+Vector2(MARGIN,MARGIN)
	var seen:=Rect2(c.cam-half,half*2)
	var me=int(c.data.id) if c.data.get("id")!=null else -1
	var positions:Dictionary=c.positions
	var rows:Array=c.data.people
	var ground_tiles:Array=c.data.get("tiles",[])
	var mapped:=ground_tiles.size()==368640
	for i in people.size():
		var b:=people[i]
		if not b.ready:continue
		b.on=rows[i][2] and (seen.has_point(b.pos) or seen.has_point(b.goal))
		if b.on or i==me:
			b.away=false
			if b.still and (calm or Scenes.idle(i,clock,b.child,wet)==""):continue # parado e assentado: nada muda até o servidor falar de novo
			if mapped and b.pos.distance_squared_to(b.probe)>1:
				b.probe=b.pos
				b.water=b.shift==0 and int(ground_tiles[c.tile_at(b.pos)]) in [1,23]
			var speaking:bool=b.kind==TALK and b.partner>=0 and b.partner<people.size()
			var toward:=0.0
			if speaking:toward=people[b.partner].pos.x-b.pos.x
			elif b.kind==FISH and mapped:toward=water_side(c,b)
			elif b.kind==HUNT:toward=prey_at(c,b).x-b.pos.x
			for k in n:human(b,i,h,toward)
		else:follow(b)
		positions[i]=b.pos
	var base=people.size()
	for i in fauna.size():
		var b:=fauna[i]
		if not b.ready:
			b.on=false
			positions.erase(base+i)
			continue
		b.on=seen.has_point(b.pos) or seen.has_point(b.goal)
		if b.on:
			b.away=false
			if not b.still:
				for k in n:beast(b,i,h)
		else:follow(b)
		positions[base+i]=b.pos
	drift(dt)
	cost_step=(Time.get_ticks_usec()-t0)/1000.0

# Fora da tela: só a posição, sem física.
func follow(b:Body):
	if b.away and b.pos==b.goal:return
	b.away=true
	b.pos=b.goal
	b.lead=b.goal
	b.path.clear()
	b.vel=Vector2.ZERO
	b.speed=0.0
	b.air=-1.0
	b.height=0.0
	b.go=0.0
	b.since=9.0
	b.still=false

func water_side(c,b:Body)->float:
	var cell=c.tile_at(b.goal)
	var x=c.tile_x(cell)
	var y=int(cell)%c.STRIP_SIZE/64
	if x<319 and int(c.data.tiles[c.tile_id(x+1,y)]) in [1,23]:return 1.0
	if x>-256 and int(c.data.tiles[c.tile_id(x-1,y)]) in [1,23]:return -1.0
	return 1.0

func prey_at(c,b:Body)->Vector2:
	var k=b.info.get("prey")
	if k!=null and int(k)>=0 and int(k)<fauna.size() and fauna[int(k)].ready:return fauna[int(k)].pos
	return b.pos+Vector2(b.side*30,0)

func blend(h:float):
	blend_pos=1-exp(-h/CORNER)
	blend_vel=1-exp(-h/0.05)

func remaining(b:Body)->float:
	var left:=0.0
	var from:=b.lead
	for p in b.path:
		left+=from.distance_to(p)
		from=p
	return left

# Avança o ponto-guia pelo trajeto, dobrando as esquinas.
func travel(b:Body,d:float):
	while d>0 and not b.path.is_empty():
		var p:Vector2=b.path[0]
		var gap:=b.lead.distance_to(p)
		if gap<=d:
			b.lead=p
			b.path.pop_front()
			d-=gap
		else:
			b.lead+=(p-b.lead)*(d/gap)
			return

# Persegue o caminho: cruzeiro com leve folga para emendar células e frenagem no fim.
func chase(b:Body,h:float,cruise:float,accel:float,brake:float)->Vector2:
	b.since+=h
	var want:=0.0
	if not b.path.is_empty():
		if b.hold>0:b.hold-=h
		else:
			var left:=remaining(b)
			want=cruise*(0.86+0.2*left/CELL+maxf(0,left-40)/60.0)
			want=minf(want,sqrt(2*brake*left)+3)
	b.speed=move_toward(b.speed,want,(accel if want>b.speed else brake*1.6)*h)
	if b.speed>0:travel(b,b.speed*h)
	var before:=b.pos
	b.pos+=(b.lead-b.pos)*blend_pos
	if b.path.is_empty() and b.pos.distance_squared_to(b.lead)<0.01:b.pos=b.lead
	return b.pos-before

# Tudo no lugar e sem mola em movimento.
func quiet(b:Body)->bool:
	for k in 2:
		if b.hand_v[k].length_squared()>0.01 or b.hands[k].distance_squared_to(Arms.HANG[k])>0.04:return false
	return b.speed==0 and b.path.is_empty() and b.go==0 and b.face==b.side and absf(b.lean_v)+absf(b.squash_v)+absf(b.hair_v)<0.004 and absf(b.lean)+absf(b.squash)+absf(b.hair)<0.002

func springs(b:Body,h:float,lean_to:float):
	if calm:
		b.lean=0.0
		b.squash=0.0
		b.hair=0.0
		return
	b.lean_v+=((lean_to-b.lean)*300-b.lean_v*20)*h
	b.lean+=b.lean_v*h
	b.squash_v+=(-b.squash*620-b.squash_v*21)*h
	b.squash=clampf(b.squash+b.squash_v*h,-0.2,0.2)
	# Cabelo e barra da roupa ficam para trás e passam do ponto antes de assentar.
	b.hair_v+=((-b.vel.x*0.0055-b.hair)*190-b.hair_v*8.5-b.lean_v*2.2)*h
	b.hair=clampf(b.hair+b.hair_v*h,-0.55,0.55)

func human(b:Body,i:int,h:float,toward:float):
	# Corre quem foge, criança que se desloca e adulto que ficou para trás.
	var hurry:=b.kind==FLEE or (b.load<0.35 and ((b.child and not b.path.is_empty()) or b.path.size()>=3))
	b.run=move_toward(b.run,1.0 if hurry else 0.0,h/0.3)
	var fleeing:=b.kind==FLEE or b.run>0.5
	var moved:=chase(b,h,b.pace*(1.0+0.2*b.run),330.0 if fleeing else 250.0-90*b.load,300.0)
	var pace:=moved.length()/h
	if b.path.is_empty() and moved==Vector2.ZERO and b.vel.length_squared()<0.01:b.vel=Vector2.ZERO
	b.vel=b.vel.lerp(moved/h,blend_vel)
	b.go=move_toward(b.go,1.0 if pace>9 else 0.0,h/0.12)
	var stride:=STEP*(0.84 if fleeing else 1.0-0.18*b.load-0.12*b.tired)
	var before:=floorf(b.phase)
	b.phase+=moved.length()/stride
	if floorf(b.phase)!=before and pace>9:
		b.squash_v-=0.95+0.9*b.load
		b.hair_v+=0.8*SIDE[int(b.phase)&1]
		if not b.water:footfall(b,int(b.phase)&1,stride)
	var settled:=b.path.is_empty() and pace<12
	# Olhar: para onde anda; parado, para quem ou o que a ação envolve.
	if absf(b.vel.x)>10:b.side=signf(b.vel.x)
	elif settled and absf(toward)>3:b.side=signf(toward)
	elif settled and b.kind in [HIT,CUT,CARE,SEW]:b.side=1.0
	b.face=move_toward(b.face,b.side,h/(0.001 if calm else 0.075))
	var push:=b.vel.x*(0.0030 if fleeing else 0.0017+0.0009*b.load)
	springs(b,h,push+(moved.x/h-b.vel.x)*0.0022)
	# Transições de pose: nada troca de um quadro para o outro.
	var busy:=settled and b.kind>=HIT
	b.work=move_toward(b.work,1.0 if busy else 0.0,h/0.24)
	var laid:=settled and b.kind==SLEEP
	b.rest=move_toward(b.rest,1.0 if laid else 0.0,h/(1.5 if laid else 0.55))
	b.sit=move_toward(b.sit,1.0 if busy and b.kind==SEW else 0.0,h/0.35)
	b.talk=move_toward(b.talk,1.0 if settled and b.kind==TALK else 0.0,h/0.3)
	if busy and b.kind==HIT:
		var u:=FX.cycle(swing_time(b,i))
		if b.beat<0.56 and u>=0.56:
			b.squash_v-=1.5
			b.hair_v-=2.4
		b.beat=u
	gesture(b,i,h,settled)
	routine(b,i,h,settled)
	arms(b,i,h)
	# Quem trabalha ou conversa segue ativo; os demais descansam quando a pose termina.
	b.still=b.kind in [REST,SLEEP] and b.work==0 and b.sit==0 and b.talk==0 and b.feel==0 and b.play==0 and b.pull==Vector2.ZERO and b.rest==(1.0 if laid else 0.0) and quiet(b)

# Para onde cada mão vai; a mola dá o peso: atrasa, passa um pouco do ponto e assenta.
func arms(b:Body,i:int,h:float):
	var alive:=0.0 if calm else 1.0
	var speaking:=speech(b)
	for k in 2:
		var s:=1.0-2.0*k
		var to:Vector2=Arms.HANG[k]
		var w:=15.0
		var z:=0.55
		if b.go>0:
			# Oposto às pernas; na fuga, dobrados e altos; com peso, mais juntos do corpo.
			var wave:=-sin((b.phase+k+0.5)*PI)*b.go
			var along:=clampf(b.vel.x/40.0,-1,1)
			to+=Vector2(wave*(2.6*absf(along)+0.3*s),-absf(wave)*0.7-(1-absf(along))*wave*1.5)
			if b.kind==FLEE or b.run>0.5:to+=Vector2(2.2+wave*1.2,-3.6+wave)*b.go
			elif b.load>0.35:to=to.lerp(Vector2(s*0.3,4),0.6)
		var lively:=speaking if k==0 else speaking*clampf(sin(clock*1.3+i)*3,0,1)
		if lively>0:
			var gesture:=Vector2(4.6+sin(clock*5.1)*1.4*alive,-1+cos(clock*3.7)*2.2*alive) if k==0 else Vector2(-3.5+sin(clock*4.3)*alive,0.5+cos(clock*3.3)*alive)
			to=to.lerp(gesture,lively)
		elif b.talk>0:to+=Vector2(s*0.4,-0.3)*b.talk
		if b.kind==CARRY and b.rest<=0:
			# Tábuas e toras no colo, pelas duas pontas; o saco de sementes na mão da frente.
			if b.act.contains("sementes"):
				if k==0:to=Vector2(3.5,1)
			else:to=Vector2(s*3.6,2.4)
			w=28.0
		var mine:=b.feel>0.05 and b.work<=0.12 and b.kind!=CARRY and b.rest<=0.3
		if mine:
			to=to.lerp(pose(b,i,k,to),b.feel)
			w=30.0 if b.shown=="fight" else 20.0
			z=0.6
		if b.rest>0.3:to=Arms.HANG[k]
		elif b.work>0.12 and b.kind!=OTHER:
			to=Arms.HANG[k].lerp(b.want[k],b.work) if b.want[k]!=Vector2.ZERO else to
			w=34.0
			z=0.8
		if b.play>0.02:
			to=to.lerp(Scenes.hand(b.scene,k,clock+i*1.9,Arms.HANG[k]),b.play)
			w=24.0
			z=0.7
		Arms.drive(b.hands,b.hand_v,k,to,0.0 if calm else w,z,h)

# O que a pessoa está fazendo da própria vida neste instante.
func routine(b:Body,i:int,h:float,settled:bool):
	var want:=""
	if not calm and settled and b.social=="" and b.rest<=0 and not b.water:
		want=b.forced
		if want=="":want=Scenes.of_action(b.act)
		if want=="" and b.kind==REST and b.talk==0 and not (b.act in ["Preso","Morte violenta","No colo da mãe"]):
			want=Scenes.idle(i,clock,b.child,wet)
	if want!="" and b.play<0.05:b.scene=want
	b.play=move_toward(b.play,1.0 if want!="" and want==b.scene else 0.0,h/0.3)
	if b.play<=0:return
	b.pose_of=Scenes.body(b.scene,clock+i*1.9)
	b.lean_v+=b.pose_of.lean*b.side*b.play*280*h

# Quanto de espaço cada gesto deixa entre os dois, em pixels.
const GAPS={"fight":16.0,"hug":9.0,"hands":14.0,"angry":19.0,"afraid":34.0,"gossip":13.0,"secret":12.0}

func companion(b:Body)->Body:
	if b.mate<0 or b.mate>=people.size():return null
	var other:=people[b.mate]
	if not other.ready or other.pos.distance_squared_to(b.pos)>CELL*CELL*9:return null
	return other

# O corpo inteiro reage: aproxima ou recua do outro, inclina, treme, avança no soco e sofre o impacto.
func gesture(b:Body,i:int,h:float,settled:bool):
	if b.social!="" and b.social!=b.shown and b.feel<0.05:b.shown=b.social
	var on:=b.social!="" and b.social==b.shown and b.rest<=0 and b.water==false
	b.feel=move_toward(b.feel,1.0 if on else 0.0,h/0.25)
	var other:=companion(b)
	var dir:=b.side
	var to:=Vector2.ZERO
	if other!=null and b.feel>0:
		var gap:=other.pos-b.pos
		dir=signf(gap.x) if absf(gap.x)>1 else (1.0 if i<b.mate else -1.0)
		if settled:b.side=dir
		var together:=other.mate==i or b.shown=="afraid"
		if together:
			var spot:Vector2=(b.pos+other.pos)*0.5-Vector2(dir*GAPS.get(b.shown,16.0)*0.5,0)
			to=(spot-b.pos).limit_length(14)*b.feel
	var alive:=0.0 if calm else 1.0
	var lean:=0.0
	match b.shown:
		"fight":
			var before:=b.hit
			b.hit=fposmod(clock*1.3+(0.5 if i>b.mate else 0.0),1.0)
			var punch:=sin(clampf((b.hit-0.35)/0.3,0,1)*PI)
			to.x+=dir*punch*4*b.feel*alive
			lean=dir*(0.06+0.2*punch)
			if before<0.5 and b.hit>=0.5 and other!=null and other.mate==i and b.feel>0.9:
				other.lean_v+=dir*3.2*alive
				other.squash_v-=1.6*alive
				other.hair_v+=dir*3*alive
				if not b.water:footfall(b,int(clock)&1,STEP)
		"hug":lean=dir*0.13
		"gossip":lean=dir*0.15
		"secret":lean=dir*0.2
		"angry":
			lean=dir*0.1
			if fposmod(clock+i*0.37,0.7)<h:
				b.squash_v-=1.3*alive
		"afraid":
			lean=-dir*0.16
			to.x+=sin(clock*41+i)*0.7*alive*b.feel
	if calm:
		b.pull=to
		b.pull_v=Vector2.ZERO
		return
	b.lean_v+=lean*b.feel*260*h
	b.pull_v+=((to-b.pull)*140-b.pull_v*19)*h
	b.pull+=b.pull_v*h
	if to==Vector2.ZERO and b.pull.length_squared()<0.02 and b.pull_v.length_squared()<0.05:
		b.pull=Vector2.ZERO
		b.pull_v=Vector2.ZERO

# Onde cada mão quer estar em cada gesto (+x é a frente do corpo).
func pose(b:Body,i:int,k:int,rest:Vector2)->Vector2:
	var alive:=0.0 if calm else 1.0
	var talking:=(int(clock/2.6)&1)==(0 if i<b.mate else 1)
	match b.shown:
		"fight":
			if k==1:return Vector2(4,-3)   # guarda
			if b.hit<0.35:return Vector2(-3,-2)
			return Vector2(8,-3) if b.hit<0.62 else Vector2(2,-1)
		"hug":return Vector2(6,0.5) if k==0 else Vector2(7,-1.5)
		"hands":
			var other:=companion(b)
			if other==null:return rest
			# A mão do lado do outro vai até o meio do caminho; a outra balança solta.
			var toward:=signf(other.pos.x-b.pos.x)*(1.0 if b.face>=0 else -1.0)
			if (k==0)!=(toward>=0):return rest
			return Vector2(toward*4.2,3.4+sin(clock*3)*0.3*alive)
		"angry":
			if k==0 and fposmod(clock+i,2.4)<0.9:return Vector2(3,-4+sin(clock*22)*1.3*alive)
			return Vector2(2.0 if k==0 else -2.0,3.6)
		"afraid":return Vector2(3.0,-4.0+sin(clock*31+k)*0.5*alive) if k==0 else Vector2(5.5,-2.5)
		"gossip":
			if talking:return Vector2(2.2,-4.6) if k==0 else rest
			return Vector2(1.5,-3.5) if k==0 and fposmod(clock,2.6)>1.8 else rest
		"secret":
			if k==0 and (talking or fposmod(clock+i,3.0)<0.8):return Vector2(0.8,-4.4)
			return Vector2(-1,3) if k==1 else rest
	return rest

# Vara, peixe, gotas, migalhas: o que a cena põe em volta do corpo, saindo das mãos de verdade.
func scenery(b:Body,i:int):
	if b.play<0.5:return
	var out:=1.0 if b.face>=0 else -1.0
	var drop:float=b.pose_of.drop*b.play
	var held:=[]
	for k in 2:
		var p:Vector2=Arms.JOINTS[k]+b.hands[k]
		held.append(Vector2(p.x-b.lean*out*p.y,p.y+drop-b.pose_of.lift*b.play))
	pen.draw_set_transform_matrix(view*Transform2D(Vector2(out,0),Vector2(0,1),snap(b.pos+b.pull)))
	Scenes.props(pen,b.scene,clock+i*1.9,held[0],held[1])

# Balãozinho em pixels acima da cabeça.
const ICONS={
	"hug":["01010","11111","11111","01110","00100"],"hands":["01010","11111","11111","01110","00100"],
	"fight":["10001","01010","00000","01010","10001"],"angry":["01010","11011","00000","11011","01010"],
	"afraid":["00100","00100","01110","11111","01110"],"gossip":["00000","00000","10101","00000","00000"],
	"secret":["01110","01010","11111","11011","11111"]}
const TINTS={"hug":Color("e8557a"),"hands":Color("e8557a"),"fight":Color("e2532f"),"angry":Color("d83b2b"),"afraid":Color("4f9fe0"),"gossip":Color("6b5a86"),"secret":Color("b58a1e")}

func bubble(b:Body):
	if b.feel<0.6 or not ICONS.has(b.shown):return
	var at:=snap(b.pos+b.pull)+Vector2(0,-37+(0.0 if calm else sin(clock*3)*0.8))
	pen.draw_set_transform_matrix(view*Transform2D(0,at))
	pen.draw_rect(Rect2(-5,-5,11,11),Color("2a1b24"))
	pen.draw_rect(Rect2(-4,-4,9,9),Color("fff6e4"))
	pen.draw_rect(Rect2(-1,6,3,2),Color("fff6e4"))
	var rows=ICONS[b.shown]
	for y in 5:
		for x in 5:
			if rows[y][x]=="1":pen.draw_rect(Rect2(-2+x,-2+y,1,1),TINTS[b.shown])

# Quanto a pessoa está com a palavra neste instante.
func speech(b:Body)->float:
	if b.talk<=0:return 0.0
	var mine=(int(clock/2.6)+b.turn)&1==0
	var u:=fposmod(clock,2.6)
	return b.talk*(1.0 if mine else 0.0)*smoothstep(0,0.3,u)*(1-smoothstep(2.2,2.6,u))

# A árvore treme no ritmo de FX.cycle(elapsed); por isso só o martelo e os vizinhos têm fase própria.
func swing_time(b:Body,i:int)->float:
	var mine=last.get("id")!=null and int(last.id)==i
	var t:=clock*(1.3 if b.tool=="hammer" else 1.0)
	return t if mine else t+i*0.237

const HOPS={1:[12.0,5.0,0.25,0.07],2:[24.0,8.0,0.46,0.10],4:[24.0,12.0,0.62,0.05]} # distância, altura, tempo no ar, pausa
const TROT={0:[46.0,11.0],3:[52.0,9.0],5:[40.0,8.0]} # velocidade, passada

func beast(b:Body,i:int,h:float):
	var moved:Vector2
	if HOPS.has(b.species):moved=leap(b,h)
	else:
		b.prowl=move_toward(b.prowl,1.0 if b.stalking else 0.0,h/0.5)
		var gait=TROT[clampi(b.species,0,5)] if TROT.has(b.species) else TROT[3]
		moved=chase(b,h,gait[0]*(1-0.42*b.prowl),190.0,170.0)
		var before:=floorf(b.phase)
		b.phase+=moved.length()/gait[1]
		if floorf(b.phase)!=before and moved.length()/h>9:
			b.squash_v-=0.5
			if b.prowl<0.5:footfall(b,int(b.phase)&1,gait[1])
	var pace:=moved.length()/h
	b.vel=b.vel.lerp(moved/h,blend_vel)
	b.go=move_toward(b.go,1.0 if pace>6 else 0.0,h/0.14)
	if absf(b.vel.x)>7:b.side=signf(b.vel.x)
	b.face=move_toward(b.face,b.side,h/(0.001 if calm else 0.09))
	springs(b,h,b.vel.x*0.0008)
	b.still=b.air<0 and b.prowl==(1.0 if b.stalking else 0.0) and quiet(b)

# Coelho, cervo e pássaro: agacha, impulsiona, voa em arco e amortece. No chão não anda.
func leap(b:Body,h:float)->Vector2:
	b.since+=h
	var before:=b.pos
	if b.air<0:
		b.height=0.0
		if b.pause>0:b.pause-=h
		if b.path.is_empty():
			b.pos=b.lead
			return b.pos-before
		if b.hold>0:
			if b.hold==0.07:b.squash_v-=2.4
			b.hold-=h
			return Vector2.ZERO
		if b.pause>0:return Vector2.ZERO
		var spec=HOPS[b.species]
		var left:=remaining(b)
		b.hop=left/maxf(1.0,ceilf(left/spec[0]-0.05))
		b.hop_time=spec[2]*(1.0 if left<30 else 0.7)
		b.air=0.0
		b.squash_v+=2.6
	var was=b.air
	b.air=minf(1.0,b.air+h/b.hop_time)
	travel(b,(b.air-was)*b.hop)
	b.pos=b.lead
	b.height=4*b.air*(1-b.air)*HOPS[b.species][1]*(0.4 if calm else 1.0)
	b.phase+=(b.air-was)
	if b.air>=1:
		if remaining(b)<0.1:travel(b,1.0) # sobra de arredondamento: pousa exatamente na célula
		b.pos=b.lead
		b.air=-1.0
		b.height=0.0
		b.pause=HOPS[b.species][3]
		b.squash_v-=2.8
		b.hair_v-=2.2*b.side
		if b.species!=4:
			footfall(b,0,4)
			footfall(b,1,4)
	return b.pos-before

# ---------------------------------------------------------------- poeira e respingos

# Cada pisada solta grãos presos ao chão: ficam para trás enquanto a criatura segue.
func footfall(b:Body,foot:int,stride:float):
	if calm or dust.size()>=DUST_MAX:return
	var dir=b.vel.normalized()
	var at=b.pos+Vector2(dir.x*stride*0.4+SIDE[foot]*(1-absf(dir.x))*3.5,-1+SIDE[foot]*absf(dir.x))
	var count=1+roundi((2.0+1.6*b.load+(1.5 if b.kind==FLEE else 0.0))*Prefs.density())
	var color=Color("9ce7f5") if wet else Color("edcc89")
	for j in count:
		var spread=randf()
		dust.append([at,Vector2(-dir.x*(6+16*spread)+randf_range(-9,9),-dir.y*8-randf_range(8,20)*(1.4 if wet else 1.0)),0.0,0.26+0.24*spread,color,1.0+float(j%2)])

func drift(dt:float):
	var k=0
	for g in dust:
		g[2]+=dt
		if g[2]>=g[3]:continue
		g[1].y+=62*dt
		g[1].x*=exp(-dt*3)
		g[0]+=g[1]*dt
		dust[k]=g
		k+=1
	dust.resize(k)

# ---------------------------------------------------------------- desenho

# Chamado uma vez por quadro, com a câmera já posta e antes dos objetos: sombras e poeira no chão.
func ground(c,inside:bool):
	var t0=Time.get_ticks_usec()
	pen=c
	zoom=c.zoom
	view=Transform2D(Vector2(zoom,0),Vector2(0,zoom),(c.get_viewport_rect().size/2-c.cam*zoom).round())
	var strength=Prefs.shadow_alpha()
	if strength>0:
		var tint=Color(0.035,0.157,0.129,0.396*strength)
		for i in people.size():
			var b:=people[i]
			if not b.on or b.water or c.underground(int(last.people[i][0]))!=inside:continue
			var laid:=smoothstep(0.45,1,b.rest)
			var up:=absf(sin(b.phase*PI))*b.go
			var w=(15.0-1.6*up)*(1-0.3*b.squash)+13*laid
			c.draw_texture_rect(shade,Rect2(snap(b.pos)+Vector2(-w/2+b.lean*7,-2.6),Vector2(w,5.2)),false,tint)
		if not inside:
			for i in fauna.size():
				var b:=fauna[i]
				if not b.on:continue
				var rig=Rig.beast(b.species)
				var w=rig.width*(1-0.022*b.height)
				c.draw_texture_rect(shade,Rect2(snap(b.pos)+Vector2(-w/2,-w*0.15),Vector2(w,w*0.3)),false,Color(tint,tint.a*(1-0.03*b.height)))
	for g in dust:
		var u:float=g[2]/g[3]
		c.draw_rect(Rect2(g[0],Vector2(g[5]*(1+u*0.6),1)),Color(g[4],0.78*(1-u)))
	cost_draw=(Time.get_ticks_usec()-t0)/1000.0

# Encaixa no pixel da tela (não no do mundo): nítido e sem trepidar ao andar.
func snap(p:Vector2)->Vector2:
	return (p*zoom).round()/zoom

func person(c,i:int):
	if i>=people.size():return
	var b:=people[i]
	if not b.on:return
	var t0=Time.get_ticks_usec()
	draw_person(c,b,i)
	if zoom>=0.7:
		bubble(b)
		scenery(b,i)
	pen.draw_set_transform_matrix(view)
	cost_draw+=(Time.get_ticks_usec()-t0)/1000.0

# A folha só é refeita quando a linha da pessoa muda ou enquanto o desenho próprio não chegou.
func dress(c,b:Body,row:Array):
	var looks=[row[1],row[4]]
	var rev:int=c.Custom.revision(row[4])
	var waiting=rev!=0 and c.drawings.get(rev)==null
	if not b.fixed or b.worn_looks!=looks:
		var tex=c.Custom.avatar(c,row[1],row[4],int(row[5]) if row.size()>5 else 0)
		b.skin=Rig.person(c,tex,rev)
		b.fixed=b.skin.ready and not waiting
		b.worn_looks=looks
	b.worn=row

func draw_person(c,b:Body,i:int):
	var row:Array=last.people[i]
	if not b.fixed or not is_same(b.worn,row):dress(c,b,row)
	var rig:Rig.Person=b.skin
	var base:=snap(b.pos+b.pull)
	if zoom<0.7 and b.rest<=0 and b.kind!=CARRY and not b.water:
		# Mapa afastado: poucos pixels por pessoa, uma chamada.
		var flip:=20.0 if b.face>=0 else -20.0
		pen.draw_texture_rect(rig.whole,Rect2(base-Vector2(10,29+absf(sin(b.phase*PI))*b.go*1.5),Vector2(flip,29)),false)
		return
	if zoom<1.15 and b.rest<=0 and b.work<=0 and not b.water:
		small(b,rig,base)
		return
	var still:=1.0-b.go
	var alive:=0.0 if calm else 1.0
	var t:=clock+i*1.71
	if b.still and b.rest==0 and b.tired==0 and not b.water and b.kind!=CARRY:
		# Parado: só respira e pisca; pernas numa peça e tronco com cabeça em outra.
		pen.draw_texture_rect_region(rig.whole,Rect2(base.x-10*b.face,base.y-7,20*b.face,7),Rect2(0,22,20,7))
		pen.draw_set_transform_matrix(view*Transform2D(Vector2(b.face,0),Vector2(0,1+sin(t*(2.1+3.6*b.fear))*0.018*alive),base-Vector2(0,6.5)))
		if not calm and blink(i):pen.draw_texture_rect_region(rig.tex,Rect2(-10,-22.5,20,23),Rect2(40,0,20,23))
		else:pen.draw_texture_rect_region(rig.whole,Rect2(-10,-22.5,20,23),Rect2(0,0,20,23))
		return
	# Largura do giro: o corpo afina ao virar em vez de trocar de lado num quadro.
	var sx:=(1.0 if b.face>=0 else -1.0)*maxf(absf(b.face),0.55)
	var laid:=smoothstep(0.42,1.0,b.rest)
	var seat:=maxf(smoothstep(0,0.42,b.rest),b.sit)
	var breath:=sin(t*(1.5 if b.rest>0.5 else 2.1-0.6*b.tired+3.6*b.fear))
	var sy:=1.0+b.squash+breath*(0.016+0.012*b.tired)*still*alive-0.035*b.tired-0.03*b.load
	var lean:=b.lean
	var bob:=absf(sin(b.phase*PI))*b.go*alive*(1.7-0.8*b.load-0.6*b.tired)
	var nod:float=0.7*b.tired+0.6*b.go*alive*(1-absf(sin(b.phase*PI-0.5)))+b.pose_of.nod*b.play
	bob=bob*(1.0+0.8*b.run)+b.pose_of.lift*b.play
	var tilt:=0.0
	var lift:=0.28
	var swing_at:=swing_time(b,i)
	var bend:=0.0
	if b.work>0:
		var u:=FX.cycle(swing_at)
		if b.kind==HIT or b.tool!="":lift=lerpf(0.28,FX.swing(u,b.tool),b.work)
		else:lift=lerpf(0.28,0.5-0.5*cos(TAU*u),b.work)
		var power:=1.0 if b.tool!="" else 0.45
		if b.kind in [HUNT,FISH,SEW]:power=0.2
		bend=maxf(0,lift)*3*b.work*power
		# No alto o tronco recua; no golpe ele acompanha a ferramenta.
		lean+=(lift*0.17-0.05)*b.work*power
		nod+=maxf(0,lift)*0.8*power
	var speaking:=speech(b)
	if b.talk>0:
		nod+=alive*b.talk*(maxf(0,sin(clock*6.5))*0.7*speaking+maxf(0,sin(clock*3.1+i))**6*1.1*(1-speaking))
		tilt=0.05*sin(clock*2.4+i)*b.talk*alive
	tilt+=b.hair*0.22
	var root:=view
	if b.water:
		# Jangada: balança com a água e leva a pessoa junto, em pé e firme.
		var rock=sin(clock*1.9+i)*0.035*alive+b.lean*0.35
		root=view*Transform2D(rock,base+Vector2(0,sin(clock*2.3+i)*0.8*alive))
		pen.draw_set_transform_matrix(root)
		FX.raft(c,Vector2.ZERO,b.go>0.3)
		upper(b,rig,root,sx,sy,lean,Vector2(0,-2),nod,tilt,i,false,22)
		limbs(b,rig,root,sx,sy,lean,Vector2(0,-2))
		return
	if laid>0:
		root=view*Transform2D(-PI/2*0.94*laid*signf(sx),base+Vector2(12.5*signf(sx),-3.5)*laid)
	else:root=view*Transform2D(0,base)
	# Pernas: presas ao quadril; o pé apoiado fica no mesmo ponto do chão durante o passo.
	var hip:=29.0-rig.hip
	var drop:float=4.0*seat*(1-laid)+bend+b.pose_of.drop*b.play
	var pelvis:=Vector2(lean*hip,-hip*lerpf(sy,1.0,0.6)-bob+drop)
	var fleeing:=b.kind==FLEE or b.run>0.5
	var stride:=STEP*(0.84 if fleeing else 1.0-0.18*b.load-0.12*b.tired)*0.5
	var speed:=maxf(b.vel.length(),1.0)
	var along:=b.vel/speed
	var length:=float(29-rig.legs)
	for leg in 2:
		var u:=fposmod((b.phase+leg)*0.5,1)
		var reach:=1-4*u if u<0.5 else smoothstep(0.5,1,u)*2-1
		var up:=0.0 if u<0.5 else sin((u-0.5)*TAU)*(3.4 if fleeing else 2.4-0.9*b.tired-0.6*b.load)
		var foot:=Vector2(along.x*reach*stride,along.y*reach*1.6-up)*b.go
		# Base mais aberta no golpe, para sustentar o peso.
		foot.x+=(leg*2-1)*1.2*b.work*(1.0 if b.tool!="" else 0.0)+seat*(1-laid)*(leg*2-1)*1.5
		var top:=pelvis+Vector2(0,float(rig.legs-rig.hip)*sy)
		if rig.skirt:top.x+=foot.x*0.45
		var column:=3 if (leg==0)==(sx>0) else 10
		var limb:=(foot-top)/length
		limb.y=maxf(limb.y,0.3)
		pen.draw_set_transform_matrix(root*Transform2D(Vector2(sx,0),limb,top))
		pen.draw_texture_rect_region(rig.tex,Rect2(column-10,0,7,length),Rect2(column,rig.legs,7,length))
	var off:=Vector2(0,drop-bob-(b.squash*14 if b.kind==CARRY else 0.0))
	upper(b,rig,root,sx,sy,lean,Vector2(0,drop-bob),nod,tilt,i,b.rest>0.6,rig.hip)
	FX.flesh=rig.skin
	var out:=signf(sx)
	if b.kind==CARRY and b.rest<=0:bundle(b,root,lean,bob,out)
	if b.rest>0.9:
		pen.draw_set_transform_matrix(view)
		FX.perform(c,b.info,base+Vector2(-4*out,8),"Descansando",0.28,clock)
	elif b.work>0.12 and b.kind!=OTHER and b.play<0.05:
		var at=Vector2.ZERO
		# Caça mira no mundo; o resto trabalha virado para o lado do corpo.
		var mirror:=out
		var rise:=drop-bend
		if b.kind==HUNT:
			pen.draw_set_transform_matrix(view)
			at=base
			mirror=1.0
			rise=0.0
		else:pen.draw_set_transform_matrix(view*Transform2D(Vector2(out,0),Vector2(0,1),base+Vector2(0,rise)))
		# As ferramentas saem das mãos de verdade, e o trabalho diz onde elas precisam estar.
		var trunk:=Transform2D(Vector2(sx*(1-0.6*b.squash),0),Vector2(-lean,sy),off)
		var held:=[]
		for k in 2:
			var p:Vector2=trunk*(Arms.JOINTS[k]+b.hands[k])
			held.append(Vector2(p.x*mirror,p.y-rise))
		var want:=[]
		FX.perform(c,b.info,at,b.act,lift,swing_at,held,want)
		var back:=trunk.affine_inverse()
		for k in 2:
			b.want[k]=back*Vector2(want[k].x*mirror,want[k].y+rise)-Arms.JOINTS[k] if k<want.size() else Vector2.ZERO
		var item=FX.hand_item(b.info,c.data.tiles)
		if item in ["Fruta","Fibra","Tora","Pedra","Tábua","Metal","Minério","Agulha de osso","Peixe","Carne"]:
			pen.draw_texture_rect(c.art[c.ICONS[item]],Rect2(at+held[0]+Vector2(-2,-8),Vector2(10,10)),false)
	limbs(b,rig,root,sx,sy,lean,off)

# Os braços por cima do que seguram: o punho fecha sobre o cabo.
func limbs(b:Body,rig:Rig.Person,root:Transform2D,sx:float,sy:float,lean:float,off:Vector2):
	if not rig.arms or b.rest>0.6:return
	pen.draw_set_transform_matrix(root*Transform2D(Vector2(sx*(1-0.6*b.squash),0),Vector2(-lean,sy),off))
	for k in [1,0]:
		if rig.cloak and b.hands[k].distance_squared_to(Arms.HANG[k])<0.4:continue
		Arms.paint(pen,rig,k,Arms.JOINTS[k],b.hands[k])

# De longe a pessoa tem poucos pixels: corpo inteiro com passo e balanço, em três chamadas.
func small(b:Body,rig:Rig.Person,base:Vector2):
	var sx:=(1.0 if b.face>=0 else -1.0)*maxf(absf(b.face),0.55)
	var bob:=absf(sin(b.phase*PI))*b.go*(0.0 if calm else 1.5)
	var swing:=sin(b.phase*PI)*b.go*3.0
	for leg in 2:
		var side:=float(leg*2-1)
		pen.draw_set_transform_matrix(view*Transform2D(Vector2(sx,0),Vector2(side*swing/7.0,1),base+Vector2(0,-7)))
		pen.draw_texture_rect_region(rig.tex,Rect2(-7+7*leg,0,7,7),Rect2(3+7*leg,22,7,7))
	pen.draw_set_transform_matrix(view*Transform2D(Vector2(sx,0),Vector2(-b.lean,1+b.squash),base-Vector2(0,bob)))
	pen.draw_texture_rect_region(rig.whole,Rect2(-10,-29,20,23),Rect2(0,0,20,23))
	if b.kind==CARRY:
		pen.draw_set_transform_matrix(view*Transform2D(Vector2(1,0),Vector2(-b.lean,1),base-Vector2(0,bob)))
		FX.flesh=rig.skin
		bundle(b,view*Transform2D(0,base),b.lean,bob,signf(sx))
	if rig.arms:
		pen.draw_set_transform_matrix(view*Transform2D(Vector2(sx,0),Vector2(-b.lean,1+b.squash),base-Vector2(0,bob)))
		for k in [1,0]:
			if not rig.cloak:Arms.paint(pen,rig,k,Arms.JOINTS[k],b.hands[k])

# Tronco, barra da roupa, cabeça e cabelo. Cada parte gira na junta, então nada se solta.
func upper(b:Body,rig:Rig.Person,root:Transform2D,sx:float,sy:float,lean:float,off:Vector2,nod:float,tilt:float,i:int,asleep:bool,hip:int):
	var out:=1.0 if sx>0 else -1.0
	var trunk:=Transform2D(Vector2(sx*(1-0.6*b.squash),0),Vector2(-lean,sy),off)
	if b.water:
		pen.draw_set_transform_matrix(root*trunk)
		pen.draw_texture_rect_region(rig.tex,Rect2(-10,-8,20,8),Rect2(0,21,20,8))
	elif rig.skirt:
		# A saia ou veste balança a partir da cintura, atrasada como o cabelo.
		var rows=float(rig.legs-hip+1)
		var sway=b.hair*0.55+sin(b.phase*PI)*0.10*b.go
		pen.draw_set_transform_matrix(root*trunk*Transform2D(Vector2(1,0),Vector2(sway*out,1),Vector2(0,hip-29)))
		pen.draw_texture_rect_region(rig.tex,Rect2(-10,0,20,rows),Rect2(0,hip,20,rows))
	pen.draw_set_transform_matrix(root*trunk)
	pen.draw_texture_rect_region(rig.tex,Rect2(-10,-15,20,hip-13),Rect2(0,14,20,hip-13))
	var neck:=root*trunk*Transform2D(Vector2(1,0),Vector2(-tilt*out,1),Vector2(0,-14+nod))
	pen.draw_set_transform_matrix(neck)
	var closed=asleep or (not calm and blink(i))
	pen.draw_texture_rect_region(rig.tex,Rect2(-10,-15,20,15),Rect2(40 if closed else 0,0,20,15))
	if rig.strands>0:
		var hang:=Transform2D(Vector2(1,0),Vector2((-b.hair*1.5+tilt)*-out,1),Vector2(0,-2))
		pen.draw_set_transform_matrix(neck*hang)
		pen.draw_texture_rect_region(rig.tex,Rect2(-10,0,20,rig.strands),Rect2(20,13,20,rig.strands))

func blink(i:int)->bool:
	var tired=people[i].tired
	var span=3.1+(i*7%5)*0.45-1.2*tired
	return fposmod(clock+i*1.37,span)<0.12+0.2*tired

# "Levando ...": o volume pesa a cada passo.
func bundle(b:Body,root:Transform2D,lean:float,bob:float,out:float):
	var bounce=b.squash*14
	pen.draw_set_transform_matrix(root*Transform2D(Vector2(out,0),Vector2(-lean*out,1),Vector2(0,-bob-bounce)))
	if b.act.contains("sementes"):
		FX.dot(pen,Vector2(7,-9),3.4,Color("6a4a2a"))
		FX.dot(pen,Vector2(7,-9),2.5,Color("b98a52"))
		pen.draw_line(Vector2(5.5,-12),Vector2(8.5,-12),Color("ffce76"),1.4)
		return
	# Tábuas e toras no colo: os braços passam por cima e seguram pelas pontas.
	if planks==null:
		var layers=[]
		for j in 3:
			layers.append([box(-10,-9.6-j*2.3,20,3.2),Color("462919")])
			layers.append([box(-10,-8.9-j*2.3,20,1.8),Color("d0924a") if j%2==0 else Color("aa6033")])
		for x in [-5.0,4.0]:layers.append([box(x,-14.2,1.2,7.6),Color("edcf85")])
		planks=FX.mesh_of(layers)
	pen.draw_mesh(planks,null)

static func box(x:float,y:float,w:float,h:float)->PackedVector2Array:
	return PackedVector2Array([Vector2(x,y),Vector2(x+w,y),Vector2(x+w,y+h),Vector2(x,y+h)])

# ---------------------------------------------------------------- animais

func animal(c,i:int):
	if i>=fauna.size() or not fauna[i].on:return
	var t0=Time.get_ticks_usec()
	draw_beast(c,fauna[i],i)
	pen.draw_set_transform_matrix(view)
	cost_draw+=(Time.get_ticks_usec()-t0)/1000.0

func draw_beast(c,b:Body,i:int):
	var rig:Dictionary=Rig.beast(b.species)
	var tex:Texture2D=c.art[rig.art]
	var s:=float(rig.scale)
	var size:=tex.get_size()
	if rig.has("whole"):
		# Balança no passo e respira parado; o pinguim gingando.
		var pace:=0.0 if calm else 1.0
		var step:=absf(sin(b.phase*PI))*b.go*pace
		var roll:=sin(b.phase*PI)*(0.16 if b.species==9 else 0.04)*b.go*pace
		var grow:=1.0+sin((clock+i*2.3)*2.2)*0.02*(1-b.go)*pace
		pen.draw_set_transform_matrix(view*Transform2D(roll,snap(b.pos)-Vector2(0,step*1.6))*Transform2D(Vector2(s if b.face>=0 else -s,0),Vector2(0,s*grow),Vector2.ZERO))
		pen.draw_texture(tex,Vector2(-size.x/2,-size.y))
		return
	if zoom<0.7:
		var area:=size*s
		pen.draw_texture_rect(tex,Rect2(snap(b.pos)-Vector2(area.x/2,area.y+b.height),Vector2(area.x if b.face>=0 else -area.x,area.y)),false)
		return
	var alive:=0.0 if calm else 1.0
	var t:=clock+i*2.3
	var still:=1-b.go
	var hopper:=HOPS.has(b.species)
	var flying:=b.air>=0
	var sx:=(1.0 if b.face>=0 else -1.0)*maxf(absf(b.face),0.55)*s
	var sy:=s*(1+b.squash+sin(t*2.4)*0.014*still*alive)
	# No salto o corpo empina na subida e aponta para baixo na descida.
	var pitch:=0.0
	if flying and not calm:pitch=-0.24*cos(b.air*PI)*absf(clampf(b.vel.x/25.0,-1,1))
	var bob:=absf(sin(b.phase*PI))*b.go*alive*(0.0 if hopper else 1.1)*(1-0.7*b.prowl)
	var crouch:=2.6*b.prowl
	var origin:=view*Transform2D(0,snap(b.pos)-Vector2(0,b.height+bob))
	var body:=origin*Transform2D(Vector2(sx,0),Vector2(0,sy),Vector2(0,crouch))
	if pitch!=0:body=body*Transform2D(0,Vector2(0,-9))*Transform2D(pitch,Vector2(0,9))
	var half:=size.x/2
	# Pernas em diagonal no trote; no salto, dianteiras à frente e traseiras empurrando.
	var stride:float=TROT[b.species][1]*0.5/s if TROT.has(b.species) else 0.0
	var along:=clampf(b.vel.x/maxf(b.vel.length(),1),-1,1)*signf(sx)
	for leg in rig.legs.size():
		var spec:Array=rig.legs[leg]
		var length:float=size.y-1-spec[2]
		var foot:=Vector2(0,length)
		if hopper:
			if flying:
				var tuck=sin(b.air*PI)
				var front=leg>=rig.legs.size()/2
				foot.x+=(1.0 if front else -1.0)*cos(b.air*PI*0.8)*rig.reach*absf(clampf(b.vel.x/20.0,-1,1))
				foot.y-=length*(0.42 if b.species!=4 else 0.7)*tuck
		else:
			var u:=fposmod((b.phase+[0,1,1,0][leg%4])*0.5,1)
			var reach:=1-4*u if u<0.5 else smoothstep(0.5,1,u)*2-1
			foot.x+=reach*stride*along*b.go
			foot.y+=(bob-crouch)/s-(0.0 if u<0.5 else sin((u-0.5)*TAU)*2.0*b.go)
		pen.draw_set_transform_matrix(body*Transform2D(Vector2(1,0),foot/length,Vector2(spec[0]-half,spec[2]-size.y)))
		pen.draw_texture_rect_region(tex,Rect2(0,0,spec[1],length),Rect2(spec[0],spec[2],spec[1],length))
	if rig.has("tail"):
		var wag:=b.hair*0.9+sin(t*(7.0 if b.go>0.3 else 2.6))*(0.10+0.08*b.go)*alive*(1-0.8*b.prowl)-0.12*b.prowl
		part(tex,body,rig.tail,rig.tail_at,wag,size)
	pen.draw_set_transform_matrix(body)
	for r in rig.body:pen.draw_texture_rect_region(tex,Rect2(r.position-Vector2(half,size.y),r.size),r)
	if rig.has("wing"):wing(size,t,flying)
	if rig.has("ears"):
		var twitch:=maxf(0,sin(t*1.7))**24*sin(clock*34)*0.16*alive*still
		part(tex,body,rig.ears,rig.ears_at,clampf(b.hair*1.1*signf(sx)-absf(b.vel.x)*0.004+twitch,-0.5,0.4),size)
	if rig.has("head"):
		# Parado: fareja ou pasta de tempos em tempos. Espreitando: cabeça baixa e firme.
		var low:=smoothstep(0.35,0.75,sin(t*0.62))*still*alive
		var angle:float=rig.graze*low*(1+0.12*sin(clock*8+i)*low)+sin(b.phase*PI*2)*0.035*b.go*alive+0.17*b.prowl
		part(tex,body,rig.head,rig.head_at,angle*(1-0.7*b.prowl*low),size)

# Desenha um pedaço do animal girando na própria junta.
func part(tex:Texture2D,body:Transform2D,r:Rect2,joint:Vector2,angle:float,size:Vector2):
	pen.draw_set_transform_matrix(body*Transform2D(angle,joint-Vector2(size.x/2,size.y)))
	pen.draw_texture_rect_region(tex,Rect2(r.position-joint,r.size),r)

func wing(size:Vector2,t:float,flying:bool):
	if not flying:return
	var flap=sin(clock*(14.0 if calm else 34.0))
	var at=Vector2(15,11)-Vector2(size.x/2,size.y)
	for side in [0.0,1.0]:
		var tip=at+Vector2(-6-side*2,-9*flap-2+side*2)
		pen.draw_primitive(PackedVector2Array([at+Vector2(-3,1),at+Vector2(4,0),tip+Vector2(3,0),tip]),PackedColorArray([FEATHER[int(side)]]),PackedVector2Array())

# Caça abatida: tomba e quica uma vez antes de sumir (só depois que o servidor a retira do mapa).
func fallen(c,tex,p:Vector2,age:float):
	var size:Vector2=tex.get_size()*0.85
	var drop:=minf(age/0.32,1)
	var angle:=(1-pow(1-drop,3))*PI*0.5-0.22*exp(-age*6)*absf(sin(age*17))*float(drop>=1)
	pen.draw_set_transform_matrix(view*Transform2D(0.0 if calm else angle,p))
	pen.draw_texture_rect(tex,Rect2(Vector2(-size.x/2,-size.y),size),false,Color(1,0.9,0.82,1-age))
	pen.draw_set_transform_matrix(view)
