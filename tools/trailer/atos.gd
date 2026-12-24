extends "palco.gd"
# As cenas, na ordem do filme. Elenco: moradores comuns do jogo.
# m1 Flora (flor no cabelo) · h2 o marido, ruivo de barba · m6 quem manda no bando (chapéu) · h6 e m8 os do bando
# m3 a amiga que trai · h1, m4, h4, m7, m5 vizinhos
const NOITE=Color(0.36,0.42,0.66)
const AURORA=Color(0.80,0.66,0.74)
const DIA=Color(1,1,0.97)
const POENTE=Color(1.0,0.76,0.62)
const GRAMA=Color("4f9450")
const TERRA=Color("a87c50")

func montes(cor0,cor1,cor2,b=0.0):
	# Presos ao chão: o deslocamento lateral é menor que o da cena, o horizonte é o mesmo.
	var y=gy-10-b
	for q in [["serra0",y-1,0.15,cor0,0.55,0],["serra1",y,0.25,cor1,0.5,60],["mata0",y+1,0.4,cor2,0.55,20]]:
		var base=at(0,q[1]).y
		var im=image(q[0])
		var s=S(0.4)*q[4]
		var w=im.get_width()*s
		var x=fposmod(q[5]*s-cam.x*q[2]*U-W/2,w)-w
		while x<W:
			c.draw_texture_rect(im,Rect2(x,base-im.get_height()*s,w+1,im.get_height()*s),false,q[3])
			x+=w

# ===== 1. fogueira: a câmera desce das estrelas pela fumaça até o acampamento =====
func move_fogueira():
	var u=io(t/1.0) # a câmera assenta antes da legenda
	cam=Vector2(p(0,2),lerpf(p(-52,-60),0,u))
	zm=p(1.12,0.88)
	tint=NOITE.lerp(AURORA,io(t/D))
	lampada=Vector3(p(8,10),0,0.45)

func draw_fogueira(i):
	var fx=p(8.0,10.0)
	var fl=0.9+0.07*sin(T*11)+0.05*sin(T*23)
	match i:
		0:
			sky("ceu_noite")
			sky("ceu_aurora",io(t/D)*0.9)
			stars(1-0.6*io(t/D),150,0.8)
			montes(Color("4b4a78"),Color("35365f"),Color("26304a"))
			chao(GRAMA,16)
		1:light(fx,gy-4,70,Color(1,0.45,0.15,0.5*fl))
		2:
			var quente=tint.lerp(Color(1.05,0.8,0.6),0.45*fl)
			if not V:
				arvore(1,-114,gy-4)
				arvore(2,100,gy-4)
			L("hut",p(-62,-50),gy-1,{"reg":"casa","sombra":true,"cor":quente})
			fumaca(fx,gy-12,{"alto":95,"n":16,"a":0.42})
			L("campfire",fx,gy+2,{"k":0.75,"cor":Color.WHITE,"reg":"objeto","id":"fogueira"})
			fogo(fx,gy-1,0.62,1)
			var pe=io((t-D*0.62)/0.5)
			L("stump",p(-18,-15),gy+1,{"k":0.6,"cor":quente})
			gente("h2",p(-18,-15),gy+1,{"face":1,"senta":1-pe,"cor":quente,"mao":Vector2(8,-11).lerp(Vector2(6,-14),pe),"olha":0.06*sin(t*1.7),"grupo":"toco"})
			# Flora põe lenha: o braço vai e volta, e o fogo responde.
			var poe=sin(clampf((t-D*0.40)/0.8,0,1)*PI)
			gente("m1",p(37,36),gy+1,{"face":-1,"inclina":0.10*poe,"baixa":1.5*poe,"mao":Vector2(6,-10).lerp(Vector2(11,-8),poe),"mao2":Vector2(5,-9).lerp(Vector2(10,-7),poe),"cor":quente})
		3:
			light(fx,gy-5,22,Color(1,0.6,0.22,0.6*fl))
			for j in 16:
				var u=fposmod(rnd(j+20)+T*(0.3+rnd(j+21)*0.3),1)
				dot(at(fx+sin(T*1.4+j*2)*5*u+(rnd(j+22)-0.5)*7+u*10,gy-6-u*60),6*(1-u*0.5),Color(1,0.75-0.3*u,0.25,1-u))
		4:fade(1-io(t/0.7))

# ===== 2 e 3. o machado desce no último quadro; no primeiro do plano seguinte o martelo já bate =====
func move_machado():
	zm=p(1.75,1.35)
	cam=Vector2(p(10,8),p(4,4))
	tint=AURORA.lerp(DIA,0.6)
	sol=Vector2(-0.7,0.22)
	sol_a=0.35
	var hit=fposmod(t-D,beat*2)
	shake=Vector2(0,5)*pulse(hit,0,0.05)*float(t>0.2)

func draw_machado(i):
	var cada=beat*2
	match i:
		0:
			sky("ceu_aurora")
			sky("ceu_dia",0.75)
			clouds(Color(1,0.92,0.86,0.6))
			montes(Color("9aa6c0"),Color("7d95a8"),Color("6f9a86"))
			chao(GRAMA,16)
		2:
			var g=golpe(D,cada,4)
			var hit=fposmod(t-D,cada)
			var mx=p(-6.0,-10.0)
			if not V:arvore(3,-66,gy-5)
			arvore(5,mx+26,gy,{"k":p(1.45,1.15),"treme":0.02*exp(-hit*7)*sin(hit*46)})
			# o talho no tronco cresce a cada golpe
			var golpes=floor((t-D)/cada+1.0+D/cada)
			quad(mx+17.6,gy-11,1.5+golpes*1.1,2.2,Color("f0c98a"))
			quad(mx+17.6,gy-11,1.5+golpes*1.1,0.7,Color("6b3f28"))
			gente("h2",mx,gy,{"face":1,"mao":g[0],"mao2":g[1],"ang":g[2],"item":"machado","inclina":0.02+0.13*g[3],"baixa":2*g[3],"base":1})
			lascas(mx+18,gy-10,hit,10,Color("f0c98a"),0.8)
			for j in 7:
				var u=fposmod(rnd(j+50)+T*0.32,1)
				dot(at(mx+8+rnd(j+51)*44+sin(u*8+j)*4,gy-60+u*62),7,Color(Color("7fb757"),1-u*u))
		3:light(p(-60,-50),-30,70,Color(1,0.8,0.45,0.22))

func move_estaca():
	move_machado()
	var hit=fposmod(t,beat*2)
	shake=Vector2(0,5)*pulse(hit,0,0.05)
	cam=Vector2(p(10,8)+p(6,3)*io(t/D),p(4,4))
	zm=lerpf(p(1.75,1.35),p(1.45,1.2),io(t/D))

func draw_estaca(i):
	var mx=p(-6.0,-10.0)
	match i:
		0:
			sky("ceu_dia")
			clouds(Color(1,0.96,0.92,0.7))
			montes(Color("a9bccb"),Color("88a9b4"),Color("7cab8c"))
			chao(GRAMA,16)
		2:
			var g=golpe(0,beat*2,4)
			var hit=fposmod(t,beat*2)
			# a armação da cabana, atrás
			var bx=mx+42
			for q in [[bx-14,24],[bx+2,24],[bx+18,24]]:quad(q[0],gy-6-q[1],3,q[1],Color("6b3f28")*tint)
			quad(bx-17,gy-33,41,3,Color("9a6238")*tint)
			quad(bx-17,gy-33,41,1,Color("c98a4c")*tint)
			var h=9.0-1.1*floor(t/(beat*2))
			quad(mx+16.6,gy-h,4,h,Color("6b3f28")*tint)
			quad(mx+17.3,gy-h,2.4,h,Color("b5713f")*tint)
			reg("objeto","estaca",Rect2(at(mx+16.6,gy-h),Vector2(4,h)*S()),{"grupo":"obra"})
			gente("m1",mx,gy,{"face":1,"mao":g[0],"mao2":g[1],"ang":g[2],"item":"martelo","inclina":0.02+0.12*g[3],"baixa":1.6*g[3],"base":1,"grupo":"obra"})
			poeira(mx+18.6,gy,hit,6,Color(0.86,0.74,0.55),0.45,0.5)
			# o marido chega com a tora que acabou de cortar
			var a=anda(p(108,74),p(58,36),-0.5,D*0.94)
			gente("h2",a[0],gy+p(3,8),{"face":-1,"rumo":-1,"go":a[1],"mao":Vector2(7,-9),"mao2":Vector2(-7,-9),"item":"tora","item_em":Vector2(0,-10),"livre":true})
		3:light(p(-60,-50),-30,70,Color(1,0.85,0.5,0.18))

# ===== 4. o lote: a mesma casa no mesmo lugar; a fumaça da fogueira vira a da chaminé =====
const ETAPAS=["hut","depot","house","casa_tijolo"]
func passo_lote():return D/4.0

func hora_lote():return clampf(t/D,0,1)*3.0

func move_lote():
	var h=hora_lote()
	zm=lerpf(p(1.2,0.98),p(1.08,0.88),io(t/D))
	cam=Vector2(p(0,2),p(0,2))
	tint=[DIA,DIA,POENTE,NOITE.lerp(Color.WHITE,0.12),NOITE][int(h)].lerp([DIA,POENTE,NOITE.lerp(Color.WHITE,0.12),NOITE][mini(int(h),3)],smoothstep(0.3,0.9,h-int(h)))
	var arco=ate(h,0,2.4)
	sol=Vector2(lerpf(1.1,-1.3,arco),0.2)
	sol_a=0.38*(1-smoothstep(2.1,2.6,h))
	var e=fposmod(t,passo_lote())
	shake=Vector2(0,5)*pulse(e,0,0.07)*float(t>0.3)

func draw_lote(i):
	var h=hora_lote()
	var et=mini(int(t/passo_lote()),3)
	var e=t-et*passo_lote()
	var luz=smoothstep(2.3,2.9,h)
	match i:
		0:
			sky("ceu_dia")
			sky("ceu_tarde",smoothstep(1.2,1.9,h))
			sky("ceu_noite",smoothstep(2.1,2.8,h))
			stars(smoothstep(2.3,2.9,h))
			var arco=ate(h,0,2.3)
			disc(lerpf(-100,100,arco)*p(1,0.55),gy-20-sin(arco*PI)*p(62,74),44,Color("fffbe0"),Color("ffc95e"))
			clouds(Color(1,0.95,0.9,0.55*(1-0.7*luz))*Color(tint.r,tint.g,tint.b,1))
			montes(Color(0.66,0.74,0.82)*tint,Color(0.52,0.66,0.72)*tint,Color(0.7,0.86,0.78)*tint)
			chao(GRAMA,16)
		2:
			if not V:
				arvore(3,-100,gy-5)
				moinho(97,gy-8,1.0,0.94)
			var x0=[-14.0,-15.0,0.0,0.0][et]
			var q=back(e/0.28) if et>0 else 1.0
			var w=exp(-e*8)*sin(e*30) if et>0 else 0.0
			var casa_y=gy-5
			# fumaça na mesma coluna: fogo, fogo, chaminé, chaminé
			if et<2:
				fumaca(24,gy-9,{"alto":70})
				L("campfire",24,gy+1,{"k":0.5,"reg":"objeto","id":"fogueira","cor":Color.WHITE})
				fogo(24,gy-1,0.4,1)
			casa(ETAPAS[et],x0,casa_y,{"sq":Vector2(1+0.10*w,q*(1-0.12*w)),"luz":luz})
			if et>=2:fumaca(x0+[0,0,20.0,21.5][et],casa_y-[0,0,56.0,65.0][et]*q,{"alto":60})
			# andaime na meia batida antes de cada troca
			var falta=passo_lote()-e
			if et<3 and falta<beat*0.9:
				for k in 3 if et>0 else 2:
					var a=ate(beat*0.9-falta,k*0.05,k*0.05+0.1)
					L("andaime",x0-(24 if et>0 else 12)+k*24,casa_y-1,{"cor":Color(tint.r,tint.g,tint.b,a),"sq":Vector2(1,back(a))})
			poeira(0,casa_y+1,e-0.02 if et>0 else -1.0,14,Color(0.93,0.84,0.66),2.0,0.7)
			if et>0:lascas(0,casa_y-18,e-0.02,16,Color("e0a05a"),1.8)
			var m=golpe(passo_lote()*et,beat*0.5 if V else beat)
			var acaba=smoothstep(2.5,2.8,h)
			if acaba<0.5:
				gente("m1",p(-57,-55),gy+2,{"face":1,"mao":m[0],"mao2":m[1],"ang":m[2],"item":"martelo","inclina":0.10*m[3],"baixa":1.3*m[3],"base":1})
				if et<2:L("stump",38,gy+4,{"k":0.5,"reg":"objeto","id":"toco","grupo":"obra"})
				gente("h2",p(57,54),gy+2,{"grupo":"obra","face":-1,"mao":m[0],"mao2":m[1],"ang":m[2],"item":"martelo","inclina":0.10*m[3],"baixa":1.3*m[3],"base":1})
			else:
				# à noite param e olham a casa acesa
				gente("m1",p(-57,-55),gy+2,{"face":1,"nod":-0.6,"olha":0.05,"cor":tint.lerp(Color(1,0.8,0.6),0.35)})
				gente("h2",p(57,54),gy+2,{"face":-1,"nod":-0.6,"olha":0.05,"cor":tint.lerp(Color(1,0.8,0.6),0.35)})
		3:
			if et==3:
				for q in [-15,15]:light(q,gy-27,17,Color(1,0.62,0.22,0.55*luz))
				light(0,gy+4,44,Color(1,0.55,0.2,0.20*luz))
			elif et<2:light(24,gy-4,20,Color(1,0.5,0.16,0.35))

# ===== 6. mercado: a moeda escapa do balcão e cai =====
func move_mercado():
	var u=t/D
	var q=io(ate(u,0.42,0.95))
	zm=lerpf(p(1.22,0.95),2.8,q)
	fecha=u>0.5
	var m=moeda_mercado()
	cam=Vector2(p(4,2),0).lerp(m,q)
	tint=DIA
	sol=Vector2(-0.6,0.2)
	sol_a=0.35

func moeda_mercado():
	var u=t/D
	var borda=p(30.0,27.0)
	var topo=gy-18.5
	if u<0.34:return Vector2(borda+8,topo-3)
	if u<0.58:return Vector2(lerpf(borda+8,borda,ate(u,0.34,0.40))-26*io(ate(u,0.40,0.58)),topo)
	var v=ate(u,0.58,1.0)
	# rola de volta, passa da borda e cai devagar, já fora do balcão
	var a=ate(v,0,0.42)
	var b=ate(v,0.42,1)
	return Vector2(borda-26+28*io(a)+2*b,topo+13*b*b)

func draw_mercado(i):
	var u=t/D
	match i:
		0:
			sky("ceu_dia")
			clouds(Color(1,0.96,0.92,0.7))
			montes(Color("a9bccb"),Color("88a9b4"),Color("7cab8c"))
			chao(GRAMA,16)
			trilha_de_terra(gy-3,12,TERRA)
		2:
			var bx=p(-6.0,-8.0)
			if not V:
				casa("house",-90,gy-6)
				arvore(0,98,gy-6)
			gente("m4",bx,gy-6,{"face":1,"mao":Vector2(9,-14).lerp(Vector2(11,-15),sin(t*3)*0.5+0.5) if u<0.5 else Vector2(10,-18),"grupo":"banca","nod":0.4*sin(t*2.2),"olha":0.08*io(ate(u,0.5,0.62))})
			L("banca",bx,gy+1,{"reg":"objeto","grupo":"banca","sombra":true})
			for k in 5:
				var n=["ico_fruta","ico_peixe","ico_couro","ico_fruta","ico_osso"][k]
				if k<4:L(n,bx-27+k*11,gy-18,{"k":7.0/image(n).get_width()})
			var m=moeda_mercado()
			var paga=ate(u,0.12,0.30)
			var volta=io(ate(u,0.36,0.5))
			var hx=p(52.0,48.0)
			var mao=Vector2(5,-9).lerp(Vector2(hx-(m.x if u<0.36 else p(38.0,35.0)),-20),io(paga)*(1-volta))
			gente("m1",hx,gy,{"face":-1,"mao":mao,"inclina":0.06*paga*(1-volta),"nod":0.9*volta,"olha":0.08*volta,"grupo":"banca"})
			if u>0.12:
				var giro=absf(cos(t*9)) if u>0.36 else 1.0
				var y=lerpf(gy-12,m.y,io(paga)) if u<0.34 else m.y
				var x=lerpf(hx-6,m.x,io(paga)) if u<0.34 else m.x
				L("moeda",x,y+2.5,{"k":0.25,"cor":Color.WHITE,"sq":Vector2(maxf(giro,0.2),1)})
		3:
			var m=moeda_mercado()
			if u>0.36:light(m.x,m.y,7,Color(1,0.8,0.35,0.5))

# ===== 7. cofre: a mesma moeda entra no cofre de quem manda =====
func cofre_x():return p(42.0,38.0)
func move_cofre():
	gy=p(34.0,56.0)
	var q=io(ate(t,p(0.2,0.15),p(0.75,0.65)))
	zm=lerpf(2.8,p(1.16,0.92),q)
	cam=Vector2(cofre_x(),gy-30).lerp(Vector2(p(0,2),0),q)
	tint=Color(0.80,0.62,0.56)
	fecha=t<1.4
	lampada=Vector3(p(-4,-6),0,0.4)

func moeda_cofre():
	# chega caindo no centro do quadro, como saiu do plano anterior
	var u=ate(t,0,0.62)
	return Vector2(cofre_x(),lerpf(gy-30,gy-14,u*u))

func draw_cofre(i):
	var tl=0.94+0.05*sin(T*9)
	var lx=p(-4.0,-6.0)
	match i:
		0:
			fade(1,Color("1b1118"))
			var y0=at(0,gy-14).y
			for k in range(-22,22):
				var x=k*10.0
				quad(x,gy-240,9.4,226,(Color("4a2c26") if k%2 else Color("432720")))
				quad(x+9.4,gy-240,0.6,226,Color("241519"))
			c.draw_rect(Rect2(0,y0,W,H),Color("37211f"))
			for k in 9:quad(-200,gy-14+k*k*1.4,400,0.7,Color("241519"))
			quad(-200,gy-16,400,2.4,Color("2a181a"))
		1:light(lx,gy-58,96,Color(1,0.55,0.22,0.42*tl))
		2:
			# lampião do teto
			quad(lx-0.4,gy-240,0.8,172,Color("1a1014"))
			quad(lx-5,gy-68,10,2.4,Color("3a2a26"))
			quad(lx-3.4,gy-65.6,6.8,6.4,Color("ffd27a"))
			quad(lx-1.6,gy-64,3.2,4,Color("fff7d0"))
			var mx=p(-34.0,-36.0)
			var manda=io(ate(t/D,0.70,0.84))
			gente("m6",mx+8,gy-20,{"face":1,"nod":0.5*(1-manda),"mao":Vector2(7,-13).lerp(Vector2(13,-17),manda),"grupo":"mesa","inclina":0.05*manda})
			L("mesa",mx,gy,{"reg":"objeto","id":"mesa","grupo":"mesa"})
			# pilha de moedas na mesa, contadas uma a uma
			for k in 5:
				var n=1+(k*7)%4
				for j in n:quad(mx-33+k*7,gy-31-j*1.6,5,1.4,Color("ffce5c") if j%2 else Color("e0a03c"))
			var cx=cofre_x()
			L("cofre_tampa",cx,gy-23,{"cor":tint})
			for j in 26:
				var x=cx-23+rnd(j+5)*42
				quad(x,gy-24-rnd(j+6)*3.5-6*exp(-pow((x-cx)/14,2)),4,1.8,[Color("ffce5c"),Color("e0a03c"),Color("ffdc7e")][j%3])
			var m=moeda_cofre()
			if t<0.62:L("moeda",m.x,m.y+2.5,{"k":0.25,"cor":Color.WHITE,"sq":Vector2(maxf(absf(cos((t+D)*9)),0.2),1)})
			L("cofre_frente",cx,gy,{"reg":"objeto","id":"cofre","sombra":true})
			if t>0.62:
				for j in 7:
					var e=t-0.62
					if e<0.6:
						var a=-PI*(j+0.5)/7
						dot(at(cx+cos(a)*e*34,gy-28+sin(a)*e*46+e*e*90),0.0 if e>0.55 else 9,Color("ffdc7e"))
			if not V:
				var ouve=manda
				gente("h6",-88,gy-2,{"face":1,"nod":-0.3*ouve,"mao":Vector2(5,-9),"mao2":Vector2(-5,-9)})
				gente("m8",86,gy-2,{"face":-1,"nod":-0.3*ouve,"mao":Vector2(5,-9),"mao2":Vector2(-5,-9)})
		3:
			light(lx,gy-62,16,Color(1,0.75,0.4,0.6*tl))
			light(cofre_x(),gy-25,20,Color(1,0.7,0.25,0.22+0.35*pulse(t,0.62,0.3)))
		4:pass

# ===== 8. tributo =====
func move_tributo():
	zm=lerpf(p(1.12,0.90),p(1.22,0.96),io(t/D))
	cam=Vector2(p(4,3),0)
	tint=POENTE
	sol=Vector2(-1.2,0.2)
	sol_a=0.42

func draw_tributo(i):
	var u=t/D
	match i:
		0:
			sky("ceu_tarde")
			disc(p(70,40),gy-30,56,Color("fff3c2"),Color("ffb04c"))
			clouds(Color(1,0.75,0.6,0.5))
			montes(Color("b07a86"),Color("8a5c78"),Color("7a5a62"))
			chao(GRAMA,16)
			trilha_de_terra(gy-3,12,TERRA)
		1:light(p(70,40),gy-30,70,Color(1,0.55,0.25,0.35),0.15)
		2:
			var hx=p(-66.0,-41.0)
			casa("casa_tijolo",hx,gy-5,{"luz":0.8})
			fumaca(hx+21.5,gy-70,{"alto":50,"a":0.35})
			var mx=p(-12.0,8.0)
			var da=io(ate(u,0.50,0.62))
			var solta=io(ate(u,0.70,0.80))
			var ax=anda(p(96,86),p(14,33),-0.2,D*0.44)
			var bx=anda(p(124,110),p(42,56),-0.2,D*0.47)
			gente("h2",mx,gy,{"face":1,"nod":1.2*da,"inclina":0.05*da,"mao":Vector2(5,-9).lerp(Vector2(p(12,12),-12),da*(1-solta)),"item":"saco","nome":"h2"} if u<0.66 else {"face":1,"nod":1.6,"mao":Vector2(5,-9).lerp(Vector2(12,-12),1-solta)})
			var pega=io(ate(u,0.52,0.64))
			var joga=ate(u,0.80,0.98)
			var o={"face":-1,"rumo":-1,"go":ax[1],"livre":ax[1]>0}
			if ax[1]<=0.05:
				o.mao=Vector2(5,-9).lerp(Vector2(11,-13),pega)
				if u>=0.66:o.item="saco"
				if u>=0.80:o.mao=Vector2(9,-14-1.5*sin(joga*PI*2))
			gente("h6",ax[0],gy,o)
			gente("m8",bx[0],gy+1,{"face":-1,"rumo":-1,"go":bx[1],"livre":bx[1]>0,"olha":0.05})
		3:light(p(-66,-41),gy-26,34,Color(1,0.6,0.25,0.18))

# ===== 10. boato: o mesmo balão passa de boca em boca e muda no caminho =====
func roda():return p([-78.0,-30.0,18.0,66.0],[-50.0,-8.0,34.0])
func move_boato():
	zm=p(1.22,0.98)
	cam=Vector2(lerpf(p(-6,-2),p(4,2),io(t/D)),p(0,0))
	tint=NOITE.lerp(POENTE,0.62)
	sol_a=0.0

func draw_boato(i):
	var r=roda()
	var n=r.size()
	var passo=D/n
	var k=mini(int(t/passo),n-1)
	var e=t-k*passo
	match i:
		0:
			sky("ceu_tarde")
			sky("ceu_noite",0.7)
			stars(0.6)
			montes(Color("5a4a74"),Color("43406a"),Color("33405a"))
			chao(GRAMA,16)
			trilha_de_terra(gy-3,12,TERRA)
		2:
			var ids=p(["h1","m4","h4","m3"],["h1","h4","m3"])
			for j in n:
				var fala=1.0 if j==k else 0.0
				var ouve=1.0 if j==k+1 else 0.0
				var o={"face":1 if j<=k and j<n-1 else -1}
				var g=sin(t*9)*0.5+0.5
				if fala>0 and j<n-1:
					o.mao=Vector2(8,-13).lerp(Vector2(10,-16),g)
					o.inclina=0.07*io(e/0.25)
				elif ouve>0:
					o.inclina=0.05*io(e/0.3)
					o.nod=0.5*maxf(0,sin(t*7))
				elif j<k:
					o.mao=Vector2(3,-17)
				gente(ids[j],r[j],gy,o)
			var de=r[k]
			var pra=r[mini(k+1,n-1)]
			var salto=io(ate(e,passo*0.66,passo)) if k<n-1 else 0.0
			var bx=lerpf(de,pra,salto)
			var by=gy-32-sin(salto*PI)*9
			var tam=1.0+0.16*k+0.16*salto
			var ico=["ico_moeda","ico_faca","ico_faca","ico_faca"][k] if not V else ["ico_moeda","ico_faca","ico_faca"][k]
			balao(bx,by,ico,(back(t/0.25) if k==0 else 1.0)*tam,{"fundo":Color("fff4d9").lerp(Color("f0a08a"),clampf((k+salto)/(n-1),0,1))})
		3:light(p(-6,-4),gy-10,90,Color(1,0.5,0.3,0.10))

# ===== 11. traição: a amiga entrega onde ele mora =====
func move_traicao():
	zm=lerpf(p(1.22,0.98),p(1.32,1.02),io(t/D))
	cam=Vector2(p(4,2),0)
	tint=NOITE.lerp(Color.WHITE,0.08)
	lampada=Vector3(vitima_x()+8,0,0.3)
	acesa=1.0

func vitima_x():
	return anda(p(-128,-92),p(-34,-34),0.0,D*1.12)[0]

func draw_traicao(i):
	var u=t/D
	var bx=p(26.0,10.0)
	var mx=p(66.0,34.0)
	match i:
		0:
			sky("ceu_noite")
			stars(1)
			montes(Color("34406a"),Color("29345a"),Color("22304a"))
			chao(GRAMA,16)
			trilha_de_terra(gy-3,12,TERRA)
		2:
			if not V:arvore(0,112,gy-6)
			var vem=1-io(ate(u,0.0,0.12))
			var fala=ate(u,0.10,0.42)
			var passa=io(ate(u,0.30,0.46))
			var paga=io(ate(u,0.55,0.66))
			var recebe=io(ate(u,0.60,0.70))
			var am={"face":-1,"inclina":0.08*sin(clampf(fala,0,1)*PI)}
			am.mao=Vector2(5,-9).lerp(Vector2(9,-15),sin(clampf(fala,0,1)*PI)).lerp(Vector2(11,-12),recebe)
			if u>0.72:
				am.item="saco"
				am.nod=1.4*io(ate(u,0.72,0.86))
			gente("m3",mx,gy,am)
			var b={"face":1,"nod":0.4*sin(ate(u,0.42,0.56)*PI*2)}
			if u>0.46:
				b.mao=Vector2(5,-9).lerp(Vector2(12,-12),paga*(1-io(ate(u,0.74,0.84))))
				if u<=0.72:b.item="saco"
			if u>0.84:b.face=-1
			gente("m6",bx,gy,b)
			balao(lerpf(mx,bx,passa),gy-32-sin(passa*PI)*6,"casa_tijolo" if u>0.08 else "ico_faca",(1.48 if not V else 1.32)*(1-io(ate(u,0.50,0.58))),{"fundo":Color("f0a08a") if u<0.08 else Color("fff4d9")})
			var a=anda(p(-128,-92),p(-34,-34),0.0,D*1.12)
			gente("h2",a[0],gy+1,{"face":1,"go":a[1],"mao":Vector2(9,-14),"item":"lanterna","livre":a[0]<p(-80,-52),"cor":tint.lerp(Color(1.05,0.85,0.66),0.7)})
		3:
			var x=vitima_x()+9
			light(x,gy-9,34,Color(1,0.6,0.24,0.55+0.03*sin(T*17)))
			light(x,gy-9,9,Color(1,0.85,0.5,0.6))

# ===== 12. lampião: a sombra que não é dele =====
func luz_lampiao():
	var apaga=D*(4.0/5.0 if not V else 0.75)
	if t>=apaga:return 0.0
	var f=1.0
	if t>apaga-0.7:f=0.55+0.45*absf(sin(t*23)*cos(t*13))
	return f

func move_lampiao():
	zm=lerpf(p(1.32,1.02),p(1.7,1.35),io(t/D))
	acesa=luz_lampiao()
	var a=anda(p(-34,-34),p(-4,-6),-0.4,D*0.42)
	cam=Vector2(lerpf(p(4,2),p(2,0),io(t/D)),p(4,4)*io(t/D))
	tint=NOITE*Color(0.55,0.55,0.62)
	lampada=null

func draw_lampiao(i):
	var f=luz_lampiao()
	var a=anda(p(-34,-34),p(-4,-6),-0.4,D*0.42)
	var x=a[0]
	var lx=x+9
	match i:
		0:
			sky("ceu_noite")
			stars(0.7)
			montes(Color("232c4c"),Color("1c2542"),Color("182238"))
			# muro comprido: é nele que a sombra cresce
			var topo=gy-62
			quad(-200,topo,400,50,Color("5a4a50")*(tint+Color(0.12,0.10,0.08,0)))
			for r in 9:
				quad(-200,topo+r*5.6,400,0.7,Color("2b2733"))
				for k in 34:quad(-200+k*12+(r%2)*6,topo+r*5.6,0.7,5.6,Color("2b2733"))
			quad(-200,topo-2,400,3,Color("3a3440"))
			chao(Color("3b6b48"),12,false)
			trilha_de_terra(gy-3,12,TERRA)
		1:light(lx,gy-14,64,Color(1,0.56,0.22,0.62*f))
		2:
			if f>0:
				# a sombra dele, à esquerda da luz, e outra, que chega devagar
				var muro=gy-13
				silhueta("h2",x-20,muro,1.35,0.50*f,1)
				var chega=io(ate(t/D,0.22,0.74))
				silhueta("m6",lerpf(p(-120,-92),p(-46,-42),chega),muro,lerpf(1.5,1.75,chega),0.62*f,1)
			var vira=t>D*0.60
			var susto=io(ate(t/D,0.60,0.66))
			gente("h2",x,gy,{"face":-1 if vira else 1,"go":a[1],"mao":Vector2(9,-14-2*susto) if not vira else Vector2(-9,-14-2*susto),"tras":vira,"item":"lanterna","nod":-0.4*susto,"estica":0.03*susto,"cor":tint.lerp(Color(1.05,0.82,0.6),0.72*f)})
		3:
			light(lx,gy-10,11,Color(1,0.85,0.5,0.7*f))
		4:
			var apaga=D*(4.0/5.0 if not V else 0.75)
			if t>=apaga:
				fade(1)
				# a brasa do pavio e um fio de fumaça, no ponto onde a vela do túmulo vai acender
				var e=t-apaga
				var q=brasa()
				dot(q,24,Color(1,0.35,0.10,0.35*exp(-e*1.1)))
				dot(q,12,Color(1,0.55,0.2,exp(-e*0.9)))
				for j in 9:
					var u=e*0.9-j*0.06
					if u>0 and u<1:dot(q+Vector2(u*24+sin(u*9)*7,-u*150),8+u*10,Color(0.5,0.52,0.6,0.55*(1-u)))

func brasa():return Vector2(W/2,H/2)+Vector2(p(0,0),p(120,150))

func silhueta(id,x,y,k,a,f):
	var r=modelo("models/"+id)
	var s=S()*k
	c.draw_set_transform(at(x,y),0,Vector2(s*f,s))
	c.draw_texture_rect(r.whole,Rect2(-10,-29,20,29),false,Color(0.02,0.02,0.06,a))
	c.draw_set_transform(Vector2.ZERO)

# ===== 13. luto: a vela acende onde o lampião apagou =====
func move_luto():
	zm=lerpf(p(1.7,1.35),p(1.35,1.08),io(t/D))
	# a vela nasce exatamente no ponto da brasa
	var alvo=Vector2(vela().x,vela().y)-(brasa()-Vector2(W,H)/2)/S()
	cam=alvo.lerp(Vector2(p(2,2),p(0,0)),io(ate(t/D,0.12,1)))
	tint=NOITE.lerp(AURORA,0.25+0.45*io(t/D))
	lampada=Vector3(vela().x,0,0.35)

func vela():return Vector2(p(-2.0,-3.0),gy-1.0)

func draw_luto(i):
	var v=vela()
	var ac=io(t/0.5)
	match i:
		0:
			sky("ceu_noite")
			sky("ceu_aurora",0.15+0.6*io(t/D))
			stars(0.8*(1-io(t/D)))
			montes(Color("4b4a78").lerp(Color("7d6284"),io(t/D)),Color("35365f").lerp(Color("5c4d74"),io(t/D)),Color("28344c"))
			chao(Color("447f4c"),16)
		1:light(v.x,v.y-4,44,Color(1,0.5,0.2,0.36*ac*(0.94+0.05*sin(T*13))))
		2:
			if not V:arvore(4,84,gy-7)
			gente("m4",p(-66,-47),gy-1,{"livre":true,"face":1,"nod":2.2,"mao":Vector2(3,-9),"mao2":Vector2(1,-9)})
			if not V:gente("h1",52,gy-1,{"face":-1,"nod":2.2,"mao":Vector2(3,-9),"mao2":Vector2(1,-9)})
			L("lapide",p(-20,-21),gy+1,{"reg":"objeto","id":"lapide","sombra":true})
			quad(v.x-1,v.y-3,2,4,Color("f3ead2")*tint)
			var fl=1+0.15*sin(T*15)
			if ac>0:
				quad(v.x-0.8,v.y-3-2.6*fl*ac,1.6,2.6*fl*ac,Color("ffbf32"))
				quad(v.x-0.4,v.y-3-1.6*fl*ac,0.8,1.6*fl*ac,Color("fff3a8"))
			# Flora se abaixa e deixa a flor
			var desce=io(ate(t/D,0.22,0.48))
			var larga=ate(t/D,0.52,0.60)
			var fx=p(20.0,18.0)
			var o={"face":-1,"senta":desce,"baixa":2.0*desce,"nod":1.2+1.0*desce,"inclina":0.10*desce,"mao":Vector2(6,-11).lerp(Vector2(12,-3),desce),"mao2":Vector2(4,-10).lerp(Vector2(9,-4),desce)}
			if larga<=0:o.item="flor"
			else:L("flor",fx-12,gy+1,{"k":0.9})
			gente("m1",fx,gy,o)
		3:light(v.x,v.y-5,9,Color(1,0.8,0.45,0.7*ac))
		4:fade(1-io(t/0.55)*1.0 if t<0.55 else 0.0)
		5:
			if t<0.55:light(v.x,v.y-5,8,Color(1,0.7,0.3,0.8*ac))

# ===== 14. vingança ou recomeço =====
func move_vinganca():
	zm=lerpf(p(1.10,0.88),p(1.18,0.94),io(t/D))
	cam=Vector2(p(0,2),0)
	var u=io(ate(t/D,0.45,1))
	tint=NOITE.lerp(AURORA,0.35+0.5*u).lerp(DIA,0.35*u)
	lampada=Vector3(p(12,12),0,0.35)

func draw_vinganca(i):
	var u=t/D
	var claro=io(ate(u,0.45,1))
	var fx=p(6.0,4.0)
	match i:
		0:
			sky("ceu_noite")
			sky("ceu_aurora",0.5+0.5*claro)
			stars(0.5*(1-claro))
			disc(p(60,30),lerpf(gy+4,gy-20,claro),60,Color("fffbe0"),Color("ffc95e"))
			montes(Color("6a5580").lerp(Color("a07c98"),claro),Color("4d4570").lerp(Color("7f6a90"),claro),Color("33405a").lerp(Color("5a6a6a"),claro))
			chao(GRAMA,16)
			trilha_de_terra(gy-3,12,TERRA)
		1:light(p(60,30),gy-14,90,Color(1,0.6,0.3,0.5*claro),0.15)
		2:
			# quem manda no bando encara, recua e vai embora
			var sai=D*0.60
			var b=anda(p(-42,-42),p(-140,-110),sai,D*1.5)
			var face=1 if t<sai else -1
			gente("m6",b[0],gy,{"face":face,"rumo":-1,"go":b[1],"inclina":-0.06*io(ate(u,0.42,0.52))*float(face>0),"livre":b[1]>0})
			if not V:
				var c1=anda(-70,-160,sai-0.25,D*1.45)
				gente("h6",c1[0],gy+1,{"face":1 if t<sai-0.25 else -1,"rumo":-1,"go":c1[1],"livre":true})
			var ergue=io(ate(u,0.05,0.2))*(1-io(ate(u,0.62,0.82)))
			gente("m1",fx,gy,{"face":-1,"mao":Vector2(6,-9).lerp(Vector2(9,-17),ergue),"ang":-1.35,"item":"tocha","inclina":0.05*ergue})
			var gente_=p([["h1",32],["m4",56],["m7",80]],[["h1",29],["m4",53]])
			for j in gente_.size():
				var entra=0.18+j*0.13
				var a=anda(gente_[j][1]+p(46,40),gente_[j][1],D*(entra-0.18),D*entra+0.35)
				gente(gente_[j][0],a[0],gy+(j%2),{"face":-1,"rumo":-1,"go":a[1],"mao":Vector2(8,-13),"item":"lanterna","livre":a[1]>0 or t<D*entra})
		3:
			var ergue=io(ate(u,0.05,0.2))*(1-io(ate(u,0.62,0.82)))
			var q=Vector2(fx-lerpf(6,9,ergue)-2,gy-lerpf(9,17,ergue)-9)
			var fl=0.92+0.08*sin(T*19)
			light(q.x,q.y,30,Color(1,0.55,0.2,0.55*fl*(1-0.6*claro)))
			for g in p([32,56,80],[29,53]):light(g-9,gy-8,15,Color(1,0.62,0.25,0.4*(1-0.6*claro)*io(ate(u,0.3,0.6))))
		4:
			var ergue=io(ate(u,0.05,0.2))*(1-io(ate(u,0.62,0.82)))
			var q=Vector2(fx-lerpf(6,9,ergue)-2,gy-lerpf(9,17,ergue)-8)
			fogo(q.x,q.y+1,0.38,1)

# ===== 15. cidade: o mesmo lote, agora até o prédio alto =====
const ETAPAS2=["casa_tijolo","casa_moderna","predio_baixo","predio_alto"]
func quando(k):return D*[0.0,0.22,0.46,0.70][k]
func move_cidade():
	gy=p(26.0,52.0)
	var q=0.0
	for k in [1,2,3]:q=lerpf(q,[0,0.25,0.62,1.0][k],io(ate(t,quando(k)-0.15,quando(k)+0.55)))
	zm=lerpf(p(1.08,0.88),p(0.58,0.56),q)
	cam=Vector2(p(0,2),lerpf(0,p(-42,-34),q))
	tint=AURORA.lerp(DIA,io(t/(D*0.4)))
	sol=Vector2(-0.5,0.16)
	sol_a=0.32
	for k in [1,2,3]:shake+=Vector2(0,6)*pulse(t,quando(k),0.08)

func draw_cidade(i):
	match i:
		0:
			sky("ceu_aurora")
			sky("ceu_dia",io(t/(D*0.4)))
			disc(p(-60,-34),gy-62,56,Color("fffbe0"),Color("ffd98a"))
			clouds(Color(1,0.96,0.92,0.75),9,-0.45,0.4)
			montes(Color("a9bccb")*tint,Color("88a9b4")*tint,Color("7cab8c")*tint)
			chao(GRAMA,16)
			trilha_de_terra(gy-3,11,Color("8f8f92").lerp(TERRA,1-io(ate(t,quando(1),quando(2)))))
		2:
			var et=0
			for k in [1,2,3]:
				if t>=quando(k):et=k
			var e=t-quando(et)
			var q=back(e/0.32) if et>0 else 1.0
			var w=exp(-e*8)*sin(e*30) if et>0 else 0.0
			# vizinhos dos lados sobem meia batida depois, cada um no seu lote
			var lados=p([[-120.0,["house","casa_tijolo","casa_moderna","predio_baixo"]],[120.0,["depot","house","casa_tijolo","casa_moderna"]],[-216.0,["depot","house","casa_moderna","casa_moderna"]],[218.0,["house","casa_tijolo","predio_baixo","predio_baixo"]]],[[-116.0,["house","casa_tijolo","casa_tijolo","casa_moderna"]],[116.0,["depot","house","casa_moderna","casa_moderna"]]])
			for l in lados:
				var ee=0
				for k in [1,2,3]:
					if t>=quando(k)+beat*0.5:ee=k
				var g=t-quando(ee)-beat*0.5
				var qq=back(g/0.32) if ee>0 and l[1][ee]!=l[1][ee-1] else 1.0
				casa(l[1][ee],l[0],gy-5,{"sq":Vector2(1,qq)})
				if ee>0 and l[1][ee]!=l[1][ee-1]:poeira(l[0],gy-4,g,10,Color(0.9,0.85,0.75),1.7)
			casa(ETAPAS2[et],0,gy-5,{"sq":Vector2(1+0.08*w,q*(1-0.10*w))})
			if et==0:fumaca(21.5,gy-70,{"alto":60})
			var falta=(quando(et+1) if et<3 else 99.0)-t
			if falta<beat*0.8:
				var larg=[3,4,4][et]
				for k in larg:
					for j in 2:L("andaime",(k-(larg-1)/2.0)*24,gy-6-j*24,{"cor":Color(tint.r,tint.g,tint.b,ate(beat*0.8-falta,0.04*k,0.04*k+0.1))})
			poeira(0,gy-4,e-0.02 if et>0 else -1.0,18,Color(0.9,0.85,0.78),2.6,0.8)
			# a flor do túmulo agora é canteiro; Flora rega o passado e segue
			var a=anda(p(-60,-54),p(-54,-52),0,0.6)
			gente("m1",-59,gy+3,{"face":1,"nod":-0.8,"olha":0.06})
			for k in 3:L("flor",-74+k*3-1,gy-3.5,{"k":0.7})
			var v=anda(74,60,0.2,D*0.5)
			gente("h1",v[0],gy+3,{"face":-1,"rumo":-1,"go":v[1],"mao":Vector2(6,-12),"mao2":Vector2(4,-10),"item":"caixa","livre":true})
		3:light(p(-60,-34),gy-62,70,Color(1,0.8,0.45,0.25),0.15)

# ===== 17. fábrica e energia =====
func postes():return p([44.0,72.0,100.0],[62.0])
func move_fabrica():
	gy=p(26.0,52.0)
	zm=lerpf(p(1.02,0.80),p(1.1,0.84),io(t/D))
	cam=Vector2(p(6,2),p(-4,0))
	var n=io(ate(t/D,0.15,0.6))
	tint=POENTE.lerp(NOITE.lerp(Color.WHITE,0.15),n)
	sol=Vector2(1.0,0.16)
	sol_a=0.3*(1-n)

func draw_fabrica(i):
	var n=io(ate(t/D,0.15,0.6))
	var fx=p(-44.0,-26.0)
	var ps=postes()
	match i:
		0:
			sky("ceu_tarde")
			sky("ceu_noite",n)
			stars(n*0.9)
			montes(Color("a07088").lerp(Color("34406a"),n),Color("7d5878").lerp(Color("29345a"),n),Color("6a5664").lerp(Color("22304a"),n))
			chao(GRAMA,16)
			trilha_de_terra(gy-3,11,Color("77777c"))
		2:
			for x in [79.5-56,95.5-56]:
				fumaca(fx+x,gy-82,{"alto":p(52.0,74.0),"n":14,"a":0.75,"grosso":1.7,"cor":Color(0.80,0.78,0.80)})
			L("fabrica",fx,gy-5,{"reg":"casa","sombra":true})
			for x in [8,26,78,94]:quad(fx-56+x+1,gy-5-32,11,10,Color(1,0.85,0.5,n*0.7))
			# o fio sai da fábrica; a corrente corre e acende um poste por batida
			var ant=Vector2(fx+54,gy-40)
			for k in ps.size():
				var q=Vector2(ps[k],gy-44)
				for j in 12:
					var u0=j/12.0
					var u1=(j+1)/12.0
					c.draw_line(at(lerpf(ant.x,q.x,u0),lerpf(ant.y,q.y,u0)+sin(u0*PI)*5),at(lerpf(ant.x,q.x,u1),lerpf(ant.y,q.y,u1)+sin(u1*PI)*5),Color("1c2028"),5)
				var corre=ate(t,beat*(k+0.5),beat*(k+1))
				if corre>0 and corre<1:
					var z=at(lerpf(ant.x,q.x,corre),lerpf(ant.y,q.y,corre)+sin(corre*PI)*5)
					dot(z,22,Color("fff3a8"))
					dot(z,38,Color(1,0.85,0.3,0.4))
				ant=q
				L("poste",ps[k],gy+1,{"reg":"objeto","id":"poste%d"%k})
				if t>beat*(k+1):quad(ps[k]-2,gy-41,4,5,Color("fff7d0"))
			var a=anda(p(20,42),p(29,47),0.0,D*0.4)
			gente("h4",a[0],gy+3,{"face":1,"go":a[1],"nod":-0.7*io(ate(t/D,0.4,0.55)),"mao":Vector2(6,-12),"mao2":Vector2(4,-10),"item":"caixa","livre":true})
		3:
			for k in ps.size():
				if t>beat*(k+1):
					light(ps[k],gy-39,26,Color(1,0.85,0.55,0.55))
					light(ps[k],gy+2,30,Color(1,0.75,0.4,0.22))
			for x in [8,26,78,94]:light(fx-56+x+6,gy-32,13,Color(1,0.7,0.3,0.35*n))

# ===== 18. ideia: o desenho na tela vira o foguete de verdade =====
func tela_y():return gy-58.0
func move_ideia():
	gy=p(36.0,56.0)
	var q=io(ate(t/D,p(0.55,0.66),1.0))
	q=q*q
	fecha=q>0
	zm=lerpf(p(1.12,0.92),p(5.2,6.6),q)
	cam=Vector2(p(0,2),p(-2,0)).lerp(Vector2(p(24,16),tela_y()),q)
	tint=Color(0.72,0.78,0.92)
	lampada=Vector3(p(24,16),0,0.25)

func draw_ideia(i):
	var cx=p(24.0,16.0)
	var liga=ate(t,0.12,0.3)
	match i:
		0:
			fade(1,Color("141c2c"))
			quad(-200,gy-240,400,226,Color("26344a"))
			for k in 15:quad(-200+k*28,gy-240,1,226,Color("1e2a3e"))
			quad(-200,gy-16,400,3,Color("1a2436"))
			quad(-200,gy-13,400,120,Color("202b3e"))
			# janela: os postes acesos lá fora
			var wx=p(-78.0,-46.0)
			quad(wx-17,gy-84,34,28,Color("10182a"))
			quad(wx-15,gy-82,30,24,Color("1b2c52"))
			for k in 5:quad(wx-13+k*6,gy-58-[8,14,10,17,6][k],5,[8,14,10,17,6][k],Color("0f1a34"))
			for k in 7:quad(wx-12+(k*7)%25,gy-64+(k*5)%5,1.4,1.4,Color("ffd98a"))
			quad(wx-0.7,gy-82,1.4,24,Color("10182a"))
		1:light(cx,gy-56,74,Color(0.25,0.6,0.85,0.32*liga))
		2:
			quad(cx-46,gy-28,92,4,Color("8a93a0")*tint)
			quad(cx-46,gy-28,92,1,Color("d5dadd")*tint)
			for x in [cx-42,cx+39]:quad(x,gy-24,3,24,Color("5b6470")*tint)
			L("computador",cx,gy-28,{"reg":"objeto","id":"computador","grupo":"mesa"})
			tela(cx,liga)
			var digita=sin(t*21)*0.8
			var pronto=io(ate(t/D,0.5,0.62))
			gente("m7",cx-48,gy,{"k":1.7,"face":1,"mao":Vector2(9,-17+digita).lerp(Vector2(11,-20),pronto),"mao2":Vector2(7,-17-digita),"nod":-0.5*pronto,"grupo":"mesa"})
		3:light(cx,gy-56,36,Color(0.3,0.75,0.95,0.28*liga))

# A tela: linhas de código, depois o foguete em traço azul.
func tela(cx,liga):
	if liga<=0:return
	var o=Vector2(cx-27,gy-28-52+6)
	quad(o.x,o.y,54,30*liga,Color("0f2c44"))
	for k in 9:quad(o.x+k*6,o.y,0.25,30,Color(0.4,0.75,0.95,0.25))
	for k in 5:quad(o.x,o.y+k*6,54,0.25,Color(0.4,0.75,0.95,0.25))
	for k in 5:
		var w=[14,9,16,7,12][k]*ate(t,0.25+k*0.12,0.45+k*0.12)
		quad(o.x+2,o.y+4+k*4.6,w,1.2,Color("68d26a") if k%2 else Color("79c7d6"))
	var q=Vector2(cx,tela_y()+13.8)
	var pts=[Vector2(18,1),Vector2(25,13),Vector2(28,26),Vector2(28,54),Vector2(36,72),Vector2(36,82),Vector2(28,74),Vector2(24,83),Vector2(12,83),Vector2(8,74),Vector2(0,82),Vector2(0,72),Vector2(8,54),Vector2(8,26),Vector2(11,13),Vector2(18,1)]
	var k=0.30
	var faz=ate(t,D*0.28,D*0.62)*(pts.size()-1)
	for j in pts.size()-1:
		var u=clampf(faz-j,0,1)
		if u<=0:break
		var a=q+(pts[j]-Vector2(18,92))*k
		var b=q+(pts[j].lerp(pts[j+1],u)-Vector2(18,92))*k
		c.draw_line(at(a.x,a.y),at(b.x,b.y),Color("dff7f7"),0.5*S())
	if faz>14:
		var a=q+(Vector2(13,37)-Vector2(18,92))*k
		c.draw_rect(Rect2(at(a.x,a.y),Vector2(10,10)*k*S()),Color("dff7f7"),false,0.4*S())

# ===== 19. foguete =====
func acende():return beat*4*p(1.0,0.75)
func sobe_y():
	var e=t-acende()-beat*1.0
	return 0.0 if e<0 else 13.0*e*e+3*e
func move_foguete():
	gy=p(48.0,62.0)
	# abre do tamanho em que o desenho terminou na tela
	var q=outc(ate(t,0,0.9))
	fecha=t<0.6
	var y=sobe_y()
	zm=lerpf(p(1.75,2.2),p(0.86,0.82),q)
	cam=Vector2(0,gy-58).lerp(Vector2(p(0,3),p(-2,4)),q)+Vector2(0,-y*0.55)
	var fo=ate(t,acende(),acende()+0.25)
	shake=Vector2(sin(T*91),cos(T*83))*(5*fo+4*pulse(t,acende(),0.3))
	tint=AURORA.lerp(POENTE,0.5)
	sol=Vector2(0.9,0.15)
	sol_a=0.3*(1-fo*0.7)

func draw_foguete(i):
	var fo=ate(t,acende(),acende()+0.2)
	var y=sobe_y()
	var base=gy-11
	match i:
		0:
			sky("ceu_noite")
			sky("ceu_aurora",0.95)
			stars(0.5,110,0.4)
			clouds(Color(0.95,0.7,0.65,0.4))
			montes(Color("8a5f80"),Color("6a4d78"),Color("4c5868"))
			chao(GRAMA,16)
		1:
			if fo>0:light(0,base-y+4,110,Color(1,0.55,0.2,0.65*fo))
		2:
			L("torre",-34,base+1,{"reg":"objeto","sombra":true})
			L("plataforma",0,gy,{"reg":"objeto","sombra":true})
			for k in 4:
				if fo<=0:quad(-23,base-80+k*20,6,1.4,Color("b65b43")*tint)
			var lados=p([["m1",-72],["h1",-94],["m4",-116],["m3",72],["h4",94],["m7",116]],[["m1",-62],["h1",61]])
			for j in lados.size():
				var alegre=ate(t,acende()+beat*1.5+j*0.07,acende()+beat*2+j*0.07)
				var pulo=absf(sin((t-acende())*7+j))*2.2*alegre
				var f=1 if lados[j][1]<0 else -1
				var o={"face":f,"nod":-0.9*fo,"olha":-0.05*fo}
				if alegre>0:
					o.mao=Vector2(6,-10).lerp(Vector2(8,-24),alegre)
					o.mao2=Vector2(-6,-10).lerp(Vector2(-7,-23),alegre)
				o.livre=absf(lados[j][1])>110
				gente(lados[j][0],lados[j][1],gy+4-pulo,o)
			for j in 60:
				if fo<=0:break
				var e=t-acende()-j*0.03
				if e<0:continue
				var u=fposmod(e/1.5,1)
				var lado=-1 if j%2 else 1
				var g=ate(t,acende(),acende()+1.2)
				var qq=at(lado*(8+u*p(46.0,36.0)*g)*(0.6+rnd(j)*0.5),gy-2-u*(3+12*rnd(j+3))*g)
				var r=(4+u*9)*S()*0.8
				c.draw_rect(Rect2((qq-Vector2(r,r*0.7)/2).snapped(Vector2(4,4)),Vector2(r,r*0.7)),Color(0.96,0.88,0.84,0.75*(1-u)))
			rastro(0,base-y,gy-6)
			if fo>0:fogo_foguete(0,base-y,1.0*fo)
			L("foguete",0,base-y,{"reg":"objeto","id":"foguete","livre":true})
			if fo<=0:fumaca(12,base-10,{"alto":16,"n":7,"a":0.35})
		3:
			if fo>0:light(0,base-y+6,34,Color(1,0.75,0.4,0.8*fo))

func rastro(x,de,ate_):
	# coluna de fumaça entre o motor e o chão: a mesma coluna da fogueira e da chaminé
	var n=int((ate_-de)/3.0)
	for j in n:
		var y=de+12+j*3.0
		if y>ate_:break
		var v=j/float(maxi(n,1))
		var r=(5+v*7+rnd(j)*3)*S()
		var q=at(x+sin(j*1.7+T*2)*1.5+v*v*4,y)
		c.draw_rect(Rect2((q-Vector2(r,r*0.8)/2).snapped(Vector2(4,4)),Vector2(r,r*0.8)),Color(0.97,0.90,0.86,0.80-0.35*v))

func fogo_foguete(x,y,f):
	for lay in [[7.5,24,Color("ff6a1c")],[5.5,18,Color("ffa42c")],[3.2,12,Color("fff3a8")]]:
		var n=int(lay[1])
		for j in n:
			var u=j/float(n)
			var w=lay[0]*2*(1-u*u)*(0.88+0.12*sin(T*40+j))*f
			quad(x-w/2,y+j*f-1,w,1.2,lay[2])

# ===== 20. subida: as nuvens passam, o céu vira estrelas =====
func move_subida():
	gy=p(48.0,62.0)
	zm=lerpf(p(0.86,0.82),p(0.5,0.46),io(t/D))
	shake=Vector2(sin(T*91),cos(T*83))*4*(1-t/D)
	tint=AURORA.lerp(POENTE,0.5)

func draw_subida(i):
	var u=t/D
	var q=io(u)
	var fy=lerpf(p(34.0,40.0),p(-46.0,-60.0),q*q)
	match i:
		0:
			c.draw_texture_rect(image("ceu_noite"),Rect2(-40,-40,W+80,H+80),false)
			c.draw_texture_rect(image("ceu_aurora"),Rect2(-40,-40,W+80,H*(1+1.6*q)+80),false,Color(1,1,1,pow(1-q,1.4)))
			stars(0.3+0.7*q,170,1.0)
			for j in 12:
				var v=fposmod(rnd(j+7)+t*(1.1+rnd(j+8)*0.5),1)
				var y=v*H*1.4-H*0.2
				var x=rnd(j+9)*W-140
				var a=(1-q)*0.75
				for k in 3:c.draw_rect(Rect2(Vector2(x+k*40,y-k*18).snapped(Vector2(8,8)),Vector2(340-k*90,20)),Color(1,0.80,0.74,a))
		2:
			rastro(0,fy,fy+190)
			fogo_foguete(0,fy,1.0+0.2*sin(T*30))
			L("foguete",0,fy,{"reg":"objeto","id":"foguete","livre":true,"cor":Color.WHITE})
		3:light(0,fy+8,46,Color(1,0.7,0.35,0.7))

# ===== 21. título: o ponto de luz que sobe é o foguete; embaixo, o vale que eles fizeram =====
func bate():return beat*4*p(1.0,0.5)
func move_titulo():
	gy=p(32.0,46.0)
	var u=outc(t/(D*0.55))
	cam=Vector2(0,lerpf(p(-46,-50),0,u))
	zm=lerpf(p(1.1,0.95),p(1.0,0.86),u)
	tint=NOITE.lerp(AURORA,0.45*io(t/D))
	sol_a=0
	shake=Vector2(0,8)*pulse(t,bate(),0.10)

func draw_titulo(i):
	match i:
		0:
			sky("ceu_noite")
			sky("ceu_aurora",0.35+0.4*io(t/D))
			stars(1,170,0.7)
			montes(Color("4b4a78"),Color("35365f"),Color("26304a"),p(13,20))
			chao(Color("447f4c"),p(25,32))
		1:
			var v=t/D
			var k=outc(v*p(2.0,3.6))
			var q=Vector2(W*(0.5+0.42*k),H*lerpf(p(0.62,0.42),0.07,k))
			for j in 26:dot(q+Vector2(-j*p(5.0,2.5),j*p(4.0,4.0)),(9-j*0.25)*(1-v*0.5),Color(1,0.9,0.7,0.9*(1-j/26.0)))
			dot(q,12,Color(1,0.97,0.85))
		2:
			# a rua inteira, cada casa no seu lote, luzes acesas
			var rua=p([[-104.0,"hut",0.38],[-76.0,"depot",0.38],[-42.0,"house",0.38],[-4.0,"casa_tijolo",0.38],[37.0,"casa_moderna",0.38],[79.0,"predio_baixo",0.38]],[[-55.0,"house",0.5],[-14.0,"casa_tijolo",0.5],[31.0,"predio_baixo",0.5]])
			for r in rua:casa(r[1],r[0],gy-p(20,27),{"k":r[2],"luz":1.0,"sombra":false})
			moinho(p(108,64),gy-p(20,27),p(0.5,0.5))
			fumaca(p(-4,-14)+p(8.2,10.7),gy-p(45,60),{"alto":26,"a":0.3,"n":8,"grosso":0.6})
			var fila=p([["m5",-59],["h1",-23],["m1",9],["m4",24],["m7",58]],[["h1",-34],["m1",1],["m4",19]])
			for j in fila.size():
				gente(fila[j][0],fila[j][1],gy-p(1,5),{"k":p(0.6,0.7),"face":1 if j%2==0 else -1,"nod":-0.7,"olha":0.03*sin(T*0.9+j),"cor":tint.lerp(Color(1,0.85,0.7),0.4)})
		3:
			var rua=p([[-42.0,18],[-4.0,18],[37.0,20],[79.0,30]],[[-55.0,16],[-14.0,18],[31.0,30]])
			for r in rua:light(r[0],gy-p(30,38),r[1],Color(1,0.62,0.25,0.30))
			for j in 18:
				var u=fposmod(rnd(j+60)+T*0.05,1)
				dot(at((rnd(j+61)-0.5)*230,gy+6-u*50),6,Color(0.9,1,0.5,0.7*sin(u*PI)*(0.5+0.5*sin(T*3+j))))
		4:pass
