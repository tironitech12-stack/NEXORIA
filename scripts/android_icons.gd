extends SceneTree
# Refaz os ícones do Android com a arte do jogo:
# godot --headless --path apps/client-godot --script ../../scripts/android_icons.gd
const OUT="res://android/"

func art(name,scale):
	var img=Image.load_from_file("res://art/"+name+".png")
	img.convert(Image.FORMAT_RGBA8)
	img.resize(img.get_width()*scale,img.get_height()*scale,Image.INTERPOLATE_NEAREST)
	return img

func stand(to,img,x,floor_y):
	to.blend_rect(img,Rect2i(Vector2i.ZERO,img.get_size()),Vector2i(x-img.get_width()/2,floor_y-img.get_height()))

func _initialize():
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(OUT))
	# Fundo: céu do menu, sol, árvores e o chão do vale.
	var back=Image.create(432,432,false,Image.FORMAT_RGBA8)
	for y in range(0,432,8):
		var t=y/300.0
		var sky=Color("0f2926").lerp(Color("86545c"),minf(1,t*1.6)) if t<.625 else Color("86545c").lerp(Color("ffad5d"),minf(1,(t-.625)*2.6))
		back.fill_rect(Rect2i(0,y,432,8),sky)
	for y in range(-104,104,8):
		var half=int(sqrt(104*104-y*y)/8)*8
		back.fill_rect(Rect2i(216-half,196+y,half*2,8),Color("fffbd2").lerp(Color("ffbd54"),(y+104)/208.0))
	for i in 5:stand(back,art("tree"+str(i%4),3),[20,100,216,332,412][i],[300,290,284,290,300][i])
	var ground=Image.load_from_file("res://art/vale.png")
	ground.convert(Image.FORMAT_RGBA8)
	ground=ground.get_region(Rect2i(96,96,108,40))
	ground.resize(432,160,Image.INTERPOLATE_NEAREST)
	back.blit_rect(ground,Rect2i(0,0,432,160),Vector2i(0,284))
	# Frente: o habitante, dentro da área que nenhum formato de ícone corta (264 px no centro).
	var front=Image.create(432,432,false,Image.FORMAT_RGBA8)
	var person=art("person0",8)
	stand(front,person,216,216+person.get_height()/2)
	var mono=front.duplicate()
	for y in 432:
		for x in 432:
			var c=mono.get_pixel(x,y)
			mono.set_pixel(x,y,Color(1,1,1,0 if c.a<.5 else 1.0 if c.get_luminance()>.3 else .55))
	var whole=back.duplicate()
	whole.blend_rect(front,Rect2i(0,0,432,432),Vector2i.ZERO)
	whole=whole.get_region(Rect2i(72,72,288,288))
	whole.resize(192,192,Image.INTERPOLATE_LANCZOS)
	for item in [[back,"fundo_432"],[front,"frente_432"],[mono,"mono_432"],[whole,"icone_192"]]:item[0].save_png(OUT+item[1]+".png")
	quit()
