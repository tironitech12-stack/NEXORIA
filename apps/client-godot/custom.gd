extends RefCounted
const FIELDS=["Pele","Cabelo","Penteado","Curiosidade","Cautela","Estoque"]
const LEVELS=[["Mel","Cobre","Areia","Ébano"],["Castanho","Preto","Ruivo","Loiro"],["Curto","Longo","Coque","Crista"],["Baixa","Média","Alta","Muito alta"],["Baixa","Média","Alta","Muito alta"],["Mínimo","Moderado","Alto","Máximo"]]
const GENDERS=["Homem","Mulher"]
const WEAR=[["Túnica","Colete de couro","Veste longa","Peles"],["Nenhum","Colar","Pena","Bolsa"]]
const MODELS=[["Caçador","Lenhador","Ancião","Pastor","Ferreiro","Explorador","Curandeiro","Guerreiro"],["Coletora","Caçadora","Tecelã","Curandeira","Anciã","Exploradora","Cozinheira","Guerreira"]]
const T=preload("res://theme.gd")
const Pixels=preload("res://pixels.gd")

static func texture(c,n):
	if not c.art.has(n):c.art[n]=load("res://art/models/"+n+".png")
	return c.art[n]

# Aparência de quem está criando: pele, cabelo, penteado, gênero, roupa e acessório.
static func looks(c):
	return c.features.slice(0,3)+[c.gender]+c.wear

static func style(c):
	return {"gender":c.gender,"wear":c.wear,"sprite":c.sprite_code}

# O desenho próprio, se houver, ou a aparência montada.
static func preview(c,look,looks,sprite):
	var d=Pixels.decode(sprite)
	return avatar(c,look,looks) if d==null else ImageTexture.create_from_image(Pixels.image(d))

# O snapshot traz só o número do desenho de cada pessoa; aqui pedimos os que faltam.
static func sync(c,packet):
	var sent=packet.get("sprites",{})
	var missing=[]
	for i in packet.people.size():
		var rev=revision(packet.people[i][4])
		if rev==0 or c.drawings.has(rev):continue
		if not sent.has(str(i)):
			missing.append(i)
			continue
		var d=Pixels.decode(sent[str(i)])
		c.drawings[rev]=null if d==null else Pixels.image(d)
		if d!=null and c.art.has("own%d"%rev):c.art["own%d"%rev].set_image(c.drawings[rev])
	if not missing.is_empty():c.send({"op":"Sprites","ids":missing})

static func revision(looks):
	return int(looks[6]) if looks.size()>6 else 0

# sex só vale para quem ainda não traz o gênero dentro de looks.
static func avatar(c,look,looks,sex=0):
	var rev=revision(looks)
	if rev!=0:
		var own="own%d"%rev
		if not c.art.has(own):
			var known=c.drawings.get(rev)
			c.art[own]=ImageTexture.create_from_image(known if known!=null else avatar(c,look,looks.slice(0,6)).get_image())
		return c.art[own]
	var traits=[0,0,0,0,0,0]
	for i in mini(looks.size(),6):traits[i]=int(looks[i])
	if looks.size()<4:traits[3]=int(sex)
	var tag=str(look,traits)
	if c.art.has(tag):return c.art[tag]
	var woman=traits[3]==1
	var img=(texture(c,"mulher%d"%look) if woman else c.art["person"+str(int(look))]).get_image()
	img.convert(Image.FORMAT_RGBA8)
	var all=Rect2i(0,0,Pixels.W,Pixels.H)
	if traits[4]>0:img.blend_rect(texture(c,"roupa%d%d"%[traits[3],traits[4]]).get_image(),all,Vector2i.ZERO)
	var skin=Color(["ecab70","b76d46","ffd09a","814335"][int(traits[0])])
	var hair=Color(["59302a","242131","a34322","d69942"][int(traits[1])])
	for y in img.get_height():
		for x in img.get_width():
			var value=img.get_pixel(x,y).to_html(false)
			if value in ["f4b477","b76d46","ffd09a","d98956"]:img.set_pixel(x,y,skin)
			if value in ["b36a48","7c4236","d08a5b","954b39"]:img.set_pixel(x,y,skin.darkened(0.28))
			if value in ["422737","542f21","272235","843d29"]:img.set_pixel(x,y,hair)
			if value in ["7e4541","ad6741","50415b","d96b37"]:img.set_pixel(x,y,hair.lightened(0.26))
	match int(traits[2]):
		1:
			if woman:
				for x in [3,15]:
					img.fill_rect(Rect2i(x,12,2,8),Color("271e2a"))
					img.fill_rect(Rect2i(4 if x==3 else 15,11,1,8),hair)
				img.fill_rect(Rect2i(4,12,1,4),hair.lightened(0.2))
			else:
				for x in [3,15]:
					img.fill_rect(Rect2i(x,9,2,10),hair)
					img.fill_rect(Rect2i(x,10,1,7),hair.lightened(0.2))
		2:
			if woman:
				img.fill_rect(Rect2i(7,0,6,4),Color("271e2a"))
				img.fill_rect(Rect2i(8,1,4,4),hair)
				img.fill_rect(Rect2i(8,1,2,1),hair.lightened(0.3))
			else:
				img.fill_rect(Rect2i(6,0,7,5),hair)
				img.fill_rect(Rect2i(7,1,4,1),hair.lightened(0.3))
		3:
			for x in range(5,15,2):img.fill_rect(Rect2i(x,1+x%3,2,4),hair)
	if traits[5]>0:img.blend_rect(texture(c,"acessorio%d%d"%[traits[3],traits[5]]).get_image(),all,Vector2i.ZERO)
	c.art[tag]=ImageTexture.create_from_image(img)
	return c.art[tag]

static var wood

# O tema de madeira com folga à esquerda do texto nos campos.
static func fields_theme():
	if wood!=null:return wood
	wood=T.make()
	for kind in ["OptionButton","LineEdit"]:
		for state in ["normal","hover","pressed","focus","disabled"]:
			if kind=="LineEdit" and not state in ["normal","focus"]:continue
			var box=wood.get_stylebox(state,"Button").duplicate()
			box.content_margin_left=11
			box.content_margin_right=11
			wood.set_stylebox(state,kind,box)
	for kind in ["Button","OptionButton"]:
		var off=wood.get_stylebox("disabled",kind).duplicate()
		off.bg_color=Color("2b1d12")
		off.border_color=Color("5a3d22")
		wood.set_stylebox("disabled",kind,off)
	return wood

static func put(c,node,x,y,w,h):
	node.theme=fields_theme()
	if node.get_parent()==null:c.ui.add_child(node)
	node.position=Vector2(x,y)
	node.size=Vector2(w,h)
	return node

static func picker(c,x,y,items,selected,callback):
	var b=OptionButton.new()
	b.fit_to_longest_item=false
	b.clip_text=true
	for item in items:b.add_item(item)
	b.select(maxi(selected,0))
	b.item_selected.connect(callback)
	b.item_selected.connect(func(_i):Sfx.play("click"))
	return put(c,b,x,y,282,38)

static func press(c,text,x,y,w,action,accent=false):
	var b=T.button(c.ui,text,x,y,w,40,action)
	put(c,b,x,y,w,40)
	if accent:gild(b)
	return b

static func gild(b):
	for state in ["normal","hover","pressed"]:b.add_theme_stylebox_override(state,T.frame("a8692a" if state=="normal" else "c4823a",T.GOLD))

static func genders(parent,x,y,w,gender,action):
	for i in 2:
		var b=T.button(parent,GENDERS[i],x+i*(w/2+2),y,w/2-2,36,action.bind(i))
		if i==gender:gild(b)

static func models(c,x,y,w):
	press(c,("IA local  /  Escolher GPT" if c.model=="" else c.model).left(27)+"  ›",x,y,w,func():preload("res://mind.gd").new().open(c,false))

static func draw(c):
	var current=Pixels.decode(c.sprite_code)
	if current==null:current=Pixels.from_image(avatar(c,c.look,looks(c)).get_image())
	preload("res://editor.gd").new().open(c,c,current,c.gender,func(sprite,gender):
		c.sprite_code=sprite
		c.gender=gender
		c.build())

static func create(c):
	put(c,Panel.new(),136,48,1008,624)
	c.label("Crie seu habitante",174,66,30)
	var box=put(c,Control.new(),0,0,0,0)
	genders(box,175,124,270,c.gender,func(i):
		c.gender=i
		c.build())
	var frame=put(c,Panel.new(),238,168,144,194)
	frame.add_theme_stylebox_override("panel",T.frame("5f7f4a"))
	c.portrait=TextureRect.new()
	c.portrait.position=Vector2(250,178)
	c.portrait.scale=Vector2(6,6)
	c.ui.add_child(c.portrait)
	c.cycle(0)
	var drawn=c.sprite_code!=""
	var montage=[press(c,"‹",177,245,48,c.cycle.bind(-1)),press(c,"›",396,245,48,c.cycle.bind(1))]
	var caption=T.label(c.ui,"Desenho próprio" if drawn else "Cor da túnica",175,365,270,22,c.GOLD if drawn else c.PALE,15)
	caption.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	press(c,"Editar desenho  ›" if drawn else "Modelos e desenho  ›",175,390,176 if drawn else 270,draw.bind(c))
	if drawn:press(c,"Remover",357,390,88,func():
		c.sprite_code=""
		c.build())
	c.entry=c.field(175,436,270,"Nome do habitante")
	put(c,c.entry,175,436,270,40)
	c.entry.max_length=18
	c.entry.text=c.draft
	c.entry.text_changed.connect(func(s):c.draft=s)
	# Coluna da esquerda: aparência. Coluna da direita: temperamento.
	for i in 6:
		var x=485+int(i/3)*320
		var y=112+(i%3)*72
		c.label(FIELDS[i],x,y,16,c.PALE)
		var b=picker(c,x,y+26,LEVELS[i],c.features[i],func(j):
			c.features[i]=j
			c.cycle(0))
		if i<3:montage.append(b)
	for i in 2:
		c.label(["Roupa","Acessório"][i],485,328+i*72,16,c.PALE)
		montage.append(picker(c,485,354+i*72,WEAR[i],c.wear[i],func(j):
			c.wear[i]=j
			c.cycle(0)))
	for control in montage:
		control.disabled=drawn
		if drawn:control.tooltip_text="Remova o desenho próprio para montar a aparência."
	c.label("Perfil",805,328,16,c.PALE)
	picker(c,805,354,c.PROFILES,c.profile,func(i):c.profile=i)
	c.label("Decisões",805,400,16,c.PALE)
	models(c,805,426,282)
	c.label("Prompt de personalidade",175,484,15,c.GOLD)
	var prompt=TextEdit.new()
	prompt.placeholder_text="Ex.: Sou cauteloso, gosto de explorar e prefiro não caçar."
	prompt.wrap_mode=TextEdit.LINE_WRAPPING_BOUNDARY
	prompt.text=c.personality
	var paper=T.frame("2b1d12")
	paper.content_margin_left=11
	paper.content_margin_top=7
	prompt.add_theme_stylebox_override("normal",paper)
	prompt.text_changed.connect(func():c.personality=prompt.text)
	put(c,prompt,175,508,912,78)
	press(c,"Atributos e objetivos   ›",383,608,355,func():c.Life.new().open(c))
	press(c,"Voltar",175,608,162,c.back)
	press(c,"Começar uma vida",804,608,283,func():c.send({"op":"Create","name":c.draft,"profile":c.profile,"look":c.look,"identity":c.identity,"traits":c.features,"model":c.model,"prompt":c.personality,"sex":c.gender,"style":style(c)}),true)
	if c.touch!=null:c.touch.stack_create()
