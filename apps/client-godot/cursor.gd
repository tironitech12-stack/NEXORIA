extends Node
# Cursor de mão: aponta em menus e painéis, abre sobre o mapa e fecha ao arrastar.
# Sobre um painel o Godot usa a forma do próprio controle (ARROW); sobre o mapa, a forma padrão.
const POINT=preload("res://art/cursor_point.png")
const OPEN=preload("res://art/cursor_open.png")
const CLOSED=preload("res://art/cursor_closed.png")
const TIP=Vector2(12,1)
const PALM=Vector2(16,16)
const MAP=Input.CURSOR_DRAG
var state:=""
var dragging:=false

func _ready():
	apply()

func _process(_delta):
	if dragging and not (over_map() and Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT)):dragging=false
	apply()

func _notification(what):
	if what==NOTIFICATION_APPLICATION_FOCUS_OUT:dragging=false

# Chamado pelo arraste do mapa. O toque também gera eventos de mouse emulados: esses não contam.
func grab(event):
	if event.device!=InputEvent.DEVICE_ID_EMULATION:dragging=true

# O mapa só pode ser arrastado no mundo e sem janela modal aberta.
func over_map():
	if get_parent().screen!="world":return false
	for window in get_window().get_embedded_subwindows():
		if window.exclusive and window.visible:return false
	return true

func apply():
	var next="closed" if dragging else "open" if over_map() else "point"
	if next==state:return
	var was=state
	state=next
	if state=="closed" or was in ["","closed"]:paint(state=="closed")
	Input.set_default_cursor_shape(Input.CURSOR_ARROW if state=="point" else MAP)

# Fechada em todas as formas: a mão não muda se o arraste passar por cima de um painel.
func paint(closed):
	if not DisplayServer.has_feature(DisplayServer.FEATURE_CUSTOM_CURSOR_SHAPE):return
	for shape in [Input.CURSOR_ARROW,Input.CURSOR_POINTING_HAND]:
		Input.set_custom_mouse_cursor(CLOSED if closed else POINT,shape,PALM if closed else TIP)
	Input.set_custom_mouse_cursor(CLOSED if closed else OPEN,MAP,PALM)
