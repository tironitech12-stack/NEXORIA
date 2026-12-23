extends Node2D
# Acabamento comum: escurece os cantos e, nas pontas do plano, clarões e fades pedidos pelo roteiro.
var force=0.45
var time=0.0
var tex:GradientTexture2D

func _ready():
	tex=GradientTexture2D.new()
	tex.width=480
	tex.height=270
	tex.fill=GradientTexture2D.FILL_RADIAL
	tex.fill_from=Vector2(0.5,0.5)
	tex.fill_to=Vector2(1.08,0.98)
	var g=Gradient.new()
	g.offsets=PackedFloat32Array([0.0,0.55,1.0])
	g.colors=PackedColorArray([Color(0.02,0.04,0.09,0),Color(0.02,0.04,0.09,0.06),Color(0.02,0.04,0.09,1)])
	tex.gradient=g
	texture_filter=CanvasItem.TEXTURE_FILTER_LINEAR

func _draw():
	draw_texture_rect(tex,Rect2(0,0,1920,1080),false,Color(1,1,1,force))
