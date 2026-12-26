extends RefCounted
# Cenas do dia a dia sobre o corpo do próprio boneco: pesca, comida, água, banho, chuva e os momentos livres.
# Tudo é função do tempo, com gravidade de verdade no que cai, voa ou quica.
# Coordenadas: pés na origem, +x para a frente do corpo. A mão é um deslocamento a partir do ombro.

const G=110.0 # gravidade em pixels/s², na escala do boneco
const IDLE=["stretch","yawn","wave","juggle","dance","gaze","kick","flower"]

# Momento livre: de tempos em tempos, cada um inventa o seu.
static func idle(i:int,clock:float,child:bool,rain:bool)->String:
	if rain:return "shelter"
	var at=clock+i*7.3
	var slot=int(at/7.0)
	var u=at-slot*7.0
	if u<0.6 or u>4.8:return ""
	var pick=absi(hash(Vector2i(slot,i)))%14
	if child and pick<7:return "hop" if pick<4 else "juggle"
	return IDLE[pick] if pick<IDLE.size() else ""

static func of_action(act:String)->String:
	if act.begins_with("Comendo"):return "eat"
	if act.begins_with("Bebendo"):return "drink"
	if act=="Lavando-se":return "wash"
	if act=="Pescando":return "fish"
	return ""

# Onde a mão k quer estar.
static func hand(name:String,k:int,t:float,rest:Vector2)->Vector2:
	match name:
		"fish":
			var p=fposmod(t,8.0)
			var at=Vector2(6,0.5)
			if p<0.8:at=Vector2(-4,-4.5)
			elif p<1.1:at=Vector2(7,-3.5)
			elif p>=5.0 and p<6.2:at=Vector2(2.5,-3+sin(t*30)*0.7)
			elif p>=6.2:at=Vector2(4.5,-5)
			return at if k==0 else at+Vector2(0.5,1.5)
		"eat":
			if k==1:return rest
			return Vector2(4,-0.5).lerp(Vector2(-1.6,-4.6),smoothstep(0.15,0.45,fposmod(t,1.6)/1.6)*(1-smoothstep(0.65,0.95,fposmod(t,1.6)/1.6)))
		"drink":
			var up=smoothstep(0.25,0.55,fposmod(t,2.4)/2.4)*(1-smoothstep(0.75,0.95,fposmod(t,2.4)/2.4))
			return Vector2(5.5,3.5).lerp(Vector2(-0.5,-4),up)+Vector2(k,0)
		"wash":return Vector2(3.5+cos(t*9+k*PI)*2.2,-1+sin(t*9+k*PI)*2.6)
		"shelter":return Vector2(0.5,-5.8) if k==0 else Vector2(3.5,-5.4)
		"stretch":
			var open=smoothstep(0,1.2,fposmod(t,7.0))
			return rest.lerp(Vector2(2.5 if k==0 else -2.5,-5.6),open)
		"yawn":return Vector2(-1.2,-4.6) if k==0 else Vector2(-2.5,-5.0*absf(sin(t*0.9)))
		"wave":return Vector2(3.5+sin(t*11)*2.0,-4.8) if k==0 else rest
		"juggle":return Vector2((4.0 if k==0 else 5.0)+sin(t*9+k*PI)*1.2,1.2+cos(t*9+k*PI)*1.2)
		"dance":
			var beat=sin(t*5.2+k*PI)
			return Vector2((3.5 if k==0 else -3.5)+cos(t*5.2)*1.2,-1.0-4.0*maxf(beat,0))
		"gaze":return Vector2(-2.5,2.5) if k==0 else Vector2(1.5,3)
		"kick":return Vector2(-3,1) if k==0 else Vector2(3.5,-1)
		"flower":
			var p=fposmod(t,7.0)
			if k==1:return rest
			return Vector2(5,4.5) if p<2.6 else Vector2(0.5,-4)
		"hop":return Vector2(2.5 if k==0 else -2.5,-4.5 if fposmod(t,0.7)<0.45 else 1.0)
	return rest

# Tronco e cabeça: inclinação, agachamento, cabeceio e altura do salto.
static func body(name:String,t:float)->Dictionary:
	var out={"lean":0.0,"drop":0.0,"nod":0.0,"lift":0.0}
	match name:
		"fish":
			var p=fposmod(t,8.0)
			if p<0.8:out.lean=-0.12
			elif p<1.1:out.lean=0.18
			elif p>=5.0 and p<6.2:out.lean=-0.22
		"eat":out.nod=absf(sin(t*14))*0.8 if fposmod(t,1.6)>1.0 else 0.0
		"drink":
			out.drop=4.0
			out.lean=0.22
			out.nod=-1.0 if fposmod(t,2.4)>1.3 else 0.8
		"wash":
			out.drop=2.0
			out.lean=0.08+sin(t*9)*0.03
		"shelter":
			out.lean=0.1
			out.nod=1.0
		"stretch":
			out.lean=-0.1*smoothstep(0,1.2,fposmod(t,7.0))
			out.nod=-1.0
		"yawn":
			out.lean=-0.07
			out.nod=-1.2*absf(sin(t*0.9))
		"wave":out.lean=0.05
		"juggle":out.nod=-0.8
		"dance":
			out.lean=sin(t*2.6)*0.16
			out.lift=absf(sin(t*5.2))*1.6
		"gaze":out.nod=-1.6
		"kick":out.lean=-0.12 if fposmod(t,1.8)<0.4 else 0.02
		"flower":
			if fposmod(t,7.0)<2.6:
				out.drop=5.0
				out.lean=0.28
		"hop":
			# Salto de verdade: sobe e desce em parábola.
			var u=fposmod(t,0.7)
			if u<0.45:out.lift=maxf(0,G*1.6*u*(0.45-u)*0.5)
			else:out.drop=2.0
	return out

static func px(c:CanvasItem,p:Vector2,col:Color,w:=1.0,h:=1.0):
	c.draw_rect(Rect2(p.round(),Vector2(w,h)),col)

# Gotas, migalhas e pedrinhas: saem com velocidade e caem.
static func fall(c:CanvasItem,from:Vector2,age:float,vel:Vector2,col:Color,floor_y:=0.0):
	if age<0:return
	var p=from+vel*age+Vector2(0,0.5*G*age*age)
	if p.y<=floor_y:px(c,p,col)

# O que aparece em volta do corpo. a e b são as duas mãos.
static func props(c:CanvasItem,name:String,t:float,a:Vector2,b:Vector2):
	var water=Color("aee8f7")
	match name:
		"fish":
			var p=fposmod(t,8.0)
			var angle=-0.75
			if p<0.8:angle=lerpf(-0.75,-2.5,smoothstep(0,0.8,p))
			elif p<1.1:angle=lerpf(-2.5,-0.5,(p-0.8)/0.3)
			elif p>=5.0 and p<6.2:angle=-1.25
			var tip=a+Vector2.from_angle(angle)*15
			var bend=Vector2(2.5,2.0) if p>=5.0 and p<6.2 else Vector2.ZERO
			c.draw_polyline(PackedVector2Array([a-Vector2.from_angle(angle)*2,a.lerp(tip,0.6)-bend*0.4,tip+bend]),Color("8a5a2c"),1.2)
			var float_at=Vector2(30,-1+sin(t*2.3)*0.8)
			if p>=5.0 and p<6.2:float_at.y+=2.0+sin(t*24)
			if p<0.9:return
			if p<1.5:float_at=(tip+bend).lerp(float_at,(p-0.9)/0.6)+Vector2(0,-sin((p-0.9)/0.6*PI)*9)
			if p<6.2:
				c.draw_line(tip+bend,float_at,Color(1,1,1,0.7),0.5)
				px(c,float_at-Vector2(1,1),Color("e2523a"),2,2)
				if p>=5.0:
					for j in 5:fall(c,Vector2(30,-1),fposmod(t+j*0.13,0.45),Vector2((j-2)*9,-26),water,1.0)
			else:
				# O peixe sai da água em arco e vem parar na mão.
				var u=clampf((p-6.2)/0.6,0,1)
				var at=Vector2(30,-1).lerp(a+Vector2(2,3),u)+Vector2(0,-4.0*14*u*(1-u))
				var flap=sin(t*26)*1.0
				c.draw_line(tip,at,Color(1,1,1,0.7),0.5)
				px(c,at+Vector2(-2,-1),Color("9fb7c9"),5,3)
				px(c,at+Vector2(-4,-1+flap),Color("6d8598"),2,2)
				px(c,at+Vector2(1,-1),Color("1f2a33"))
				for j in 4:fall(c,at,fposmod(t+j*0.11,0.4),Vector2((j-1.5)*7,-8),water,1.0)
		"eat":
			var left=1.0-clampf(fposmod(t,8.0)/8.0,0,0.7)
			c.draw_circle(a+Vector2(1,-1),1.0+1.8*left,Color("d94330"))
			px(c,a+Vector2(1,-4),Color("a9d456"),2,1)
			var bite=fposmod(t,1.6)-0.85
			for j in 4:fall(c,Vector2(2,-17),bite-j*0.03,Vector2(-5+j*4,-10-j*3),Color("f0b070"))
		"drink":
			var u=fposmod(t,2.4)
			px(c,a+Vector2(-1,-1),water,3,1)
			for j in 4:fall(c,a,fposmod(u+j*0.14,0.55),Vector2(-3+j*2,0),water)
		"wash":
			for j in 6:
				var u=fposmod(t*0.7+j/6.0,1)
				c.draw_arc((a+b)*0.5+Vector2(sin(j*2.4+t)*5,-u*10),0.8+u*1.2,0,TAU,8,Color(1,1,1,1-u),0.6)
				fall(c,(a+b)*0.5,fposmod(t+j*0.09,0.5),Vector2((j-2.5)*6,-6),water)
		"shelter":
			for j in 5:fall(c,a.lerp(b,j/4.0)+Vector2(0,-2),fposmod(t+j*0.17,0.5),Vector2((j-2)*11,-14),water)
		"yawn":
			if sin(t*0.9)>0.4 or sin(t*0.9)<-0.4:px(c,Vector2(1,-18),Color("2a1b24"),2,2)
		"juggle":
			for j in 3:
				var u=fposmod(t*1.15+j/3.0,1.0)
				var back=u>0.5
				var v=fposmod(u*2,1.0)
				var from=b if back else a
				var to=a if back else b
				var at=from.lerp(to,v)+Vector2(0,-4.0*(4.0 if back else 13.0)*v*(1-v))
				px(c,at-Vector2(1,1),[Color("e2523a"),Color("f2c14e"),Color("57a7e0")][j],3,3)
		"dance":
			for j in 2:
				var u=fposmod(t*0.55+j*0.5,1)
				var at=Vector2(-8+16*j+sin(u*7)*3,-24-u*14)
				var col=Color(1,0.93,0.6,1-u)
				px(c,at,col,2,2)
				px(c,at+Vector2(1,-4),col,1,4)
		"gaze":
			for j in 3:
				if fposmod(t*1.3+j*0.33,1)<0.55:
					var at=Vector2(2+j*7,-37-(j%2)*4)
					px(c,at+Vector2(-1,0),Color("fff2b0"),3,1)
					px(c,at+Vector2(0,-1),Color("fff2b0"),1,3)
		"kick":
			# Pedrinha chutada: voa, quica perdendo força e para.
			var u=fposmod(t,1.8)-0.4
			var at=Vector2(6,-1)
			if u>0:
				var v=Vector2(34,-38)
				for bounce in 3:
					var air=-2*v.y/G
					if u<=air:
						at+=v*u+Vector2(0,0.5*G*u*u)
						break
					at.x+=v.x*air
					u-=air
					v*=0.5
					v.y=-absf(v.y)
			px(c,at-Vector2(1,1),Color("8d8f94"),2,2)
		"flower":
			var at=a if fposmod(t,7.0)>=2.6 else Vector2(10,-1)
			px(c,at+Vector2(0,-1),Color("4f9a44"),1,4)
			for d in [Vector2(-1,-2),Vector2(1,-2),Vector2(0,-3),Vector2(0,-1)]:px(c,at+d,Color("f27bb0"))
			px(c,at+Vector2(0,-2),Color("ffd34d"))
