extends RefCounted

const WOOD="3a2a1c"
const EDGE="8a5a2b"
const INK="1d130b"
const GOLD="ffcf79"
const CREAM="fff1d0"
const PAPER="f5dfb0"
const RED="952f26"

static func frame(bg=WOOD,edge=EDGE):
	var box=StyleBoxFlat.new()
	box.bg_color=Color(bg)
	box.border_color=Color(edge)
	box.set_border_width_all(2)
	box.shadow_color=Color(INK)
	box.shadow_size=2
	box.shadow_offset=Vector2(0,2)
	return box

static func make():
	var theme=Theme.new()
	theme.default_font_size=15
	theme.set_stylebox("panel","Panel",frame())
	theme.set_color("font_color","Label",Color(CREAM))
	for state in ["normal","hover","pressed","focus","disabled"]:
		var box=frame("58351f" if state=="normal" else "784124",GOLD if state in ["hover","focus","pressed"] else EDGE)
		if state=="focus":
			box.draw_center=false
			box.shadow_size=0
		theme.set_stylebox(state,"Button",box)
		if state in ["normal","focus"]:
			var field=box.duplicate()
			field.content_margin_left=9
			field.content_margin_right=6
			theme.set_stylebox(state,"LineEdit",field)
	theme.set_color("font_color","Button",Color(CREAM))
	theme.set_color("font_color","LineEdit",Color(CREAM))
	theme.set_color("font_placeholder_color","LineEdit",Color(GOLD))
	return theme

static func icon(index):
	var sprite=AtlasTexture.new()
	sprite.atlas=preload("res://art/hud.png")
	sprite.region=Rect2(index*16,0,16,16)
	return sprite

static func put(parent,node,x,y,w,h):
	parent.add_child(node)
	node.position=Vector2(x,y)
	node.size=Vector2(w,h)
	return node

static func label(parent,text,x,y,w,h,color=CREAM,sz=15):
	var l=Label.new()
	l.text=text
	l.clip_text=true
	l.mouse_filter=Control.MOUSE_FILTER_IGNORE
	l.add_theme_color_override("font_color",Color(color))
	l.add_theme_font_size_override("font_size",sz)
	l.vertical_alignment=VERTICAL_ALIGNMENT_CENTER
	return put(parent,l,x,y,w,h)

static func picture(parent,texture,x,y,w,h):
	var pic=TextureRect.new()
	pic.expand_mode=TextureRect.EXPAND_IGNORE_SIZE
	pic.stretch_mode=TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	pic.texture=texture
	pic.mouse_filter=Control.MOUSE_FILTER_IGNORE
	return put(parent,pic,x,y,w,h)

static func button(parent,text,x,y,w,h,action,hint=""):
	var b=Button.new()
	b.text=text
	b.tooltip_text=hint
	b.pressed.connect(action)
	b.pressed.connect(func():Sfx.play("click"))
	b.add_theme_font_size_override("font_size",14)
	return put(parent,b,x,y,w,h)

static func arrow(b,dir):
	# Seta em pixels: não depende dos símbolos da fonte. Fica à esquerda em abas largas.
	b.draw.connect(func():
		var mid=Vector2(minf(b.size.x/2,17),b.size.y/2).round()
		for i in 4:
			var at=mid+dir*(4-i*2)
			var half=1+i*2
			var box=Vector2(2,half*2) if dir.x!=0 else Vector2(half*2,2)
			b.draw_rect(Rect2(at-box/2,box),Color(GOLD)))
