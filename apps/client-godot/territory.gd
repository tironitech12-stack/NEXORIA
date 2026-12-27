extends Control
# Vista de domínio: abre quando o zoom já está no mínimo e o jogador continua afastando.
# É só um jeito de olhar o vale (nada no mundo muda): as terras em regiões com nome e
# contorno, na cor de quem manda, cinza quando livres, e quanta gente há em cada uma.

const Extremes=preload("res://extremes.gd")
const COLS:=576
const ROWS:=640
const STEP:=2                 # blocos por ponto do desenho
const W:=COLS/STEP
const H:=ROWS/STEP
const RIVER:=32               # o rio separa as regiões do vale em duas margens
const PALETTE:=["c8201c","a30fb0","d98a12","1f8f4e","2258c7","0f9c9c","b8336a","7a8a12","8a4b1f","5b3fc4","d2541b","2a7fb8"]
# [nome, coluna, linha]: o centro de cada região.
const REGIONS:=[
	["Geleira do Norte",-222,90],["Picos do Yeti",-226,280],["Tundra Branca",-176,190],["Lagos de Gelo",-214,470],["Costa Gelada",-164,520],["Passo Nevado",-166,360],
	["Mata do Alto",-84,70],["Campo dos Ipês",-20,100],["Pinhal Velho",-92,200],["Várzea Funda",-8,240],["Serra do Meio",-74,330],["Clareira Antiga",-4,390],["Bosque das Fontes",-88,450],["Foz do Oeste",-30,540],
	["Nascente",74,70],["Vale das Flores",150,100],["Pedreira Grande",96,200],["Mata Funda",160,250],["Cerrado Claro",70,330],["Chapada Verde",136,400],["Campina do Sul",80,480],["Foz do Leste",150,540],
	["Dunas Altas",224,90],["Oásis do Sol",284,200],["Chapada Vermelha",220,290],["Mar de Areia",284,390],["Ruínas Secas",222,450],["Costa Dourada",260,540],
]

var game
var cells:=PackedInt32Array() # ponto -> região, ou -1 para água
var shade:=PackedFloat32Array() # relevo: escurece serras e mata
var picture: ImageTexture
var domains:=[]      # {label, detail, color, spots:[Vector2 em blocos], band:bool}
var owners:=[]       # região -> índice do domínio ou -1
var raiders:=[]      # região -> bando presente onde há província, ou -1
var heads:=[]        # região -> habitantes vivos
var anchors:=[]      # região -> centro do nome, em pontos do desenho
var painted:=""
var hover:=-1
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
	if cells.is_empty():survey()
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

static func side(col:float)->int:
	if col<Extremes.SNOW_END:return 0
	if col>=Extremes.SAND_START:return 3
	return 1 if col<RIVER else 2

# Região de um bloco: o centro mais perto do mesmo lado, com a borda entortada.
static func region_at(col:float,row:float)->int:
	var at:=Vector2(col+sin(row*0.049)*13+sin(row*0.157+col*0.05)*5,row+sin(col*0.083)*11+sin(col*0.191+row*0.04)*4)
	# A divisa entre neve, margens e deserto também serpenteia.
	var here:=side(at.x)
	var best:=-1
	var near:=INF
	for k in REGIONS.size():
		if side(REGIONS[k][1])!=here:continue
		var far:=at.distance_squared_to(Vector2(REGIONS[k][1],REGIONS[k][2]))
		if far<near:
			near=far
			best=k
	return best

# Feito uma vez: o contorno das regiões acompanha o litoral e o relevo do mundo.
func survey():
	var tiles:Array=game.data.tiles
	cells.resize(W*H)
	shade.resize(W*H)
	for y in H:
		for x in W:
			var col:=x*STEP-256
			var k:=int(tiles[game.tile_id(col,y*STEP)])
			var o:=y*W+x
			cells[o]=-1 if k==23 else region_at(col,y*STEP)
			shade[o]=0.24 if k==24 else (0.34 if k==1 else (0.1 if k==3 else 0.0))
	anchors=[]
	var sums:=[]
	sums.resize(REGIONS.size())
	sums.fill(Vector3.ZERO)
	for o in W*H:
		if cells[o]>=0:sums[cells[o]]+=Vector3(o%W,o/W,1)
	for s in sums:anchors.append(Vector2(s.x,s.y)/maxf(s.z,1))

func refresh():
	wait=0
	domains=read_domains(game.data,func(i):return Vector2(game.tile_x(i)+256,int(i)%game.STRIP_SIZE/64))
	var held:=holders(domains)
	owners=held[0]
	raiders=held[1]
	heads=[]
	heads.resize(REGIONS.size())
	heads.fill(0)
	for p in game.data.people:
		if not p[2]:continue
		var at:=int(p[0])
		var k:=region_at(game.tile_x(at),at%game.STRIP_SIZE/64)
		heads[k]+=1
	var mark:=str(owners)+str(raiders)+str(domains.map(func(d):return d.color))
	if mark!=painted or picture==null:
		painted=mark
		paint()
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
			"detail":"Província %s"%p.name,"people":int(p.members),"color":color_of(str(p.name)),
			"spots":p.get("spots",[]).map(at),"band":false})
	for g in plots.get("gangs",[]):
		out.append({"label":"Bando %s"%g.name,"detail":"Chefe %s"%g.boss,"people":g.members.size(),
			"color":color_of("bando "+str(g.name)),"spots":g.get("spots",[]).map(at),"band":true})
	return out

# A região é de quem tem mais casas nela. Província vem antes de bando; bando manda onde
# ninguém mais manda e aparece riscado onde divide a terra com uma província.
static func holders(list:Array)->Array:
	var count:=[]
	for i in REGIONS.size():count.append({})
	for k in list.size():
		for s in list[k].spots:
			var region:=region_at(s.x-256,s.y)
			count[region][k]=count[region].get(k,0)+1
	var out:=[]
	var extra:=[]
	for region in REGIONS.size():
		var best:=[-1,-1]
		var most:=[0,0]
		for k in count[region]:
			var kind:=1 if list[k].band else 0
			if count[region][k]>most[kind]:
				most[kind]=count[region][k]
				best[kind]=k
		out.append(best[0] if best[0]>=0 else best[1])
		extra.append(best[1] if best[0]>=0 else -1)
	return [out,extra]

func ground_color(k:int)->Color:
	if owners[k]>=0:return domains[owners[k]].color
	var here:=side(REGIONS[k][1])
	var grey:=Color("aeb6bd") if here==0 else (Color("9a9184") if here==3 else Color("7d7f80"))
	return grey.darkened(0.05*(k%3))

func paint():
	var img:=Image.create(W,H,false,Image.FORMAT_RGBA8)
	for y in H:
		for x in W:
			var o:=y*W+x
			var k:=cells[o]
			if k<0:continue
			# Contorno: preto entre regiões e no litoral, um aro claro logo por dentro.
			var edge:=4
			for d in [1,2,3]:
				for n in [o-d if x>=d else -1,o+d if x<W-d else -1,o-W*d,o+W*d]:
					if n<0 or n>=W*H or cells[n]!=k:
						edge=d
						break
				if edge<4:break
			var c:=ground_color(k).darkened(shade[o])
			if raiders[k]>=0 and (x+y)%9<3:c=domains[raiders[k]].color
			if edge==1:c=Color("14121a")
			elif edge==2:c=c.darkened(0.3)
			elif edge==3:c=c.lightened(0.22)
			img.set_pixel(x,y,c)
	picture=ImageTexture.create_from_image(img)

func soldier(at:Vector2,color:Color):
	draw_circle(at+Vector2(0,-4),3.5,Color("f0c49a"))
	draw_rect(Rect2(at+Vector2(-4.5,-9),Vector2(9,3)),color.darkened(0.45))
	draw_rect(Rect2(at+Vector2(-4,0),Vector2(8,7)),color.darkened(0.45))

func centered(font:Font,at:Vector2,text:String,size_:int,color:Color):
	var wide:=font.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,size_).x
	var from:=(at-Vector2(wide/2,0)).round()
	draw_string_outline(font,from,text,HORIZONTAL_ALIGNMENT_LEFT,-1,size_,4,Color(0,0,0,0.75))
	draw_string(font,from,text,HORIZONTAL_ALIGNMENT_LEFT,-1,size_,color)

func _draw():
	if picture==null:return
	var view:=get_viewport_rect().size
	# Mar escuro, mais claro no meio.
	draw_rect(Rect2(Vector2.ZERO,view),Color("06182f"))
	for j in 8:
		draw_circle(view*Vector2(0.4,0.5),view.x*(0.55-j*0.055),Color(0.05,0.27,0.45,0.09))
	var scale_:=minf((view.y-66)/H,view.x*0.62/W)
	frame=Rect2(Vector2(24,58),Vector2(W,H)*scale_)
	# Sombra e volume: as terras saltam do mar.
	draw_texture_rect(picture,Rect2(frame.position+Vector2(6,8),frame.size),false,Color(0,0,0,0.55))
	draw_texture_rect(picture,frame,false)
	var font:=ThemeDB.fallback_font
	centered(font,Vector2(view.x/2,40),"Quem domina o vale",32,Color.WHITE)
	for k in REGIONS.size():
		var at:Vector2=frame.position+anchors[k]*scale_
		var held:int=owners[k]
		centered(font,at+Vector2(0,-10),REGIONS[k][0],13 if held<0 else 14,Color("e8e8e8") if held<0 else Color.WHITE)
		centered(font,at+Vector2(0,4),str(heads[k]),13,Color.WHITE)
		soldier(at+Vector2(0,17),domains[held].color if held>=0 else Color("8f9aa0"))
		if held>=0:centered(font,at+Vector2(0,38),domains[held].label,12,Color("ffe9a8"))
	var me=game.data.get("id")
	if me!=null and int(me)<game.data.people.size():
		var i:int=int(game.data.people[int(me)][0])
		var here:=frame.position+Vector2(game.tile_x(i)+256,i%game.STRIP_SIZE/64)/STEP*scale_
		draw_circle(here,6,Color.WHITE)
		draw_circle(here,3.5,Color("ffb000"))
	# Um cartão por domínio, com a borda na cor dele.
	var x:=frame.end.x+24
	var wide:=(view.x-x-24-10)/2
	for k in domains.size():
		var card:=Rect2(x+(k%2)*(wide+10),72+(k/2)*86,wide,78)
		if card.end.y>view.y-56:break
		var d:Dictionary=domains[k]
		draw_rect(card,Color(d.color.darkened(0.65),0.92))
		draw_rect(card,d.color.lightened(0.1),false,3)
		draw_string(font,card.position+Vector2(10,22),d.label,HORIZONTAL_ALIGNMENT_LEFT,wide-16,15,Color.WHITE)
		draw_string(font,card.position+Vector2(10,42),d.detail,HORIZONTAL_ALIGNMENT_LEFT,wide-16,13,Color("d7dde2"))
		var lands:int=owners.count(k)+raiders.count(k)
		draw_string(font,card.position+Vector2(10,66),"%d %s · %d %s"%[lands,"região" if lands==1 else "regiões",d.people,"pessoa" if d.people==1 else "pessoas"],HORIZONTAL_ALIGNMENT_LEFT,wide-16,13,Color("ffe9a8"))
	if domains.is_empty():
		draw_string(font,Vector2(x,100),"Todas as terras estão livres.",HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,18,Color.WHITE)
		draw_string(font,Vector2(x,126),"Ninguém fundou província nem bando.",HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,14,Color("a9bccb"))
	if hover>=0:
		var who:String="Terra livre" if owners[hover]<0 else domains[owners[hover]].label+" · "+domains[owners[hover]].detail
		draw_string(font,Vector2(x,view.y-46),REGIONS[hover][0]+" — "+who,HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,16,Color.WHITE)
	draw_string(font,Vector2(x,view.y-22),"Toque numa região para ir até lá · aproxime ou Esc para fechar",HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,13,Color("a9bccb"))

func under(at:Vector2)->Vector2i:
	if not frame.has_point(at):return Vector2i(-1,-1)
	var p:=Vector2i((at-frame.position)/frame.size*Vector2(W,H))
	return p.clamp(Vector2i.ZERO,Vector2i(W-1,H-1))

func _gui_input(e):
	if e is InputEventMouseMotion:
		var p:=under(e.position)
		var now:=cells[p.y*W+p.x] if p.x>=0 else -1
		if now!=hover:
			hover=now
			queue_redraw()
	elif e is InputEventMouseButton and e.pressed:
		if e.button_index==4:close()
		elif e.button_index==1:
			var p:=under(e.position)
			if p.x>=0:
				game.follow=false
				game.cam=Vector2(p.x*STEP-256,p.y*STEP)*24
				game.zoom=1.2
			close()
	elif e is InputEventMagnifyGesture and e.factor>1.02:
		close()
	accept_event()

func _unhandled_key_input(e):
	if visible and e.is_pressed() and e.keycode==KEY_ESCAPE:
		close()
		get_viewport().set_input_as_handled()
