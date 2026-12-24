extends Window
# Muda a aparência de um habitante que já vive no vale. É só visual: o servidor valida e limita.
const T=preload("res://theme.gd")
const Custom=preload("res://custom.gd")
const Pixels=preload("res://pixels.gd")
const Touch=preload("res://touch.gd")
const WAIT=6000
static var next_change=0
var game
var look=0
var looks=[]
var sprite=""
var root
var note

static func entry(c):
	var b=Button.new()
	b.text="Mudar aparência"
	b.custom_minimum_size=Vector2(0,34)
	b.disabled=c.demo
	b.pressed.connect(func():new().open(c))
	b.pressed.connect(func():Sfx.play("click"))
	return b

func open(c):
	game=c
	var person=c.data.people[int(c.data.id)]
	look=int(person[1])
	looks=[0,0,0,0,0,0]
	for i in mini(6,person[4].size()):looks[i]=int(person[4][i])
	var known=c.drawings.get(Custom.revision(person[4]))
	if known!=null:sprite=Pixels.encode(Pixels.from_image(known))
	title="Aparência do habitante"
	size=Vector2i(600,452)
	transient=true
	exclusive=true
	unresizable=true
	canvas_item_default_texture_filter=Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST
	close_requested.connect(queue_free)
	c.add_child(self)
	fill()
	popup_centered()

func fill():
	if is_instance_valid(root):root.queue_free()
	root=T.put(self,Control.new(),0,0,600,452)
	root.theme=Custom.fields_theme()
	T.put(root,Panel.new(),0,0,600,452)
	var frame=T.put(root,Panel.new(),59,66,162,220)
	frame.add_theme_stylebox_override("panel",T.frame("5f7f4a"))
	T.picture(root,Custom.preview(game,look,looks,sprite),70,74,140,203)
	var drawn=sprite!=""
	T.button(root,"Editar desenho  ›" if drawn else "Modelos e desenho  ›",20,298,240,38,draw)
	if drawn:T.button(root,"Remover desenho próprio",20,342,240,38,func():
		sprite=""
		fill())
	var names=[Custom.FIELDS[0],Custom.FIELDS[1],Custom.FIELDS[2],"","Roupa","Acessório"]
	var row=0
	for i in 6:
		if i==3:continue
		T.label(root,names[i],290,14+row*66,290,24,T.GOLD,15)
		var b=OptionButton.new()
		for item in (Custom.LEVELS[i] if i<3 else Custom.WEAR[i-4]):b.add_item(item)
		b.select(looks[i])
		b.disabled=drawn
		b.item_selected.connect(func(j):
			looks[i]=j
			Sfx.play("click")
			fill())
		T.put(root,b,290,40+row*66,290,36)
		row+=1
	note=T.label(root,"Remova o desenho próprio para montar a aparência." if drawn else "Muda só o visual; a vida segue igual.",20,384,560,22,T.CREAM,14)
	T.button(root,"Cancelar",290,404,120,38,queue_free)
	Custom.gild(T.button(root,"Aplicar",420,404,160,38,apply_look))
	if Touch.tall(game):one_column()

# Em pé: o boneco em cima, os campos embaixo.
func one_column():
	size=Vector2i(400,800)
	root.size=size
	root.get_child(0).size=size
	for node in root.get_children().slice(1):
		if node==note:
			node.position=Vector2(20,688)
			node.size=Vector2(360,44)
			node.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
		elif node.position.y>=404:
			node.size=Vector2(120 if node.size.x<130 else 230,48)
			node.position=Vector2(20 if node.size.x<130 else 150,738)
		elif node.position.x>=290:
			node.position+=Vector2(-270,330)
			node.size.x=360
		else:node.position+=Vector2(60,-52)

func stand(tall):
	if tall==(size.x<600):return
	size=Vector2i(600,452)
	fill()

func draw():
	var start=Pixels.decode(sprite)
	if start==null:start=Pixels.from_image(Custom.avatar(game,look,looks).get_image())
	preload("res://editor.gd").new().open(game,self,start,looks[3],func(code,_gender):
		sprite=code
		fill())

func apply_look():
	if Time.get_ticks_msec()<next_change:
		note.text="Aguarde alguns segundos para mudar de novo."
		return
	next_change=Time.get_ticks_msec()+WAIT
	game.send({"op":"Appearance","traits":looks.slice(0,3),"style":{"gender":looks[3],"wear":looks.slice(4,6),"sprite":sprite}})
	var c=game
	c.get_tree().create_timer(.8).timeout.connect(func():
		if is_instance_valid(c) and c.screen=="world" and c.tab=="Pessoa":
			c.hud.open_panel()
			c.refresh())
	queue_free()
