extends SubViewport
# Quadro final. Cada imagem vai crua para o ffmpeg por um cano: sem perda e sem arquivo intermediário gigante.
var pipe
var file
var frames=0

func arma(quadro:Vector2i,escala:float):
	size=Vector2i(Vector2(quadro)*escala)
	size_2d_override=quadro
	size_2d_override_stretch=true
	render_target_update_mode=SubViewport.UPDATE_ALWAYS
	canvas_item_default_texture_filter=Viewport.DEFAULT_CANVAS_ITEM_TEXTURE_FILTER_NEAREST

func open(ffmpeg,path,fps=60,crf=9):
	pipe=OS.execute_with_pipe(ffmpeg,["-y","-loglevel","error","-f","rawvideo","-pix_fmt","rgba","-s","%dx%d"%[size.x,size.y],"-r",str(fps),"-i","-","-c:v","libx264","-preset","veryfast","-crf",str(crf),"-pix_fmt","yuv420p" if crf>12 else "yuv444p",path],true)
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
