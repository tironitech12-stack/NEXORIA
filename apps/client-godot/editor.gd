extends Window
# Editor de desenho do habitante: grade 20x29, paleta indexada, modelos prontos e PNG.
const T=preload("res://theme.gd")
const Pixels=preload("res://pixels.gd")
const Files=preload("res://files.gd")
const Custom=preload("res://custom.gd")
const Touch=preload("res://touch.gd")
const CELL=19
const MAP_ZOOM=2.35
const TOOLS=["Lápis","Borracha","Balde","Conta-gotas"]
const KEYS=[KEY_P,KEY_E,KEY_G,KEY_I]
var game
var done
var gender=0
var shelf=0
var d
var montage
var tool=0
var slot=1
var symmetric=false
var past=[]
var future=[]
var last=Vector2i(-1,-1)
var root=Control.new()
var grid=Control.new()
var map=Control.new()
var note
var tools=[]
var swatches=[]
var thumbs=[]
var color=ColorPickerButton.new()
var extra
var undo
var redo
var mirror
var sample=ImageTexture.new()
var shelf_at=Vector2(690,38)

func open(c,parent,start,sex,callback):
	game=c
	d=start
	gender=sex
	shelf=sex
	done=callback
	montage=copy()
	title="Desenho do habitante"
	size=Vector2i(960,626)
	transient=true
	exclusive=true
	unresizable=true
	canvas_item_default_texture_filter=Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST
	close_requested.connect(queue_free)
	window_input.connect(keys)
	parent.add_child(self)
	T.put(self,root,0,0,960,626)
	root.theme=Custom.fields_theme()
	T.put(root,Panel.new(),0,0,960,626)
	T.label(root,"20 × 29 pixels · quadriculado = transparente",16,8,400,24,T.GOLD,15)
	T.put(root,grid,16,38,Pixels.W*CELL,Pixels.H*CELL)
	grid.draw.connect(draw_grid)
	grid.gui_input.connect(paint)
	grid.mouse_default_cursor_shape=Control.CURSOR_CROSS
	T.label(root,"Ferramentas",416,8,250,24,T.GOLD,15)
	for i in 4:
		tools.append(T.button(root,TOOLS[i],416+i%2*128,38+i/2*44,122,38,pick_tool.bind(i),"Tecla "+OS.get_keycode_string(KEYS[i])))
	undo=T.button(root,"Desfazer",416,126,122,38,step.bind(past,future),"Ctrl+Z")
	redo=T.button(root,"Refazer",544,126,122,38,step.bind(future,past),"Ctrl+Y")
	T.button(root,"Espelhar",416,170,122,38,flip,"Inverte o desenho da esquerda para a direita")
	mirror=T.button(root,"Simetria",544,170,122,38,toggle_mirror,"Pinta os dois lados ao mesmo tempo")
	T.label(root,"Paleta · até %d cores"%Pixels.COLORS,416,216,250,24,T.GOLD,15)
	for i in Pixels.COLORS:
		var b=T.button(root,"",416+i%5*50,244+i/5*36,48,34,pick_slot.bind(i+1))
		swatches.append(b)
	T.put(root,color,416,356,122,38)
	var caption=T.label(color,"Mudar cor",0,0,122,38,T.CREAM,14)
	caption.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
	caption.add_theme_constant_override("outline_size",6)
	caption.add_theme_color_override("font_outline_color",Color(T.INK))
	color.edit_alpha=false
	color.tooltip_text="Muda a cor escolhida em todo o desenho"
	color.pressed.connect(remember)
	color.color_changed.connect(recolor)
	var chooser=color.get_picker()
	chooser.presets_visible=false
	chooser.color_modes_visible=false
	extra=T.button(root,"+ Nova cor",544,356,122,38,add_color)
	T.label(root,"No mapa, em tamanho real",416,402,250,24,T.GOLD,15)
	T.put(root,map,416,430,250,159)
	map.clip_contents=true
	map.draw.connect(draw_map)
	T.label(root,"Modelos prontos",690,8,250,24,T.GOLD,15)
	fill_shelf()
	T.button(root,"Começar do zero",690,270,254,38,load_drawing.bind(Pixels.blank(),"Folha em branco. Bom desenho!"))
	T.button(root,"Voltar ao desenho inicial",690,314,254,38,func():load_drawing(montage,"Desenho inicial restaurado."))
	T.button(root,"Importar PNG",690,364,124,38,func():Files.open(self,imported),"PNG de até 20×29 pixels e 64 KB")
	T.button(root,"Exportar PNG",820,364,124,38,func():Files.save(self,d,say))
	note=T.label(root,"",690,410,254,128,T.CREAM,15)
	note.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	note.vertical_alignment=VERTICAL_ALIGNMENT_TOP
	T.button(root,"Cancelar",690,551,110,38,queue_free)
	Custom.gild(T.button(root,"Usar este boneco",806,551,138,38,finish))
	if Touch.on() and not Touch.tall(self):stack_columns()
	say("Escolha um modelo e use como está, ou pinte por cima.")
	refresh()
	popup_centered()

# Em pé: desenho, ferramentas e modelos, um embaixo do outro.
var stood=false
func stand(tall):
	if tall==stood or not tall:return # virar com o desenho aberto só amplia ou reduz a tela
	stood=true
	size=Vector2i(412,1790)
	root.size=size
	root.get_child(0).size=size
	for node in root.get_children().slice(1):
		if node.position.x>=690:node.position+=Vector2(-611,1200)
		elif node.position.x>=416:node.position+=Vector2(-335,592)
	shelf_at=Vector2(79,1238)
	fill_shelf()

# No celular a terceira coluna desce para baixo do desenho: a tela rola e nada encolhe.
func stack_columns():
	size=Vector2i(682,966)
	root.size=size
	root.get_child(0).size=size
	for node in root.get_children():
		if node.position.x>=690:
			node.position+=Vector2(-674,602) if node.position.y<270 else Vector2(-274,366)
		elif node.position.x>=416 and node.position.y>=350:node.position.y+=18
	for i in swatches.size():
		swatches[i].position.y=244+i/5*42
		swatches[i].size.y=40
	shelf_at=Vector2(16,640)

func say(text):
	note.text=text

func copy():
	return {"pal":d.pal.duplicate(),"pix":d.pix.duplicate()}

func remember():
	past.append(copy())
	if past.size()>80:past.pop_front()
	future.clear()

func step(from,to):
	if from.is_empty():return
	to.append(copy())
	d=from.pop_back()
	refresh()

func load_drawing(new,message):
	remember()
	d={"pal":new.pal.duplicate(),"pix":new.pix.duplicate()}
	say(message)
	refresh()

func imported(result):
	if result.has("error"):say(result.error)
	else:load_drawing(result.data,"PNG importado com %d cores."%result.data.pal.size())

func finish():
	if Pixels.ink(d)<Pixels.MIN_INK:
		say("Pinte pelo menos %d pixels antes de usar."%Pixels.MIN_INK)
		return
	var code=Pixels.encode(d)
	queue_free()
	done.call(code,gender)

func fill_shelf():
	for b in thumbs:b.queue_free()
	thumbs.clear()
	for i in 2:
		var b=T.button(root,Custom.GENDERS[i],shelf_at.x+i*129,shelf_at.y,125,34,func():
			shelf=i
			fill_shelf())
		if i==shelf:Custom.gild(b)
		thumbs.append(b)
	for i in 8:
		var tex=Custom.texture(game,"%s%d"%["hm"[shelf],i+1])
		var b=T.button(root,"",shelf_at.x+i%4*64,shelf_at.y+42+i/4*92,62,88,choose.bind(tex,i),Custom.MODELS[shelf][i])
		b.accessibility_name=Custom.MODELS[shelf][i]
		T.picture(b,tex,1,0,60,87)
		thumbs.append(b)

func choose(tex,i):
	gender=shelf
	load_drawing(Pixels.from_image(tex.get_image()),"Modelo: "+Custom.MODELS[shelf][i]+".")

func pick_tool(i):
	tool=i
	refresh()

func toggle_mirror():
	symmetric=not symmetric
	refresh()

func pick_slot(i):
	slot=i
	if tool in [1,3]:tool=0
	refresh()

func add_color():
	remember()
	d.pal.append(d.pal[slot-1].lightened(.15) if slot<=d.pal.size() else Color.WHITE)
	slot=d.pal.size()
	say("Cor nova na paleta. Use “Mudar cor” para ajustar.")
	refresh()

func recolor(c):
	d.pal[slot-1]=Color(c.to_html(false))
	refresh()

func flip():
	remember()
	var old=d.pix.duplicate()
	for i in Pixels.SIZE:d.pix[i]=old[i/Pixels.W*Pixels.W+Pixels.W-1-i%Pixels.W]
	refresh()

func keys(e):
	if not e is InputEventKey or not e.pressed:return
	if e.keycode==KEY_ESCAPE:queue_free()
	elif e.is_command_or_control_pressed():
		if e.keycode==KEY_Y or e.keycode==KEY_Z and e.shift_pressed:step(future,past)
		elif e.keycode==KEY_Z:step(past,future)
	elif KEYS.has(e.keycode):pick_tool(KEYS.find(e.keycode))

func refresh():
	slot=clampi(slot,1,maxi(1,d.pal.size()))
	for i in 4:select(tools[i],tool==i)
	select(mirror,symmetric)
	undo.disabled=past.is_empty()
	redo.disabled=future.is_empty()
	extra.disabled=d.pal.size()>=Pixels.COLORS
	color.disabled=d.pal.is_empty()
	for i in swatches.size():
		var known=i<d.pal.size()
		var b=swatches[i]
		b.disabled=not known
		for state in ["normal","hover","pressed","disabled"]:
			var box=T.frame(d.pal[i] if known else Color(T.INK),T.CREAM if known and i+1==slot else T.EDGE)
			box.set_border_width_all(4 if known and i+1==slot else 2)
			b.add_theme_stylebox_override(state,box)
	if not d.pal.is_empty():color.color=d.pal[slot-1]
	grid.queue_redraw()
	map.queue_redraw()

func select(b,on):
	if on:Custom.gild(b)
	else:
		for state in ["normal","hover","pressed"]:b.remove_theme_stylebox_override(state)

func paint(e):
	var at=Vector2i((e.position/CELL).floor()) if e is InputEventMouse else Vector2i.ZERO
	if e is InputEventMouseButton and e.button_index==MOUSE_BUTTON_LEFT:
		if not e.pressed:
			last=Vector2i(-1,-1)
			return
		if not inside(at):return
		if tool==3:
			var v=d.pix[at.y*Pixels.W+at.x]
			if v>0:pick_slot(v)
			else:say("Esse pixel é transparente.")
			return
		if tool!=1 and d.pal.is_empty():return
		remember()
		last=at
		if tool==2:fill(at)
		else:dab(at)
		refresh()
	elif e is InputEventMouseMotion and last.x>=0 and tool<2:
		for p in Geometry2D.bresenham_line(last,at):dab(p)
		last=at.clamp(Vector2i.ZERO,Vector2i(Pixels.W-1,Pixels.H-1))
		grid.queue_redraw()
		map.queue_redraw()

func inside(p):
	return p.x>=0 and p.y>=0 and p.x<Pixels.W and p.y<Pixels.H

func dab(p):
	if not inside(p):return
	var v=0 if tool==1 else slot
	d.pix[p.y*Pixels.W+p.x]=v
	if symmetric:d.pix[p.y*Pixels.W+Pixels.W-1-p.x]=v

func fill(at):
	var old=d.pix[at.y*Pixels.W+at.x]
	if old==slot:return
	var open_cells=[at]
	while not open_cells.is_empty():
		var p=open_cells.pop_back()
		if not inside(p) or d.pix[p.y*Pixels.W+p.x]!=old:continue
		d.pix[p.y*Pixels.W+p.x]=slot
		for step_to in [Vector2i.LEFT,Vector2i.RIGHT,Vector2i.UP,Vector2i.DOWN]:open_cells.append(p+step_to)

func draw_grid():
	for i in Pixels.SIZE:
		var rect=Rect2(i%Pixels.W*CELL,i/Pixels.W*CELL,CELL,CELL)
		var v=d.pix[i]
		grid.draw_rect(rect,d.pal[v-1] if v>0 else Color("4a4038" if (i%Pixels.W+i/Pixels.W)%2 else "5a4e44"))
	for x in Pixels.W+1:grid.draw_line(Vector2(x*CELL,0),Vector2(x*CELL,Pixels.H*CELL),Color("ffcf7966" if x==Pixels.W/2 else "00000033"))
	for y in Pixels.H+1:grid.draw_line(Vector2(0,y*CELL),Vector2(Pixels.W*CELL,y*CELL),Color("00000033"))

func draw_map():
	var view=map.size
	map.draw_texture_rect_region(game.art.vale,Rect2(Vector2.ZERO,view),Rect2(Vector2(560,790),view/MAP_ZOOM))
	var feet=Vector2(view.x/2,view.y*.78).round()
	map.draw_line(feet-Vector2(6,0)*MAP_ZOOM,feet+Vector2(6,0)*MAP_ZOOM,Color("102b2677"),3*MAP_ZOOM)
	var sprite=Vector2(Pixels.W,Pixels.H)*MAP_ZOOM
	sample.set_image(Pixels.image(d))
	map.draw_texture_rect(sample,Rect2(feet-Vector2(sprite.x/2,sprite.y),sprite),false)
	map.draw_rect(Rect2(Vector2.ZERO,view),Color(T.EDGE),false,4)
