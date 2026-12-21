extends Panel
const T=preload("res://theme.gd")
const ITEMS=["Fruta","Carne","Tora","Tábua","Cabo","Fibra","Pedra","Lasca","Lenha","Minério","Metal","Couro","Osso"]
const USE=["Alimentação","Alimentação","Desdobrar em tábuas","Construções e cabos","Ferramentas","Amarras","Lâminas e fogo","Acender o fogo","Combustível","Fundição","Forja e moedas","Roupa","Agulha"]
var slots=[]

func setup(game):
	for i in ITEMS.size():
		var item=ITEMS[i]
		var slot=T.put(self,Panel.new(),6+i*44,5,41,49)
		slot.tooltip_text=item+" · "+USE[i]
		T.picture(slot,game.art[game.ICONS[item]],6,2,29,27)
		var count=T.label(slot,"",1,27,39,21,T.CREAM,16)
		count.horizontal_alignment=HORIZONTAL_ALIGNMENT_CENTER
		slots.append(count)

func update_counts(inventory):
	for i in ITEMS.size():
		var qty=int(inventory.get(ITEMS[i],0))
		slots[i].text=str(qty)
		slots[i].get_parent().modulate.a=.51 if qty==0 else 1
