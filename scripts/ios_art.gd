extends SceneTree
# Gera o ícone e a tela de abertura do iOS desenhando a própria abertura do jogo (intro.gd).
# Uso (precisa de vídeo, não funciona com --headless):
#   godot --path apps/client-godot --script ../../scripts/ios_art.gd
const OUT="res://ios/"
const LOOP=["tree0","tree1","tree2","tree3","tree4","tree5","bush","animal0","animal2","stump","fern","flower","person0"]
var traveller:Image

func _initialize():
	root.mode=Window.MODE_MINIMIZED
	run.call_deferred()

func shot(size:Vector2i,time:float):
	var view=SubViewport.new()
	view.size=size
	view.render_target_update_mode=SubViewport.UPDATE_ALWAYS
	view.canvas_item_default_texture_filter=Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST
	root.add_child(view)
	var silent=Node.new() # a abertura pede música; aqui não toca nada
	var code=GDScript.new()
	code.source_code="extends Node\nvar current=\"menu\"\nfunc select_track(_n):pass\n"
	code.reload()
	silent.set_script(code)
	view.add_child(silent)
	# load() e não preload(): intro.gd usa o autoload Prefs, que só existe depois do início.
	var intro=load("res://intro.gd").new()
	intro.texture_filter=CanvasItem.TEXTURE_FILTER_NEAREST
	intro.music=silent
	for n in LOOP:intro.art[n]=load("res://art/"+n+".png")
	view.add_child(intro)
	intro.set_active(true)
	intro.set_process(false)
	intro.clock=time
	intro.choices.hide()
	intro.mute_button.hide()
	intro.position=((Vector2(size)-Vector2(1280,720))*.5).round()
	traveller=intro.back_view.get_image()
	intro.queue_redraw()
	for i in 3:await RenderingServer.frame_post_draw
	var image=view.get_texture().get_image()
	view.queue_free()
	image.convert(Image.FORMAT_RGB8) # sem canal alfa: a App Store recusa ícone transparente
	return image

func run():
	# Ícone: o viajante de costas, grande e centrado diante do sol, para ler bem em 58 px.
	var icon=(await shot(Vector2i(1280,720),0.0)).get_region(Rect2i(512,222,256,256))
	icon.convert(Image.FORMAT_RGBA8)
	var hero=traveller.get_region(traveller.get_used_rect())
	hero.resize(hero.get_width()*7,hero.get_height()*7,Image.INTERPOLATE_NEAREST)
	icon.blend_rect(hero,Rect2i(Vector2i.ZERO,hero.get_size()),Vector2i((256-hero.get_width())/2,256-hero.get_height()+28))
	icon.convert(Image.FORMAT_RGB8)
	icon.resize(1024,1024,Image.INTERPOLATE_NEAREST)
	icon.save_png(OUT+"icone_1024.png")
	# Abertura: 1560x720 cobre do iPad (4:3) ao iPhone (19,5:9); o corte só acontece nas laterais.
	var splash=await shot(Vector2i(1560,720),3.5)
	splash.resize(3120,1440,Image.INTERPOLATE_NEAREST)
	splash.save_png(OUT+"abertura.png")
	print("iOS: ícone e abertura gravados em ",OUT)
	quit()
