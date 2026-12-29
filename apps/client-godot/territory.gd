extends Control
# Vista de domínio: abre quando o zoom já está no mínimo e o jogador continua afastando.
# É um mapa político do vale (nada no mundo muda): terreno de verdade, regiões com nome,
# fronteiras na cor de quem manda, pergaminho quando livres. Enquanto está aberto, relê o que
# o servidor conta e anuncia quem tomou o quê.

const Touch=preload("res://touch.gd")
const Extremes=preload("res://extremes.gd")
const COLS:=576
const ROWS:=640
const STEP:=2                 # blocos por ponto do desenho
const W:=COLS/STEP
const H:=ROWS/STEP
const RIVER:=32               # o rio separa as regiões do vale em duas margens
# Em ordem de contraste: os primeiros domínios ficam com as cores mais diferentes entre si.
const PALETTE:=["b0433a","3d6fae","c8952c","5f8f42","7d569f","2b908c","cc6a32","b75c87","8f6b40","9aa032","4a4f94","7a2f4a","5c9ac2","48684f"]
const INK:=Color("1b1410")
const PAPER:=Color("e9dcb8")
const PANEL:=Color("241c14")
const GOLD:=Color("d8b25a")
const FLASH:=8.0              # segundos em que uma região que mudou de mãos fica marcada
# [nome, coluna, linha]: o centro de cada região.
const REGIONS:=[
	["Geleira do Norte",-222,90],["Picos do Yeti",-226,280],["Tundra Branca",-176,190],["Lagos de Gelo",-214,470],["Costa Gelada",-164,520],["Passo Nevado",-166,360],
	["Mata do Alto",-84,70],["Campo dos Ipês",-20,100],["Pinhal Velho",-92,200],["Várzea Funda",-8,240],["Serra do Meio",-74,330],["Clareira Antiga",-4,390],["Bosque das Fontes",-88,450],["Foz do Oeste",-30,540],
	["Nascente",74,70],["Vale das Flores",150,100],["Pedreira Grande",96,200],["Mata Funda",160,250],["Cerrado Claro",70,330],["Chapada Verde",136,400],["Campina do Sul",80,480],["Foz do Leste",150,540],
	["Dunas Altas",224,90],["Oásis do Sol",284,200],["Chapada Vermelha",220,290],["Mar de Areia",284,390],["Ruínas Secas",222,450],["Costa Dourada",260,540],
]
# Chão de cada bioma do vale, na ordem de biomes.gd: campina, brejo, campo, mata, pinhal,
# encosta, praia, gruta e cerrado.
const GROUND:=["7fa856","4f8f74","a9b95a","3f7548","55775f","9a9a86","d9c68c","74788c","bf9c55"]

# O desenho das terras é feito uma vez por mudança, numa textura à parte: depois é só uma imagem.
const LAND:="""
shader_type canvas_item;
render_mode unshaded,blend_disabled;
uniform sampler2D cells:filter_nearest; // r: região+1 (0 é mar), g: rio
uniform sampler2D ground:filter_linear;
uniform vec2 grid;
uniform float texel;  // pontos do desenho por pixel da tela
uniform float ui;     // pixels por ponto de interface
uniform int owner[28];
uniform int raid[28];
uniform vec4 tint[28];
uniform vec4 raid_tint[28];

vec2 look(ivec2 p){
	if(p.x<0||p.y<0||p.x>=int(grid.x)||p.y>=int(grid.y))return vec2(0.0);
	vec2 v=texelFetch(cells,p,0).rg;
	return vec2(floor(v.r*255.0+0.5),v.g);
}
// A região que mais pesa em volta do ponto: a divisa sai lisa em vez de em degraus.
int pick(vec2 p,out float river){
	vec2 q=p-0.5;
	ivec2 b=ivec2(floor(q));
	vec2 f=q-vec2(b);
	vec2 a=look(b),c=look(b+ivec2(1,0)),d=look(b+ivec2(0,1)),e=look(b+ivec2(1,1));
	vec4 w=vec4((1.0-f.x)*(1.0-f.y),f.x*(1.0-f.y),(1.0-f.x)*f.y,f.x*f.y);
	river=dot(w,vec4(a.y,c.y,d.y,e.y));
	vec4 id=vec4(a.x,c.x,d.x,e.x);
	float best=a.x;
	float most=0.0;
	for(int i=0;i<4;i++){
		float sum=dot(w,vec4(equal(id,vec4(id[i]))));
		if(sum>most){most=sum;best=id[i];}
	}
	return int(best);
}
int realm(int id){
	if(id==0)return -2;
	return owner[id-1];
}
void fragment(){
	vec2 p=UV*grid;
	float river,skip;
	int id=pick(p,river);
	int mine=realm(id);
	float thin=0.0,thick=0.0,glow=0.0,shore=0.0;
	for(int i=0;i<8;i++){
		float a=float(i)*0.785398;
		vec2 dir=vec2(cos(a),sin(a))*texel*ui;
		if(pick(p+dir*0.8,skip)!=id)thin+=1.0;
		if(realm(pick(p+dir*1.7,skip))!=mine)thick+=1.0;
		int far=pick(p+dir*7.0,skip);
		if(realm(far)!=mine)glow+=1.0;
		if(far!=0)shore+=1.0;
	}
	if(id==0){
		vec3 sea=mix(vec3(0.075,0.16,0.22),vec3(0.20,0.36,0.43),min(shore/4.0,1.0));
		if(thick>0.0)sea=vec3(0.07,0.055,0.04);
		COLOR=vec4(sea,1.0);
	}else{
		vec3 g=texture(ground,UV).rgb;
		float light=dot(g,vec3(0.3,0.6,0.1));
		vec3 c;
		if(mine<0){
			c=mix(vec3(0.83,0.76,0.60),g,0.48);
		}else{
			c=mix(tint[id-1].rgb,g,0.16)*(0.82+0.36*light);
		}
		if(raid[id-1]>=0&&mod((FRAGCOORD.x+FRAGCOORD.y)/ui,11.0)<4.0)c=raid_tint[id-1].rgb;
		c=mix(c,vec3(0.22,0.47,0.66),smoothstep(0.25,0.6,river));
		if(mine>=0)c=mix(c,tint[id-1].rgb*0.52,min(glow/3.0,1.0)*0.85);
		if(thin>0.0)c=mix(c,vec3(0.13,0.09,0.06),min(thin/3.0,1.0)*0.55);
		if(thick>0.0)c=mix(c,vec3(0.07,0.055,0.04),min(thick/2.0,1.0));
		COLOR=vec4(c,1.0);
	}
}
"""

var game
var cells:=PackedInt32Array() # ponto -> região, ou -1 para água
var ground:=PackedColorArray() # cor do terreno em cada ponto
var marks:=[]        # [ponto, é serra] para os riscos de relevo
var domains:=[]      # {key, label, detail, chief, color, people, spots:[Vector2 em blocos], band}
var owners:=[]       # região -> índice do domínio ou -1
var raiders:=[]      # região -> bando presente onde há província, ou -1
var heads:=[]        # região -> habitantes vivos
var anchors:=[]      # região -> centro do nome, em pontos do desenho
var sizes:=[]        # região -> largura aproximada, em pontos do desenho
var news:=[]         # o que mudou desde que o mapa foi visto, o mais novo primeiro
var flashes:={}      # região -> instante em que a marca some
var colors:={}       # chave do domínio -> cor da paleta, a mesma enquanto ele existir
var before:={}       # região -> [chave, nome] e chave -> chefe, na última leitura
var painted:=""
var shown:=""
var hover:=-1
var wait:=0.0
var frame:=Rect2()
var legend:=Rect2()
var exit_box:=Rect2()
var u:=1.0           # unidades do viewport por ponto de interface
var bake: SubViewport
var sheet: ColorRect
var chart: Control
var ink: Control
var pulse: Control
var bold: FontVariation
var fingers:={}
var spread:=0.0      # distância entre os dois dedos quando o segundo encostou
var press_at=null

func setup(owner_game):
	game=owner_game
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter=Control.MOUSE_FILTER_STOP
	visible=false
	bake=SubViewport.new()
	bake.disable_3d=true
	bake.render_target_update_mode=SubViewport.UPDATE_DISABLED
	add_child(bake)
	sheet=ColorRect.new()
	var shader:=Shader.new()
	shader.code=LAND
	sheet.material=ShaderMaterial.new()
	sheet.material.shader=shader
	bake.add_child(sheet)
	chart=layer(func():chart.draw_texture_rect(bake.get_texture(),frame,false))
	ink=layer(draw_ink)
	pulse=layer(draw_pulse)
	bold=FontVariation.new()
	bold.base_font=ThemeDB.fallback_font
	bold.variation_embolden=0.6
	resized.connect(func():
		if visible:arrange())

func layer(drawer:Callable)->Control:
	var c:=Control.new()
	c.set_anchors_preset(Control.PRESET_FULL_RECT)
	c.mouse_filter=Control.MOUSE_FILTER_IGNORE
	c.draw.connect(drawer)
	add_child(c)
	return c

func open():
	if game.data.is_empty() or game.data.get("tiles",[]).size()!=COLS*ROWS:return
	visible=true
	move_to_front()
	fingers.clear()
	press_at=null
	hover=-1
	if cells.is_empty():survey()
	painted=""
	shown=""
	refresh()

func close():
	visible=false

func _process(dt):
	if not visible:return
	if game.screen!="world":
		close()
		return
	wait+=dt
	if wait>0.5:refresh()
	if not flashes.is_empty():pulse.queue_redraw()

static func side(col:float)->int:
	if col<Extremes.SNOW_END:return 0
	if col>=Extremes.SAND_START:return 3
	return 1 if col<RIVER else 2

static var sides:=[] # lado -> regiões dele, para não varrer todas a cada ponto

# Região de um bloco: o centro mais perto do mesmo lado, com a borda entortada.
static func region_at(col:float,row:float)->int:
	if sides.is_empty():
		sides=[[],[],[],[]]
		for k in REGIONS.size():sides[side(REGIONS[k][1])].append([k,Vector2(REGIONS[k][1],REGIONS[k][2])])
	var at:=Vector2(col+sin(row*0.049)*13+sin(row*0.157+col*0.05)*5,row+sin(col*0.083)*11+sin(col*0.191+row*0.04)*4)
	# A divisa entre neve, margens e deserto também serpenteia.
	var best:=-1
	var near:=INF
	for r in sides[side(at.x)]:
		var far:=at.distance_squared_to(r[1])
		if far<near:
			near=far
			best=r[0]
	return best

# Feito uma vez: as regiões e o terreno acompanham o mundo de verdade.
func survey():
	var tiles:Array=game.data.tiles
	cells.resize(W*H)
	ground.resize(W*H)
	var ids:=PackedByteArray()
	ids.resize(W*H*2)
	var land:=PackedByteArray()
	land.resize(W*H*3)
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
			var c:=terrain(col,row,k)
			ground[o]=c
			ids[o*2]=cells[o]+1
			ids[o*2+1]=255 if k==1 else 0
			land[o*3]=c.r8
			land[o*3+1]=c.g8
			land[o*3+2]=c.b8
	anchors=[]
	sizes=[]
	var sums:=[]
	sums.resize(REGIONS.size())
	sums.fill(Vector3.ZERO)
	for o in W*H:
		if cells[o]>=0:sums[cells[o]]+=Vector3(o%W,o/W,1)
	for n in sums:
		anchors.append(Vector2(n.x,n.y)/maxf(n.z,1))
		sizes.append(sqrt(n.z))
	sheet.material.set_shader_parameter("cells",ImageTexture.create_from_image(Image.create_from_data(W,H,false,Image.FORMAT_RG8,ids)))
	sheet.material.set_shader_parameter("ground",ImageTexture.create_from_image(Image.create_from_data(W,H,false,Image.FORMAT_RGB8,land)))
	sheet.material.set_shader_parameter("grid",Vector2(W,H))
	# Relevo: picos riscados à mão onde há serra, copas onde há mata.
	marks=[]
	const GRID:=8
	for gy in H/GRID:
		for gx in W/GRID:
			var n:=Extremes.dice(gx*7349+gy*911)
			var x:=mini(gx*GRID+n%5,W-1)
			var y:=mini(gy*GRID+(n/5)%5,H-1)
			var o:=y*W+x
			if cells[o]<0:continue
			if kinds[o]==24:marks.append([Vector2(x,y),true])
			elif kinds[o] in [3,14,15,16,17,18,19] and n%2==0:marks.append([Vector2(x,y),false])

func terrain(col:int,row:int,k:int)->Color:
	var snow:=Extremes.amount(col,row) if col<32 else 0.0
	var sand:=Extremes.amount(col,row) if col>=32 else 0.0
	var vary:=(Extremes.dice(col*131+row)%100-50)*0.0008
	if k==1:return Color("bfe3f2") if snow>0.5 else Color("3f7fa8")
	if k==24:return Color("7f8798") if snow>0.5 else (Color("9c6240") if sand>0.5 else Color("77706a"))
	if k==25:return Color("e4cf98")
	var base:=Color(GROUND[game.biomes.inland(clampi(col,-128,191),row,0)])
	base=base.lerp(Color("eef4fb"),snow).lerp(Color("e2bd74"),sand)
	if k in [3,14,15,16,17,18,19]:base=base.darkened(0.2*(1-snow*0.6))
	return base.lightened(vary) if vary>0 else base.darkened(-vary)

func color_for(key:String,taken:Array)->Color:
	if not colors.has(key):
		var at:=0
		while at<PALETTE.size()-1 and at in taken:at+=1
		if at in taken:at=absi(key.hash())%PALETTE.size()
		colors[key]=at
		taken.append(at)
	return Color(PALETTE[colors[key]])

func refresh():
	wait=0
	domains=read_domains(game.data,func(i):return Vector2(game.tile_x(i)+256,int(i)%game.STRIP_SIZE/64))
	# Quem sumiu devolve a cor; quem continua fica com a sua.
	var alive:=domains.map(func(d):return d.key)
	for key in colors.keys():
		if not key in alive:colors.erase(key)
	var taken:Array=colors.values()
	for d in domains:d.color=color_for(d.key,taken)
	var held:=holders(domains)
	owners=held[0]
	raiders=held[1]
	heads=[]
	heads.resize(REGIONS.size())
	heads.fill(0)
	for p in game.data.people:
		if not p[2]:continue
		var at:=int(p[0])
		heads[region_at(game.tile_x(at),at%game.STRIP_SIZE/64)]+=1
	compare()
	var now:=str([owners,raiders,domains.map(func(d):return [d.key,d.label,d.people,d.color]),heads,mine_at(),news])
	if now!=shown:
		shown=now
		arrange()

# Diz o que mudou de mãos desde a última leitura.
func compare():
	var now:={}
	for region in REGIONS.size():
		var k:int=owners[region]
		now[region]="" if k<0 else domains[k].key
	for d in domains:now[d.key]=[d.chief,d.label]
	if not before.is_empty():
		for d in domains:
			if before.has(d.key) and before[d.key][0]!=d.chief:
				tell("%s tomou a liderança: %s"%[d.chief,d.detail])
				for region in REGIONS.size():
					if owners[region]>=0 and domains[owners[region]].key==d.key:flash(region)
			elif not before.has(d.key):tell("Surgiu um novo domínio: %s (%s)"%[d.detail,d.label])
		for region in REGIONS.size():
			if before[region]==now[region]:continue
			flash(region)
			var k:int=owners[region]
			if k<0:tell("%s ficou livre"%REGIONS[region][0])
			else:tell("%s passou para %s"%[REGIONS[region][0],domains[k].label])
	before=now

func tell(text:String):
	news.push_front(text)
	news.resize(mini(news.size(),6))

func flash(region:int):
	flashes[region]=Time.get_ticks_msec()/1000.0+FLASH

func mine_at():
	var me=game.data.get("id")
	if me==null or int(me)>=game.data.people.size():return null
	var i:int=int(game.data.people[int(me)][0])
	return Vector2(game.tile_x(i)+256,i%game.STRIP_SIZE/64)/STEP

static func cap(text:String)->String:
	return text.substr(0,1).to_upper()+text.substr(1)

# Quem manda onde, a partir do que o servidor conta a todos.
static func read_domains(data:Dictionary,at:Callable)->Array:
	var out:=[]
	var plots:Dictionary=data.get("plots",{})
	for p in plots.get("civic",{}).get("provinces",[]):
		out.append({"key":"p:"+str(p.name),"label":"%s %s"%[cap(str(p.title)),p.leader.name],"chief":str(p.leader.name),
			"detail":"Província %s"%p.name,"name":str(p.name),"people":int(p.members),"color":Color.GRAY,
			"spots":p.get("spots",[]).map(at),"band":false})
	# Terra murada de quem não está em província também tem dono.
	var lone:={}
	for w in data.get("walled",[]):
		if w.get("province")!=null:continue
		var who:String=str(w.owner)
		if not lone.has(who):
			lone[who]={"key":"m:"+who,"label":who,"chief":who,"detail":"Terra murada de %s"%who,"name":who,"people":1,"color":Color.GRAY,"spots":[],"band":false}
		lone[who].spots.append_array(w.spots.map(at))
	out.append_array(lone.values())
	for g in plots.get("gangs",[]):
		out.append({"key":"g:"+str(g.name),"label":"Chefe %s"%g.boss,"chief":str(g.boss),
			"detail":"Bando %s"%g.name,"name":str(g.name),"people":g.members.size(),"color":Color.GRAY,
			"spots":g.get("spots",[]).map(at),"band":true})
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

# Divide a área livre da tela entre o mapa e a legenda, em pé ou deitado.
func arrange():
	var touch:bool=Touch.on()
	u=Touch.unit(self) if touch else 1.15
	var area:Rect2=Touch.safe(self) if touch else get_viewport_rect()
	area=area.grow(-6*u)
	var head:=44.0*u
	exit_box=Rect2(area.end.x-44*u,area.position.y,44*u,40*u)
	var body:=Rect2(area.position+Vector2(0,head),area.size-Vector2(0,head))
	var scale_:float
	if body.size.y>body.size.x:
		scale_=minf(body.size.x/W,body.size.y*0.68/H)
		frame=Rect2(Vector2(body.position.x+(body.size.x-W*scale_)/2,body.position.y),Vector2(W,H)*scale_)
		legend=Rect2(body.position.x,frame.end.y+8*u,body.size.x,body.end.y-frame.end.y-8*u)
	else:
		scale_=minf(body.size.y/H,body.size.x*0.66/W)
		frame=Rect2(body.position+Vector2(0,(body.size.y-H*scale_)/2),Vector2(W,H)*scale_)
		legend=Rect2(frame.end.x+10*u,body.position.y,body.end.x-frame.end.x-10*u,body.size.y)
	paint()
	queue_redraw()
	chart.queue_redraw()
	ink.queue_redraw()
	pulse.queue_redraw()

# Só redesenha as terras quando muda de dono ou de tamanho.
func paint():
	var stretch:float=get_viewport().get_final_transform().get_scale().x
	var pixels:=Vector2i((frame.size*minf(stretch,1600.0/maxf(frame.size.y,1))).round()).max(Vector2i(2,2))
	var owner_:=PackedInt32Array()
	var raid:=PackedInt32Array()
	var tint:=PackedColorArray()
	var raid_tint:=PackedColorArray()
	for region in REGIONS.size():
		var k:int=owners[region]
		var r:int=raiders[region]
		# O número de cada domínio vem da cor: a ordem da lista pode mudar sem mudar o mapa.
		owner_.append(-1 if k<0 else colors[domains[k].key])
		raid.append(-1 if r<0 else colors[domains[r].key])
		tint.append(Color.BLACK if k<0 else domains[k].color)
		raid_tint.append(Color.BLACK if r<0 else domains[r].color)
	var now:=str([pixels,owner_,raid])
	if now==painted:return
	painted=now
	bake.size=pixels
	sheet.size=pixels
	var m:ShaderMaterial=sheet.material
	m.set_shader_parameter("texel",float(W)/pixels.x)
	m.set_shader_parameter("ui",clampf(u*pixels.x/frame.size.x,1.0,3.5))
	m.set_shader_parameter("owner",owner_)
	m.set_shader_parameter("raid",raid)
	m.set_shader_parameter("tint",tint)
	m.set_shader_parameter("raid_tint",raid_tint)
	bake.render_target_update_mode=SubViewport.UPDATE_ONCE

func fs(points:float)->int:
	return maxi(8,roundi(points*u))

func wide_of(font:Font,text:String,size_:int)->float:
	return font.get_string_size(text,HORIZONTAL_ALIGNMENT_LEFT,-1,size_).x

# Fundo da tela, moldura, título e legenda.
func _draw():
	var view:=get_viewport_rect().size
	draw_rect(Rect2(Vector2.ZERO,view),Color("14100c"))
	draw_rect(frame.grow(4*u),GOLD.darkened(0.45))
	draw_rect(frame.grow(2*u),INK)
	var font:Font=ThemeDB.fallback_font
	draw_string(bold,Vector2(legend.position.x if view.y>view.x else frame.position.x,exit_box.position.y+27*u),"Quem domina o vale",HORIZONTAL_ALIGNMENT_LEFT,-1,fs(19),PAPER)
	draw_rect(exit_box,PANEL)
	draw_rect(exit_box,GOLD,false,maxf(1,u))
	var c:=exit_box.get_center()
	for d in [Vector2(1,1),Vector2(1,-1)]:draw_line(c-d*7*u,c+d*7*u,PAPER,2.5*u,true)
	draw_legend(font)

func draw_shield(at:Vector2,size_:float,color:Color,band:bool):
	var pts:=PackedVector2Array([at,at+Vector2(size_,0),at+Vector2(size_,size_*0.65),at+Vector2(size_*0.5,size_*1.15),at+Vector2(0,size_*0.65)])
	draw_colored_polygon(pts,color)
	if band:
		for i in [0.25,0.62]:draw_line(at+Vector2(0,size_*(i+0.2)),at+Vector2(size_*i*1.4,0),INK,size_*0.13)
	pts.append(at)
	draw_polyline(pts,GOLD,maxf(1,u),true)

func draw_legend(font:Font):
	draw_rect(legend,PANEL)
	draw_rect(legend,GOLD.darkened(0.35),false,maxf(1,u))
	var pad:=8*u
	var inner:=legend.grow(-pad)
	var key_high:=50.0*u
	var news_high:=0.0
	if not news.is_empty():news_high=(mini(news.size(),3)*15+20)*u
	var row:=38.0*u
	var room:=inner.size.y-key_high-news_high
	var columns:=maxi(1,int(inner.size.x/(172*u)))
	var rows:=maxi(1,int(room/row))
	var cap_:=rows*columns
	var listed:=domains.size() if domains.size()<=cap_ else cap_-1
	var wide:=inner.size.x/columns
	for k in listed:
		var d:Dictionary=domains[k]
		var at:=inner.position+Vector2((k%columns)*wide,(k/columns)*row)
		draw_shield(at+Vector2(0,4*u),20*u,d.color,d.band)
		var text:=wide-30*u
		var lands:int=owners.count(k)+raiders.count(k)
		draw_string(bold,at+Vector2(28*u,15*u),d.label,HORIZONTAL_ALIGNMENT_LEFT,text,fs(13),PAPER)
		draw_string(font,at+Vector2(28*u,29*u),"%s · %d reg. · %d pess."%[d.name,lands,d.people],HORIZONTAL_ALIGNMENT_LEFT,text,fs(10.5),PAPER.darkened(0.28))
	if listed<domains.size():
		draw_string(font,inner.position+Vector2((listed%columns)*wide,(listed/columns)*row+22*u),"+ %d outros domínios"%(domains.size()-listed),HORIZONTAL_ALIGNMENT_LEFT,wide-4*u,fs(12),PAPER)
	if domains.is_empty():
		draw_string(bold,inner.position+Vector2(0,16*u),"Todas as terras estão livres.",HORIZONTAL_ALIGNMENT_LEFT,inner.size.x,fs(14),PAPER)
		draw_string(font,inner.position+Vector2(0,34*u),"Ninguém fundou província nem bando.",HORIZONTAL_ALIGNMENT_LEFT,inner.size.x,fs(11.5),PAPER.darkened(0.28))
	if news_high>0:
		var top:=inner.end.y-key_high-news_high
		draw_line(Vector2(inner.position.x,top+2*u),Vector2(inner.end.x,top+2*u),GOLD.darkened(0.35),maxf(1,u))
		draw_string(bold,Vector2(inner.position.x,top+16*u),"Mudanças",HORIZONTAL_ALIGNMENT_LEFT,inner.size.x,fs(11.5),GOLD)
		for i in mini(news.size(),3):
			draw_string(font,Vector2(inner.position.x,top+(31+i*15)*u),news[i],HORIZONTAL_ALIGNMENT_LEFT,inner.size.x,fs(11),PAPER if i==0 else PAPER.darkened(0.3))
	# Como ler o mapa, e o que está sob o ponteiro.
	var base:=inner.end.y-key_high
	draw_line(Vector2(inner.position.x,base+3*u),Vector2(inner.end.x,base+3*u),GOLD.darkened(0.35),maxf(1,u))
	var x:=inner.position.x
	var free_box:=Rect2(x,base+10*u,11*u,11*u)
	draw_rect(free_box,Color("c9bc94"))
	draw_string(font,Vector2(x+15*u,base+20*u),"livre",HORIZONTAL_ALIGNMENT_LEFT,-1,fs(10.5),PAPER)
	x+=54*u
	draw_rect(Rect2(x,base+10*u,11*u,11*u),Color("5f8f42"))
	draw_line(Vector2(x,base+21*u),Vector2(x+11*u,base+10*u),Color("b0433a"),3*u)
	draw_string(font,Vector2(x+15*u,base+20*u),"disputada",HORIZONTAL_ALIGNMENT_LEFT,-1,fs(10.5),PAPER)
	x+=82*u
	draw_circle(Vector2(x+5*u,base+15.5*u),5*u,Color.WHITE)
	draw_circle(Vector2(x+5*u,base+15.5*u),3*u,Color("ffb000"))
	draw_string(font,Vector2(x+15*u,base+20*u),"você",HORIZONTAL_ALIGNMENT_LEFT,-1,fs(10.5),PAPER)
	var hint:="Toque numa região para ir lá · afaste os dedos para voltar" if Touch.on() else "Clique numa região para ir lá · Esc para fechar"
	if hover>=0:
		var who:String="terra livre" if owners[hover]<0 else domains[owners[hover]].label+", "+domains[owners[hover]].detail
		hint=REGIONS[hover][0]+" — "+who
	draw_multiline_string(font,Vector2(inner.position.x,base+35*u),hint,HORIZONTAL_ALIGNMENT_LEFT,inner.size.x,fs(10),2,PAPER.darkened(0.3))

func spot(p:Vector2)->Vector2:
	return frame.position+p*(frame.size.x/W)

func write(font:Font,at:Vector2,text:String,size_:int,color:Color,outline:Color):
	ink.draw_string_outline(font,at.round(),text,HORIZONTAL_ALIGNMENT_LEFT,-1,size_,maxi(2,int(size_/4.0)),outline)
	ink.draw_string(font,at.round(),text,HORIZONTAL_ALIGNMENT_LEFT,-1,size_,color)

# Primeiro lugar perto de `at` que não pisa em outro letreiro, ou nada.
func place(at:Vector2,dims:Vector2,used:Array,reach:float):
	for offset in [Vector2.ZERO,Vector2(0,-1),Vector2(0,1),Vector2(-1,0),Vector2(1,0),Vector2(0,-2),Vector2(0,2),Vector2(-1,-1),Vector2(1,1),Vector2(1,-1),Vector2(-1,1),Vector2(0,-3),Vector2(0,3)]:
		var box:=Rect2(at+offset*dims*Vector2(0.45,0.6)*reach-dims/2,dims)
		box.position=box.position.clamp(frame.position,(frame.end-dims).max(frame.position))
		if used.all(func(other):return not other.intersects(box)):
			used.append(box)
			return box
	return null

# A placa de um domínio fica na região dele mais perto do meio das suas terras.
func seat(k:int)->int:
	var list:=range(REGIONS.size()).filter(func(r):return owners[r]==k)
	if list.is_empty():return -1
	var middle:=Vector2.ZERO
	for r in list:middle+=anchors[r]/list.size()
	list.sort_custom(func(a,b):return anchors[a].distance_squared_to(middle)<anchors[b].distance_squared_to(middle))
	return list[0]

# Relevo, placas dos domínios, nomes das regiões e você.
func draw_ink():
	var font:Font=ThemeDB.fallback_font
	var scale_:=frame.size.x/W
	for m in marks:
		var at:=spot(m[0])
		if m[1]:
			var s:=3.2*scale_
			ink.draw_colored_polygon(PackedVector2Array([at+Vector2(-s,s*0.6),at+Vector2(0,-s*0.7),at+Vector2(s,s*0.6)]),Color(0.93,0.89,0.78,0.55))
			ink.draw_polyline(PackedVector2Array([at+Vector2(-s,s*0.6),at+Vector2(0,-s*0.7),at+Vector2(s,s*0.6)]),Color(INK,0.6),maxf(1,scale_*0.6),true)
		else:ink.draw_circle(at,1.3*scale_,Color(0.08,0.2,0.1,0.45))
	var used:=[]
	var me=mine_at()
	if me!=null:used.append(Rect2(spot(me)-Vector2(7,7)*u,Vector2(14,14)*u))
	# Letras que acompanham o tamanho do mapa, sem ficar miúdas nem estourar as regiões.
	var small:=clampi(roundi(frame.size.x/44.0),fs(8),fs(12.5))
	var big:=roundi(small*1.22)
	var seats:=[]
	var order:=range(domains.size())
	order.sort_custom(func(a,b):return owners.count(a)>owners.count(b))
	for k in order:
		var region:=seat(k)
		if region<0:continue
		var d:Dictionary=domains[k]
		var title:String=d.label
		var sub:String=d.name
		var dims:=Vector2(maxf(wide_of(bold,title,big),wide_of(font,sub,small))+big*0.9,big+small+big*0.75)
		var box=place(spot(anchors[region]),dims,used,1.0)
		if box==null:continue
		seats.append(region)
		ink.draw_rect(Rect2(box.position+Vector2(2,3)*u,box.size),Color(0,0,0,0.45))
		ink.draw_rect(box,Color(PANEL,0.95))
		ink.draw_rect(Rect2(box.position,Vector2(box.size.x,3*u)),d.color.lightened(0.2))
		ink.draw_rect(box,GOLD,false,maxf(1,u))
		var mid:float=box.get_center().x
		ink.draw_string(bold,Vector2(mid-wide_of(bold,title,big)/2,box.position.y+big*1.15).round(),title,HORIZONTAL_ALIGNMENT_LEFT,-1,big,PAPER)
		ink.draw_string(font,Vector2(mid-wide_of(font,sub,small)/2,box.position.y+big*1.15+small*1.2).round(),sub,HORIZONTAL_ALIGNMENT_LEFT,-1,small,d.color.lightened(0.55))
	var list:=range(REGIONS.size())
	# Donas primeiro, depois as habitadas, depois as maiores.
	var rank:=func(r):return (2000 if owners[r]>=0 or raiders[r]>=0 else 0)+(1000 if heads[r]>0 else 0)+sizes[r]
	list.sort_custom(func(a,b):return rank.call(a)>rank.call(b))
	for r in list:
		# Se não couber, tenta uma vez com letra menor antes de ficar sem nome.
		for size_ in [small,roundi(small*0.82)]:
			if label_region(font,r,size_,used):break
	if me!=null:
		var here:=spot(me)
		ink.draw_circle(here,6*u,INK)
		ink.draw_circle(here,5*u,Color.WHITE)
		ink.draw_circle(here,3*u,Color("ffb000"))

# O nome da região e quanta gente há nela; falso quando não há lugar.
func label_region(font:Font,r:int,small:int,used:Array)->bool:
	var scale_:=frame.size.x/W
	var name_:String=REGIONS[r][0]
	var lines:=[name_]
	if wide_of(font,name_,small)>sizes[r]*scale_*0.95 and " " in name_:
		var cut:=name_.rfind(" ")
		lines=[name_.left(cut),name_.substr(cut+1)]
	var people:=str(heads[r]) if heads[r]>0 else ""
	var dims:=Vector2.ZERO
	for line in lines:dims.x=maxf(dims.x,wide_of(font,line,small))
	dims.y=lines.size()*small*1.12
	if people!="":dims.y+=small*1.2
	var box=place(spot(anchors[r]),dims,used,0.8)
	if box==null:return false
	var owned:bool=owners[r]>=0
	var color:=Color.WHITE if owned else INK
	var around:=Color(0,0,0,0.7) if owned else Color(PAPER,0.85)
	var mid:float=box.get_center().x
	var y:float=box.position.y+small*0.95
	for line in lines:
		write(font,Vector2(mid-wide_of(font,line,small)/2,y),line,small,color,around)
		y+=small*1.12
	if people!="":
		var w:=wide_of(bold,people,small)
		var chip:=Rect2(mid-(w+small*1.3)/2,y-small*0.85,w+small*1.3,small*1.15)
		ink.draw_rect(chip,Color(PANEL,0.85))
		var head_at:=chip.position+Vector2(small*0.5,small*0.42)
		ink.draw_circle(head_at,small*0.17,PAPER)
		ink.draw_rect(Rect2(head_at+Vector2(-small*0.22,small*0.2),Vector2(small*0.44,small*0.38)),PAPER)
		ink.draw_string(bold,Vector2(chip.position.x+small*0.95,y+small*0.07).round(),people,HORIZONTAL_ALIGNMENT_LEFT,-1,small,PAPER)
	return true

# Anel que pulsa onde a terra acabou de mudar de mãos.
func draw_pulse():
	var now:=Time.get_ticks_msec()/1000.0
	for region in flashes.keys():
		if now>flashes[region]:
			flashes.erase(region)
			continue
		var beat:=fmod(now,1.0)
		var at:=spot(anchors[region])
		var reach:float=sizes[region]*frame.size.x/W*0.32
		pulse.draw_arc(at,reach*(0.6+beat*0.6),0,TAU,40,Color(1,0.95,0.6,1.0-beat),3*u,true)
		pulse.draw_arc(at,reach*0.6,0,TAU,40,Color(1,0.95,0.6,0.75),1.5*u,true)

func under(at:Vector2)->Vector2i:
	if not frame.has_point(at):return Vector2i(-1,-1)
	var p:=Vector2i((at-frame.position)/frame.size*Vector2(W,H))
	return p.clamp(Vector2i.ZERO,Vector2i(W-1,H-1))

# Dois dedos se abrindo aproximam: volta ao vale. O Esc é pego aqui, antes dos atalhos do HUD.
func _input(e):
	if not visible:return
	if e is InputEventKey and e.pressed and e.keycode==KEY_ESCAPE:
		close()
		get_viewport().set_input_as_handled()
	elif e is InputEventScreenTouch:
		if e.pressed:
			fingers[e.index]=e.position
			if fingers.size()==2:
				var two:=fingers.values()
				spread=two[0].distance_to(two[1])
				press_at=null
		else:fingers.erase(e.index)
	elif e is InputEventScreenDrag and fingers.has(e.index):
		fingers[e.index]=e.position
		if fingers.size()>=2:
			var two:=fingers.values()
			if two[0].distance_to(two[1])>spread*1.25+20:
				close()
				get_viewport().set_input_as_handled()

# Vale ao soltar: o primeiro dedo de uma pinça não pode levar o jogador a lugar nenhum.
func _gui_input(e):
	if e is InputEventMouseMotion and not Touch.on():
		var p:=under(e.position)
		var now:=cells[p.y*W+p.x] if p.x>=0 else -1
		if now!=hover:
			hover=now
			queue_redraw()
	elif e is InputEventMouseButton and e.button_index==4 and e.pressed:close()
	elif e is InputEventMouseButton and e.button_index==1:
		if e.pressed:
			press_at=e.position if fingers.size()<2 else null
		elif press_at!=null and e.position.distance_to(press_at)<14*u:
			press_at=null
			tap(e.position)
	elif e is InputEventMagnifyGesture and e.factor>1.02:
		close()
	accept_event()

func tap(at:Vector2):
	var p:=under(at)
	if exit_box.has_point(at):close()
	elif p.x>=0:
		game.follow=false
		game.cam=Vector2(p.x*STEP-256,p.y*STEP)*24
		game.zoom=1.2
		close()
	elif not legend.has_point(at):close()
