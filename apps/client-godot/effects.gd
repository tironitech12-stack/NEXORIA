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
	return act=="Coletando" or act.begins_with("Construindo") or act.begins_with("Fabricando") or act.begins_with("Forjando") or act.begins_with("Montando") or act.begins_with("Acendendo") or act.begins_with("Caçando") or act in ["Desdobrando tora","Talhando cabos","Instalando assoalho","Erguendo abrigo","Extraindo minério","Lascando pedras","Encaixando lâmina","Testando amarras","Plantando sementes","Preparando caça","Costurando couro","Fundindo minério","Fazendo agulha de osso","Definindo preço","Abastecendo loja","Atendendo na loja","Negociando tábuas","Cunhando moedas"]

static func person(c,p,i,moving):
	var tex=c.Custom.avatar(c,c.data.people[i][1],c.data.people[i][4])
	var a=c.data.subjects[i] if c.demo else (c.data.me if c.data.id==i else null)
	var t=c.elapsed
	var phase=t*15+i
	var work=busy(a) and (not moving or int(a.get("wait",0))>0)
	var act=str(a.action) if work else ""
	var lift=0.5+0.5*sin(t*11)
	var base=p.round()
	c.draw_line(base+Vector2(-6,0),base+Vector2(6,0),Color("102b2677"),3)
	if moving and not work:
		for side in [-1,1]:
			var stride=round(sin(phase)*side*2)
			var x=3 if side<0 else 10
			c.draw_texture_rect_region(tex,Rect2(base+Vector2(x-10+stride,-6-minf(0,stride)),Vector2(7,6)),Rect2(x,23,7,6))
			c.draw_line(base+Vector2(side*5,-12),base+Vector2(side*6-stride,-8),Color("d79763"),2)
			var dust=fposmod(t*3+side*0.25,1)
			c.draw_rect(Rect2(base+Vector2(side*(4+dust*4),-dust*4),Vector2(2,1)),Color(0.93,0.80,0.54,0.6*(1-dust)))
		c.draw_texture_rect_region(tex,Rect2(base+Vector2(-10,-29),Vector2(20,23)),Rect2(0,0,20,23))
	else:
		var bend=round(2+lift*5) if work else 0
		var lean=round(lift*2) if work else 0
		c.draw_texture_rect(tex,Rect2(base+Vector2(-10+lean,-29+bend),Vector2(20,29-bend)),false)
		if work:
			c.draw_line(base+Vector2(2,-16+bend),base+Vector2(10+lean,-12-lift*6),Color("e9a776"),3)
	if not work:return
	perform(c,a,base,act,lift,t)

static func perform(c,a,base,act,lift,t):
	var hand=base+Vector2(8,-12-8*lift)
	var strike=lift>0.72
	c.draw_line(base+Vector2(4,-14),hand,Color("e9a776"),2)
	if act=="Coletando":
		var kind=int(c.data.tiles[int(a.pos)])
		if kind==3:
			axe_swing(c,base,lift)
			if strike:chips(c,base+Vector2(16,-18),t,Color("d7a15a"),Color("7dcc68"))
		elif kind==4 or kind==17:
			pick_swing(c,base,lift)
			if strike:sparks(c,base+Vector2(14,-8),t)
		elif kind==5 or kind==7:
			c.draw_line(hand,hand+Vector2(8,-4+lift*8),Color("e8efe4"),2)
			if strike:chips(c,base+Vector2(12,-6),t,Color("c6d86a"),Color("8fbf4a"))
		else:
			c.draw_circle(hand,3,Color("e34732"))
			c.draw_line(hand,hand+Vector2(2,-4),Color("acdd62"),2)
	elif act.begins_with("Construindo") or act in ["Erguendo abrigo","Instalando assoalho","Montando fogueira","Montando lareira"]:
		if act=="Construindo · Fornalha":furnace(c,base+Vector2(22,0),0.35+0.65*lift,false)
		hammer(c,base,lift)
		if strike:chips(c,base+Vector2(18,-10),t,Color("e0b06a"),Color("f0d7a0"))
	elif act in ["Desdobrando tora","Talhando cabos"] or act.begins_with("Fabricando"):
		saw(c,base,lift,act=="Talhando cabos")
		if strike:chips(c,base+Vector2(16,-4),t,Color("e0b06a"),Color("c48952"))
	elif act=="Caçando com arco":
		bow_shot(c,base,lift,a)
	elif act=="Caçando com lança":
		spear_thrust(c,base,lift)
	elif act=="Extraindo minério" or act=="Lascando pedras":
		pick_swing(c,base,lift)
		if strike:sparks(c,base+Vector2(14,-6),t)
	elif act.begins_with("Forjando") or act=="Encaixando lâmina" or act=="Cunhando moedas":
		hammer(c,base,lift)
		if strike:sparks(c,base+Vector2(12,-8),t)
	elif act in ["Bebendo água","Bebendo água da caverna","Lavando-se"]:
		c.draw_arc(base+Vector2(8,0),3+lift*6,0,PI,12,Color("85f4ff"),2)
		c.draw_circle(hand,2,Color("b8f4ff"))
	elif act=="Descansando":
		c.draw_string(ThemeDB.fallback_font,base+Vector2(8,-26-lift*8),"z Z",0,-1,11,Color.WHITE)
	elif act=="Comendo fruta" or act=="Preparando caça":
		c.draw_circle(hand,3,Color("e34732") if act=="Comendo fruta" else Color("d88354"))
	elif act.begins_with("Acendendo"):
		c.draw_line(hand,hand+Vector2(7,-1),Color("8a5428"),2)
		c.draw_circle(hand+Vector2(8,-2),1.6,Color("ffe080"))
		if strike:sparks(c,base+Vector2(18,-4),t)
	elif act=="Fundindo minério":
		c.draw_rect(Rect2(hand+Vector2(-2,-2),Vector2(5,4)),Color("8a6a4a"))
		hammer(c,base,lift)
		if strike:sparks(c,base+Vector2(16,-8),t)
	elif act=="Testando amarras" or act=="Plantando sementes" or act.begins_with("Costurando") or act.begins_with("Fazendo"):
		c.draw_line(hand,hand+Vector2(8,-4+lift*6),Color("d7c27a"),2)
		c.draw_arc(hand,6,0,TAU*lift,12,GOLD,2)
	else:
		hammer(c,base,lift)

static func axe_swing(c,base,lift):
	var grip=base+Vector2(6,-16)
	var head=base+Vector2(-2+lift*4,-34+lift*16)
	c.draw_line(grip,head,Color("8a5428"),4)
	c.draw_line(head+Vector2(-8,-2),head+Vector2(7,3),Color("f4f7ef"),5)
	c.draw_arc(grip,18,-2.4,-0.6+lift*1.2,10,Color(1,0.93,0.72,0.7),2)
	if lift>0.62:chips(c,base+Vector2(0,-22),c.elapsed,Color("d7a15a"),Color("7dcc68"))

static func pick_swing(c,base,lift):
	var ang=-1.2+lift*2.0
	var grip=base+Vector2(6,-17)
	var head=grip+Vector2(cos(ang),sin(ang))*20
	c.draw_line(grip,head,Color("8a5428"),4)
	c.draw_line(head+Vector2(-7,3),head+Vector2(8,-4),Color("e4ebf0"),4)
	if lift>0.7:sparks(c,base+Vector2(16,-6),c.elapsed)

static func hammer(c,base,lift):
	var ang=-1.55+lift*2.5
	var grip=base+Vector2(7,-17)
	var head=grip+Vector2(cos(ang),sin(ang))*20
	c.draw_line(grip,head,Color("8a5428"),4)
	c.draw_rect(Rect2(head-Vector2(6,4),Vector2(12,8)),Color("e7eef2"))
	c.draw_rect(Rect2(head-Vector2(5,3),Vector2(10,3)),Color("9aa6ae"))
	if lift>0.68:
		c.draw_circle(base+Vector2(18,-6),4,Color(1,0.92,0.62,0.85))
		chips(c,base+Vector2(18,-8),c.elapsed,Color("e0b06a"),Color("f0d7a0"))

static func saw(c,base,lift,knife):
	var x=8+lift*12
	c.draw_line(base+Vector2(6,-2),base+Vector2(28,-2),Color("c48952"),5)
	c.draw_line(base+Vector2(6,-4),base+Vector2(28,-4),Color("e0b06a"),2)
	if knife:
		c.draw_line(base+Vector2(6,-14),base+Vector2(x+12,-18),Color("f4f7ef"),3)
	else:
		c.draw_line(base+Vector2(x,-16),base+Vector2(x+14,-8),Color("f4f7ef"),3)
		for tooth in 4:
			c.draw_line(base+Vector2(x+tooth*3,-15+tooth),base+Vector2(x+2+tooth*3,-12+tooth),Color("d5dde2"),1)
	if lift>0.55:chips(c,base+Vector2(20,-4),c.elapsed,Color("e0b06a"),Color("c48952"))

static func bow_shot(c,base,lift,a):
	c.draw_arc(base+Vector2(10,-14),9,-1.2,1.2,12,Color("e0b06a"),2)
	c.draw_line(base+Vector2(10,-23),base+Vector2(10,-5),Color("f4efe4"),1)
	var dest=base+Vector2(28,-12)
	if a.get("prey")!=null:
		var prey=int(a.prey)
		if prey>=0 and prey<c.data.animals.size() and int(c.data.animals[prey])<4096:
			dest=c.point(int(c.data.animals[prey]))
	var tip=base.lerp(dest,clampf(lift,0,1))+Vector2(0,-12)
	c.draw_line(tip-Vector2(8,0),tip,Color("f4efe4"),2)
	c.draw_circle(tip,2,Color("f0d7a0"))

static func spear_thrust(c,base,lift):
	var reach=12+lift*22
	c.draw_line(base+Vector2(2,-14),base+Vector2(reach,-18),Color("c49258"),4)
	c.draw_colored_polygon(PackedVector2Array([base+Vector2(reach,-20),base+Vector2(reach+10,-18),base+Vector2(reach,-15)]),Color("f4f7ef"))
	if lift>0.72:c.draw_circle(base+Vector2(reach+8,-18),3,Color(1,0.86,0.55,0.8))

static func chips(c,origin,t,a,b):
	for j in 7:
		var u=fposmod(t*2.4+j*0.17,1)
		var p=origin+Vector2(sin(j*1.7+t)*10*u,-8-u*16+j)
		c.draw_rect(Rect2(p,Vector2(3,2)),Color(a if j%2==0 else b,1.0-u))

static func sparks(c,origin,t):
	for j in 6:
		var u=fposmod(t*3.0+j*0.2,1)
		c.draw_circle(origin+Vector2(cos(j+t)*12*u,-u*14),1.6,Color(1,0.86,0.45,1.0-u))

static func flame(c,p,power):
	var h=6+8*power
	c.draw_colored_polygon(PackedVector2Array([p+Vector2(-4,0),p+Vector2(0,-h),p+Vector2(4,0)]),Color("ff9a30"))
	c.draw_colored_polygon(PackedVector2Array([p+Vector2(-2,0),p+Vector2(0,-h*0.6),p+Vector2(2,0)]),Color("ffe080"))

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

static func caption(c,a,pos):
	var view=outlook(a,c.data.tiles)
	var action=view.doing
	var goal=view.goal
	var font=ThemeDB.fallback_font
	var w=maxf(110,maxf(font.get_string_size(action,0,-1,15).x,font.get_string_size(goal,0,-1,12).x)+24)
	var h=46 if goal!="" and goal!=action else 32
	var origin=(pos-Vector2(w/2,38+h-32)).round()
	c.draw_style_box(c.style("102622ee","729679"),Rect2(origin,Vector2(w,h)),)
	c.draw_string(font,origin+Vector2(0,20),action,HORIZONTAL_ALIGNMENT_CENTER,w,15,Color("fff4d9"))
	if h>32:
		c.draw_string(font,origin+Vector2(0,36),goal,HORIZONTAL_ALIGNMENT_CENTER,w,12,GOLD)
	if a.wait>0 and a.duration>0:
		c.draw_rect(Rect2(origin+Vector2(7,h-6),Vector2((w-14)*(1.0-a.wait/a.duration),3)),GOLD)
