extends Node2D
# As cenas de animação do trailer. Cada quadro é função só do tempo: qualquer trecho pode ser regravado sozinho.
# Medidas em "pixels de arte": 1 = 4 pixels do vídeo, origem no centro da tela (480x270 visíveis).
const PERSONS=["person0","person1","person2","person3","models/m1","models/h6","models/m7","models/h2"]
var folder=""
var scene=""
var length=1.0
var Letters
var top
var t=0.0
var tex={}
var cam=Vector2.ZERO
var zm=1.0
var shake=Vector2.ZERO
var layers=[]
var c # camada em que se desenha agora
var river={}
var edge=[]

func _ready():
	texture_filter=CanvasItem.TEXTURE_FILTER_NEAREST
	river=JSON.parse_string(FileAccess.get_file_as_string(folder+"/rio.json"))
	edge=JSON.parse_string(FileAccess.get_file_as_string(folder+"/penhasco.json"))
	var add=CanvasItemMaterial.new()
	add.blend_mode=CanvasItemMaterial.BLEND_MODE_ADD
	for i in 6:
		var n=Node2D.new()
		if i%2==1:n.material=add
		n.draw.connect(paint.bind(i))
		add_child(n)
		layers.append(n)

func show_at(time):
	t=time
	call("move_"+scene)
	for n in layers:n.queue_redraw()
	if top!=null:top.queue_redraw()

func paint(i):
	c=layers[i]
	call("draw_"+scene,i)
	c.draw_set_transform(Vector2.ZERO)

func titles():
	c=top
	if has_method("text_"+scene):call("text_"+scene)

# ---------- ferramentas ----------
func image(n):
	if not tex.has(n):
		var own=folder+"/"+n+".png"
		tex[n]=ImageTexture.create_from_image(Image.load_from_file(own)) if FileAccess.file_exists(own) else load("res://art/"+n+".png")
	return tex[n]

static func rnd(i):
	return fposmod(sin(i*127.1+11.7)*43758.5453,1.0)

static func io(u):
	u=clampf(u,0,1)
	return u*u*u*(u*(u*6-15)+10)

static func outc(u):
	return 1-pow(1-clampf(u,0,1),3)

static func back(u):
	u=clampf(u,0,1)
	return 1+2.7*pow(u-1,3)+1.7*pow(u-1,2)

static func pulse(x,at,fall):
	return 0.0 if x<at else exp(-(x-at)/fall)

func size_at(par):
	return 4.0*(1+(zm-1)*par)

func at(x,y,par):
	return Vector2(960,540)+shake*par+(Vector2(x,y)-cam*par)*size_at(par)

# Sprite com os pés em (x,y). par = quanto acompanha a câmera (0 longe, 1 no plano da ação, >1 na frente).
func L(n,x,y,par,col=Color.WHITE,k=1.0,turn=0.0,squash=Vector2.ONE,flip=false):
	var im=image(n)
	put(im,Rect2(Vector2.ZERO,im.get_size()),x,y,par,col,k,turn,squash,flip)

func F(n,w,index,x,y,par,col=Color.WHITE,k=1.0,turn=0.0,squash=Vector2.ONE,flip=false):
	var im=image(n)
	put(im,Rect2(index*w,0,w,im.get_height()),x,y,par,col,k,turn,squash,flip)

func put(im,src,x,y,par,col,k,turn,squash,flip):
	var s=size_at(par)*k
	c.draw_set_transform(at(x,y,par),turn,Vector2((-s if flip else s)*squash.x,s*squash.y))
	c.draw_texture_rect_region(im,Rect2(-src.size.x/2,-src.size.y,src.size.x,src.size.y),src,col)
	c.draw_set_transform(Vector2.ZERO)

func wide(n,y,par,col,k=1.0,shift=0.0):
	# Repete a camada para os lados até cobrir a tela.
	var w=image(n).get_width()*k
	var mid=round((cam.x*par-shift)/w)
	for j in [-1,0,1]:L(n,shift+(mid+j)*w,y,par,col,k)

func dot(p,s,col):
	c.draw_rect(Rect2((p-Vector2(s,s)/2),Vector2(s,s)),col)

func light(x,y,par,r,col):
	var p=at(x,y,par)
	var q=r*size_at(par)
	c.draw_texture_rect(image("luz"),Rect2(p-Vector2(q,q),Vector2(q,q)*2),false,col)

func fill(col):
	c.draw_rect(Rect2(0,0,1920,1080),col)

func sky(n,a=1.0,dy=0.0):
	c.draw_texture_rect(image(n),Rect2(-320,-60-cam.y*0.35+dy,2560,1320),false,Color(1,1,1,a))

func stars(a,n=120):
	for i in n:
		var p=Vector2(rnd(i)*1960-20,rnd(i+500)*620)-cam*0.25
		var tw=0.55+0.45*sin(t*(1.2+rnd(i+90)*2.4)+i)
		var s=4 if i%5 else 8
		dot(p.snapped(Vector2(4,4)),s,Color(1,0.96,0.84,a*tw*(0.4+0.6*rnd(i+7))))
		if i%23==0:
			dot(p.snapped(Vector2(4,4))+Vector2(0,-8),4,Color(1,0.96,0.84,a*tw*0.35))
			dot(p.snapped(Vector2(4,4))+Vector2(0,8),4,Color(1,0.96,0.84,a*tw*0.35))
			dot(p.snapped(Vector2(4,4))+Vector2(-8,0),4,Color(1,0.96,0.84,a*tw*0.35))
			dot(p.snapped(Vector2(4,4))+Vector2(8,0),4,Color(1,0.96,0.84,a*tw*0.35))

func disc(x,y,par,r,hi,lo):
	var p=at(x,y,par).round()
	var step=4
	for q in range(-r,r,step):
		var half=round(sqrt(maxf(0,r*r-q*q))/step)*step
		c.draw_rect(Rect2(p.x-half,p.y+q,half*2,step),hi.lerp(lo,(q+r)/(2.0*r)))

func fog(y,par,col,seed_,n=16,speed=5.0,h=7.0):
	# Bancos de névoa em faixas de pixels, deslizando.
	var s=size_at(par)
	for i in n:
		var w=60+rnd(i+seed_)*120
		var x=fposmod(rnd(i+seed_+40)*620+t*speed*(0.6+rnd(i+seed_+80)*0.8)-cam.x*par,620)-310
		var yy=y+(rnd(i+seed_+20)-0.5)*h*2
		for k in 3:
			var ww=(w-k*22)*s
			var p=Vector2(960+x*s+(k*9)*s,540+(yy-k*3-cam.y*par)*s)
			c.draw_rect(Rect2(p.x-ww/2,p.y,ww,3*s),Color(col.r,col.g,col.b,col.a*(0.5+0.5*rnd(i+seed_+60))))

func wind(x,time):
	return 0.45+0.35*sin(time*1.7-x*0.045)+0.2*sin(time*4.3-x*0.11)+gust(time-x*0.004)

var gust_at=-9.0
func gust(time):
	var u=(time-gust_at)/0.9
	return 1.5*sin(clampf(u,0,1)*PI)

func ground(x):
	return edge[posmod(int(round(x))+320,640)]

# Penhasco com o topo por volta de y; o capim balança com o vento.
func ledge(y,par,col,blades=230,light_col=Color("a3c465")):
	L("penhasco",0,y+150-26,par,col)
	var s=size_at(par)
	for i in blades:
		var x=(rnd(i+900)-0.5)*560
		var h=3+int(rnd(i+901)*6)
		var base=at(x,y-26+ground(x)+1,par)
		var push=wind(x,t)*(h*0.42)
		var tone=Color("2b6444").lerp(light_col,rnd(i+902))*col
		tone.a=1
		for j in h:
			var u=(j+1.0)/h
			c.draw_rect(Rect2(base+Vector2(push*u*u*s-s/2,-(j+1)*s),Vector2(s,s+0.6)),tone.lightened(0.22*u))
		if i%17==0:dot(base+Vector2(push*s,-(h+1)*s),2*s,[Color("f6d36b"),Color("fff1d0"),Color("e98a8a")][i%3]*Color(col.r,col.g,col.b,1))

func top_of(x,y):
	return y-26+ground(x)+3

# Viajante de costas, com cajado e lanterna que balança.
func traveler(x,y,par,col,k,glow):
	var s=size_at(par)*k
	var foot=at(x,y,par)
	var breath=sin(t*2.1)*0.012
	var hand=foot+Vector2(15,-31)*s
	for j in 58:
		c.draw_rect(Rect2(foot+Vector2(16+sin(j*0.12)*0.6,-j-1)*s,Vector2(2,1.1)*s),(Color("6b4227") if j%7 else Color("8d5a34"))*col)
	F("capuz_costas",52,int(t*11)%16,x,y+3*k,par,col,k,0,Vector2(1,1+breath))
	c.draw_rect(Rect2(hand-Vector2(1.5,1.5)*s,Vector2(5,4)*s),Color("2a1424"))
	c.draw_rect(Rect2(hand+Vector2(-0.5,-0.5)*s,Vector2(3,2)*s),Color("c98a5b")*col)
	var hook=foot+Vector2(17,-58)*s
	c.draw_rect(Rect2(hook,Vector2(7,1.4)*s),Color("8d5a34")*col)
	var swing=0.16*sin(t*2.6)+0.12*wind(x,t)
	c.draw_set_transform(hook+Vector2(6,1)*s,-swing,Vector2(s,s))
	c.draw_rect(Rect2(-0.4,0,0.8,3),Color("3a2a26"))
	c.draw_rect(Rect2(-3,3,6,1.4),Color("4a3428"))
	c.draw_rect(Rect2(-2.5,4.4,5,6),Color("ffd27a") if glow>0 else Color("5a4a3a"))
	c.draw_rect(Rect2(-1.2,6,2.4,3.4),Color("fff7d0") if glow>0 else Color("4a3c32"))
	c.draw_rect(Rect2(-3,10.4,6,1.4),Color("4a3428"))
	c.draw_set_transform(Vector2.ZERO)

func lamp_spot(x,y,k):
	var swing=0.16*sin(t*2.6)+0.12*wind(x,t)
	return Vector2(x+(23+sin(swing)*7)*k,y-(57-cos(swing)*7)*k)

func glints(n,par,y0,col,x0=0.0):
	# Reflexos correndo pelo rio pintado em vale.png.
	for i in n:
		var row=int(pow(rnd(i+300),1.4)*150)+8
		var life=fposmod(t*(0.7+rnd(i+301))+rnd(i+302),1)
		var x=(river.cx[row]-360)+(rnd(i+303+floor(t*(0.7+rnd(i+301))+rnd(i+302)))-0.5)*river.meia[row]*1.5
		var p=at(x+x0,y0+row-170,par)
		var w=(2+row*0.06)*size_at(par)
		c.draw_rect(Rect2(p-Vector2(w/2,0),Vector2(w,size_at(par))),Color(col.r,col.g,col.b,col.a*sin(life*PI)))

func bird(p,s,phase,col):
	var up=sin(phase)
	c.draw_rect(Rect2(p,Vector2(2,1)*s),col)
	for side in [-1,1]:
		for j in 3:c.draw_rect(Rect2(p+Vector2(0.5+side*(j+1)*1.2-0.5,-up*(j+0.6)*0.9)*s,Vector2(1.5,1)*s),col)

func walker(n,x,y,par,col,k,phase,flip=false,hop=1.0):
	# Passo do próprio jogo: as pernas vêm da folha, alternadas, e o corpo quica.
	var im=image(n)
	var s=size_at(par)*k
	var up=abs(sin(phase))*1.8*hop
	c.draw_set_transform(at(x,y,par),0,Vector2(-s if flip else s,s))
	c.draw_rect(Rect2(-7,-1,14,2),Color(0,0.03,0.05,0.35))
	for side in [-1,1]:
		var stride=sin(phase)*side*2.4*hop
		var src=Rect2(3 if side<0 else 10,23,7,6)
		c.draw_texture_rect_region(im,Rect2(src.position.x-10+stride,-6-maxf(0,-stride)*0.8,7,6),src,col)
	c.draw_texture_rect_region(im,Rect2(-10,-29-up,20,23.4),Rect2(0,0,20,23.4),col)
	c.draw_set_transform(Vector2.ZERO)

func motes(n,col,rise,spread=1.0,size=4):
	for i in n:
		var u=fposmod(rnd(i+60)+t*rise*(0.5+rnd(i+61)),1)
		var p=Vector2(fposmod(rnd(i+62)*2000+sin(t*0.9+i)*40*spread-cam.x*3,1960)-20,1100-u*1140)
		dot(p,size if i%3 else size*1.5,Color(col.r,col.g,col.b,col.a*sin(u*PI)*(0.5+0.5*sin(t*3+i*2))))

func leaves(n,col,speed):
	for i in n:
		var u=fposmod(rnd(i+160)+t*speed*(0.6+0.5*rnd(i+161)),1)
		var p=Vector2(u*2100-90,rnd(i+162)*820+120+sin(u*9+i)*60)
		c.draw_set_transform(p,u*14+i,Vector2.ONE)
		c.draw_rect(Rect2(-6,-3,12,6),col.lerp(Color("e98a4a"),rnd(i+163)))
	c.draw_set_transform(Vector2.ZERO)

func fade(a,col=Color.BLACK):
	if a>0:c.draw_rect(Rect2(0,0,1920,1080),Color(col.r,col.g,col.b,clampf(a,0,1)))

func dust(x,y,par,age,n,col,power=1.0):
	if age<0 or age>0.8:return
	var u=age/0.8
	for i in n:
		var a=PI+PI*(i+0.5)/n
		var d=outc(u)*(14+rnd(i+70)*22)*power
		var p=at(x+cos(a)*d*1.5,y+sin(a)*d*0.55-2,par)
		dot(p,(5-4*u)*size_at(par)*power,Color(col.r,col.g,col.b,0.75*(1-u)))

# ---------- 1. noite ----------
func move_noite():
	var u=io(t/length)
	cam=Vector2(lerpf(-14,10,u),lerpf(-66,0,outc(t/length)))
	zm=lerpf(1.0,1.07,u)

func draw_noite(i):
	match i:
		0:
			sky("ceu_noite")
			stars(1)
			disc(-120,-78,0.12,74,Color("f4f0d8"),Color("b9c4d8"))
			var p=at(-120,-78,0.12)
			for q in [[-30,-18,20],[14,22,28],[26,-26,14]]:c.draw_rect(Rect2(p+Vector2(q[0],q[1]),Vector2(q[2],q[2]*0.7)).abs(),Color("a9b4cc66"))
			var fly=(t-1.05)/0.55
			if fly>0 and fly<1:
				for j in 22:dot(Vector2(1180+fly*520-j*13,120+fly*190-j*4.75),6 if j<3 else 4,Color(1,0.97,0.85,(1-j/22.0)*sin(fly*PI)))
			wide("serra0",38,0.2,Color("2b3d68"))
			wide("serra1",46,0.3,Color("1e2f56"),1.0,90)
			fog(40,0.35,Color(0.45,0.6,0.85,0.09),1)
			L("vale",0,186,0.5,Color(0.17,0.25,0.42))
			glints(46,0.5,186,Color(0.75,0.87,1,0.75))
			fog(60,0.55,Color(0.45,0.6,0.85,0.08),200,14)
		1:
			light(-120,-78,0.12,150,Color(0.5,0.6,0.85,0.35))
			var on=clampf((t-1.7)/0.5,0,1)*(0.8+0.2*sin(t*17))
			light(-62,84,0.5,30,Color(1,0.55,0.18,0.75*on))
			light(-62,84,0.5,7,Color(1,0.85,0.5,on))
			dot(at(-62,84,0.5),6,Color(1,0.8,0.4,on))
		2:
			var p=at(-62,82,0.5)
			var on=clampf((t-1.7)/0.5,0,1)
			for j in 7:
				var u=fposmod(t*0.35+j/7.0,1)
				dot(p+Vector2(u*26+sin(j+t)*4,-u*92),6+u*8,Color(0.6,0.66,0.8,0.22*on*(1-u)))
			wide("mata1",212,1.15,Color("0a1226"),1.6,40)
		3:motes(16,Color(0.8,1,0.5,0.8),0.10)
		4:fade(1-io(t/1.15))

func text_noite():
	if t>0.75:Letters.paint(c,"Tironi Tech apresenta".to_upper(),960,470,7,t-0.75,length-0.28-t,false,0.02)

# ---------- 2. caverna ----------
func cave_x():
	return -92+43*t

func move_caverna():
	cam=Vector2(lerpf(-62,48,smoothstep(-0.3,1.1,t/length)),4-3*sin(t*0.8))
	zm=lerpf(1.12,1.0,io(t/length))

const GEMS=[[-150,84,0.62,1.0,"azul",0],[-58,72,0.5,0.7,"roxo",0],[34,86,0.66,1.35,"azul",0],[118,70,0.5,0.8,"azul",0],[160,88,0.7,1.2,"roxo",0],[-104,112,1.18,1.2,"roxo",2],[196,116,1.2,1.5,"azul",2]]
func draw_caverna(i):
	var x=cave_x()
	match i:
		0:
			fill(Color("070c1a"))
			wide("gruta0",140,0.35,Color(1.15,1.2,1.35))
			fog(60,0.4,Color(0.2,0.55,0.75,0.10),30)
			for g in GEMS:
				if g[5]==0:L("cristal_"+g[4],g[0],g[1],g[2],Color(0.35,0.4,0.55).lerp(Color(1,1,1),gem(g,x)),g[3]*0.8)
			wide("gruta1",142,0.8,Color(1,1,1.1),1.0,60)
		1:
			for g in GEMS:
				if g[5]==0:
					var hue=Color(0.2,0.8,1) if g[4]=="azul" else Color(0.7,0.35,1)
					light(g[0],g[1]-24*g[3],g[2],64*g[3],Color(hue.r,hue.g,hue.b,0.12+0.5*gem(g,x)))
			light(x+17,50,1,120,Color(1,0.62,0.28,0.42+0.03*sin(t*19)))
		2:
			F("capuz_lado",56,int(t*13.3)%12,x,103,1,Color(0.95,0.88,0.9),1.5)
			var s=size_at(1)*1.5
			var hand=at(x+21,103-29*1.5,1)
			for j in 30:c.draw_rect(Rect2(hand+Vector2(0,(j-15))*s,Vector2(1.6,1.1)*s),Color("7a4c2c"))
			var hang=hand+Vector2(1,-15)*s
			c.draw_set_transform(hang,0.18*sin(t*7.0),Vector2(s,s))
			c.draw_rect(Rect2(-0.4,0,0.8,2.5),Color("3a2a26"))
			c.draw_rect(Rect2(-3,2.5,6,1.4),Color("5a4030"))
			c.draw_rect(Rect2(-2.5,3.9,5,5),Color("ffd27a"))
			c.draw_rect(Rect2(-1.2,5,2.4,3),Color("fff7d0"))
			c.draw_rect(Rect2(-3,8.9,6,1.4),Color("5a4030"))
			c.draw_set_transform(Vector2.ZERO)
			for j in 5:
				var u=fposmod(t*0.8+j*0.37,1)
				var dx=-120+j*66
				if u<0.6:dot(at(dx,-60+u*u*430,0.9),6,Color(0.6,0.95,1,0.8))
				else:
					for side in [-1,1]:dot(at(dx+side*(u-0.6)*22,94-sin((u-0.6)/0.4*PI)*7,0.9),5,Color(0.6,0.95,1,1-u))
		3:
			light(x+22,47,1,38,Color(1,0.75,0.4,0.75+0.06*sin(t*23)))
			light(x+22,47,1,16,Color(1,0.9,0.7,0.8))
			motes(46,Color(0.5,0.9,1,0.8),0.10,2.0)
		4:
			for g in GEMS:
				if g[5]==2:L("cristal_"+g[4],g[0],g[1]+10,g[2],Color(0.12,0.16,0.3).lerp(Color(0.6,0.7,0.9),gem(g,x)*0.7),g[3])
			wide("gruta2",150,1.55,Color(0.75,0.8,1),1.1,20)
			fade(1-io(t/0.35))

func gem(g,x):
	var away=(g[0]-cam.x*g[2])-(x-cam.x)
	return clampf(exp(-away*away/2600.0)*0.85+0.16+0.07*sin(t*2+g[0]),0,1)

# ---------- 3. penhasco ----------
func move_penhasco():
	gust_at=1.55
	var u=t/length
	cam=Vector2(lerpf(-22,-4,io(u)),lerpf(6,-2,io(u)))
	zm=lerpf(1.0,1.16,u*u*(3-2*u))

func dawn_land(glow,tint0,tint1,tint2):
	wide("serra0",36,0.18,tint0)
	wide("serra1",44,0.28,tint1,1.0,150)
	fog(38,0.32,Color(1,0.75,0.65,0.10+0.07*glow),5,16,4)
	L("vale",30,182,0.46,tint2)

func draw_penhasco(i):
	var u=t/length
	var warm=io(u)
	match i:
		0:
			sky("ceu_noite")
			stars(1-warm*0.75)
			sky("ceu_aurora",0.35+0.65*warm,40*(1-warm))
			dawn_land(warm,Color("3a3a6a").lerp(Color("7d5478"),warm),Color("2a2f58").lerp(Color("54416a"),warm),Color(0.20,0.27,0.44).lerp(Color(0.48,0.44,0.60),warm))
			glints(40,0.46,182,Color(1,0.8,0.7,0.3+0.5*warm),30)
			fog(66,0.5,Color(0.8,0.75,0.95,0.13),240,22,6,16)
		1:light(40,34,0.2,170,Color(1,0.5,0.28,0.10+0.50*warm*warm))
		2:
			ledge(94,1,Color(0.34,0.38,0.58).lerp(Color(0.62,0.52,0.62),warm),260)
			traveler(-52,top_of(-52,94),1,Color(0.52,0.50,0.70).lerp(Color(0.86,0.74,0.78),warm),1.5,1)
		3:
			var p=lamp_spot(-52,top_of(-52,94),1.5)
			light(p.x,p.y,1,46,Color(1,0.62,0.25,0.62+0.05*sin(t*21)))
			light(p.x,p.y,1,14,Color(1,0.9,0.6,0.7))
		4:
			leaves(9,Color("6f9a5a"),0.42 if t<1.5 else 0.42)
			fade(1-io(t/0.3))
		5:fade(pow(clampf((u-0.86)/0.14,0,1),2)*0.55,Color(1,0.72,0.42))

# ---------- 4. amanhecer ----------
func move_amanhecer():
	var u=io(t/length)
	cam=Vector2(lerpf(-46,34,outc(t/length*0.9)),lerpf(16,-4,outc(t/length)))
	zm=lerpf(1.14,1.0,outc(t/length))

func draw_amanhecer(i):
	var warm=outc(t/2.2)
	var sun=lerpf(34,-42,outc(t/3.6))
	match i:
		0:
			sky("ceu_aurora")
			sky("ceu_dia",io(t/3.4)*0.92)
			disc(24,sun,0.1,92,Color("fffbe0"),Color("ffc95e"))
			for j in 9:
				var x=fposmod(rnd(j+20)*560+t*3,560)-280
				var y=-92+rnd(j+21)*62
				for k in 3:c.draw_rect(Rect2(at(x-20+k*7,y-k*3,0.15),Vector2(52-k*15,3)*4),Color(1,0.86,0.72,0.55))
			dawn_land(1,Color("8a5f80").lerp(Color("8fb0c4"),warm),Color("5e4a74").lerp(Color("6f98a4"),warm),Color(0.55,0.48,0.62).lerp(Color(1,0.98,0.9),warm))
			glints(80,0.46,182,Color(1,0.95,0.75,0.9),30)
		1:
			var p=at(24,sun,0.1)
			for j in 14:
				var a=j/14.0*TAU+t*0.05
				var w=0.05+0.035*sin(j*2.3+t*0.9)
				var r=1500
				c.draw_colored_polygon(PackedVector2Array([p,p+Vector2.from_angle(a-w)*r,p+Vector2.from_angle(a+w)*r]),Color(1,0.72,0.35,0.075*warm))
			light(24,sun,0.1,190,Color(1,0.66,0.3,0.62))
		2:
			for j in 15:
				var b=t-0.2
				if b<0:continue
				var p=at(-96-absf(j-7)*13+(j%2)*5+b*62,30+(j-7)*6.5-b*30+rnd(j)*5+sin(b*2+j)*2,0.75)
				bird(p,3.6+rnd(j+4)*1.2,b*(15+rnd(j)*4)+j,Color("2c2438"))
			fog(78,0.6,Color(1,0.9,0.78,0.16*(1-warm*0.6)),260,20,9,16)
			var tint=Color(0.5,0.42,0.55).lerp(Color(1,0.98,0.92),warm)
			ledge(112,1.2,tint,240)
			var hop=maxf(0,sin(clampf((t-1.3)/0.55,0,1)*PI))
			var run=clampf(t-1.3,0,9)
			L("animal2",-120-run*4,top_of(-120-run*4,112)-hop*7,1.2,tint,1.5,-hop*0.10)
			L("animal0",96+run*17,top_of(96+run*17,112)-absf(sin(run*7))*7,1.2,tint,1.2)
			L("animal0",128+run*21,top_of(128+run*21,112)-absf(sin(run*7+1))*7,1.2,tint,1.0)
		3:motes(26,Color(1,0.85,0.5,0.7),0.12)
		4:leaves(7,Color("8fb35a"),0.3)
		5:fade(0.85*exp(-t*5.5),Color(1,0.86,0.6))

# ---------- 9. lobo ----------
const PAIRS=[[-150,8,0.55,1,0.79],[132,-4,0.5,0.9,1.19],[62,20,0.7,1.25,1.38],[-84,30,0.8,1.4,1.58],[176,34,0.85,1.5,1.78]]
func move_lobo():
	var kick=pulse(t,1.98,0.12)
	cam=Vector2(lerpf(-8,6,t/length),0)
	zm=1.0+0.10*io(t/length)+0.05*kick
	shake=Vector2(sin(t*90),cos(t*77))*14*kick

func wolf_x():
	return lerpf(-190,-30,outc((t-1.58)/1.3))

func draw_lobo(i):
	match i:
		0:
			sky("ceu_mata")
			disc(70,-70,0.1,60,Color("dfe6ee"),Color("9fb2c8"))
			wide("mata1",60,0.35,Color("3a5570"),1.5)
			fog(40,0.4,Color(0.5,0.65,0.8,0.10),60,18,9,14)
			wide("mata1",92,0.62,Color("24384f"),2.2,130)
		1:
			light(70,-70,0.1,130,Color(0.45,0.55,0.75,0.4))
		2:
			fog(70,0.7,Color(0.5,0.65,0.8,0.09),90,18,14,16)
			wide("mata1",136,1.0,Color("121f30"),3.0,70)
			for j in PAIRS.size():eyes(PAIRS[j],j)
		4:
			var x=wolf_x()
			var y=96
			c.draw_rect(Rect2(0,at(0,88,1).y,1920,900),Color("060b14"))
			for j in 240:
				var gx=(rnd(j+400)-0.5)*560
				var h=3+rnd(j+401)*7
				var s=size_at(1)
				var p=at(gx,90+rnd(j+402)*6,1)
				c.draw_rect(Rect2(p+Vector2(wind(gx,t)*h*0.3*s*0.5,-h*s),Vector2(s,h*s)),Color("0b1522").lerp(Color("22384c"),rnd(j+403)*0.8))
			if t>1.58:
				var walk=int((t-1.58)*11)%8 if t<2.75 else 1
				var rim=Color("46607c")
				F("lobo",84,walk,x+1,y-1,1,rim*2.2,2.2)
				F("lobo",84,walk,x,y,1,Color("7d92b0"),2.2)
				var e=Vector2(x+55,y-91)
				if not(t>2.62 and t<2.70):
					var q=at(e.x,e.y,1)
					c.draw_rect(Rect2(q-Vector2(14,9),Vector2(27,18)),Color("ffd34a"))
					c.draw_rect(Rect2(q-Vector2(3,10),Vector2(8,18)),Color("2a1408"))
			fog(98,1.15,Color(0.5,0.65,0.8,0.10),120,18,20,12)
		5:
			if t>1.58:light(wolf_x()+55,5,1,26,Color(1,0.75,0.2,0.75))
			for j in PAIRS.size():
				var g=PAIRS[j]
				if t>g[4]:light(g[0],g[1],g[2],20*g[3],Color(1,0.7,0.2,0.28*lid(g)))

func lid(g):
	var u=(t-g[4])/0.14
	if u<0:return 0.0
	if absf(t-g[4]-0.95)<0.05:return 0.1
	return back(u)

func eyes(g,j):
	var o=lid(g)
	if o<=0:return
	var s=size_at(g[2])*g[3]
	for side in [-1,1]:
		var p=at(g[0]+side*5*g[3],g[1],g[2])
		c.draw_rect(Rect2(p-Vector2(2.2*s,1.3*s*o),Vector2(4.4*s,2.6*s*o)),Color("ffcf4a"))
		c.draw_rect(Rect2(p+Vector2(-side*0.2*s-0.5*s,-1.3*s*o),Vector2(1*s,2.6*s*o)),Color("2a1408"))

# ---------- 12. confronto ----------
const JUMP=1.579
const HIT=2.10
func move_confronto():
	var k=pulse(t,0.79,0.14)*0.6+pulse(t,HIT,0.22)*1.6
	var chase=io((t-0.9)/1.2)
	cam=Vector2(lerpf(-16,12,chase),lerpf(0,6,chase))
	zm=1.0+0.13*chase+0.07*pulse(t,HIT,0.2)
	shake=Vector2(sin(t*97),cos(t*83))*20*k

func bolt():
	return maxf(pulse(t,0.79,0.10),maxf(pulse(t,0.95,0.12)*0.8,pulse(t,HIT,0.10)*0.7))

func draw_confronto(i):
	var b=bolt()
	match i:
		0:
			sky("ceu_tempestade")
			fade(b*0.75,Color("9fb4e0"))
			if t>0.79 and t<1.12:
				var p=Vector2(610,-10)
				for j in 13:
					var q=p+Vector2((rnd(j+floor(t*30)*0+3)-0.42)*130,52)
					c.draw_line(p,q,Color(0.95,0.97,1,b),14-j*0.7)
					if j%4==2:c.draw_line(q,q+Vector2(-90+rnd(j)*180,90),Color(0.8,0.88,1,b*0.8),5)
					p=q
			wide("serra1",48,0.25,Color("1a2438").lerp(Color("4d5f86"),b),1.0,60)
			wide("mata1",82,0.5,Color("0f1828").lerp(Color("20304a"),b),1.8,20)
			fog(74,0.6,Color(0.5,0.6,0.8,0.08),130,18,30,12)
		2:
			var ground_col=Color(0.30,0.36,0.50).lerp(Color(0.75,0.82,1),b)
			ledge(86,1,ground_col,220,Color("7da07a"))
			var wx=wolf_at()
			var pose=wolf_pose()
			var y=top_of(wx.x,86)
			F("lobo",84,pose[0],wx.x+2,y-wx.y-2,1,Color("7f98c0")*(0.7+b),1.7,pose[1],pose[2])
			F("lobo",84,pose[0],wx.x,y-wx.y,1,Color("56657f").lerp(Color("c9d6f0"),b),1.7,pose[1],pose[2])
			var hx=78+4*outc((t-HIT)/0.2)*float(t>HIT)-10*io((t-1.7)/0.35)
			var guard=io((t-1.0)/0.3)
			F("capuz_lado",56,3 if t<HIT else 9,hx,top_of(hx,86)+1,1,Color(0.72,0.66,0.78).lerp(Color(1,0.95,1),b),1.8,0.10*guard*(1-2*io((t-1.85)/0.2)),Vector2(1,1-0.06*guard),true)
			lantern_swing(hx,true)
			dust(wx.x-20,y,1,t-JUMP,9,Color(0.45,0.5,0.6))
			dust(-60,y,1,t-2.72,11,Color(0.45,0.5,0.6),1.2)
		3:
			var q=lantern_swing(0,false)
			light(q.x,q.y,1,92+30*pulse(t,HIT,0.3),Color(1,0.58,0.22,0.6+0.05*sin(t*23)))
			light(q.x,q.y,1,20,Color(1,0.9,0.6,0.8))
			var wx=wolf_at()
			var pose=wolf_pose()
			if absf(pose[1])<0.7:
				var e=Vector2(42.5*pose[2].x,-71*pose[2].y).rotated(pose[1])
				light(wx.x+e.x,top_of(wx.x,86)-wx.y+e.y,1,12,Color(1,0.7,0.2,0.9))
			if t>HIT and t<HIT+0.7:
				var u=(t-HIT)/0.7
				for j in 34:
					var a=rnd(j+600)*TAU
					var d=outc(u)*(20+rnd(j+601)*74)
					var p=at(34+cos(a)*d,28+sin(a)*d*0.8+u*u*40,1)
					dot(p,(3.2-2.8*u)*4,Color(1,0.6+0.35*rnd(j+602),0.25,1-u))
		4:
			for j in 130:
				var u=fposmod(rnd(j+700)+t*(1.5+rnd(j+701)*0.6),1)
				var p=Vector2(rnd(j+702)*2200-u*230-60,u*1240-80)
				c.draw_line(p,p+Vector2(-9,46),Color(0.7,0.82,1,0.15+0.20*rnd(j+703)),2)
		5:
			fade(b*0.25,Color(0.8,0.88,1))
			fade(pulse(t,HIT,0.09)*0.8,Color(1,0.85,0.6))

func wolf_at():
	if t<1.18:return Vector2(-118+t*20,0)
	if t<JUMP:return Vector2(-94-12*io((t-1.18)/0.35),0)
	if t<HIT:
		var u=(t-JUMP)/(HIT-JUMP)
		return Vector2(lerpf(-106,20,u),4*u*(1-u)*52+18*u)
	var u=clampf((t-HIT-0.06)/0.6,0,1)
	return Vector2(lerpf(20,-78,outc(u)),lerpf(18,0,u*u)+4*u*(1-u)*20)

func wolf_pose():
	if t<1.18:return [int(t*8)%8,0.0,Vector2.ONE]
	if t<JUMP:
		var u=io((t-1.18)/0.3)
		return [1,0.05*u,Vector2(1+0.10*u,1-0.24*u)]
	if t<HIT:
		var u=(t-JUMP)/(HIT-JUMP)
		return [8,lerpf(-0.42,0.22,u),Vector2(1.16-0.12*u,0.92+0.06*u)]
	var u=clampf((t-HIT-0.06)/0.62,0,1)
	return [8 if u<1 else 1,lerpf(-0.3,-TAU,io(u)) if u<1 else 0.0,Vector2.ONE if u<1 else Vector2(1.06,0.86+0.1*io((t-2.8)/0.3))]

func lantern_swing(hx,show):
	# O golpe com a lanterna: recua, varre e deixa um rastro de luz.
	var x=78-10*io((t-1.7)/0.35)
	var pull=io((t-1.2)/0.4)
	var hit=clampf((t-1.88)/0.24,0,1)
	hit=hit*hit*(3-2*hit)
	var a=lerpf(lerpf(-2.25,-1.0,pull),-3.35,hit)
	var base=Vector2(x-15,top_of(x,86)-42)
	var tip=base+Vector2.from_angle(a)*44
	if show:
		var s=size_at(1)
		if hit>0.05 and t<HIT+0.16:
			for j in 16:
				var b=lerpf(a,-1.0,j/16.0*hit)
				c.draw_arc(at(base.x,base.y,1),(44-j*0.4)*s,b,b+0.12,5,Color(1,0.75,0.35,0.55*(1-j/16.0)),s*3)
		c.draw_line(at(base.x,base.y,1),at(tip.x,tip.y,1),Color("24141c"),s*3)
		c.draw_line(at(base.x,base.y,1),at(tip.x,tip.y,1),Color("9a6238"),s*1.5)
		var p=at(tip.x,tip.y,1)
		c.draw_rect(Rect2(p-Vector2(5,5)*s,Vector2(10,11)*s),Color("3a2824"))
		c.draw_rect(Rect2(p-Vector2(3.5,3.5)*s,Vector2(7,8)*s),Color("ffce70"))
		c.draw_rect(Rect2(p-Vector2(1.6,1.6)*s,Vector2(3.4,4.6)*s),Color("fff8d8"))
	return tip

# ---------- 15. fogueira ----------
const SEATS=[[-96,0,0,0.0],[-62,-7,4,0.0],[62,-7,5,0.0],[98,0,6,0.0],[-134,5,1,0.35],[136,5,3,0.9]]
func move_fogueira():
	cam=Vector2(lerpf(10,-6,io(t/length)),lerpf(-8,4,outc(t/length)))
	zm=lerpf(0.98,1.12,io(t/length))

func flick():
	return 0.86+0.08*sin(t*11)+0.06*sin(t*23+1)

func draw_fogueira(i):
	var f=flick()
	match i:
		0:
			sky("ceu_noite")
			stars(1)
			wide("serra1",26,0.25,Color("1d2c50"),1.0,40)
			wide("mata1",66,0.5,Color("14233a").lerp(Color("4a3a3c"),0.35*f),1.6,20)
			for h in [["house",-172,2.0],["hut",150,2.0],["shop",218,2.0]]:L(h[0],h[1],68,0.62,Color(0.30,0.32,0.5).lerp(Color(0.85,0.55,0.4),0.3*f),h[2])
			var s=size_at(1)
			c.draw_rect(Rect2(0,at(0,62,0.8).y,1920,900),Color("13222c"))
			for j in 26:
				var y=62+j*4
				var glow=exp(-pow((y-94)/34.0,2))
				var half=lerpf(60,250,j/26.0)*(0.8+0.5*glow)
				var p=at(0,y,0.9)
				c.draw_rect(Rect2(p.x-half*s*0.8,p.y,half*s*1.6,4.4*s),Color(0.62,0.36,0.17,0.32*glow*f))
		1:
			for q in [[-181,52],[-163,52],[146,54],[208,50],[228,50]]:light(q[0],q[1],0.62,16,Color(1,0.65,0.25,0.6))
			light(0,82,1,170,Color(1,0.45,0.14,0.42*f))
		2:
			for g in SEATS:sitter(g,f)
			L("campfire",0,104,1,Color(1,0.95,0.9),2.4)
			flames(0,94,f)
			for j in 26:
				var u=fposmod(rnd(j+20)+t*(0.32+rnd(j+21)*0.3),1)
				var p=at(sin(t*1.4+j*2)*12*u+(rnd(j+22)-0.5)*18+u*16,86-u*150,1)
				dot(p,7*(1-u*0.6),Color(1,0.75-0.3*u,0.25,1-u))
			bubble(-60,24,"ico_tora",t-0.95)
			bubble(66,24,"house",t-1.75)
			bubble(-98,30,"ico_fruta",t-2.75)
		3:
			light(0,82,1,64,Color(1,0.62,0.22,0.7*f))
		4:
			F("capuz_costas",52,int(t*8)%16,-34,166,1.35,Color(0.40,0.30,0.38),2.0)
			L("costas4",60,164,1.35,Color(0.32,0.26,0.36),3.4,0,Vector2(1,1+0.012*sin(t*2.4)))
			L("costas3",104,170,1.35,Color(0.28,0.24,0.34),3.4,0,Vector2(1,1+0.012*sin(t*2.4+1)))
			fade(1-io(t/0.28))
		5:
			light(-34,64,1.35,60,Color(1,0.45,0.15,0.16*f))
			motes(14,Color(1,0.7,0.3,0.6),0.16)

func sitter(g,f):
	var x=g[0]
	var y=100+g[1]
	var col=Color(0.62,0.5,0.55).lerp(Color(1.05,0.86,0.68),f*(1-absf(x)/210.0))
	var come=clampf((t-g[3])/1.25,0,1)
	if g[3]>0 and come<1:
		var from=x*1.9
		walker(PERSONS[g[2]],lerpf(from,x,outc(come)),y+4,1,col,2.4,t*13,x>0,1-come*0.3)
		return
	var land=t-g[3]-1.25 if g[3]>0 else 9.0
	var sq=1-0.16*exp(-land*7)*cos(land*18) if land<1 else 1.0
	var breathe=1+0.012*sin(t*2.6+x)
	var im=image(PERSONS[g[2]])
	L("stump",x,y+7,1,col*Color(0.8,0.75,0.8),2.0)
	var nod=sin(t*3.1+x)*0.02
	var s=size_at(1)*2.4
	c.draw_set_transform(at(x,y,1),nod,Vector2(s,s*sq*breathe))
	c.draw_texture_rect_region(im,Rect2(-10,-24,20,24),Rect2(0,0,20,24),col)
	c.draw_set_transform(Vector2.ZERO)

func flames(x,y,f):
	# Línguas de fogo em blocos: base larga, ponta que dança.
	var s=size_at(1)*2
	for lay in [[9,15,Color("c4391c")],[7,12,Color("ff7920")],[5,8.5,Color("ffbf32")],[2.6,5,Color("fff3a8")]]:
		for j in range(int(lay[1])):
			var u=j/float(lay[1])
			var w=lay[0]*pow(1-u,0.8)*(0.9+0.2*sin(t*17+j*0.9))
			var dx=sin(t*9-j*0.55)*2.6*u+sin(t*15-j*0.8)*1.2*u
			c.draw_rect(Rect2(at(x,y,1)+Vector2(dx-w/2,-j-1)*s,Vector2(w,1.15)*s),lay[2])

func bubble(x,y,icon,age):
	if age<0:return
	var k=back(age/0.28)*(1-io((age-1.55)/0.2))
	if k<=0.02:return
	var p=at(x,y+sin(t*3+x)*0.8,1)
	c.draw_set_transform(p,0,Vector2(k,k)*size_at(1))
	c.draw_rect(Rect2(-11,-19,22,18),Color("2a1b24"))
	c.draw_rect(Rect2(-12,-18,24,16),Color("2a1b24"))
	c.draw_rect(Rect2(-11,-18,22,16),Color("fff4d9"))
	c.draw_rect(Rect2(-3,-2,6,2),Color("fff4d9"))
	c.draw_rect(Rect2(-1,0,3,2),Color("fff4d9"))
	var im=image(icon)
	var w=im.get_size()*(16.0/im.get_width() if im.get_width()<=16 else 20.0/im.get_width())
	c.draw_texture_rect(im,Rect2(Vector2(-w.x/2,-10-w.y/2),w),false)
	c.draw_set_transform(Vector2.ZERO)

# ---------- 18. a vila crescendo ----------
const BEAT=0.5172
# [arte, x, fileira (0 fundo, 1 frente), batida em que nasce, escala]
const TOWN=[["hut",-8,1,0.0,1.5],["campfire",30,1,0.5,1.3],["house",74,1,1.0,1.5],["hut",-70,0,1.5,1.3],["sawmill",-92,1,2.0,1.5],["house",20,0,2.5,1.25],["depot",150,1,3.0,1.5],["shop",-176,1,3.5,1.5],["house",96,0,4.0,1.25],["hut",-140,0,4.5,1.3],["shop",168,0,5.0,1.25],["house",222,1,5.5,1.5],["house",-224,0,6.0,1.25],["furnace",112,1,6.25,1.3],["bench",-44,1,6.5,1.3]]
func move_vila():
	gust_at=2.4
	cam=Vector2(lerpf(18,0,io(t/length)),lerpf(34,4,outc(t/length)))
	zm=lerpf(1.55,1.0,io(t/length*1.05))
	shake=Vector2(0,4)*pulse(fposmod(t,BEAT),0,0.07)

func hours():
	# 0 manhã, 1 tarde, 2 noite, 3 manhã de novo
	return clampf(t/length,0,1)*3.05

func daytint():
	var h=hours()
	var list=[Color(1,1,0.97),Color(1.05,0.72,0.58),Color(0.28,0.34,0.58),Color(1,0.98,0.92),Color(1,1,0.95)]
	return list[int(h)].lerp(list[int(h)+1],smoothstep(0.25,0.8,h-int(h)))

func draw_vila(i):
	var h=hours()
	var tint=daytint()
	var night=clampf(1-absf(h-2.0)/0.72,0,1)
	match i:
		0:
			sky("ceu_dia")
			sky("ceu_tarde",smoothstep(0.25,0.8,h)*(1-smoothstep(2.4,2.9,h)))
			sky("ceu_noite",smoothstep(1.2,1.75,h)*(1-smoothstep(2.25,2.8,h)))
			stars(night)
			var arc=(h+0.45)/2.05 if h<1.6 else ((h-1.6)/0.85 if h<2.45 else (h-2.45)*0.7)
			var isun=h<1.6 or h>=2.45
			disc(-260+arc*520,20-sin(arc*PI)*118,0.1,62 if isun else 48,Color("fffbe0") if isun else Color("eef0e6"),Color("ffc95e") if isun else Color("aebbd0"))
			for j in 8:
				var x=fposmod(rnd(j+20)*560+t*46,560)-280
				for k in 3:c.draw_rect(Rect2(at(x-20+k*7,-86+rnd(j+21)*52-k*3,0.15),Vector2(52-k*15,3)*4),Color(1,0.93,0.86,0.5)*Color(tint.r,tint.g,tint.b,1))
			wide("serra0",40,0.2,Color(0.62,0.74,0.84)*tint)
			wide("serra2",52,0.35,Color(0.42,0.62,0.6)*tint,1.0,80)
			wide("mata0",66,0.55,tint*Color(0.85,0.92,0.95),1.5,30)
		2:
			c.draw_rect(Rect2(0,at(0,58,0.8).y,1920,900),Color("3b7f4a")*tint*Color(1,1,1,1))
			for j in 60:
				var p=at((rnd(j+800)-0.5)*620,60+rnd(j+801)*34,0.8)
				c.draw_rect(Rect2(p,Vector2(3+rnd(j)*7,1)*4),Color("5d9b4e")*tint)
			for g in [[-40,0,1.8],[52,0,2.2],[-190,0,1.2],[130,0,3.0],[196,0,4.2],[-108,0,3.8]]:tree_out(g,tint)
			for g in TOWN:
				if g[2]==0:rise(g,tint)
			for j in 5:
				var x=fposmod(j*113+t*(16+j*3)*(1 if j%2 else -1),520)-260
				if t>j*BEAT*0.9:walker(PERSONS[j+1],x,76,0.8,tint,1.1,t*14+j,j%2==0)
			ledge(104,1,tint,230)
			for g in TOWN:
				if g[2]==1:rise(g,tint)
			for j in 7:
				var x=fposmod(j*97+40+t*(20+j*4)*(1 if j%2 else -1),560)-280
				if t>j*BEAT*0.7:walker(PERSONS[j],x,top_of(x,104)+6,1.05,tint,1.5,t*15+j,j%2==0)
		3:
			for g in TOWN:
				var age=t-g[3]*BEAT
				if age<0.3:continue
				var y=base_y(g)
				if g[0] in ["house","hut","shop"]:light(g[1],y-16*g[4],0.8 if g[2]==0 else 1.0,26*g[4],Color(1,0.62,0.22,0.75*night))
				elif g[0] in ["campfire","furnace"]:light(g[1],y-8,1,(34+3*sin(t*19))*(0.6+0.6*night),Color(1,0.5,0.16,0.5+0.4*night))
		4:
			for g in TOWN:
				var age=t-g[3]*BEAT
				dust(g[1],base_y(g),0.8 if g[2]==0 else 1.0,age-0.08,12,Color(0.93,0.84,0.66),g[4]*0.8)
				if age>0.05 and age<0.7:
					for j in 9:
						var a=-PI*(j+0.5)/9
						var u=age/0.65
						var p=at(g[1]+cos(a)*u*46,base_y(g)-14+sin(a)*u*44+u*u*44,1)
						c.draw_rect(Rect2(p,Vector2(12,6)),Color("e0a05a") if j%2 else Color("8a5428"))
			leaves(6,Color("8fb35a"),0.5)

func base_y(g):
	return 74.0 if g[2]==0 else top_of(g[1],104)

func rise(g,tint):
	var age=t-g[3]*BEAT
	if age<0:return
	var k=back(age/0.30)
	var wob=exp(-age*8)*sin(age*30)
	L(g[0],g[1],base_y(g),0.8 if g[2]==0 else 1.0,tint,g[4],0,Vector2(k*(1-0.18*wob),k*(1+0.22*wob)))

func tree_out(g,tint):
	# As árvores tombam para a vila caber.
	var age=t-g[2]*BEAT
	var fall=clampf(age/0.5,0,1)
	if fall>=1:return
	L("tree%d"%(int(absf(g[0]))%6),g[0],76,0.8,Color(tint.r,tint.g,tint.b,1-pow(fall,4)),1.0,fall*fall*1.45)

# ---------- 28. corrida ----------
func move_corrida():
	cam=Vector2(t*150-60,2+2*sin(t*9))
	zm=lerpf(1.10,1.0,outc(t/length))

func draw_corrida(i):
	var flash=pow(clampf((t/length-0.80)/0.20,0,1),1.6)
	match i:
		0:
			sky("ceu_tarde")
			disc(70,14,0.02,120,Color("fffbd2"),Color("ffbd54"))
			wide("serra0",38,0.06,Color("b56a6e"))
			wide("serra1",48,0.14,Color("80506a"),1.0,60)
			wide("mata0",62,0.34,Color("6d4a5a"),1.7)
			wide("mata1",96,0.62,Color("4a3648"),1.5,50)
		1:light(70,14,0.02,220,Color(1,0.6,0.28,0.65))
		2:
			var s=size_at(1)
			c.draw_rect(Rect2(0,at(0,84,1).y,1920,900),Color("3a4a3c"))
			for j in 260:
				var gx=cam.x+fposmod(rnd(j+800)*600-cam.x,600)-300
				var h=4+rnd(j+801)*8
				var bend=(1.0+0.6*sin(t*8-gx*0.05))*h*0.35
				var p=at(gx,86+rnd(j+802)*5,1)
				for k in 3:c.draw_rect(Rect2(p+Vector2(-bend*k*k*0.22*s,-h*s*(k+1)/3.0),Vector2(s,h*s/3.0+1)),Color("4c6b43").lerp(Color("e9a65a"),rnd(j+803)*0.4+k*0.14))
			var tint=Color(1,0.80,0.70)
			for j in 4:
				var x=cam.x-50-j*46+sin(t*2+j)*5
				walker(PERSONS[[4,1,5,3][j]],x,92+j%2*3,1,tint,2.7,t*21+j*1.3,false,1.5)
			var deer=fposmod(t*1.55,1)
			L("animal2",cam.x+128,88-sin(deer*PI)*22,1,tint,1.9,lerpf(-0.22,0.2,deer))
			F("capuz_lado",56,int(t*21)%12,cam.x+18,94-absf(sin(t*11))*3,1,Color(1,0.86,0.8),1.65,0.10)
			for j in 12:
				var u=fposmod(t*2.6+j/12.0,1)
				dot(at(cam.x+18-(j%5)*40-u*46,92-sin(u*PI)*8,1),(3.6-3*u)*4,Color(0.95,0.72,0.48,0.55*(1-u)))
		3:motes(20,Color(1,0.8,0.4,0.8),0.2)
		4:
			var s=size_at(1.9)
			c.draw_rect(Rect2(0,at(0,130,1).y,1920,400),Color("1c1826"))
			for j in 150:
				var gx=fposmod(rnd(j+840)*560-cam.x*1.9,560)-280
				var h=10+rnd(j+841)*22
				for k in 5:c.draw_rect(Rect2(960+(gx-k*k*(0.35+0.12*sin(t*9+j)))*s,540+(132-(k+1)*h/5)*s,(2.4-k*0.35)*s,(h/5+0.5)*s),Color("1c1826").lerp(Color("5a3440"),k*0.16))
			leaves(12,Color("ffb35a"),0.9)
		5:fade(flash,Color(1,0.93,0.76))

# ---------- 29. respiro e título ----------
const TITLE_AT=4.1379
const NAME=["N","E","X","O","R","I","A"]
func move_titulo():
	gust_at=TITLE_AT-0.1
	var u=io(t/4.6)
	cam=Vector2(lerpf(-26,0,u),lerpf(26,-14,u))
	zm=lerpf(1.42,1.0,u)

const FRIENDS=[[8,"costas4",0.0,0],[46,"costas1",0.0,0],[-92,"costas2",1.1,-1],[84,"costas7",1.7,1],[-130,"costas0",2.3,-1],[120,"costas3",2.9,1]]
func draw_titulo(i):
	match i:
		0:
			sky("ceu_tarde")
			stars(0.35*io((t-3)/4),70)
			disc(0,20,0.1,124,Color("fffbd2"),Color("ffb04a"))
			for j in 10:
				var x=fposmod(rnd(j+20)*600+t*2.2,600)-300
				for k in 3:c.draw_rect(Rect2(at(x-20+k*8,-70+rnd(j+21)*72-k*3,0.12),Vector2(64-k*18,3)*4),Color(1,0.74,0.54,0.38))
		1:light(0,20,0.1,210,Color(1,0.55,0.22,0.60+0.03*sin(t*1.7)))
		2:
			if t>TITLE_AT-1.0:logo()
			wide("serra0",40,0.18,Color("a95f68"))
			wide("serra1",48,0.28,Color("76496a"),1.0,150)
			fog(42,0.32,Color(1,0.7,0.5,0.16),5,16,4)
			L("vale",0,186,0.46,Color(0.80,0.58,0.56))
			glints(70,0.46,186,Color(1,0.82,0.55,0.9))
			for j in 13:
				var q=home(j)
				L("mini_"+["house","hut","shop","house","hut","sawmill","house","hut","depot"][j%9],q.x,q.y,0.46,Color(0.88,0.62,0.58),q.z)
				for k in 5:
					var u=fposmod(t*0.22+k/5.0+rnd(j),1)
					if j%3==0:dot(at(q.x+3+u*9+sin(t+k)*1.5,q.y-19*q.z-u*24,0.46),(1.5+u*3)*4,Color(0.9,0.75,0.75,0.22*(1-u)))
		3:
			for j in 13:
				var q=home(j)
				light(q.x,q.y-7*q.z,0.46,15*q.z,Color(1,0.7,0.3,0.8*io((t-0.5-j*0.13)/0.6)))
		4:
			ledge(100,1,Color(0.66,0.48,0.52),260,Color("ffb870"))
			for g in FRIENDS:
				var come=clampf((t-g[2])/1.5,0,1)
				var x=lerpf(g[0]+g[3]*120,g[0],outc(come))
				var col=Color(0.74,0.52,0.56)
				if come<1 and g[3]!=0:walker(g[1],x,top_of(x,100)+2,1,col,2.15,t*13,false,1-come*0.4)
				else:L(g[1],x,top_of(x,100)+2,1,col,2.15,0,Vector2(1,1+0.012*sin(t*2.2+x)))
			traveler(-44,top_of(-44,100),1,Color(0.88,0.62,0.62),1.25,1)
		5:
			var p=lamp_spot(-44,top_of(-44,100),1.25)
			light(p.x,p.y,1,38,Color(1,0.62,0.25,0.6+0.05*sin(t*21)))
			light(p.x,p.y,1,12,Color(1,0.9,0.6,0.7))
			motes(30,Color(1,0.78,0.4,0.8),0.09)
			fade(0.95*exp(-t*3.2),Color(1,0.9,0.72))
			fade(0.30*pulse(t,TITLE_AT,0.35),Color(1,0.75,0.4))

func home(j):
	# Casas nas clareiras, longe do rio e maiores conforme a distância encurta.
	var row=[24,30,36,42,50,58,66,40,54,72,82,62,90][j]
	var side=[-1,1,-1,1,-1,1,-1,-1,1,1,-1,-1,1][j]
	var x=river.cx[row]-360+side*(river.meia[row]*1.7+16+rnd(j+50)*42)
	return Vector3(x,186-170+row,0.42+row*0.0062)

func logo():
	# As letras nascem atrás das serras, como na abertura do jogo, uma puxando a outra.
	var cell=26
	var left=960-41*cell/2.0
	for lay in 4:
		for g in 7:
			var u=clampf((t-(TITLE_AT-0.86)-g*0.06)/0.80,0,1)
			var y0=lerpf(640,128,1+1.9*pow(u-1,3)+0.9*pow(u-1,2))
			var beat=1.0+0.0*g
			var rows=Letters.G[NAME[g]]
			var w=5 if NAME[g]!="I" else 5
			var shape=rows if NAME[g]!="I" else ["11111","00100","00100","00100","00100","00100","11111"]
			for y in 7:
				for x in w:
					if shape[y][x]=="0":continue
					var r=Rect2(left+(6*g+x)*cell*beat,y0+y*cell,cell,cell)
					match lay:
						0:c.draw_rect(r.grow(18),Color(1,0.8,0.38,0.05))
						1:c.draw_rect(Rect2(r.position+Vector2(0,11),r.size).grow(8),Color("2a1c33"))
						2:c.draw_rect(r.grow(6),Color("552c38"))
						3:
							var col=Color("fffbd6").lerp(Color("ffad4c"),y/6.0)
							var shine=exp(-pow((6*g+x+y*0.7-(t-TITLE_AT-0.9)*26)/2.6,2))
							c.draw_rect(r,col.lerp(Color.WHITE,shine))
							c.draw_rect(Rect2(r.position,Vector2(cell,4)),Color(1,1,1,0.28))

func text_titulo():
	if t>6.05:Letters.paint(c,"Um jogo de Tironi Tech".to_upper(),960,378,7,t-6.05,99,false,0.02)
	fade(io((t-(length-1.15))/1.0))
