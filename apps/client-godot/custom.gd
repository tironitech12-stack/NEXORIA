extends RefCounted
const FIELDS=["Pele","Cabelo","Penteado","Curiosidade","Cautela","Estoque"]
const LEVELS=[["Mel","Cobre","Areia","Ébano"],["Castanho","Preto","Ruivo","Loiro"],["Curto","Longo","Coque","Crista"],["Baixa","Média","Alta","Muito alta"],["Baixa","Média","Alta","Muito alta"],["Mínimo","Moderado","Alto","Máximo"]]
static func avatar(c,look,traits,sex=0):
	var tag="%d_%d_%d_%d_%d"%[look,traits[0],traits[1],traits[2],int(sex)]
	if c.art.has(tag):return c.art[tag]
	var img=c.art["person"+str(int(look))].get_image()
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
			for x in [3,15]:
				img.fill_rect(Rect2i(x,9,2,10),hair)
				img.fill_rect(Rect2i(x,10,1,7),hair.lightened(0.2))
		2:
			img.fill_rect(Rect2i(6,0,7,5),hair)
			img.fill_rect(Rect2i(7,1,4,1),hair.lightened(0.3))
		3:
			for x in range(5,15,2):img.fill_rect(Rect2i(x,1+x%3,2,4),hair)
	if int(sex)==1:
		for x in [2,16]:
			img.fill_rect(Rect2i(x,8,2,12),hair)
			img.fill_rect(Rect2i(x,9,1,8),hair.lightened(0.18))
		img.fill_rect(Rect2i(5,6,10,2),hair)
	var texture=ImageTexture.create_from_image(img)
	c.art[tag]=texture
	return texture

static func picker(c,x,y,w,items,selected,callback):
	var b=OptionButton.new()
	b.position=Vector2(x,y)
	b.size=Vector2(w,40)
	b.fit_to_longest_item=false
	for item in items:b.add_item(item)
	b.select(maxi(selected,0))
	b.item_selected.connect(callback)
	c.ui.add_child(b)
	return b

static func models(c,x,y,w,playing):
	var current=c.data.me.model if playing else c.model
	var title="IA local  /  Escolher GPT" if current=="" else current
	if playing:title="Editar IA e personalidade"
	c.button(title.left(27)+"  ›",x,y,w,func():preload("res://mind.gd").new().open(c,playing))

static func create(c):
	c.panel(136,55,1008,610)
	c.label("Crie seu personagem",174,81,32)
	c.label("APARÊNCIA",175,152,15,c.GOLD)
	c.portrait=TextureRect.new()
	c.portrait.position=Vector2(248,197)
	c.portrait.scale=Vector2(6,6)
	c.ui.add_child(c.portrait)
	c.cycle(0)
	c.button("‹",177,266,48,c.cycle.bind(-1))
	c.button("›",396,266,48,c.cycle.bind(1))
	c.label("Cor da túnica",249,379,16,c.PALE)
	c.label("Sexo",351,396,14,c.PALE)
	c.entry=c.field(175,412,168,"Nome")
	c.entry.max_length=18
	c.entry.text=c.draft
	c.entry.text_changed.connect(func(s):c.draft=s)
	for i in 6:
		var x=485+int(i/3)*320
		var y=151+(i%3)*83
		c.label(FIELDS[i],x,y,16,c.PALE)
		picker(c,x,y+26,282,LEVELS[i],c.features[i],func(j):
			c.features[i]=j
			c.cycle(0))
	picker(c,351,414,94,["Homem","Mulher"],c.sex,func(i):
		c.sex=i
		c.cycle(0))
	c.label("Perfil",485,402,16,c.PALE)
	picker(c,485,428,282,c.PROFILES,c.profile,func(i):c.profile=i)
	c.label("Decisões",805,402,16,c.PALE)
	models(c,805,428,282,false)
	c.label("Prompt de personalidade",175,478,15,c.GOLD)
	var prompt=TextEdit.new()
	prompt.position=Vector2(175,503)
	prompt.size=Vector2(912,71)
	prompt.placeholder_text="Ex.: Sou cautelosa, gosto de explorar e prefiro não caçar."
	prompt.wrap_mode=TextEdit.LINE_WRAPPING_BOUNDARY
	prompt.text=c.personality
	prompt.text_changed.connect(func():c.personality=prompt.text)
	c.ui.add_child(prompt)
	c.button("Atributos e objetivos   ›",383,588,355,func():c.Life.new().open(c))
	c.button("Voltar",175,588,162,c.back)
	c.button("Começar uma vida",804,588,283,func():c.send({"op":"Create","name":c.draft,"profile":c.profile,"look":c.look,"identity":c.identity,"traits":c.features,"model":c.model,"prompt":c.personality,"sex":c.sex}),true)
