extends RefCounted
# Recolhe um painel do HUD para uma aba pequena e o restaura. O estado fica em Prefs.
const T=preload("res://theme.gd")
const TIME=.15
var hud
var id
var title
var panel
var corner
var tab
var caption
var away

func _init(owner,key,name,side):
	hud=owner
	id=key
	title=name
	away=side
	tab=T.button(hud,"",0,0,140,36,toggle,"Mostrar "+name.to_lower())
	tab.accessibility_name="Mostrar "+name.to_lower()
	T.arrow(tab,-away)
	caption=T.label(tab,name,30,0,104,34,T.CREAM,15)
	caption.text_overrun_behavior=TextServer.OVERRUN_TRIM_ELLIPSIS
	tab.hide()

func attach(node,button_parent=null):
	panel=node
	corner=T.button(button_parent if button_parent else node,"",0,0,32,32,toggle,"Recolher "+title.to_lower())
	corner.accessibility_name="Recolher "+title.to_lower()
	T.arrow(corner,away)

func folded():
	return Prefs.folds.get(id,false)

func toggle():
	set_folded(not folded())
	var next=tab if folded() else corner
	if is_instance_valid(next) and next.is_visible_in_tree():next.grab_focus()

func set_folded(value):
	Prefs.set_fold(id,value)
	if not value:hud.only(id)
	hud.layout(true)

func place(rect,small,animate):
	# `rect` é o painel aberto; `small` é a aba.
	slide(panel,rect,not folded(),animate)
	slide(tab,small,folded(),animate)
	caption.size=Vector2(small.size.x-36,small.size.y-2)

func slide(node,rect,shown,animate):
	if node.has_meta("tween"):node.get_meta("tween").kill()
	if not animate or Prefs.reduced or (not shown and not node.visible):
		node.position=rect.position
		node.size=rect.size
		node.modulate.a=1
		node.visible=shown
		return
	if not node.visible:
		node.position=rect.position+away*18
		node.size=rect.size
		node.modulate.a=0
		node.show()
	var tween=node.create_tween().set_parallel().set_ease(Tween.EASE_OUT).set_trans(Tween.TRANS_CUBIC)
	node.set_meta("tween",tween)
	tween.tween_property(node,"position",rect.position+(Vector2.ZERO if shown else away*18),TIME)
	if shown:tween.tween_property(node,"size",rect.size,TIME)
	tween.tween_property(node,"modulate:a",1.0 if shown else 0.0,TIME)
	if not shown:tween.chain().tween_callback(node.hide)
