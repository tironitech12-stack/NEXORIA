extends SceneTree
# Grava o filme inteiro (ou fotos dele) num formato, com legendas, título e áreas de cada elemento para a checagem.
# godot --path apps/client-godot --script filme.gd -- roteiro.json pasta_da_arte saida.mkv ffmpeg escala [foto prefixo seg,seg…]
# Os planos j_* são gameplay real: quadros de <trabalho>/jogo_<formato>/<nome>/, desenhados por baixo das legendas.
const Letras=preload("cartela.gd")
var R
var out
var stage
var top
var veu
var frame=0
var warm=4
var fotos=[]
var prefixo=""
var log_={}
var clipe
var legenda_atual=null
var porco
var antigo          # último quadro do plano anterior, sem letras: some por cima do novo
var mistura=0       # quadros que faltam da passagem
var limpo=false     # desenhando só para guardar esse quadro
const PASSAGEM=0.36 # s de fusão entre planos
var W
var H
var V

func _initialize():
	setup.call_deferred()

func setup():
	var a=OS.get_cmdline_user_args()
	R=JSON.parse_string(FileAccess.get_file_as_string(a[0]))
	V=R.formato=="v"
	W=1080 if V else 1920
	H=1920 if V else 1080
	var here=get_script().resource_path.get_base_dir()
	out=load(here+"/saida.gd").new()
	out.arma(Vector2i(W,H),float(a[4]))
	root.add_child(out)
	stage=load(here+"/atos.gd").new()
	stage.folder=a[1]
	stage.V=V
	stage.W=float(W)
	stage.H=float(H)
	porco=ImageTexture.create_from_image(Image.load_from_file(here+"/porco.png"))
	out.add_child(stage)
	veu=Sprite2D.new()
	veu.texture=vinheta()
	veu.centered=false
	veu.scale=Vector2(W/240.0,H/240.0)
	veu.texture_filter=CanvasItem.TEXTURE_FILTER_LINEAR
	out.add_child(veu)
	top=Node2D.new()
	top.draw.connect(titles)
	out.add_child(top)
	if a.size()>5:
		prefixo=a[6]
		for s in a[7].split(","):fotos.append(int(float(s)*R.fps))
		frame=fotos.pop_front()
	else:
		log_={"formato":R.formato,"quadros":{}}
		out.open(a[3],a[2],int(R.fps),20 if float(a[4])<1 else 9)
	show()
	RenderingServer.frame_post_draw.connect(shot)

func vinheta():
	var g=GradientTexture2D.new()
	g.width=240
	g.height=240
	g.fill=GradientTexture2D.FILL_RADIAL
	g.fill_from=Vector2(0.5,0.5)
	g.fill_to=Vector2(1.08,0.98)
	var k=Gradient.new()
	k.offsets=PackedFloat32Array([0.0,0.55,1.0])
	k.colors=PackedColorArray([Color(0.02,0.04,0.09,0),Color(0.02,0.04,0.09,0.03),Color(0.02,0.04,0.09,0.4)])
	g.gradient=k
	return g

func plano():
	for i in range(R.planos.size()-1,-1,-1):
		if frame>=R.planos[i].de:return R.planos[i]

func show():
	var q=plano()
	var fps=float(R.fps)
	var sec=q.get("compasso",2.0)
	stage.visible=not q.nome.begins_with("j_")
	if stage.visible:stage.show_at(q.nome,(frame-q.de)/fps,frame/fps,q.quadros/fps,sec/4.0)
	else:stage.boxes=[]
	top.queue_redraw()

func shot():
	if warm>0:
		warm-=1
		return
	if prefixo!="":
		out.still(prefixo+"_%05.2f.png"%(frame/float(R.fps)))
		if fotos.is_empty():
			quit()
			return
		frame=fotos.pop_front()
		warm=1
		show()
		return
	if limpo:
		# Este desenho não entra no filme: é o plano que sai, guardado para a fusão.
		antigo=ImageTexture.create_from_image(out.get_texture().get_image())
		limpo=false
		mistura=passagem()
	else:
		out.grab()
		if frame%3==0:log_.quadros[str(frame)]=stage.boxes.duplicate()
		if mistura>0:mistura-=1
		var q=plano()
		if frame+1==int(q.de+q.quadros) and frame+1<int(R.total):
			limpo=true
			top.queue_redraw()
			return
	frame+=1
	if frame>=int(R.total):
		RenderingServer.frame_post_draw.disconnect(shot)
		out.finish()
		var f=FileAccess.open(OS.get_cmdline_user_args()[2].get_basename()+"_areas.json",FileAccess.WRITE)
		f.store_string(JSON.stringify(log_))
		f.close()
		quit()
	else:show()

func passagem()->int:
	return roundi(PASSAGEM*float(R.fps))

func linha(texto,cx,y,cell,in_t,out_t,tipo="legenda"):
	Letras.paint(top,texto,cx,y,cell,in_t,out_t)
	var w=Letras.width(texto.to_upper())*cell
	stage.boxes.append([tipo,texto,cx-w/2.0,y-3*cell,w,10*cell,"",false])

func titles():
	var s=frame/float(R.fps)
	var q=plano()
	if not stage.visible:reserva(q)
	if limpo:return
	if mistura>0:
		var k:float=mistura/float(passagem()+1)
		top.draw_texture_rect(antigo,Rect2(0,0,W,H),false,Color(1,1,1,k*k*(3-2*k)))
	var cx=(60+960)/2.0 if V else 960.0
	for g in R.legendas:
		if s<g.de or s>=g.ate:continue
		var cell=7.0
		var n=g.linhas.size()
		var y=(370.0 if n==2 else 420.0) if V else (940.0 if n==1 else 905.0)
		if V and q.nome=="titulo":y=1372.0
		if not V and q.nome=="foguete":y=985.0
		var a=minf(clampf((s-g.de)/0.2,0,1),clampf((g.ate-s)/0.15,0,1))
		var alto=(n-1)*96+7*cell
		for i in 30:
			var u=absf(i-14.5)/15.0
			top.draw_rect(Rect2(0,y+alto/2-(alto/2+90)+i*(alto+180)/30.0,W,(alto+180)/30.0),Color(0.03,0.05,0.10,0.55*a*pow(1-u,1.2)))
		for i in n:linha(g.linhas[i],cx,y+i*96,cell,s-g.de-i*0.1,g.ate-s)
	if q.nome=="titulo":
		var e=s-q.inicio-stage.bate()
		if e>=0:
			var cell=19.0 if V else 22.0
			var y=400.0 if V else 110.0
			var k=1+0.5*pow(1-clampf(e/0.16,0,1),2)
			top.draw_set_transform(Vector2(cx,y+cell*3.5)*(1-k),0,Vector2(k,k))
			Letras.paint(top,"Nexoria",cx,y,cell,e+0.1,9,0.0)
			top.draw_set_transform(Vector2.ZERO)
			var w=Letras.width("NEXORIA")*cell
			stage.boxes.append(["titulo","Nexoria",cx-w/2,y,w,7*cell,"",false])
			if e>0.6:
				# A assinatura do estúdio: o porquinho, o nome e de quem ele é.
				var yy=y+cell*7+(56 if V else 44)
				var alto=66.0
				var largo=alto*porco.get_width()/porco.get_height()
				var nome=Letras.width("PORK BELLY STUDIOS")*6.0
				var x0=cx-(largo+22+nome)/2.0
				top.draw_texture_rect(porco,Rect2(x0,yy-14,largo,alto),false,Color(1,1,1,clampf((e-0.6)/0.3,0,1)))
				linha("Pork Belly Studios",x0+largo+22+nome/2.0,yy,6.0,e-0.6,9,"titulo")
				linha("Estúdio de games da TironiTech",cx,yy+72,4.0,e-0.85,9,"titulo")
				linha("Inovação e produção",cx,yy+128,4.0,e-1.1,9,"titulo")
	# começa e termina em preto
	if s<0.45:top.draw_rect(Rect2(0,0,W,H),Color(0,0,0,1-s/0.45))
	var fim=R.total/float(R.fps)-s
	if fim<0.5:top.draw_rect(Rect2(0,0,W,H),Color(0,0,0,1-fim/0.5))

func reserva(q):
	# Quadros do jogo real em <trabalho>/jogo_<formato>/<plano>/00001.jpg…; o <plano>.json traz as áreas dos painéis.
	var pasta=OS.get_cmdline_user_args()[2].get_base_dir()+"/jogo_"+R.formato+"/"+q.nome
	var foto=pasta+"/%05d.jpg"%(frame-int(q.de)+1)
	if FileAccess.file_exists(foto):
		clipe=ImageTexture.create_from_image(Image.load_from_file(foto)) # guardado até o quadro sair
		top.draw_texture_rect(clipe,Rect2(0,0,W,H),false)
		if FileAccess.file_exists(pasta+".json"):
			for a in JSON.parse_string(FileAccess.get_file_as_string(pasta+".json")):stage.boxes.append(a)
		return
	push_error("Falta gravar o recorte "+pasta+" (recortes.py)")
