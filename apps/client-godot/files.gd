extends RefCounted
# Abre e salva o PNG do boneco: janela do sistema no computador, seletor do navegador na web.
const Pixels=preload("res://pixels.gd")
const FILE="nexoria-boneco.png"
static var picked # mantém vivo o retorno do navegador
const PICK="""
(function(limit){
	var input=document.createElement('input');
	input.type='file';
	input.accept='image/png';
	input.onchange=function(){
		var file=input.files[0];
		if(!file)return;
		if(file.size>limit){window.nexoriaPng('!');return;}
		var reader=new FileReader();
		reader.onload=function(){window.nexoriaPng(String(reader.result).split(',')[1]||'');};
		reader.onerror=function(){window.nexoriaPng('');};
		reader.readAsDataURL(file);
	};
	input.click();
})(%d);
"""

static func open(window,done):
	if OS.has_feature("web"):
		picked=JavaScriptBridge.create_callback(func(args):
			if not is_instance_valid(window):return
			var text=str(args[0])
			done.call({"error":"Arquivo grande demais. O limite é 64 KB."} if text=="!" else Pixels.from_png(Marshalls.base64_to_raw(text))))
		JavaScriptBridge.get_interface("window").nexoriaPng=picked
		JavaScriptBridge.eval(PICK%Pixels.MAX_FILE,true)
		return
	dialog(window,FileDialog.FILE_MODE_OPEN_FILE,func(path):done.call(read(path)))

static func read(path):
	var file=FileAccess.open(path,FileAccess.READ)
	if file==null:return {"error":"Não foi possível abrir o arquivo."}
	if file.get_length()>Pixels.MAX_FILE:return {"error":"Arquivo grande demais. O limite é 64 KB."}
	return Pixels.from_png(file.get_buffer(file.get_length()))

static func save(window,d,done):
	var bytes=Pixels.image(d).save_png_to_buffer()
	if OS.has_feature("web"):
		JavaScriptBridge.download_buffer(bytes,FILE,"image/png")
		done.call("Boneco baixado como "+FILE+".")
		return
	dialog(window,FileDialog.FILE_MODE_SAVE_FILE,func(path):
		var file=FileAccess.open(path,FileAccess.WRITE)
		if file==null:
			done.call("Não foi possível salvar o arquivo.")
			return
		file.store_buffer(bytes)
		done.call("Boneco salvo em "+path.get_file()+"."))

static func dialog(window,mode,done):
	var d=FileDialog.new()
	d.use_native_dialog=true
	d.access=FileDialog.ACCESS_FILESYSTEM
	d.file_mode=mode
	d.filters=PackedStringArray(["*.png ; Imagem PNG"])
	if mode==FileDialog.FILE_MODE_SAVE_FILE:d.current_file=FILE
	d.file_selected.connect(done)
	d.file_selected.connect(func(_p):d.queue_free())
	d.canceled.connect(d.queue_free)
	window.add_child(d)
	d.popup_centered(Vector2i(760,520))
