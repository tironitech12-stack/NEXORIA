extends SubViewport
# Quadro final de 1920x1080. Cada imagem vai crua para o ffmpeg por um cano: sem perda, sem AVI gigante.
var pipe
var file
var frames=0

func _init():
	size=Vector2i(1920,1080)
	render_target_update_mode=SubViewport.UPDATE_ALWAYS
	canvas_item_default_texture_filter=Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST

func open(ffmpeg,path):
	pipe=OS.execute_with_pipe(ffmpeg,["-y","-loglevel","error","-f","rawvideo","-pix_fmt","rgba","-s","1920x1080","-r","60","-i","-","-c:v","libx264","-preset","veryfast","-crf","9","-pix_fmt","yuv444p",path],true)
	assert(not pipe.is_empty(),"ffmpeg não abriu")
	file=pipe.stdio

func grab():
	var img=get_texture().get_image()
	if img.get_format()!=Image.FORMAT_RGBA8:img.convert(Image.FORMAT_RGBA8)
	file.store_buffer(img.get_data())
	frames+=1

func still(path):
	get_texture().get_image().save_png(path)

func finish():
	file.flush()
	file.close()
	pipe.stdio=null
	while OS.is_process_running(pipe.pid):OS.delay_msec(20)
	print("quadros ",frames)
