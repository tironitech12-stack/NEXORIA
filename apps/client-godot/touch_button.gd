extends BaseButton
# Área de toque de pelo menos 44 pt, sem mudar o desenho do botão. Quem aplica é touch.gd.
# A área extra nunca avança sobre um vizinho: ganha o controle mais próximo do dedo.
const Touch=preload("res://touch.gd")

func _has_point(p):
	var own=Rect2(Vector2.ZERO,size)
	if own.has_point(p):return true
	var need=Touch.TARGET*Touch.unit(self)/maxf(.01,get_global_transform_with_canvas().get_scale().x)
	if not own.grow_individual(maxf(0,(need-size.x)/2),maxf(0,(need-size.y)/2),maxf(0,(need-size.x)/2),maxf(0,(need-size.y)/2)).has_point(p):return false
	var gap=distance(own,p)
	var at=get_transform()*p
	for other in get_parent().get_children():
		if other==self or not (other is BaseButton or other is LineEdit or other is TextEdit or other is Slider or other is ItemList) or not other.visible:continue
		if distance(Rect2(Vector2.ZERO,other.size),other.get_transform().affine_inverse()*at)<gap:return false
	return true

func distance(rect,p):
	return p.distance_to(p.clamp(rect.position,rect.end))
