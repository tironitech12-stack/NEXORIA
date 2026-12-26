extends Control
# Mapa total do vale: abre quando o zoom já está no mínimo e o jogador continua afastando.
# Pinta por cor a área de quem manda (províncias e bandos) e muda junto quando os donos mudam.

const Extremes=preload("res://extremes.gd")
const COLS:=576
const ROWS:=640
const CELL:=8        # blocos por quadro de território
const REACH:=26.0    # até onde, em blocos, o domínio de uma casa se estende
const PALETTE:=["e2523a","f2b134","8e5bd9","2fb8a6","e8679f","6fbf4a","4a7ee0","d9822b","b8c13f","c14a7a","41a7d8","a86b4c"]

var game
var picture: ImageTexture
var domains:=[]      # {label, detail, color, spots:[Vector2 em blocos], band:bool}
var owned:={}        # quadro -> índice do domínio
var wait:=0.0
var frame:=Rect2()

func setup(owner_game):
	game=owner_game
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter=Control.MOUSE_FILTER_STOP
	visible=false

func open():
	if game.data.is_empty() or game.data.get("tiles",[]).size()!=COLS*ROWS:return
	visible=true
	move_to_front()
	refresh()

func close():
	visible=false

func _process(dt):
	if not visible:return
	if game.screen!="world":
		close()
		return
	wait+=dt
	if wait>1.0:refresh()

func refresh():
	wait=0
	paint_land()
	domains=read_domains(game.data,func(i):return Vector2(game.tile_x(i)+256,int(i)%game.STRIP_SIZE/64))
	owned=claim(domains)
	queue_redraw()

static func color_of(name:String)->Color:
	return Color(PALETTE[absi(name.hash())%PALETTE.size()])

# Quem manda onde, a partir do que o servidor conta a todos.
static func read_domains(data:Dictionary,at:Callable)->Array:
	var out:=[]
	var plots:Dictionary=data.get("plots",{})
	for p in plots.get("civic",{}).get("provinces",[]):
		var title:String=str(p.title)
		out.append({"label":"%s %s"%[title.substr(0,1).to_upper()+title.substr(1),p.leader.name],
			"detail":"Província %s · %d"%[p.name,int(p.members)],"color":color_of(str(p.name)),
			"spots":p.get("spots",[]).map(at),"band":false})
	for g in plots.get("gangs",[]):
		out.append({"label":"Bando %s"%g.name,"detail":"Chefe %s · %d"%[g.boss,g.members.size()],
			"color":color_of("bando "+str(g.name)),"spots":g.get("spots",[]).map(at),"band":true})
	return out

# Cada quadro fica com o domínio da casa mais próxima, até o alcance. Bando não toma a cor da província.
static func claim(list:Array)->Dictionary:
	var out:={}
	var best:={}
	for k in list.size():
		var d:Dictionary=list[k]
		var reach:=REACH*(0.7 if d.band else 1.0)
		for s in d.spots:
			for gy in range(floori((s.y-reach)/CELL),floori((s.y+reach)/CELL)+1):
				for gx in range(floori((s.x-reach)/CELL),floori((s.x+reach)/CELL)+1):
					if gx<0 or gy<0 or gx*CELL>=COLS or gy*CELL>=ROWS:continue
					var far:float=s.distance_to(Vector2(gx+0.5,gy+0.5)*CELL)
					var key:=Vector3i(gx,gy,1 if d.band else 0)
					if far<=reach and far<best.get(key,INF):
						best[key]=far
						out[key]=k
	return out

func paint_land():
	var tiles:Array=game.data.tiles
	var img:=Image.create(COLS/2,ROWS/2,false,Image.FORMAT_RGB8)
	for y in ROWS/2:
		for x in COLS/2:
			var col:=x*2-256
			var k:=int(tiles[game.tile_id(col,y*2)])
			var snow:=col<Extremes.SNOW_END
			var sand:bool=col>=Extremes.SAND_START
			var c:=Color("e9f1f8") if snow else (Color("e3bf7a") if sand else Color("5f9a4a"))
			if k==1 or k==23:c=Color("bfe3f2") if snow and k==1 else Color("1f6f95")
			elif k==24:c=Color("8a97a8") if snow else (Color("b0683f") if sand else Color("77786f"))
			elif k==3:c=c.darkened(0.28)
			elif k==25:c=Color("e4c68a")
			img.set_pixel(x,y,c)
	picture=ImageTexture.create_from_image(img)

func _draw():
	if picture==null:return
	var view:=get_viewport_rect().size
	draw_rect(Rect2(Vector2.ZERO,view),Color("0f2926f2"))
	var tall:=view.y-70
	var scale_:=minf(tall/ROWS,view.x*0.64/COLS)
	frame=Rect2(Vector2(20,54),Vector2(COLS,ROWS)*scale_)
	draw_texture_rect(picture,frame,false)
	for key in owned:
		var d:Dictionary=domains[owned[key]]
		var r:=Rect2(frame.position+Vector2(key.x,key.y)*CELL*scale_,Vector2.ONE*CELL*scale_)
		if d.band:
			draw_line(r.position,r.end,d.color,maxf(1.5,scale_*2))
		else:
			draw_rect(r,Color(d.color,0.55))
		for side in [[Vector3i(-1,0,0),r.position,Vector2(r.position.x,r.end.y)],[Vector3i(1,0,0),Vector2(r.end.x,r.position.y),r.end],[Vector3i(0,-1,0),r.position,Vector2(r.end.x,r.position.y)],[Vector3i(0,1,0),Vector2(r.position.x,r.end.y),r.end]]:
			if owned.get(key+side[0],-1)!=owned[key]:draw_line(side[1],side[2],d.color.lightened(0.3),2)
	draw_rect(frame,Color("f4e5b1"),false,2)
	var font:=ThemeDB.fallback_font
	for d in domains:
		if d.spots.is_empty():continue
		var mid:=Vector2.ZERO
		for s in d.spots:mid+=s
		var at:Vector2=frame.position+mid/d.spots.size()*scale_
		var wide:=font.get_string_size(d.label,HORIZONTAL_ALIGNMENT_LEFT,-1,14).x
		draw_rect(Rect2(at-Vector2(wide/2+5,13),Vector2(wide+10,18)),Color("0f2926dd"))
		draw_string(font,at+Vector2(-wide/2,1),d.label,HORIZONTAL_ALIGNMENT_LEFT,-1,14,d.color.lightened(0.45))
	var me=game.data.get("id")
	if me!=null and int(me)<game.data.people.size():
		var i:int=int(game.data.people[int(me)][0])
		var here:=frame.position+Vector2(game.tile_x(i)+256,i%game.STRIP_SIZE/64)*scale_
		draw_circle(here,5,Color.WHITE)
		draw_circle(here,3,Color("e2523a"))
	draw_string(font,Vector2(20,36),"Mapa do vale",HORIZONTAL_ALIGNMENT_LEFT,-1,24,Color("f4e5b1"))
	var x:=frame.end.x+22
	var y:=74.0
	draw_string(font,Vector2(x,y),"Quem manda onde",HORIZONTAL_ALIGNMENT_LEFT,-1,18,Color("f4e5b1"))
	for d in domains:
		y+=44
		if y>view.y-70:break
		draw_rect(Rect2(x,y-14,18,18),Color(d.color,0.9),not d.band,-1.0 if not d.band else 3.0)
		draw_string(font,Vector2(x+28,y),d.label,HORIZONTAL_ALIGNMENT_LEFT,view.x-x-40,16,Color.WHITE)
		draw_string(font,Vector2(x+28,y+17),d.detail,HORIZONTAL_ALIGNMENT_LEFT,view.x-x-40,12,Color("a9c6bd"))
	if domains.is_empty():
		draw_string(font,Vector2(x,y+34),"Ninguém fundou província nem bando ainda.",HORIZONTAL_ALIGNMENT_LEFT,view.x-x-20,14,Color("a9c6bd"))
	draw_string(font,Vector2(x,view.y-22),"Toque no mapa para ir até lá · aproxime ou Esc para fechar",HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,13,Color("a9c6bd"))

func _gui_input(e):
	if e is InputEventMouseButton and e.pressed:
		if e.button_index==4:close()
		elif e.button_index==1:
			if frame.has_point(e.position):
				var t:Vector2=(e.position-frame.position)/frame.size*Vector2(COLS,ROWS)
				game.follow=false
				game.cam=Vector2(t.x-256,t.y)*24
				game.zoom=1.2
			close()
	elif e is InputEventMagnifyGesture and e.factor>1.02:
		close()
	accept_event()

func _unhandled_key_input(e):
	if visible and e.is_pressed() and e.keycode==KEY_ESCAPE:
		close()
		get_viewport().set_input_as_handled()
