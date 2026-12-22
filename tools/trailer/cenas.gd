extends SceneTree
# Grava uma cena da animação 2D. Uso:
# godot --path apps/client-godot --fixed-fps 60 --script cenas.gd -- cena quadros pasta_da_arte saida.mkv ffmpeg [foto quadro,quadro…]
var out
var stage
var frame=0
var total=0
var photo=""
var marks=[]
var warm=3

func _initialize():
	setup.call_deferred()

func setup():
	var a=OS.get_cmdline_user_args()
	var here=get_script().resource_path.get_base_dir()
	total=int(a[1])
	photo=a[5] if a.size()>5 else ""
	if photo!="":
		for m in a[6].split(","):marks.append(int(m))
	out=load(here+"/saida.gd").new()
	root.add_child(out)
	stage=load(here+"/palco.gd").new()
	stage.folder=a[2]
	stage.scene=a[0]
	stage.length=total/60.0
	stage.Letters=load(here+"/cartela.gd")
	out.add_child(stage)
	var shade=load(here+"/vinheta.gd").new()
	shade.force=0.35
	out.add_child(shade)
	stage.top=Node2D.new()
	stage.top.draw.connect(stage.titles)
	out.add_child(stage.top)
	if photo=="":out.open(a[4],a[3])
	stage.show_at(first())
	RenderingServer.frame_post_draw.connect(shot)

func first():
	return 0.0 if photo=="" else marks[0]/60.0

func shot():
	if warm>0:
		warm-=1
		return
	if photo!="":
		out.still(photo+"_%d.png"%frame)
		frame+=1
		if frame<marks.size():
			stage.show_at(marks[frame]/60.0)
			warm=1
		else:quit()
		return
	out.grab()
	frame+=1
	if frame>=total:
		RenderingServer.frame_post_draw.disconnect(shot)
		out.finish()
		quit()
	else:stage.show_at(frame/60.0)
