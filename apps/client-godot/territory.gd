extends Control
# Vista de domínio: abre quando o zoom já está no mínimo e o jogador continua afastando.
# É só um jeito de olhar o vale (nada no mundo muda): as terras em regiões com nome e
# contorno, na cor de quem manda, cinza quando livres, e quanta gente há em cada uma.

const Touch=preload("res://touch.gd")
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
var ground:=PackedColorArray() # cor do terreno em cada ponto
var marks:=[]        # [ponto, figura, altura]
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

# Chão de cada bioma do vale, na ordem de biomes.gd: campina, brejo, campo, mata, pinhal,
# encosta, praia, gruta e cerrado.
const GROUND:=["6fae4a","3f9a7a","a9c24a","2f7d44","4c7c5e","9a9a86","e4cd8a","6a6f86","c9a24e"]

# Feito uma vez: as regiões, as cores do terreno e os enfeites acompanham o mundo de verdade.
func survey():
	var tiles:Array=game.data.tiles
	cells.resize(W*H)
	ground.resize(W*H)
	var kinds:=PackedByteArray()
	kinds.resize(W*H)
	for y in H:
		for x in W:
			var col:=x*STEP-256
			var row:=y*STEP
			var k:=int(tiles[game.tile_id(col,row)])
			var o:=y*W+x
			kinds[o]=k
			cells[o]=-1 if k==23 else region_at(col,row)
			ground[o]=terrain(col,row,k)
	anchors=[]
	var sums:=[]
	sums.resize(REGIONS.size())
	sums.fill(Vector3.ZERO)
	for o in W*H:
		if cells[o]>=0:sums[cells[o]]+=Vector3(o%W,o/W,1)
	for n in sums:anchors.append(Vector2(n.x,n.y)/maxf(n.z,1))
	decorate(kinds)

func terrain(col:int,row:int,k:int)->Color:
	var snow:=Extremes.amount(col,row) if col<32 else 0.0
	var sand:=Extremes.amount(col,row) if col>=32 else 0.0
	var vary:=(Extremes.dice(col*131+row)%100-50)*0.0012
	if k==1:return Color("bfe3f2") if snow>0.5 else Color("2f8fd0")
	if k==24:return (Color("8794a8") if snow>0.5 else (Color("b0663c") if sand>0.5 else Color("8d8478"))).darkened((Extremes.dice(col+row*7)%3)*0.08)
	if k==25:return Color("ecd59a")
	var base:=Color(GROUND[game.biomes.inland(clampi(col,-128,191),row,0)])
	base=base.lerp(Color("eef4fb"),snow).lerp(Color("e8c272"),sand)
	if k in [3,14,15,16,17,18,19]:base=base.darkened(0.28*(1-snow*0.6))
	elif k==2:base=base.lerp(Color("d9534a"),0.18)
	return base.lightened(vary) if vary>0 else base.darkened(-vary)

# Árvores, picos, iglus e bichos espalhados numa grade, conforme o que há embaixo.
func decorate(kinds:PackedByteArray):
	marks=[]
	const GRID:=10
	for gy in H/GRID:
		for gx in W/GRID:
			var n:=Extremes.dice(gx*7349+gy*911)
			var x:=clampi(gx*GRID+n%7,0,W-1)
			var y:=clampi(gy*GRID+(n/7)%7,0,H-1)
			var o:=y*W+x
			if cells[o]<0 or kinds[o]==1:continue
			if kinds[o]==24 and n%2==0:continue # serra sem virar um muro de triângulos
			var at:=Vector2(x,y)
			if at.distance_to(anchors[cells[o]]+Vector2(0,6))<22:continue
			var col:=x*STEP-256
			var snow:=col<Extremes.SNOW_END
			var name:=""
			var size_:=15.0
			if kinds[o]==24:
				name=("neve" if snow else "rocha")+str(n%Extremes.VARIANTS)
				size_=18.0+n%10
			elif Extremes.far(col):
				var area:=Extremes.zone(col,y*STEP)
				if n%3==0: # o bicho da área
					var list:Array=Extremes.FAUNA[area]
					name=list[(n/3)%list.size()][0]
					size_=12.0
				else:
					name=[["iceberg","cristal_gelo"],["pinho_neve","pinho_neve","tronco_neve"],["cristal_aurora","termal","pinho_neve"],["iglu","iglu","totem","boneco","treno"],
						["cacto","rola","osso"],["mesa","arco","mesa"],["palmeira","palmeira","flower"],["coluna","obelisco","piramide","coluna_quebrada"]][area][(n/7)%[2,3,3,5,3,3,3,4][area]]
					if name in ["piramide","arco","iglu"]:size_=17.0
			else:
				var biome:int=game.biomes.inland(col,y*STEP,0)
				if biome==4:name="tree%d"%(n%2)
				elif biome==3:name="tree%d"%(2+n%4)
				elif biome==2:name="flower" if n%2==0 else ("tree6" if n%11==0 else "")
				elif biome==8:name="bush" if n%3==0 else ("stone" if n%7==0 else "")
				elif n%3==0:name="tree%d"%(n%6)
				elif n%11==0:name="mushroom"
				if name in ["flower","mushroom","stone","bush"]:size_=8.0
			if name!="" and (Extremes.hills.has(name) or game.art.has(name)):marks.append([at,name,size_])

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
	# Terra murada de quem não está em província também tem dono.
	var lone:={}
	for w in data.get("walled",[]):
		if w.get("province")!=null:continue
		var who:String=str(w.owner)
		if not lone.has(who):
			lone[who]={"label":who,"detail":"Terra murada","people":1,"color":color_of(who),"spots":[],"band":false}
		lone[who].spots.append_array(w.spots.map(at))
	out.append_array(lone.values())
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

func paint():
	var img:=Image.create(W,H,false,Image.FORMAT_RGBA8)
	for y in H:
		for x in W:
			var o:=y*W+x
			var k:=cells[o]
			if k<0:continue
			# Contorno: preto entre regiões e no litoral, um aro claro logo por dentro.
			var edge:=5
			for d in [1,2,3,4]:
				for n in [o-d if x>=d else -1,o+d if x<W-d else -1,o-W*d,o+W*d]:
					if n<0 or n>=W*H or cells[n]!=k:
						edge=d
						break
				if edge<5:break
			# Terra livre mostra a natureza; terra dominada ganha um véu e a faixa na cor do dono.
			var c:=ground[o]
			var held:int=owners[k]
			if held>=0:c=c.lerp(domains[held].color,0.55)
			if raiders[k]>=0 and (x+y)%9<3:c=domains[raiders[k]].color
			if edge<=2:c=Color("14121a")
			elif edge==3:c=domains[held].color.lightened(0.15) if held>=0 else c.darkened(0.3)
			elif edge==4:c=domains[held].color.lightened(0.3) if held>=0 else c.lightened(0.18)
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
	# No celular a unidade do desenho é bem menor que um ponto: letras e cartões crescem junto.
	var touch:bool=Touch.on()
	var k_:float=clampf(Touch.unit(self)*0.85,1.0,2.8) if touch else 1.0
	var tall:=view.y>view.x
	var top:=58.0*k_
	var scale_:float=minf((view.x-32)/W,(view.y*0.62-top)/H) if tall else minf((view.y-top-8)/H,view.x*(0.55 if touch else 0.62)/W)
	frame=Rect2(Vector2((view.x-W*scale_)/2 if tall else 24.0,top),Vector2(W,H)*scale_)
	# Os nomes das regiões não podem passar do tamanho da própria região.
	var lk:float=minf(k_,maxf(1.0,frame.size.x/520.0))
	# Sombra e volume: as terras saltam do mar.
	draw_texture_rect(picture,Rect2(frame.position+Vector2(6,8),frame.size),false,Color(0,0,0,0.55))
	draw_texture_rect(picture,frame,false)
	for m in marks:
		var at:Vector2=frame.position+m[0]*scale_
		var high:float=m[2]*scale_*0.7
		var tex:Texture2D=Extremes.hills[m[1]] if Extremes.hills.has(m[1]) else game.art[m[1]]
		var dims:=tex.get_size()*(high/maxf(tex.get_height(),tex.get_width()*0.9))
		draw_texture_rect(tex,Rect2((at-Vector2(dims.x/2,dims.y)).round(),dims),false)
	var font:=ThemeDB.fallback_font
	centered(font,Vector2(view.x/2,40*k_),"Quem domina o vale",roundi(32*k_),Color.WHITE)
	for k in REGIONS.size():
		var at:Vector2=frame.position+anchors[k]*scale_
		var held:int=owners[k]
		centered(font,at+Vector2(0,-10)*lk,REGIONS[k][0],roundi((13 if held<0 else 14)*lk),Color("e8e8e8") if held<0 else Color.WHITE)
		centered(font,at+Vector2(0,4)*lk,str(heads[k]),roundi(13*lk),Color.WHITE)
		soldier(at+Vector2(0,17)*lk,domains[held].color if held>=0 else Color("8f9aa0"))
		if held>=0:centered(font,at+Vector2(0,38)*lk,domains[held].label,roundi(12*lk),Color("ffe9a8"))
	var me=game.data.get("id")
	if me!=null and int(me)<game.data.people.size():
		var i:int=int(game.data.people[int(me)][0])
		var here:=frame.position+Vector2(game.tile_x(i)+256,i%game.STRIP_SIZE/64)/STEP*scale_
		draw_circle(here,6,Color.WHITE)
		draw_circle(here,3.5,Color("ffb000"))
	# Um cartão por domínio, com a borda na cor dele.
	var x:=16.0 if tall else frame.end.x+24
	var columns:=1 if not tall and view.x-x<520*k_ else 2
	var wide:=(view.x-x-16-10*(columns-1))/columns
	var first:=frame.end.y+24 if tall else top+14
	var high:=78.0*k_
	for k in domains.size():
		var card:=Rect2(x+(k%columns)*(wide+10),first+(k/columns)*(high+8),wide,high)
		if card.end.y>view.y-56*k_:break
		var d:Dictionary=domains[k]
		draw_rect(card,Color(d.color.darkened(0.65),0.92))
		draw_rect(card,d.color.lightened(0.1),false,3)
		draw_string(font,card.position+Vector2(10,22*k_),d.label,HORIZONTAL_ALIGNMENT_LEFT,wide-16,roundi(15*k_),Color.WHITE)
		draw_string(font,card.position+Vector2(10,42*k_),d.detail,HORIZONTAL_ALIGNMENT_LEFT,wide-16,roundi(13*k_),Color("d7dde2"))
		var lands:int=owners.count(k)+raiders.count(k)
		draw_string(font,card.position+Vector2(10,66*k_),"%d %s · %d %s"%[lands,"região" if lands==1 else "regiões",d.people,"pessoa" if d.people==1 else "pessoas"],HORIZONTAL_ALIGNMENT_LEFT,wide-16,roundi(13*k_),Color("ffe9a8"))
	if domains.is_empty():
		draw_string(font,Vector2(x,first+28*k_),"Todas as terras estão livres.",HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,roundi(18*k_),Color.WHITE)
		draw_string(font,Vector2(x,first+54*k_),"Ninguém fundou província nem bando.",HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,roundi(14*k_),Color("a9bccb"))
	if hover>=0:
		var who:String="Terra livre" if owners[hover]<0 else domains[owners[hover]].label+" · "+domains[owners[hover]].detail
		draw_string(font,Vector2(x,view.y-46*k_),REGIONS[hover][0]+" — "+who,HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,roundi(16*k_),Color.WHITE)
	var hint:="Toque numa região para ir lá · toque fora para fechar" if touch else "Toque numa região para ir até lá · aproxime ou Esc para fechar"
	draw_string(font,Vector2(x,view.y-22*k_),hint,HORIZONTAL_ALIGNMENT_LEFT,view.x-x-16,roundi(13*k_),Color("a9bccb"))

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
