extends RefCounted
# Desenho do habitante: 20x29 pixels indexados, até 15 cores (0 é transparente).
# Texto enviado ao servidor: "RRGGBB…" das cores, um ponto e um dígito hexadecimal por pixel.
const W=20
const H=29
const SIZE=W*H
const COLORS=15
const MIN_INK=20
const MAX_FILE=65536
const DEFAULT=["271e2a","59302a","a34322","d69942","fff1d0","ecab70","b36a48","814335","dc5c33","2e8c97","905591","508547","603736","ffbb49","8f959c"]

static func blank():
	var pix=PackedByteArray()
	pix.resize(SIZE)
	return {"pal":DEFAULT.map(func(s):return Color(s)),"pix":pix}

static func ink(d):
	return SIZE-d.pix.count(0)

static func encode(d):
	var slots={}
	var pal=""
	var body=""
	for v in d.pix:
		if v>0 and not slots.has(v):
			slots[v]=slots.size()+1
			pal+=d.pal[v-1].to_html(false)
		body+="%x"%(slots[v] if v>0 else 0)
	return pal+"."+body

# Devolve null se o texto não for um desenho válido (ele pode vir de outro jogador).
static func decode(text):
	if not text is String or text.length()>COLORS*6+1+SIZE:return null
	var cut=text.find(".")
	if cut<6 or cut%6!=0 or cut>COLORS*6 or text.length()!=cut+1+SIZE:return null
	var d={"pal":[],"pix":PackedByteArray()}
	for i in cut/6:
		var code=text.substr(i*6,6)
		if not code.is_valid_hex_number():return null
		d.pal.append(Color(code))
	d.pix.resize(SIZE)
	for i in SIZE:
		var v="0123456789abcdef".find(text[cut+1+i])
		if v<0 or v>d.pal.size():return null
		d.pix[i]=v
	return d

static func image(d):
	var img=Image.create_empty(W,H,false,Image.FORMAT_RGBA8)
	for i in SIZE:
		if d.pix[i]>0:img.set_pixel(i%W,i/W,d.pal[d.pix[i]-1])
	return img

# Encaixa a imagem (até 20x29) com os pés na base e reduz para no máximo 15 cores.
static func from_image(source):
	var img=source.duplicate()
	img.convert(Image.FORMAT_RGBA8)
	var left=(W-img.get_width())/2
	var top=H-img.get_height()
	var seen={}
	for y in img.get_height():
		for x in img.get_width():
			var c=img.get_pixel(x,y)
			if c.a<0.5:continue
			var key=c.to_html(false)
			if not seen.has(key):seen[key]=[]
			seen[key].append((y+top)*W+x+left)
	var d={"pal":[],"pix":PackedByteArray()}
	d.pix.resize(SIZE)
	for box in boxes(seen):
		var sum=Vector3.ZERO
		var total=0
		for key in box:
			var c=Color(key)
			var n=seen[key].size()
			sum+=Vector3(c.r,c.g,c.b)*n
			total+=n
		sum/=total
		d.pal.append(Color(box[0]) if box.size()==1 else Color(Color(sum.x,sum.y,sum.z).to_html(false)))
		for key in box:
			for i in seen[key]:d.pix[i]=d.pal.size()
	return d

# Corte mediano: divide o grupo de cores mais espalhado até chegar ao limite.
static func boxes(seen):
	if seen.is_empty():return []
	if seen.size()<=COLORS:return seen.keys().map(func(k):return [k])
	var groups=[seen.keys()]
	while groups.size()<COLORS:
		var best=-1
		var spread=0.0
		var axis=0
		for i in groups.size():
			var low=Vector3.ONE
			var high=Vector3.ZERO
			for key in groups[i]:
				var c=Color(key)
				var v=Vector3(c.r,c.g,c.b)
				low=low.min(v)
				high=high.max(v)
			var span=high-low
			if span[span.max_axis_index()]>spread:
				spread=span[span.max_axis_index()]
				axis=span.max_axis_index()
				best=i
		var group=groups[best]
		group.sort_custom(func(a,b):return Color(a)[axis]<Color(b)[axis])
		groups[best]=group.slice(0,group.size()/2)
		groups.append(group.slice(group.size()/2))
	return groups

# Arquivo NÃO CONFIÁVEL: confere tudo antes de decodificar. Devolve {"data"} ou {"error"}.
static func from_png(bytes):
	if bytes.size()>MAX_FILE:return {"error":"Arquivo grande demais. O limite é 64 KB."}
	if bytes.size()<45 or bytes.slice(0,8)!=PackedByteArray([137,80,78,71,13,10,26,10]):return {"error":"Este arquivo não é um PNG."}
	if be32(bytes,8)!=13 or bytes.slice(12,16)!="IHDR".to_ascii_buffer():return {"error":"PNG inválido ou corrompido."}
	var w=be32(bytes,16)
	var h=be32(bytes,20)
	if w<1 or h<1:return {"error":"PNG inválido ou corrompido."}
	if w>W or h>H:return {"error":"A imagem tem %d×%d pixels. O limite é %d×%d."%[w,h,W,H]}
	# Só os blocos essenciais chegam ao decodificador; metadados comprimidos ficam de fora.
	var clean=bytes.slice(0,8)
	var at=8
	var ended=false
	while at+12<=bytes.size() and not ended:
		var length=be32(bytes,at)
		if length>bytes.size()-at-12:break
		var kind=bytes.slice(at+4,at+8).get_string_from_ascii()
		if kind=="IHDR" and at!=8:break
		if kind in ["IHDR","PLTE","tRNS","IDAT","IEND"]:clean.append_array(bytes.slice(at,at+12+length))
		ended=kind=="IEND"
		at+=12+length
	var img=Image.new()
	if not ended or img.load_png_from_buffer(clean)!=OK or img.get_width()!=w or img.get_height()!=h:return {"error":"PNG inválido ou corrompido."}
	var d=from_image(img)
	if ink(d)<MIN_INK:return {"error":"A imagem está quase toda transparente."}
	return {"data":d}

static func be32(b,at):
	return b[at]<<24|b[at+1]<<16|b[at+2]<<8|b[at+3]
