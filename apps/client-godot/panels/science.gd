extends GridContainer
const T=preload("res://theme.gd")
const FX=preload("res://effects.gd")
const Inventory=preload("res://inventory.gd")
const COSTS={"Peixe":"Pesca no rio","Faca":"2 pedras","Machado":"1 pedra + 1 madeira + 1 fibra","Picareta":"2 pedras + cabo + fibra","Lança":"1 cabo + pedra + fibra","Arco":"2 madeiras + 2 fibras","Martelo":"1 metal + 1 cabo","Picareta de metal":"Martelo + 1 metal","Agulha de osso":"1 osso + 1 fibra","Roupa de couro":"Agulha + 3 couro","Tábua":"1 tora › 3 tábuas + 1 lasca","Cabo":"1 tábua › 2 cabos","Metal":"2 minérios","Moeda":"1 metal › 4 moedas"}
var signature=""
var game

func tile(title,texture,known,hint="",wide=38,tall=36):
	var item=VBoxContainer.new()
	item.custom_minimum_size.x=69
	item.mouse_filter=Control.MOUSE_FILTER_PASS
	item.tooltip_text=title+"\n"+hint if known else "???"
	add_child(item)
	var tex=game.art.get(texture)
	var pic=T.picture(item,tex,0,0,wide,tall)
	pic.custom_minimum_size.y=tall
	if not known:pic.modulate=Color("35251c")
	var l=T.label(item,title if known else "???",0,0,69,18,T.INK,15)
	l.custom_minimum_size=Vector2(69,23)
	l.clip_text=false
	l.autowrap_mode=TextServer.AUTOWRAP_WORD_SMART
	l.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER

func populate(c,a):
	game=c
	var inventory=FX.inventory(a)
	var gear=FX.gear(a)
	if a.get("needle",false):gear.append("Agulha de osso")
	if a.get("clothes",false):gear.append("Roupa de couro")
	var sites=a.get("business",{}).get("sites",[])
	var fire=a.get("hearth",false) or a.get("fire",false)
	var civ=game.data.get("civilization",{})
	var stamp=str([inventory,gear,sites.size(),a.life.skills,a.skill,a.home,a.floor,fire,a.get("furnace"),civ.get("era"),civ.get("built"),civ.get("stock")])
	if stamp==signature:return
	signature=stamp
	for child in get_children():
		remove_child(child)
		child.queue_free()
	columns=maxi(3,int(get_parent().custom_minimum_size.x/72)) # em pé o painel é mais largo
	if not civ.is_empty():
		var inventions=civ.get("inventions",[])
		if inventions.is_empty():
			for spec in preload("res://inventions.gd").ITEMS:
				var stock=int(civ.get("stock",{}).get(spec.name,0))
				var known=stock>0 or spec.name in civ.get("built",[])
				if known:inventions.append({"name":spec.name,"stock":stock,"built":true,"inputs":spec.detail})
		for inv in inventions:
			if not inv.get("built",false) and int(inv.get("stock",0))<=0:continue
			var spec=preload("res://inventions.gd").find(inv.name)
			if spec.is_empty():continue
			var hint="%d × %d\n%s\nEstoque %d"%[int(spec.w),int(spec.h),str(inv.get("inputs",spec.detail)),int(inv.get("stock",0))]
			if str(inv.get("station",""))!="":hint+="\nFeito em "+str(inv.station)
			var tall=44 if spec.kind=="obra" else 32
			tile(spec.name,spec.key,true,hint,56 if spec.kind=="obra" else 32,tall)
	for name in Inventory.ITEMS+["Moeda"]:
		var qty=int(inventory.get(name,0))
		tile(name,c.ICONS[name],name in c.hud.seen_items,"Estoque: %d  "%qty+COSTS.get(name,""))
	for name in COSTS:
		if name not in Inventory.ITEMS and name!="Moeda":
			tile(name,c.ICONS[name],name in gear,COSTS[name])
	tile("Amarras","ico_fibra",a.skill,"1 madeira + 1 fibra")
	tile("Cabana","hut",a.home!=null,"2 madeiras + 1 fibra")
	tile("Assoalho","ico_tabua",a.floor,"2 tábuas")
	for i in FX.BUILDS.size():
		var spec=FX.BUILDS[i]
		tile(spec.title,["house","bench","depot","sawmill","shop"][i],i<sites.size(),FX.build_stock(a,spec))
	tile("Fogueira","campfire",fire and sites.is_empty(),"3 pedras")
	tile("Lareira","fireplace",fire and not sites.is_empty(),"4 pedras + 2 tábuas")
	tile("Fornalha","furnace",a.get("furnace")!=null,"6 pedras + 2 lenha")
	for skill in a.life.skills:
		tile(skill,"ico_martelo",a.life.skills[skill]>0,"%d práticas"%a.life.skills[skill])
