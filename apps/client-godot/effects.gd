extends RefCounted

const GOLD=Color("ffce76")
const INK=Color("102622")
const NAMES=["Fruta","Tora","Fibra","Pedra"]
static func inventory(a):
	var items=a.goods.duplicate()
	for i in 3:items[NAMES[i]]=int(a.bag[i])
	items["Pedra"]=int(a.stone)
	items["Moeda"]=int(a.get("coins",0))
	return items

static func gear(a):
	var tools=[]
	if a.knife:tools.append("Faca")
	if a.axe:tools.append("Machado")
	tools.append_array(a.tools)
	return tools

const BUILDS=[
	{"title":"Casa de madeira","boards":20,"logs":8,"fiber":10,"handles":0},
	{"title":"Bancada","boards":6,"logs":0,"fiber":0,"handles":2},
	{"title":"Depósito","boards":12,"logs":6,"fiber":0,"handles":0},
	{"title":"Serraria manual","boards":20,"logs":10,"fiber":0,"handles":0},
	{"title":"Loja de madeira","boards":30,"logs":12,"fiber":8,"handles":0},
]
static func next_build(a):
	var sites=a.get("business",{}).get("sites",[])
	var goal=int(a.get("business",{}).get("goal",0))
	if goal>sites.size() and sites.size()<BUILDS.size():
		return BUILDS[sites.size()]
	return null
static func dest_title(a):
	var goal=int(a.get("business",{}).get("goal",0))
	if goal>=1 and goal<=BUILDS.size():
		return BUILDS[goal-1].title
	return ""
static func build_stock(a,spec):
	var bits=[]
	if spec.boards>0:bits.append("Tábuas %d/%d"%[int(a.goods.get("Tábua",0)),spec.boards])
	if spec.logs>0:bits.append("Toras %d/%d"%[int(a.bag[1]),spec.logs])
	if spec.fiber>0:bits.append("Fibras %d/%d"%[int(a.bag[2]),spec.fiber])
	if spec.handles>0:bits.append("Cabos %d/%d"%[int(a.goods.get("Cabo",0)),spec.handles])
	return " · ".join(bits)
static func project(a):
	if a.hp<=0:return ["Legado","Vida encerrada"]
	if not a.skill:return ["Teste de amarras","1 madeira + 1 fibra"]
	if a.home==null:return ["Cabana","2 madeiras + 1 fibra"]
	if not a.knife:return ["Faca de pedra","2 pedras"]
	if not a.axe:return ["Machado","1 pedra + 1 madeira + 1 fibra"]
	if a.action=="Instalando assoalho":return ["Assoalho","2 tábuas · descanso mais curto"]
	if not a.tools.has("Picareta"):return ["Picareta","2 pedras + cabo + fibra"]
	if not a.tools.has("Lança"):return ["Lança","1 cabo + pedra + fibra"]
	if not a.tools.has("Arco"):return ["Arco","2 madeiras + 2 fibras"]
	var spec=next_build(a)
	if spec!=null:
		var dest=dest_title(a)
		var title=spec.title if dest=="" or dest==spec.title else spec.title+" → "+dest
		return [title,build_stock(a,spec)]
	if a.action=="Desdobrando tora":return ["Carpintaria","1 tora → 3 tábuas + 1 lasca"]
	if a.action=="Talhando cabos":return ["Carpintaria","1 tábua → 2 cabos"]
	var house=a.get("business",{}).get("sites",[]).size()>=1
	if not a.get("hearth",false) and not a.get("fire",false):
		return ["Lareira","4 pedras + 2 tábuas"] if house else ["Fogueira","3 pedras"]
	if not a.get("fire",false):return ["Acender o fogo","2 lenha + 1 lasca"]
	if int(a.get("fire_fuel",0))>0 and int(a.get("fire_fuel",0))<90:return ["Manter o fogo","1 lenha"]
	if not a.get("needle",false):return ["Agulha de osso","1 osso + 1 fibra"]
	var sites=a.get("business",{}).get("sites",[])
	if sites.size()>=1 and not a.get("clothes",false):return ["Roupa de couro","agulha + 3 couro"]
	if sites.size()>=2 and a.get("furnace")==null:return ["Fornalha","6 pedras + 2 lenha"]
	if not a.tools.has("Martelo") and int(a.goods.get("Metal",0))>=1:return ["Martelo","1 metal + 1 cabo"]
	if a.get("furnace")!=null and int(a.goods.get("Metal",0))==0 and int(a.goods.get("Minério",0))<2 and not a.tools.has("Picareta de metal"):return ["Buscar minério","2 minério para fundir metal"]
	if a.get("furnace")!=null and int(a.get("furnace_fuel",0))<=0 and (int(a.goods.get("Minério",0))>=2 and int(a.goods.get("Metal",0))<4 or a.tools.has("Martelo") and a.tools.has("Picareta") and not a.tools.has("Picareta de metal")):return ["Acender a fornalha","2 lenha"]
	if a.get("furnace")!=null and int(a.goods.get("Minério",0))>=2 and int(a.goods.get("Metal",0))<4:return ["Fundição","fornalha acesa · 2 minério + 1 lenha"]
	if a.tools.has("Martelo") and a.tools.has("Picareta") and not a.tools.has("Picareta de metal") and int(a.goods.get("Metal",0))>=1:
		return ["Picareta de metal","martelo + 1 metal"]
	if a.action=="Cunhando moedas":return ["Cunhagem","1 metal → 4 moedas"]
	if a.action=="Desmontando cabana" or a.action=="Indo desmontar a cabana":return ["Desmontar cabana","2 toras + 1 fibra"]
	return ["Atividade",a.action]
static func outlook(a,tiles):
	var doing=describe(a,tiles) if a.hp>0 else "Fim da vida"
	var plan=project(a)
	var spec=next_build(a)
	var dest=dest_title(a)
	var goal=plan[0]
	var progress=plan[1]
	var why=str(a.get("life",{}).get("cause",""))
	if a.hp<=0:
		return {"doing":doing,"goal":"Legado","why":"Vida encerrada","progress":""}
	if a.get("player",false):
		var hail=str(a.get("hail",""))
		goal="Explorar e conversar"
		progress="Clique no mapa para andar"
		why="Você controla este personagem."
		if hail!="":
			goal="Conversar com "+hail
			progress="Escreva na aba Conversa"
			why=hail+" está prestando atenção."
		elif str(a.action).begins_with("Indo até") or a.action=="Caminhando":
			goal="Chegar ao destino"
			progress="Em movimento"
			why="Você escolheu o caminho."
		return {"doing":doing,"goal":goal,"why":why,"progress":progress}
	if spec!=null:
		goal=spec.title if dest=="" or dest==spec.title else spec.title+" → "+dest
		progress=build_stock(a,spec)
		var aim=spec.title if dest=="" or dest==spec.title else spec.title+" a caminho de "+dest
		var wood_short=int(a.goods.get("Tábua",0))<spec.boards or int(a.bag[1])<spec.logs
		var fiber_short=int(a.bag[2])<spec.fiber
		var tile=int(tiles[int(a.pos)]) if tiles.size()>int(a.pos) else 0
		if a.hunger>=50 and (a.action in ["Coletando","Procurando frutos","Comendo fruta","Preparando caça"] or doing.begins_with("Colhendo")):
			why="Fome. O objetivo continua sendo "+dest+"."
		elif a.action=="Desdobrando tora" or (wood_short and doing.begins_with("Cortando")):
			why="Corta madeira para "+aim+"."
		elif a.action=="Talhando cabos":
			why="Talha cabos para "+aim+"."
		elif a.action=="Buscando madeira" or (wood_short and a.action=="Coletando" and tile==3):
			why="Corta madeira para "+aim+"."
		elif a.action=="Buscando fibras" or (fiber_short and a.action=="Coletando" and tile in [5,7]):
			why="Colhe fibras para "+aim+"."
		elif str(a.action).begins_with("Construindo") or str(a.action).begins_with("Levando materiais"):
			why="Ergue "+aim+" com o estoque juntado."
		elif why=="" or why.begins_with("Evolui") or why.begins_with("Junta materiais") or why.begins_with("Mantém"):
			why="O próximo passo é "+aim+"."
	elif why=="":
		why=plan[1]
	if a.action=="Rachando lenha":
		goal="Preparar combustível"
		progress="1 tora → 4 lenhas"
	elif a.action=="Indo colher no pomar" or doing=="Colhendo a plantação":
		goal="Repor frutas"
		progress="Colheita de 3 frutas"
	elif a.hp<40 and a.action in ["Descansando","Voltando ao abrigo"]:
		goal="Recuperar a saúde"
		progress="Saúde %d%%"%a.hp
	return {"doing":doing,"goal":goal,"why":why,"progress":progress}

static func describe(a,tiles):
	if a.action=="Coletando" and a.wait>0:
		return {8:"Colhendo a plantação",2:"Colhendo fruta",3:"Cortando madeira" if a.axe else "Recolhendo madeira",4:"Recolhendo pedra",5:"Cortando fibras" if a.knife else "Colhendo fibras",19:"Colhendo cogumelo"}.get(int(tiles[int(a.pos)]),"Coletando")
	return a.action

static func held(c,p,item,phase):
	var end=p+Vector2(sin(phase)*5,-6)
	if item=="Machado" or item=="Faca":
		c.draw_line(p,end,Color("804927"),2)
		c.draw_line(end,end+Vector2(4,1 if item=="Machado" else -4),Color("dbe0ce"),3 if item=="Machado" else 2)
	elif item=="Madeira":
		c.draw_line(p-Vector2(3,0),end+Vector2(3,0),Color("704023"),5)
		c.draw_line(p-Vector2(3,1),end+Vector2(3,-1),Color("e7a05b"),2)
	else:
		var tex=c.art[{"Fruta":"fruit","Pedra":"stone","Fibra":"reed"}[item]]
		c.draw_texture_rect(tex,Rect2(p-Vector2(5,7),Vector2(11,8)),false)

static func busy(a):
	if a==null:return false
	var act=str(a.get("action",""))
	if int(a.get("wait",0))>0:return true
	for prefix in ["Buscando","Indo","Levando","Explorando","Voltando","Fugindo","Rastreando","Visitando","Procurando","Avaliando","Observando","Saindo"]:
		if act.begins_with(prefix):return false
	return act=="Coletando" or act.begins_with("Construindo") or act.begins_with("Fabricando") or act.begins_with("Forjando") or act.begins_with("Montando") or act.begins_with("Acendendo") or act.begins_with("Caçando") or act in ["Desdobrando tora","Talhando cabos","Instalando assoalho","Erguendo abrigo","Desmontando cabana","Extraindo minério","Lascando pedras","Encaixando lâmina","Testando amarras","Plantando sementes","Preparando caça","Costurando couro","Fundindo minério","Fazendo agulha de osso","Definindo preço","Abastecendo loja","Atendendo na loja","Negociando tábuas","Cunhando moedas"]

static func raft(c,base,moving):
	# Toras amarradas, com a esteira na linha da água.
	for side in [-1,1]:
		var offset=round(fposmod(c.elapsed*8,4)) if moving else 0
		c.draw_rect(Rect2(base+Vector2(side*(17+offset)-2,2),Vector2(5,1)),Color("99e2e4"))
		c.draw_rect(Rect2(base+Vector2(side*13-3,5),Vector2(6,1)),Color("55bdce"))
	c.draw_rect(Rect2(base+Vector2(-15,-3),Vector2(30,8)),Color("123d52"))
	for j in 3:
		var start=base+Vector2(-15+j%2,-7+j*4)
		c.draw_rect(Rect2(start,Vector2(30,5)),Color("462919"))
		c.draw_rect(Rect2(start+Vector2(1,1),Vector2(28,3)),Color("aa6033"))
		c.draw_rect(Rect2(start+Vector2(2,1),Vector2(25,1)),Color("e6a956"))
		c.draw_rect(Rect2(start+Vector2(27,1),Vector2(2,3)),Color("f1bf72"))
	for x in [-11,9]:
		c.draw_rect(Rect2(base+Vector2(x,-7),Vector2(3,13)),Color("583e23"))
		c.draw_rect(Rect2(base+Vector2(x+1,-7),Vector2(1,12)),Color("edcf85"))

static func person(c,p,i,moving):
	var look=c.data.people[i]
	var sex=int(look[5]) if look.size()>5 else 0
	var tex=c.Custom.avatar(c,look[1],look[4],sex)
	var a=c.data.subjects[i] if c.demo else (c.data.me if c.data.id==i else null)
	var t=c.elapsed
	var phase=t*15+i
	var work=busy(a) and (not moving or int(a.get("wait",0))>0)
	var act=str(a.action) if work else ""
	var lift=swing(cycle(t))
	var base=p.round()
	if int(c.data.tiles[int(look[0])]) in [1,23]:
		raft(c,base,moving)
		c.draw_texture_rect_region(tex,Rect2(base+Vector2(-10,-31),Vector2(20,29)),Rect2(0,0,20,29))
		return
	if work and (act=="Extraindo minério" or (act=="Coletando" and int(c.data.tiles[int(a.pos)]) in [3,4,17])):
		base=c.point(int(a.pos))+Vector2(-23,0)
	c.draw_line(base+Vector2(-6,0),base+Vector2(6,0),Color("102b2677"),3)
	if moving and not work:
		for side in [-1,1]:
			var stride=round(sin(phase)*side*2)
			var x=3 if side<0 else 10
			c.draw_texture_rect_region(tex,Rect2(base+Vector2(x-10+stride,-6-minf(0,stride)),Vector2(7,6)),Rect2(x,23,7,6))
			c.draw_line(base+Vector2(side*5,-12),base+Vector2(side*6-stride,-8),Color("d79763"),2)
			var dust=fposmod(phase/TAU+side*0.25,1)
			var wet=c.data.get("weather",[false])[0]
			for j in 3:
				var foot=base+Vector2(side*(3+dust*(3+j*2)),-sin(dust*PI)*(2+j))
				c.draw_rect(Rect2(foot.round(),Vector2(2,1)),Color(Color("9ce7f5") if wet else Color("edcc89"),0.68*(1-dust)))
		c.draw_texture_rect_region(tex,Rect2(base+Vector2(-10,-29),Vector2(20,23)),Rect2(0,0,20,23))
	else:
		var bend=round(lift*3) if work else 0
		var lean=round(lift*4-1) if work else 0
		c.draw_texture_rect_region(tex,Rect2(base+Vector2(-10,-7),Vector2(20,7)),Rect2(0,22,20,7))
		c.draw_texture_rect_region(tex,Rect2(base+Vector2(-10+lean,-29+bend),Vector2(20,22)),Rect2(0,0,20,22))
	if not work:return
	perform(c,a,base,act,lift,t)
	var item=hand_item(a,c.data.tiles)
	if item in ["Fruta","Fibra","Tora","Pedra","Tábua","Metal","Minério","Agulha de osso","Peixe","Carne"]:
		c.draw_texture_rect(c.art[c.ICONS[item]],Rect2(base+Vector2(7,-15+lift*3),Vector2(10,10)),false)

static func cycle(t):
	return fposmod(t*1.52,1.0)

static func swing(u):
	if u<0.35:return lerpf(0.28,0.0,smoothstep(0,0.35,u))
	if u<0.56:return pow((u-0.35)/0.21,2)
	return 1.0-0.72*smoothstep(0.63,1,u)

static func burst(c,p,u,col,hot=false):
	if u<0 or u>=1:return
	if u<0.22:
		for axis in [Vector2.RIGHT,Vector2.DOWN]:
			c.draw_line(p-axis*5,p+axis*5,Color(1,0.96,0.74,1-u*4),2)
	for j in 9:
		var v=Vector2(-1.0+0.25*j,-1.1-0.8*abs(sin(j*7.3)))*(11+j%4*3)
		var q=p+v*u+Vector2(0,34*u*u)
		var tail=v.normalized()*4 if hot else Vector2.from_angle(j+u*8)*3
		c.draw_line(q.round(),(q+tail).round(),Color(col.lightened(0.17*(j%3)),1-u*u),1 if hot else 2)

static func handle(c,p,q):
	c.draw_line(p,q,Color("42281c"),4)
	c.draw_line(p,q,Color("cd8844"),2)

static func arm(c,b,h):
	var elbow=(b+h)*0.5+Vector2(-1,3)
	c.draw_line(b,elbow,Color("79432a"),4)
	c.draw_line(elbow,h,Color("efa96c"),3)
	c.draw_circle(h,2,Color("ffcb8c"))

static func perform(c,a,base,act,lift,t):
	var u=cycle(t)
	var age=(u-0.56)/0.44
	var kind=int(c.data.tiles[int(a.pos)]) if act=="Coletando" else -1
	var shoulder=base+Vector2(4,-15+3*lift)
	var hand=base+Vector2(9,-10-6*lift)
	var hot=act.begins_with("Forjando") or act in ["Cunhando moedas","Fundindo minério"]
	var wood=act.begins_with("Construindo") or act.begins_with("Montando") or act in ["Erguendo abrigo","Desmontando cabana","Instalando assoalho","Encaixando lâmina"]
	var pick=kind in [4,17] or act in ["Extraindo minério","Lascando pedras"]
	if kind==3 or pick or hot or wood or act=="Rachando lenha":
		var axe=kind==3 or act=="Rachando lenha"
		if act=="Rachando lenha":
			for side in [-1,1]:
				var log_pos=base+Vector2(24+side*(2+maxf(0,age)*5),-5)
				c.draw_rect(Rect2(log_pos-Vector2(2,5),Vector2(5,10)),Color("854320"))
				c.draw_line(log_pos-Vector2(2,5),log_pos+Vector2(2,-5),GOLD,2)
		var angle=lerpf(-2.35,-0.23 if axe else 0.34,lift)
		var d=Vector2.from_angle(angle)
		var n=d.orthogonal()*-1
		var grip=base+Vector2(5+3*lift,-17+4*lift)
		var length=15 if axe or pick else 11
		var head=grip+d*length
		var contact=head+n*(6 if axe or pick else 4)
		if hot or wood:
			var anvil=base+Vector2(18,-5)
			c.draw_rect(Rect2(anvil-Vector2(8,0),Vector2(16,5)),Color("444658") if hot else Color("754626"))
			c.draw_line(anvil-Vector2(9,0),anvil+Vector2(9,0),Color("a6b2ba") if hot else GOLD,2)
			if hot:
				c.draw_circle(anvil,9,Color(1,0.32,0.04,0.16))
				c.draw_line(anvil-Vector2(4,2),anvil+Vector2(4,-2),Color("ff9e32"),3)
		if u>0.39 and u<0.6:
			for j in 3:
				c.draw_arc(grip,length+2-j*2,angle-1.25*lift,angle,12,Color(1,0.94,0.72,0.55-j*0.15),1.5)
		handle(c,grip-d*5,head+d*2)
		arm(c,shoulder,grip)
		arm(c,shoulder-Vector2(6,0),grip+d*4)
		var shape=[Vector2(-3,-4),Vector2(3,-4),Vector2(3,4),Vector2(-3,4)]
		if axe:shape=[Vector2(-2,-3),Vector2(2,-3),Vector2(3,1),Vector2(5,6),Vector2(0,7),Vector2(-5,6),Vector2(-2,1)]
		if pick:shape=[Vector2(-4,-8),Vector2(2,-3),Vector2(2,3),Vector2(-4,8),Vector2(-1,2),Vector2(-1,-2)]
		var pts=PackedVector2Array()
		for v in shape:pts.append(head+d*v.x+n*v.y)
		c.draw_colored_polygon(pts,Color("91a8b6"))
		pts.append(pts[0])
		c.draw_polyline(pts,Color("28363e"),1.3)
		c.draw_line(pts[2],pts[3],Color("fffde8"),2)
		var impact=base+Vector2(24,-10) if axe else base+Vector2(20,-3)
		burst(c,impact,age,Color("ce8945") if axe or wood else Color("8ca4af") if pick else Color("ff961e"),hot)
		if pick:burst(c,impact,age*1.6,GOLD,true)
	elif act in ["Desdobrando tora","Talhando cabos","Preparando caça"] or act.begins_with("Fabricando") or kind in [5,7,8]:
		var knife=act in ["Talhando cabos","Preparando caça"] or kind>0
		var slide=0.5-0.5*cos(TAU*u)
		var h=base+Vector2(4+slide*10,-12+slide*4)
		var color=Color("87be49") if kind>0 else Color("c56847") if act=="Preparando caça" else Color("d69750")
		c.draw_line(base+Vector2(7,-3),base+Vector2(27,-3),color.darkened(0.4),6)
		c.draw_line(base+Vector2(7,-5),base+Vector2(27,-5),color,2)
		var end=h+Vector2(10 if knife else 16,5)
		c.draw_line(h,end,Color("b4c7cb"),4)
		if not knife:
			for j in 6:
				var q=h.lerp(end,j/6.0)
				c.draw_line(q,q+Vector2(1,3),Color("f3ffff"),1)
		handle(c,h-Vector2(3,1),h+Vector2(2,1))
		arm(c,shoulder,h)
		burst(c,base+Vector2(19,-5),age,color)
	elif act.begins_with("Caçando"):
		var target=base+Vector2(34,-10)
		if a.get("prey")!=null:
			var k=int(a.prey)
			if k>=0 and k<c.data.animals.size() and int(c.data.animals[k])<204800:
				target=c.positions.get(c.data.people.size()+k,c.point(int(c.data.animals[k])))+Vector2(0,-9)
		var dir=shoulder.direction_to(target)
		if dir.length_squared()<0.1:dir=Vector2.RIGHT
		var side=dir.orthogonal()
		var bow=act.contains("arco")
		var tip=shoulder+dir*(17+lift*16)
		if bow:
			var center=shoulder+dir*6
			c.draw_arc(center,10,dir.angle()-1.25,dir.angle()+1.25,12,GOLD,2)
			var string=center-dir*(8*smoothstep(0,0.48,u) if u<0.5 else 0.0)
			for signum in [-1,1]:c.draw_line(center+dir*3+side*9*signum,string,Color.WHITE,1)
			arm(c,shoulder,center+dir*10)
			tip=(string+dir*16).lerp(target,smoothstep(0.5,0.87,u))
			if u>0.87:return
		else:arm(c,shoulder,tip-dir*16)
		c.draw_line(tip-dir*(16 if bow else 30),tip,Color("ca904a"),2 if bow else 3)
		c.draw_colored_polygon(PackedVector2Array([tip+dir*3,tip-dir*4+side*2,tip-dir*4-side*2]),Color("e8f6ff"))
	elif act=="Descansando":
		for j in 2:
			var f=fposmod(t*0.65+j*0.5,1)
			c.draw_string(ThemeDB.fallback_font,base+Vector2(6+f*9,-21-f*14),"z",0,-1,9+int(f*4),Color(0.8,0.96,1,1-f))
	elif act.begins_with("Bebendo") or act=="Lavando-se":
		arm(c,shoulder,hand)
		c.draw_circle(hand,2,Color("b8f4ff"))
		c.draw_arc(base+Vector2(8,0),3+u*7,0,PI,12,Color(0.6,0.96,1,1-u),1)
		burst(c,base+Vector2(8,0),age,Color("60cfea"),true)
	elif act.begins_with("Acendendo") or act.begins_with("Alimentando"):
		arm(c,shoulder,hand)
		handle(c,hand,hand+Vector2(9,5))
		flame(c,hand+Vector2(9,5),lift*0.4)
	elif act=="Plantando sementes":
		hand.y+=lift*11
		arm(c,shoulder,hand)
		burst(c,base+Vector2(10,-1),age,Color("956033"))
		for j in 3:c.draw_circle(base+Vector2(6+j*4,-2),1.3,GOLD)
	elif act.begins_with("Costurando") or act.begins_with("Fazendo") or act=="Testando amarras":
		c.draw_rect(Rect2(base+Vector2(5,-8),Vector2(12,7)),Color("a85a32"))
		arm(c,shoulder,hand)
		c.draw_line(hand,hand+Vector2(4,6),Color.WHITE,1)
		c.draw_line(hand,base+Vector2(16,-5),GOLD,1)
	elif act.contains("loja") or act.contains("preço") or act.contains("Negociando"):
		arm(c,shoulder,hand)
		c.draw_rect(Rect2(hand-Vector2(4,3),Vector2(9,7)),Color("ffe5a5"))
		for j in 2:c.draw_line(hand+Vector2(-2,j*2-1),hand+Vector2(3,j*2-1),INK,1)
	elif act.begins_with("Comendo") or kind>=0:
		hand=base+Vector2(10-lift*6,-9-lift*6)
		arm(c,shoulder,hand)
		c.draw_circle(hand,3,Color("d94330"))
		c.draw_line(hand+Vector2(0,-2),hand+Vector2(3,-5),Color("a9d456"),2)

static func sparks(c,origin,t):
	for j in 6:
		var u=fposmod(t*3.0+j*0.2,1)
		c.draw_circle(origin+Vector2(cos(j+t)*12*u,-u*14),1.6,Color(1,0.86,0.45,1.0-u))

static func flame(c,p,power):
	var t=c.elapsed+p.x*0.09
	c.draw_circle(p,11+power*6,Color(1,0.44,0.08,0.09))
	for j in 3:
		var q=p+Vector2((j-1)*2,0)
		var h=(4+power*7+sin(t*13+j*3)*2)*(1.2 if j==1 else 0.8)
		c.draw_colored_polygon(PackedVector2Array([q+Vector2(-3,0),q+Vector2(sin(t*7+j)*3,-h),q+Vector2(3,0)]),Color("ff7920") if j!=1 else Color("ffbf32"))
	c.draw_circle(p+Vector2(0,-2),2.2,Color("fff7a0"))
	for j in 4:
		var u=fposmod(t*0.9+j*0.25,1)
		c.draw_circle(p+Vector2(sin(t*3+j)*u*6,-6-u*21),1,Color(1,0.78,0.2,1-u))
		c.draw_circle(p+Vector2(u*9+sin(j+t)*3,-12-u*27),2+3*u,Color(0.55,0.49,0.43,0.16*(1-u)))

static func furnace(c,p,done,lit):
	var h=10+16*clampf(done,0,1)
	c.draw_colored_polygon(PackedVector2Array([p+Vector2(-10,0),p+Vector2(-7,-h),p+Vector2(7,-h),p+Vector2(10,0)]),Color("6a6258"))
	c.draw_rect(Rect2(p+Vector2(-5,-h+6),Vector2(10,8)),Color("1a100c"))
	if lit:flame(c,p+Vector2(0,-h+12),0.8+0.2*sin(c.elapsed*8))

static func hearth_fire(c,p,house,lit,t):
	if house:
		c.draw_rect(Rect2(p+Vector2(-8,-16),Vector2(16,16)),Color("6a6258"))
		c.draw_rect(Rect2(p+Vector2(-5,-12),Vector2(10,12)),Color("1a1410"))
		if lit:flame(c,p+Vector2(0,-2),0.7+0.3*sin(t*7))
	else:
		for x in [-8,-3,3,8]:
			c.draw_circle(p+Vector2(x,0),2.2,Color("8a9094"))
		if lit:flame(c,p+Vector2(0,-1),0.75+0.25*sin(t*8))
		else:c.draw_rect(Rect2(p+Vector2(-4,-3),Vector2(8,3)),Color("6a3a1c"))

static func rising_house(c,p,done):
	var h=6+28*clampf(done,0,1)
	c.draw_rect(Rect2(p+Vector2(-16,0),Vector2(32,3)),Color("5a5348"))
	for x in [-14,12]:
		c.draw_line(p+Vector2(x,0),p+Vector2(x,-h),Color("6a3a1c"),3)
	for j in range(1+int(done*8)):
		var y=-3*j
		c.draw_line(p+Vector2(-15,y),p+Vector2(15,y),Color("d0924a") if j%2==0 else Color("8a5428"),2)
	if done>0.55:
		c.draw_colored_polygon(PackedVector2Array([p+Vector2(-18,-h+2),p+Vector2(0,-h-12),p+Vector2(18,-h+2)]),Color("6a3a22"))
		c.draw_line(p+Vector2(-18,-h+2),p+Vector2(0,-h-12),Color("e0a05a"),2)
	if done>0.8:
		c.draw_rect(Rect2(p+Vector2(-4,-10),Vector2(8,10)),Color("3a2214"))
		c.draw_rect(Rect2(p+Vector2(-12,-16),Vector2(6,6)),Color("7ec8d8"))
		c.draw_rect(Rect2(p+Vector2(6,-16),Vector2(6,6)),Color("7ec8d8"))

static func hand_item(a,tiles):
	var act=str(a.action)
	if act=="Coletando":
		return {2:"Fruta",3:"Machado" if a.axe else "Tora",4:"Pedra",5:"Faca" if a.knife else "Fibra",7:"Fibra",19:"Cogumelo"}.get(int(tiles[int(a.pos)]),"—")
	if act=="Rachando lenha":return "Machado" if a.axe else "Tora"
	if act=="Extraindo minério":
		return "Picareta de metal" if "Picareta de metal" in a.tools else "Picareta"
	if act in ["Pescando","Indo pescar","Preparando peixe"]:return "Peixe"
	if act.begins_with("Caçando"):return "Arco" if act.contains("arco") else "Lança"
	if act.begins_with("Construindo") and "Martelo" in a.tools:return "Martelo"
	return {"Talhando cabos":"Faca" if a.knife else "Tábua","Testando amarras":"Fibra","Lascando pedras":"Pedra","Desdobrando tora":"Tora","Costurando couro":"Agulha de osso","Comendo fruta":"Fruta","Cunhando moedas":"Metal","Fundindo minério":"Minério","Instalando assoalho":"Tábua"}.get(act,"—")
