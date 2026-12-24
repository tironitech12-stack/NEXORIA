extends Node2D
# Motor de cena do trailer: câmera, luz, sombra, moradores com passo plantado, casas, fumaça e registro de áreas.
# Medida: 1 unidade = 1 pixel da arte do jogo = 8 pixels do vídeo com zoom 1. Origem no centro do quadro.
# Cada quadro é função só do tempo. Os dois formatos usam o mesmo palco com posições próprias: V diz qual é.
const U=8.0
const Rig=preload("res://rig.gd")
const FX=preload("res://effects.gd")
const Arms=preload("res://arms.gd")
var folder=""
var V=false
var W=1920.0
var H=1080.0
var scene=""
var t=0.0       # segundo dentro do plano
var T=0.0       # segundo do vídeo: fumaça, vento e piscadas não recomeçam no corte
var D=1.0       # duração do plano
var beat=0.5    # tempo da música neste plano
var cam=Vector2.ZERO
var zm=1.0
var shake=Vector2.ZERO
var layers=[]
var c
var tex={}
var rigs={}
var vazio={}
var boxes=[]
var fecha=false  # câmera fechando num objeto: gente pode sair do quadro
var gy=30.0     # linha do chão onde pisam
var tint=Color.WHITE
var sol=Vector2(0.6,0.25) # para onde e quanto a sombra se deita
var sol_a=0.0
var lampada=null # luz de perto: a sombra foge dela

func _ready():
	texture_filter=CanvasItem.TEXTURE_FILTER_NEAREST
	var add=CanvasItemMaterial.new()
	add.blend_mode=CanvasItemMaterial.BLEND_MODE_ADD
	for i in 6:
		var n=Node2D.new()
		if i%2==1:n.material=add
		n.draw.connect(paint.bind(i))
		add_child(n)
		layers.append(n)

func p(h,v):return v if V else h

func show_at(nome,seg,abs_,dura,tempo):
	scene=nome
	t=seg
	T=abs_
	D=dura
	beat=tempo
	boxes=[]
	vez={}
	cam=Vector2.ZERO
	zm=1.0
	shake=Vector2.ZERO
	tint=Color.WHITE
	sol=Vector2(0.6,0.25)
	sol_a=0.0
	lampada=null
	acesa=1.0
	fecha=false
	gy=p(30.0,52.0)
	call("move_"+scene)
	for n in layers:n.queue_redraw()

func paint(i):
	c=layers[i]
	call("draw_"+scene,i)
	c.draw_set_transform(Vector2.ZERO)

# ---------- contas ----------
static func rnd(i):return fposmod(sin(i*127.1+11.7)*43758.5453,1.0)
static func io(u):
	u=clampf(u,0,1)
	return u*u*(3-2*u)
static func outc(u):return 1-pow(1-clampf(u,0,1),3)
static func inc(u):return pow(clampf(u,0,1),3)
static func back(u):
	u=clampf(u,0,1)
	return 1+2.7*pow(u-1,3)+1.7*pow(u-1,2)
static func ate(x,a,b):return clampf((x-a)/(b-a),0,1)
static func pulse(x,quando,cai):return 0.0 if x<quando else exp(-(x-quando)/cai)

func S(par=1.0):return U*(1+(zm-1)*par)
func at(x,y,par=1.0):return Vector2(W/2,H/2)+shake*par+(Vector2(x,y)-cam*par)*S(par)

# ---------- registro para a checagem ----------
func reg(kind,id,r:Rect2,o={}):
	boxes.append([kind,id,snappedf(r.position.x,0.1),snappedf(r.position.y,0.1),snappedf(r.size.x,0.1),snappedf(r.size.y,0.1),o.get("grupo",""),o.get("livre",false) or fecha])

# ---------- desenho ----------
func image(n):
	if not tex.has(n):
		var own=folder+"/"+n+".png"
		tex[n]=ImageTexture.create_from_image(Image.load_from_file(own)) if FileAccess.file_exists(own) else load("res://art/"+n+".png")
	return tex[n]

# Sprite com a base em (x,y).
func L(n,x,y,o={}):
	var im=image(n)
	var par=o.get("par",1.0)
	var s=S(par)*o.get("k",1.0)
	var sq=o.get("sq",Vector2.ONE)
	var size=im.get_size()
	var q=at(x,y,par)
	var f=-1.0 if o.get("flip",false) else 1.0
	if o.get("sombra",false):sombra(im,Rect2(Vector2.ZERO,size),x,y,s,q,f,sq.y)
	c.draw_set_transform(q,o.get("rot",0.0),Vector2(f*s*sq.x,s*sq.y))
	c.draw_texture_rect(im,Rect2(-size.x/2,-size.y,size.x,size.y),false,o.get("cor",tint))
	c.draw_set_transform(Vector2.ZERO)
	if o.has("reg"):
		var w=size.x*s
		var h=size.y*s
		reg(o.reg,o.get("id",n),Rect2(q.x-w/2,q.y-h,w,h).grow(-s),o)

func sombra(im,src,x,y,s,q,f=1.0,alto=1.0):
	var d=sol
	var a=sol_a
	if lampada!=null:
		var away=Vector2(x-lampada.x,0)
		var dist=maxf(absf(away.x),6.0)
		d=Vector2(signf(away.x)*clampf(dist/34.0,0.15,1.5),0.16)
		a=lampada.z*clampf(1.25-dist/110.0,0.1,1)
	if a<=0.01:return
	c.draw_set_transform_matrix(Transform2D(Vector2(s*f,0),Vector2(-d.x*s*alto,-d.y*s*alto),q))
	c.draw_texture_rect_region(im,Rect2(-src.size.x/2,-src.size.y,src.size.x,src.size.y),src,Color(0.01,0.03,0.08,a))
	c.draw_set_transform(Vector2.ZERO)

func wide(n,y,par,col,k=1.0,shift=0.0):
	var im=image(n)
	var w=im.get_width()*k
	var mid=round((cam.x*par-shift)/w)
	for j in [-1,0,1]:L(n,shift+(mid+j)*w,y,{"par":par,"cor":col,"k":k})

func quad(x,y,w,h,col,par=1.0):
	c.draw_rect(Rect2(at(x,y,par),Vector2(w,h)*S(par)),col)

func dot(q,s,col):c.draw_rect(Rect2(q-Vector2(s,s)/2,Vector2(s,s)),col)

func light(x,y,r,col,par=1.0):
	var q=at(x,y,par)
	var s=r*S(par)
	c.draw_texture_rect(image("luz"),Rect2(q-Vector2(s,s),Vector2(s,s)*2),false,col)

func fade(a,col=Color.BLACK):
	if a>0:c.draw_rect(Rect2(0,0,W,H),Color(col.r,col.g,col.b,clampf(a,0,1)))

# O céu termina no horizonte: as cores quentes ficam rentes à terra nos dois formatos.
func sky(n,a=1.0,base=0.0):
	var y=at(0,gy-14+base,0.3).y
	var h=maxf(y,H*0.55)
	c.draw_texture_rect(image(n),Rect2(-40,y-h*1.15,W+80,h*1.2),false,Color(1,1,1,a))
	c.draw_rect(Rect2(-40,-40,W+80,maxf(0,y-h*1.15+41)),Color(image_top(n),a))
	c.draw_rect(Rect2(-40,y+h*0.045,W+80,H),Color(image_top(n+"|"),a))

var tops={}
func image_top(n):
	if not tops.has(n):tops[n]=image(n.trim_suffix("|")).get_image().get_pixel(1,328 if n.ends_with("|") else 1)
	return tops[n]

func stars(a,n=110,low=0.55):
	if a<=0:return
	for i in n:
		var q=(Vector2(rnd(i)*(W+80)-40,rnd(i+500)*H*low)-cam*U*0.12).snapped(Vector2(4,4))
		var tw=0.55+0.45*sin(T*(1.2+rnd(i+90)*2.4)+i)
		dot(q,4 if i%5 else 8,Color(1,0.96,0.84,a*tw*(0.4+0.6*rnd(i+7))))

func disc(x,y,r,hi,lo,par=0.15):
	var q=at(x,y,par).round()
	for k in range(-r,r,4):
		var half=round(sqrt(maxf(0,r*r-k*k))/4)*4
		c.draw_rect(Rect2(q.x-half,q.y+k,half*2,4),hi.lerp(lo,(k+r)/(2.0*r)))

func clouds(col,n=7,y0=-0.42,span=0.3,seed_=20):
	for j in n:
		var x=fposmod(rnd(j+seed_)*(W+600)+T*22-cam.x*2,W+600)-300
		var y=H*(0.5+y0+rnd(j+seed_+1)*span)-cam.y*2
		for k in 3:c.draw_rect(Rect2(Vector2(x+k*36,y-k*16).snapped(Vector2(8,8)),Vector2(272-k*80,16)),col)

# Chão em perspectiva: faixas que clareiam perto do horizonte, tufos que crescem para a frente.
func chao(col,topo=16.0,flores=true,far=Color(1,1,1)):
	var y0=at(0,gy-topo).y
	var hh=H-y0+40
	for k in 9:c.draw_rect(Rect2(0,y0+hh*pow(k/9.0,1.6),W,hh),(col.lightened(0.10*(1-k/8.0))*Color(far.r,far.g,far.b)).darkened(0.05*k)*tint)
	for i in 150:
		var d=rnd(i+801)
		var yy=gy-topo+1+d*d*(topo+p(36.0,80.0))
		var xx=(rnd(i+800)-0.5)*300/minf(zm,1)
		var s=S()
		var q=at(xx,yy)
		if q.x<-40 or q.x>W+40 or q.y>H+20:continue
		var w=1.0+floor(d*3)
		var bend=sin(T*1.7-xx*0.05)*0.4*d
		var g=(Color("8cc062") if i%3 else Color("2f6b45"))*tint
		c.draw_rect(Rect2(q,Vector2(w+1,1)*s),Color(g.r,g.g,g.b,0.55))
		c.draw_rect(Rect2(q+Vector2(bend*s,-s),Vector2(1,1)*s),Color(g.r,g.g,g.b,0.8))
		if flores and i%14==0:c.draw_rect(Rect2(q+Vector2(bend*s,-2*s),Vector2(1,1)*s),[Color("f6d36b"),Color("fff1d0"),Color("e98a8a")][i%3]*tint)
	primeiro_plano()

# Primeiro plano do vertical: mato e pedras abaixo dos pés, cada um no seu lugar, sem encostar em ninguém.
func primeiro_plano():
	if not V or scene=="titulo":return
	var n=0
	for fila in 2:
		for i in range(-6,7):
			var x=i*25.0+(12.0 if fila else 0.0)+(rnd(i+fila*31+940)-0.5)*5
			if rnd(i+fila*31+950)<0.30:continue
			var nome=["fern","bush","flower","rock","reed","flower","fern"][n%7]
			n+=1
			var y=gy+30+fila*19+rnd(i+fila*31+960)*4
			L(nome,x,y,{"k":0.85+0.25*fila,"cor":tint.darkened(0.12*fila),"sombra":true,"sq":Vector2(1,1)})

func trilha_de_terra(y,h,col):
	# Caminho batido onde as pessoas andam.
	var q=at(0,y)
	c.draw_rect(Rect2(0,q.y,W,h*S()),col*tint)
	for i in 70:
		var xx=(rnd(i+300)-0.5)*300/minf(zm,1)
		c.draw_rect(Rect2(at(xx,y+rnd(i+301)*(h-1)),Vector2(2+rnd(i)*3,1)*S()),(col.lightened(0.12) if i%2 else col.darkened(0.14))*tint)

func arvore(n,x,y,o={}):
	var k=o.get("k",1.0)
	var sway=sin(T*1.3+x)*0.008+o.get("treme",0.0)
	var q=o.duplicate()
	q.merge({"rot":sway,"sombra":true})
	q.erase("reg")
	L("tree%d"%n,x,y,q)
	var par=o.get("par",1.0)
	var s=S(par)*k
	var b=at(x,y,par)
	reg("copa","copa%d"%int(x),Rect2(b.x-25*s,b.y-80*s,50*s,54*s),o)
	reg("tronco","tronco%d"%int(x),Rect2(b.x-6*s,b.y-26*s,12*s,26*s),o)

func casa(n,x,y,o={}):
	var q=o.duplicate()
	q.merge({"reg":"casa","id":n+str(int(x)),"sombra":true})
	L(n,x,y,q)
	var lz=o.get("luz",0.0)
	if lz>0 and n in ["house","casa_tijolo","casa_moderna","predio_baixo","predio_alto"]:
		L(n+"_luz",x,y,{"k":o.get("k",1.0),"sq":o.get("sq",Vector2.ONE),"cor":Color(1,1,1,lz),"par":o.get("par",1.0)})

# Vento sempre para a direita: a fumaça de um plano continua na do seguinte.
func fumaca(x,y,o={}):
	var n=o.get("n",12)
	var alto=o.get("alto",60.0)
	var col=o.get("cor",Color(0.86,0.85,0.88))
	var a=o.get("a",0.5)
	var grosso=o.get("grosso",1.0)
	var s=S(o.get("par",1.0))
	# Novelos irregulares que se fundem: três blocos por novelo, cada um com tamanho e desvio próprios.
	for j in n*2:
		var u=fposmod(T*o.get("vel",0.26)*(0.85+0.3*rnd(j+31))+rnd(j+30),1)
		var q=at(x+u*u*alto*0.35+(sin(T*0.9+j*2.1)*2.2+(rnd(j+32)-0.5)*5*grosso)*u,y-u*alto,o.get("par",1.0))
		var r=(1.5+u*6.5)*(0.7+0.6*rnd(j+33))*grosso*s
		var k=Color(col.r,col.g,col.b,a*0.55*minf(u*18,1)*pow(1-u,1.3))*Color(tint.r,tint.g,tint.b,1)
		for m in [Vector2(1,0.65),Vector2(0.62,1),Vector2(0.4,0.4)]:
			var z=(m*r).snapped(Vector2(4,4))
			c.draw_rect(Rect2((q-z/2).snapped(Vector2(4,4)),z),k)

func fogo(x,y,k,f):
	var s=S()*k
	for lay in [[9,15,Color("c4391c")],[7,12,Color("ff7920")],[5,8.5,Color("ffbf32")],[2.6,5,Color("fff3a8")]]:
		for j in range(int(lay[1])):
			var u=j/float(lay[1])
			var w=lay[0]*pow(1-u,0.8)*(0.9+0.2*sin(T*17+j*0.9))
			var dx=sin(T*9-j*0.55)*2.6*u+sin(T*15-j*0.8)*1.2*u
			c.draw_rect(Rect2(at(x,y)+Vector2(dx-w/2,-j-1)*s,Vector2(w,1.15)*s),lay[2]*Color(f,f,f,1))

func poeira(x,y,idade,n=10,col=Color(0.93,0.84,0.66),forca=1.0,dura=0.8):
	if idade<0 or idade>dura:return
	var u=idade/dura
	for i in n:
		var a=PI+PI*(i+0.5)/n
		var d=outc(u)*(10+rnd(i+70)*16)*forca
		dot(at(x+cos(a)*d*1.6,y+sin(a)*d*0.5-1),(5-4*u)*S()*forca*0.7,Color(col.r,col.g,col.b,0.8*(1-u))*Color(tint.r,tint.g,tint.b,1))

func lascas(x,y,idade,n=12,col=Color("e0a05a"),forca=1.0):
	if idade<0 or idade>0.6:return
	for j in n:
		var a=-PI*(j+0.5)/n
		var q=at(x+cos(a)*idade*52*forca,y+sin(a)*idade*(50+rnd(j)*40)*forca+idade*idade*150)
		c.draw_set_transform(q,j+idade*12,Vector2.ONE*S())
		c.draw_rect(Rect2(-1,-0.5,2.2,1),col if j%2 else col.darkened(0.35))
	c.draw_set_transform(Vector2.ZERO)

func balao(x,y,icone,k,o={}):
	# Balão de fala com um ícone do jogo; o bico aponta para quem fala.
	if k<=0.02:return
	var q=at(x,y+sin(T*3+x)*0.5)
	var s=S()*k*o.get("k",1.0)
	c.draw_set_transform(q,0,Vector2(s,s))
	var b=o.get("bico",0.0)
	c.draw_rect(Rect2(-10,-20,20,18),Color("2a1b24"))
	c.draw_rect(Rect2(-11,-19,22,16),Color("2a1b24"))
	c.draw_rect(Rect2(-10,-19,20,16),o.get("fundo",Color("fff4d9")))
	c.draw_rect(Rect2(b-2,-3,4,2),o.get("fundo",Color("fff4d9")))
	c.draw_rect(Rect2(b-1,-1,2,2),o.get("fundo",Color("fff4d9")))
	var im=image(icone)
	var z=im.get_size()*(14.0/maxf(im.get_width(),im.get_height()))
	c.draw_texture_rect(im,Rect2(Vector2(-z.x/2,-11-z.y/2),z),false,o.get("cor",Color.WHITE))
	c.draw_set_transform(Vector2.ZERO)
	reg("balao","balao",Rect2(q-Vector2(11,20)*s,Vector2(22,19)*s))

# ---------- moradores ----------
# De x0 a x1 entre t0 e t1: [x, quanto anda agora (0 a 1)]. Arranca e freia; o pé usa a distância, não o relógio.
func anda(x0,x1,t0,t1):
	var u=ate(t,t0,t1)
	var r=minf(0.22,0.35/maxf(t1-t0,0.01))
	var v=1.0/(1-r)
	var s=v*u*u/(2*r) if u<r else (1-v*(1-u)*(1-u)/(2*r) if u>1-r else v*(u-r/2))
	return [lerpf(x0,x1,s),minf(1,minf(u,1-u)/(r*0.6)) if u>0 and u<1 else 0.0]

func modelo(id):
	if not rigs.has(id):
		var im=load("res://art/"+id+".png")
		var r=Rig.build(im.get_image())
		r.whole=im
		var img=im.get_image()
		if img.is_compressed():img.decompress()
		vazio[id]=29.0-img.get_used_rect().end.y # linhas vazias sob a sola: sem isso a pessoa flutua
		rigs[id]=r
	return rigs[id]

const STEP=9.0
# o: face, go, k, senta, inclina, nod, olha, mao, mao2 (no espaço do corpo, frente = +x), item, ang, cor, some, grupo, livre
func gente(id,x,y,o={}):
	var r=modelo("models/"+id if id.length()<4 else id)
	var k=o.get("k",1.0)
	var s=S()*k
	var f=signf(o.get("face",1.0))
	var go=o.get("go",0.0)
	var cor=o.get("cor",tint)
	var foot=at(x,y+vazio["models/"+id if id.length()<4 else id]*k)
	var fase=x/(STEP*k)*signf(o.get("rumo",f))
	var senta=o.get("senta",0.0)
	var seed_=float(hash(id)%97)
	sombra(r.whole,Rect2(0,0,20,29),x,y,s,foot,f,1-0.15*senta)
	c.draw_set_transform(Vector2.ZERO)
	c.draw_rect(Rect2(at(x,y)+Vector2(-7,-0.7)*s,Vector2(14,1.8)*s),Color(0,0.02,0.05,0.28*cor.a))
	var fol=sin(T*2.1+seed_)
	var sy=1+fol*0.014*(1-go)+o.get("estica",0.0)
	var bob=absf(sin(fase*PI))*go*1.6
	var lean=o.get("inclina",0.0)+0.05*go
	var drop=4.0*senta+o.get("baixa",0.0)
	var root=Transform2D(Vector2(s*f,0),Vector2(0,s),foot)
	var hip=29.0-r.hip
	var pelvis=Vector2(lean*hip,-hip-bob+drop)
	var length=float(29-r.legs)
	for leg in 2:
		var u=fposmod((fase+leg)*0.5,1)
		var reach=1-4*u if u<0.5 else smoothstep(0.5,1,u)*2-1
		var up=0.0 if u<0.5 else sin((u-0.5)*TAU)*2.4
		var pe=Vector2(reach*STEP*0.5,-up)*go
		pe.x+=(leg*2-1)*(o.get("base",0.0)*1.2+senta*1.5)
		var top=pelvis+Vector2(0,float(r.legs-r.hip))
		if r.skirt:top.x+=pe.x*0.45
		var col=3 if leg==0 else 10
		var limb=(pe-top)/length
		limb.y=maxf(limb.y,0.3)
		c.draw_set_transform_matrix(root*Transform2D(Vector2(1,0),limb,top))
		c.draw_texture_rect_region(r.tex,Rect2(col-10,0,7,length),Rect2(col,r.legs,7,length),cor)
	var trunk=root*Transform2D(Vector2(1,0),Vector2(-lean,sy),Vector2(0,drop-bob))
	if r.skirt:
		var rows=float(r.legs-r.hip+1)
		c.draw_set_transform_matrix(trunk*Transform2D(Vector2(1,0),Vector2(sin(fase*PI)*0.10*go,1),Vector2(0,r.hip-29)))
		c.draw_texture_rect_region(r.tex,Rect2(-10,0,20,rows),Rect2(0,r.hip,20,rows),cor)
	c.draw_set_transform_matrix(trunk)
	c.draw_texture_rect_region(r.tex,Rect2(-10,-15,20,r.hip-13),Rect2(0,14,20,r.hip-13),cor)
	var nod=o.get("nod",0.0)+0.5*go*(1-absf(sin(fase*PI-0.5)))
	var neck=trunk*Transform2D(Vector2(1,0),Vector2(-o.get("olha",0.0),1),Vector2(0,-14+nod))
	c.draw_set_transform_matrix(neck)
	var pisca=o.get("dorme",false) or fposmod(T+seed_*0.37,3.3)<0.12
	c.draw_texture_rect_region(r.tex,Rect2(-10,-15,20,15),Rect2(40 if pisca else 0,0,20,15),cor)
	if r.strands>0:
		var h=sin(T*1.6+seed_)*0.05-0.10*go
		c.draw_set_transform_matrix(neck*Transform2D(Vector2(1,0),Vector2(h,1),Vector2(0,-2)))
		c.draw_texture_rect_region(r.tex,Rect2(-10,0,20,r.strands),Rect2(20,13,20,r.strands),cor)
	bracos(r,id,o,trunk,fase,go,seed_,cor)
	c.draw_set_transform(Vector2.ZERO)
	reg("pessoa",o.get("nome",id),Rect2(foot+Vector2(-9,-28)*s,Vector2(18,28)*s),o)
	return trunk

# Os braços são os do próprio boneco (arms.gd), com mola: atrasam, passam um pouco e assentam.
# o.mao e o.mao2 dizem onde a mão da frente e a de trás querem estar; o.tras manda o objeto para a de trás.
var maos={}
var vez={}
func bracos(r,id,o,trunk,fase,go,seed_,cor):
	var quem="%s:%s"%[scene,o.get("nome",id)]
	vez[quem]=vez.get(quem,0)+1
	var chave="%s:%d"%[quem,vez[quem]]
	var tras=o.get("tras",false)
	var alvo=[Vector2.ZERO,Vector2.ZERO]
	for k in 2:
		var nome="mao" if k==(1 if tras else 0) else ("" if tras else "mao2")
		var to:Vector2=Arms.HANG[k]+Vector2(0,sin(T*2.1+seed_+k)*0.25)
		if nome!="" and o.has(nome):to=o[nome]-Arms.JOINTS[k]
		elif go>0.05:
			var wave=-sin((fase+k+0.5)*PI)*go
			to+=Vector2(wave*(2.6+0.3*(1-2*k)),-absf(wave)*0.7)
		alvo[k]=Arms.reach(k,to)
	var m=maos.get(chave)
	if m==null or t-m.t>0.2 or t<m.t:
		m={"hands":alvo.duplicate(),"v":[Vector2.ZERO,Vector2.ZERO],"t":t}
		maos[chave]=m
	for k in 2:Arms.drive(m.hands,m.v,k,alvo[k],30.0,0.62,t-m.t)
	m.t=t
	if o.has("item"):
		var k=1 if tras else 0
		c.draw_set_transform_matrix(trunk*Transform2D(o.get("ang",0.0),o.get("item_em",Arms.JOINTS[k]+m.hands[k])))
		call("item_"+o.item,cor)
	c.draw_set_transform_matrix(trunk)
	for k in [1,0]:
		if r.cloak and m.hands[k].distance_squared_to(Arms.HANG[k])<0.4:continue
		Arms.paint(c,r,k,Arms.JOINTS[k],m.hands[k],cor)

# Itens: a mão está na origem; +x é a ponta.
func cabo(n,cor):
	c.draw_line(Vector2(-3,0),Vector2(n,0),Color("42281c")*cor,2.6)
	c.draw_line(Vector2(-3,0),Vector2(n,0),Color("b87840")*cor,1.3)

func item_machado(cor):
	cabo(11,cor)
	c.draw_colored_polygon(PackedVector2Array([Vector2(8,-1.6),Vector2(12,-1.6),Vector2(13,1),Vector2(14.5,6),Vector2(6.5,6),Vector2(8,1)]),Color("28363e")*cor)
	c.draw_colored_polygon(PackedVector2Array([Vector2(8.8,-0.9),Vector2(11.4,-0.9),Vector2(12.2,1.2),Vector2(13,4.6),Vector2(8,4.6),Vector2(8.8,1)]),Color("91a8b6")*cor)
	c.draw_line(Vector2(7.6,5),Vector2(13.6,5),Color("fffde8")*cor,0.9)

func item_martelo(cor):
	cabo(11,cor)
	c.draw_rect(Rect2(8.4,-4.2,5.2,9.4),Color("28363e")*cor)
	c.draw_rect(Rect2(9.1,-3.5,3.8,8),Color("91a8b6")*cor)
	c.draw_rect(Rect2(9.1,3.4,3.8,1.2),Color("fffde8")*cor)

func item_tocha(cor):
	cabo(8,cor)
	c.draw_rect(Rect2(7,-1.6,3,3.2),Color("4a3428")*cor)

func item_lanterna(_cor):
	# Pende da mão, sempre a prumo, com balanço pequeno.
	var a=sin(T*3.1)*0.10
	c.draw_line(Vector2.ZERO,Vector2(a*3,2.4),Color("3a2a26"),0.8)
	var q=Vector2(a*4,2.4)
	c.draw_rect(Rect2(q+Vector2(-3,0),Vector2(6,1.4)),Color("4a3428"))
	c.draw_rect(Rect2(q+Vector2(-2.5,1.4),Vector2(5,5)),Color("ffd27a") if acesa>0.05 else Color("4c4238"))
	c.draw_rect(Rect2(q+Vector2(-1.2,2.4),Vector2(2.4,3)),Color("fff7d0") if acesa>0.05 else Color("3a332c"))
	c.draw_rect(Rect2(q+Vector2(-3,6.4),Vector2(6,1.4)),Color("4a3428"))
var acesa=1.0

func item_flor(cor):
	c.draw_texture_rect(image("flor"),Rect2(-4.5,-10,9,14),false,cor)

func item_saco(cor):
	c.draw_rect(Rect2(-3.6,-0.5,7.2,6.5),Color("3a2417")*cor)
	c.draw_rect(Rect2(-3,0,6,5.4),Color("b98a52")*cor)
	c.draw_rect(Rect2(-1.8,-2,3.6,2),Color("8a5f34")*cor)
	c.draw_rect(Rect2(-1,1.6,2,2),Color("ffce5c")*cor)

func item_moeda(cor):
	c.draw_texture_rect(image("moeda"),Rect2(-2.5,-4.5,5,5),false,cor)

func item_tora(cor):
	c.draw_rect(Rect2(-13,-4,26,5),Color("42281c")*cor)
	c.draw_rect(Rect2(-12.4,-3.4,24.8,3.8),Color("9a6238")*cor)
	c.draw_rect(Rect2(-12.4,-3.4,24.8,1),Color("c98a4c")*cor)
	c.draw_rect(Rect2(11,-3.4,1.6,3.8),Color("f0c98a")*cor)

func item_caixa(cor):
	c.draw_rect(Rect2(-5,-5,10,9),Color("3a2417")*cor)
	c.draw_rect(Rect2(-4.3,-4.3,8.6,7.6),Color("c98a4c")*cor)
	c.draw_rect(Rect2(-4.3,-1,8.6,1),Color("8a5a34")*cor)

# Golpe da ferramenta em sincronia: impacto exatamente em `em` e a cada `cada` segundos. Devolve [mao, mao2, ang, desce].
func golpe(em,cada,alto=0.0):
	var u=fposmod((t-em)/cada+0.56,1)
	var g=FX.swing(u,"hammer" if cada<0.7 else "axe")
	var ang=lerpf(-2.2,0.18,g)
	return [Vector2(6,-15).lerp(Vector2(8.5,-9.5-alto),clampf(g,0,1)),Vector2(4,-13).lerp(Vector2(6,-8-alto),clampf(g,0,1)),ang,maxf(g,0)]

func moinho(x,y,k,par=1.0,o={}):
	L("moinho_torre",x,y,{"k":k,"par":par,"cor":o.get("cor",tint),"reg":"casa","id":"moinho"})
	var q=at(x,y-33*k,par)
	var s=S(par)*k
	for j in 4:
		c.draw_set_transform(q,T*0.9+j*PI/2,Vector2(s,s))
		var col=o.get("cor",tint)
		c.draw_rect(Rect2(-0.8,0,1.6,22),Color("5a3524")*col)
		c.draw_rect(Rect2(0.8,5,5.4,16.5),Color("2a1a22")*col)
		c.draw_rect(Rect2(1.2,5.6,4.4,15.3),Color("fff1d0")*col)
		for h in 3:c.draw_rect(Rect2(1.2,9+h*4,4.4,0.8),Color("c9a878")*col)
	c.draw_set_transform(q,0,Vector2(s,s))
	c.draw_rect(Rect2(-2,-2,4,4),Color("3a2a26"))
	c.draw_set_transform(Vector2.ZERO)
