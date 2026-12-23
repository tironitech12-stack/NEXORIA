extends RefCounted
# Esqueleto dos sprites: descobre onde ficam olhos, mechas soltas, saia e pernas em cada aparência
# (inclusive PNG importado) e monta uma folha única: corpo | mechas | rosto de olhos fechados.
# Se não reconhecer um traço, aquele detalhe simplesmente não é animado.

class Person:
	var tex:Texture2D
	var whole:Texture2D  # aparência original, para o desenho de longe
	var skin:=Color("d79763")
	var hip:=22          # primeira linha das pernas
	var legs:=22         # linha em que as pernas se separam (abaixo da saia)
	var skirt:=false
	var strands:=0       # linhas de cabelo solto abaixo do rosto
	var source:Image
	var ready:=true

static var cache={}
static var built_at:=-1

static func person(c,tex,revision:int)->Person:
	var known=c.drawings.get(revision) if revision!=0 else null
	var rig=cache.get(tex)
	if rig!=null and rig.source==known:return rig
	# No máximo uma aparência nova por quadro: ler a textura é a única parte cara.
	var now=Engine.get_process_frames()
	if built_at==now and rig==null and not cache.is_empty():
		var plain=Person.new()
		plain.tex=tex
		plain.whole=tex
		plain.ready=false
		return plain
	built_at=now
	if cache.size()>200:cache.clear()
	rig=build(known if known!=null else tex.get_image())
	rig.source=known
	rig.whole=tex
	cache[tex]=rig
	return rig

static func dark(p:Color)->bool:
	return p.a>0.5 and p.get_luminance()<0.17

static func build(source:Image)->Person:
	var rig=Person.new()
	var img=Image.create(60,29,false,Image.FORMAT_RGBA8)
	var src=source.duplicate()
	if src.is_compressed():src.decompress()
	src.convert(Image.FORMAT_RGBA8)
	var all=Rect2i(0,0,20,29)
	img.blit_rect(src,all,Vector2i.ZERO)
	img.blit_rect(src,all,Vector2i(40,0))
	rig.skin=face(src,rig.skin)
	eyes(rig,src,img)
	strands(rig,src,img)
	skirt(rig,src)
	rig.tex=ImageTexture.create_from_image(img)
	return rig

# Cor mais comum no meio do rosto; serve aos braços quando os olhos não são reconhecidos.
static func face(src,fallback:Color)->Color:
	var count={}
	var best=fallback
	var most=3
	for y in range(11,15):
		for x in range(8,12):
			var p=src.get_pixel(x,y)
			if p.a<=0.5 or p.get_luminance()<0.09:continue
			count[p]=count.get(p,0)+1
			if count[p]>most:
				most=count[p]
				best=p
	return best

# Dois traços verticais escuros, simétricos e cercados de pele.
static func eyes(rig,src,img):
	var spots=[]
	for x in range(5,15):
		var y=9
		while y<14:
			if dark(src.get_pixel(x,y)):
				var top=y
				while y<15 and dark(src.get_pixel(x,y)):y+=1
				var l=src.get_pixel(x-1,top)
				var r=src.get_pixel(x+1,top)
				var over=src.get_pixel(x,top-1)
				if y-top<=3 and not dark(l) and not dark(r) and l.a>0.5 and r.a>0.5 and not dark(over):spots.append([x,top,y-top])
			y+=1
	if spots.size()!=2 or spots[0][1]!=spots[1][1] or spots[1][0]-spots[0][0]<3:return
	var between=src.get_pixel((spots[0][0]+spots[1][0])/2,spots[0][1]+1)
	if between.a>0.5 and between.get_luminance()>0.12:rig.skin=between
	for s in spots:
		for k in s[2]:
			img.set_pixel(40+s[0],s[1]+k,rig.skin.darkened(0.42) if k==s[2]-1 else rig.skin)

# Cabelo que desce ao lado do rosto: mesma cor do topo da cabeça, colado na borda externa.
static func strands(rig,src,img):
	var tones={}
	for y in range(3,8):
		for x in range(5,15):
			var p=src.get_pixel(x,y)
			if p.a>0.5 and not near(p,rig.skin):tones[p.to_html(false)]=true
	var moved=[]
	var longest=0
	for left in [true,false]:
		for y in range(14,22):
			var x=2 if left else 17
			var dir=1 if left else -1
			while x!=(7 if left else 12) and src.get_pixel(x,y).a<=0.5:x+=dir
			var run=[]
			var locks=false
			while x!=(7 if left else 12) and run.size()<4:
				var p=src.get_pixel(x,y)
				var tone=tones.has(p.to_html(false))
				if not tone and not dark(p):break
				locks=locks or (tone and not dark(p)) or (tone and y<17)
				run.append(Vector2i(x,y))
				x+=dir
			if not locks:break
			moved.append_array(run)
			longest=maxi(longest,y-12)
	if longest<4:return
	rig.strands=longest
	for at in moved:
		img.set_pixel(20+at.x,at.y,src.get_pixel(at.x,at.y))
		img.set_pixel(at.x,at.y,Color(0,0,0,0))

static func near(a:Color,b:Color)->bool:
	return absf(a.r-b.r)+absf(a.g-b.g)+absf(a.b-b.b)<0.12

static func width(src,y)->int:
	var n=0
	for x in 20:
		if src.get_pixel(x,y).a>0.5:n+=1
	return n

# Saia ou veste: tecido largo ou inteiriço abaixo do quadril; só os pés andam por baixo.
static func skirt(rig,src):
	var last=22
	for y in range(23,28):
		var middle=src.get_pixel(9,y)
		var joined=middle.a>0.5 and src.get_pixel(10,y).a>0.5 and not dark(middle)
		if width(src,y)>=10 or joined:last=y
		else:break
	if last>=25 or width(src,23)>=10:
		rig.skirt=true
		rig.legs=mini(last+1,26)

# ---------------------------------------------------------------- animais
# Recortes em pixels da própria arte: pernas [x, largura, linha do quadril] de trás para a frente.
const BEASTS=[
	{"art":"animal1","scale":1.05,"width":34.0,"graze":0.26,"reach":0.0,
		"legs":[[14,2,23],[20,2,23],[28,2,23],[34,2,18]],
		"tail":Rect2(0,9,9,9),"tail_at":Vector2(9,15),"head":Rect2(27,0,17,18),"head_at":Vector2(30,14),
		"body":[Rect2(8,8,20,17),Rect2(27,17,7,7)]},
	{"art":"animal0","scale":0.82,"width":22.0,"graze":0.0,"reach":4.5,
		"legs":[[10,2,21],[15,2,21],[20,2,21],[24,2,19]],
		"ears":Rect2(19,3,7,6),"ears_at":Vector2(22,9),
		"body":[Rect2(5,9,26,13)]},
	{"art":"animal2","scale":0.95,"width":30.0,"graze":0.42,"reach":8.0,
		"legs":[[14,2,28],[20,2,28],[28,2,28],[34,2,24]],
		"head":Rect2(20,0,24,15),"head_at":Vector2(32,15),
		"body":[Rect2(8,14,26,16),Rect2(34,15,9,11)]},
	{"art":"animal3","scale":0.82,"width":28.0,"graze":0.24,"reach":0.0,
		"legs":[[14,2,21],[19,2,21],[26,2,21],[31,2,17]],
		"tail":Rect2(0,10,9,9),"tail_at":Vector2(9,14),"head":Rect2(27,0,15,17),"head_at":Vector2(30,13),
		"body":[Rect2(9,8,19,15),Rect2(28,16,3,6)]},
	{"art":"animal4","scale":0.82,"width":17.0,"graze":0.5,"reach":1.0,
		"legs":[[11,1,19],[17,1,19]],"wing":true,
		"head":Rect2(18,5,12,8),"head_at":Vector2(19,12),
		"body":[Rect2(2,7,16,13),Rect2(18,12,4,8)]},
	{"art":"animal5","scale":0.82,"width":27.0,"graze":0.2,"reach":0.0,
		"legs":[[12,2,20],[18,2,20],[26,2,20],[32,2,18]],
		"tail":Rect2(4,7,4,6),"tail_at":Vector2(8,11),"head":Rect2(26,6,14,13),"head_at":Vector2(28,13),
		"body":[Rect2(7,6,19,17),Rect2(25,18,7,4)]},
]

static func beast(species:int):
	return BEASTS[clampi(species,0,BEASTS.size()-1)]
