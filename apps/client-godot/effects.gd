extends RefCounted

const GOLD=Color("ffce76")
const INK=Color("102622")
const NAMES=["Fruta","Tora","Fibra","Pedra"]
static func inventory(a):
	var items=a.goods.duplicate()
	for i in 3:items[NAMES[i]]=int(a.bag[i])
	items["Pedra"]=int(a.stone)
	return items

static func gear(a):
	var tools=[]
	if a.knife:tools.append("Faca")
	if a.axe:tools.append("Machado")
	tools.append_array(a.tools)
	return tools

static func project(a):
	if a.hp<=0:return ["Legado","Vida encerrada"]
	if not a.skill:return ["Teste de amarras","1 madeira + 1 fibra"]
	if a.home==null:return ["Cabana","2 madeiras + 1 fibra"]
	if not a.knife:return ["Faca de pedra","2 pedras"]
	if not a.axe:return ["Machado","1 pedra + 1 madeira + 1 fibra"]
	if a.action=="Desdobrando tora":return ["Carpintaria","1 tora → 3 tábuas + 1 lasca"]
	if a.action=="Talhando cabos":return ["Carpintaria","1 tábua → 2 cabos"]
	if a.action=="Instalando assoalho":return ["Assoalho","2 tábuas · descanso mais curto"]
	if not a.tools.has("Picareta"):return ["Picareta","2 pedras + cabo + fibra"]
	if not a.tools.has("Lança"):return ["Lança","1 cabo + pedra + fibra"]
	if not a.tools.has("Arco"):return ["Arco","2 madeiras + 2 fibras"]
	if not a.get("fire",false):return ["Fogueira","2 lenha + 1 lasca"]
	var sites=a.get("business",{}).get("sites",[])
	var goal=int(a.get("business",{}).get("goal",0))
	var titles=["Casa de madeira","Bancada","Depósito","Serraria manual","Loja de madeira"]
	var costs=["20 tábuas + 8 toras + 10 fibras","6 tábuas + 2 cabos","12 tábuas + 6 toras","20 tábuas + 10 toras","30 tábuas + 12 toras + 8 fibras"]
	if sites.size()<goal and goal>=1 and goal<=5:
		return [titles[goal-1],costs[goal-1]]
	if sites.size()>=1 and not a.get("clothes",false):return ["Roupa de couro","3 couro + 1 osso"]
	if sites.size()>=2 and int(a.goods.get("Minério",0))>=2:return ["Fundição","2 minério + 1 lenha"]
	if a.tools.has("Picareta") and not a.tools.has("Picareta de metal") and int(a.goods.get("Metal",0))>=1:
		return ["Picareta de metal","1 metal"]
	return ["Atividade",a.action]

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

static func person(c,p,i,moving):
	var tex=c.Custom.avatar(c,c.data.people[i][1],c.data.people[i][4])
	var a=c.data.subjects[i] if c.demo else (c.data.me if c.data.id==i else null)
	var t=c.elapsed
	var phase=t*15+i
	var work=a!=null and a.wait>0
	var act=a.action if work else ""
	var lift=0.5+0.5*sin(t*6)
	var base=p.round()
	c.draw_line(base+Vector2(-6,0),base+Vector2(6,0),Color("102b2677"),3)
	if moving:
		for side in [-1,1]:
			var stride=round(sin(phase)*side*2)
			var x=3 if side<0 else 10
			c.draw_texture_rect_region(tex,Rect2(base+Vector2(x-10+stride,-6-minf(0,stride)),Vector2(7,6)),Rect2(x,23,7,6))
			c.draw_line(base+Vector2(side*5,-12),base+Vector2(side*6-stride,-8),Color("d79763"),2)
			var dust=fposmod(t*3+side*0.25,1)
			c.draw_rect(Rect2(base+Vector2(side*(4+dust*4),-dust*4),Vector2(2,1)),Color(0.93,0.80,0.54,0.6*(1-dust)))
		c.draw_texture_rect_region(tex,Rect2(base+Vector2(-10,-29),Vector2(20,23)),Rect2(0,0,20,23))
	else:
		var bend=round(lift*3) if work else 0
		c.draw_texture_rect(tex,Rect2(base+Vector2(-10,-29+bend),Vector2(20,29-bend)),false)
	if not work:return
	var hand=base+Vector2(7,-10-7*lift)
	var color=GOLD
	match act:
		"Comendo fruta":
			hand.x-=lift*6
			c.draw_circle(hand,3,Color("e34732"))
			c.draw_line(hand+Vector2(0,-2),hand+Vector2(2,-4),Color("acdd62"),2)
		"Bebendo água","Lavando-se":
			color=Color("85f4ff")
			c.draw_arc(base+Vector2(7,0),2+lift*5,0,PI,10,color,1)
			c.draw_circle(hand,2,color)
		"Descansando":
			c.draw_string(ThemeDB.fallback_font,base+Vector2(7,-24-lift*8),"z Z",0,-1,9,Color.WHITE)
			return
		"Coletando":
			var kind=int(c.data.tiles[int(a.pos)])
			var item={8:"Fruta",2:"Fruta",3:"Machado" if a.axe else "Madeira",4:"Pedra",5:"Faca" if a.knife else "Fibra",19:"Fruta"}.get(kind,"")
			if item!="":held(c,hand,item,t*6)
			color=Color("bbef7c")
		"Desdobrando tora","Talhando cabos","Instalando assoalho":
			for j in 3:
				var plank=base+Vector2(6,-j*3)
				c.draw_line(plank,plank+Vector2(14,0),Color("d99a5a"),2)
			held(c,hand,"Faca" if act=="Talhando cabos" else "Machado",t*6)
		"Erguendo abrigo":
			var done=1.0-a.wait/maxf(1,a.duration)
			var h=3+19*done
			for x in [11,27]:
				c.draw_line(base+Vector2(x,0),base+Vector2(x,-h),Color("804425"),3)
			for j in range(1+int(done*6)):
				c.draw_line(base+Vector2(10,-3*j),base+Vector2(28,-3*j),Color("e1a054"),2)
			held(c,hand,"Madeira",t*6)
		"Plantando sementes":
			held(c,base+Vector2(7,-lift*7),"Fibra",t)
		"Testando amarras":
			held(c,hand,"Fibra",t)
			c.draw_arc(hand,5,0,TAU*lift,12,GOLD,1)
		"Caçando com arco":
			c.draw_arc(hand,7,-PI/2,PI/2,10,GOLD,1)
			c.draw_line(hand-Vector2(0,7),hand+Vector2(0,7),Color.WHITE,1)
			c.draw_line(hand,hand+Vector2(14*lift,0),Color.WHITE,1)
			c.draw_circle(hand+Vector2(16*lift,-1),2,Color("f4e2b0"))
		"Caçando com lança":
			c.draw_line(hand-Vector2(5,0),hand+Vector2(14*lift,-5),GOLD,2)
			c.draw_circle(hand+Vector2(14*lift,-5),2,Color("f0d0a0"))
		"Preparando caça":
			c.draw_circle(hand,3,Color("d88354"))
		"Lascando pedras","Encaixando lâmina","Fabricando Picareta","Fabricando Arco","Fabricando Lança","Extraindo minério":
			held(c,hand,"Pedra",t)
			held(c,base+Vector2(8,-4),"Madeira" if act=="Encaixando lâmina" else "Pedra",t)
	c.draw_line(base+Vector2(5,-12),hand,Color("e9a776"),2)
	for j in 4:
		var u=fposmod(t*1.8+j*0.25,1)
		var v=Vector2(8+sin(j*13.0)*u*10,-10-u*14)
		c.draw_rect(Rect2((base+v).round(),Vector2(1.5,1.5)),Color(color,1-u))

static func caption(c,a,pos):
	var action=describe(a,c.data.tiles)
	var font=ThemeDB.fallback_font
	var w=maxf(110,font.get_string_size(action,0,-1,15).x+24)
	var origin=(pos-Vector2(w/2,38)).round()
	c.draw_style_box(c.style("102622ee","729679"),Rect2(origin,Vector2(w,32)),)
	c.draw_string(font,origin+Vector2(0,20),action,HORIZONTAL_ALIGNMENT_CENTER,w,15,Color("fff4d9"))
	if a.wait>0 and a.duration>0:
		c.draw_rect(Rect2(origin+Vector2(7,26),Vector2((w-14)*(1.0-a.wait/a.duration),3)),GOLD)
