extends Node2D
# Letras de pixel no estilo do título do jogo (mesmo degradê, contorno e sombra de intro.gd), com acentos.
const G={
"A":["01110","10001","10001","11111","10001","10001","10001"],"B":["11110","10001","10001","11110","10001","10001","11110"],
"C":["01111","10000","10000","10000","10000","10000","01111"],"D":["11110","10001","10001","10001","10001","10001","11110"],
"E":["11111","10000","10000","11110","10000","10000","11111"],"F":["11111","10000","10000","11110","10000","10000","10000"],
"G":["01111","10000","10000","10011","10001","10001","01111"],"H":["10001","10001","10001","11111","10001","10001","10001"],
"I":["111","010","010","010","010","010","111"],"J":["00111","00010","00010","00010","00010","10010","01100"],
"L":["10000","10000","10000","10000","10000","10000","11111"],"M":["10001","11011","10101","10101","10001","10001","10001"],
"N":["10001","11001","11001","10101","10011","10011","10001"],"O":["01110","10001","10001","10001","10001","10001","01110"],
"P":["11110","10001","10001","11110","10000","10000","10000"],"Q":["01110","10001","10001","10001","10101","10010","01101"],
"R":["11110","10001","10001","11110","10100","10010","10001"],"S":["01111","10000","10000","01110","00001","00001","11110"],
"T":["11111","00100","00100","00100","00100","00100","00100"],"U":["10001","10001","10001","10001","10001","10001","01110"],
"V":["10001","10001","10001","10001","10001","01010","00100"],"X":["10001","10001","01010","00100","01010","10001","10001"],
"Z":["11111","00001","00010","00100","01000","10000","11111"],".":["0","0","0","0","0","0","1"],
"…":["00000","00000","00000","00000","00000","00000","10101"],",":["00","00","00","00","00","01","10"],
"?":["01110","10001","00001","00010","00100","00000","00100"]," ":["000","000","000","000","000","000","000"]}
const MARK={"Á":["A","00010","00100"],"É":["E","00010","00100"],"Ê":["E","00100","01010"],"Ó":["O","00010","00100"],"Ã":["A","01010","10100"],"Í":["I","001","010"],"Ç":["C","",""]}
var items=[] # {text,cell,y,from,to,style}
var clock=0.0

static func rows(ch):
	if MARK.has(ch):
		var m=MARK[ch]
		if ch=="Ç":return [0,G["C"]+["00100","01000"]]
		return [-3,[m[1],m[2],"0".repeat(G[m[0]][0].length())]+G[m[0]]]
	return [0,G.get(ch,G["?"])]

static func width(text):
	var w=0
	for ch in text:w+=rows(ch)[1][0].length()+1
	return w-1

func _draw():
	for it in items:
		var t=clock
		if t<it.from or t>it.to:continue
		paint(self,it.text.to_upper(),it.get("x",960.0),it.y,it.cell,t-it.from,it.to-t,it.get("band",true))

# in_t: tempo desde a entrada; out_t: tempo até sair. Cada letra sobe com um pequeno ressalto.
static func paint(c,text,cx,top,cell,in_t,out_t,band=true,lag=0.028):
	var total=width(text)*cell
	var left=round((cx-total/2.0)/cell)*cell
	var leave=clampf(out_t/0.22,0,1)
	if band:
		var a=minf(clampf(in_t/0.25,0,1),leave)
		for i in 40:
			var u=absf(i-19.5)/20.0
			c.draw_rect(Rect2(0,top+cell*3.5-220+i*11,1920,11),Color(0.03,0.06,0.09,0.62*a*pow(1-u,1.3)))
	var glyphs=[]
	var x=left
	var n=0
	for ch in text:
		var r=rows(ch)
		var u=clampf((in_t-n*lag)/0.34,0,1)
		var ease=1.0+2.4*pow(u-1,3)+1.4*pow(u-1,2)
		if ch!=" ":glyphs.append([x,round((1-ease)*cell*5/2)*2,r,clampf(u*2.2,0,1)*leave])
		x+=(r[1][0].length()+1)*cell
		n+=1
	for layer in 3:
		for g in glyphs:
			for y in g[2][1].size():
				for i in g[2][1][y].length():
					if g[2][1][y][i]=="0":continue
					var rect=Rect2(g[0]+i*cell,top+g[1]+(y+g[2][0])*cell,cell,cell)
					match layer:
						0:c.draw_rect(Rect2(rect.position+Vector2(0,cell*0.4),rect.size).grow(cell*0.34),Color(0.06,0.12,0.14,g[3]*g[3]))
						1:c.draw_rect(rect.grow(cell*0.26),Color(0.27,0.17,0.19,g[3]*g[3]))
						2:
							var col=Color("fffbd6").lerp(Color("ffad4c"),clampf((y+g[2][0])/6.0,0,1))
							col.a=g[3]
							c.draw_rect(rect,col)
