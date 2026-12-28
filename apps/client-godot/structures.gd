extends RefCounted
# Obras por peças: chão rente ao solo, parede e porta na ordem de profundidade, teto por cima.
# Só as casas na tela são percorridas, então o tamanho da obra não pesa o quadro.

const TONES:={
	"madeira":[Color("a8753f"),Color("7a4f29"),Color("c79a5e")],
	"pedra":[Color("9a9a93"),Color("63645f"),Color("bdbcb2")],
	"metal":[Color("8ea3ad"),Color("566a75"),Color("c5d6dc")],
}
const HIGH:=18.0

var floors:=[]
var roofs:=[]
var walls:={}
var taken:={} # casas já ocupadas: a paisagem não nasce dentro da obra

func gather(game,near:Rect2):
	floors.clear()
	roofs.clear()
	walls.clear()
	taken.clear()
	var area:=Rect2i(Vector2i((near.position/24.0).floor()),Vector2i((near.size/24.0).ceil())+Vector2i(1,2))
	for s in game.data.get("structures",[]):
		var at:=Vector2i(game.tile_x(int(s.pos)),int(s.pos)%game.STRIP_SIZE/64)
		var left:=int(s.built)
		var tone:String=s.material if TONES.has(s.material) else "madeira"
		# Vãos derrubados por quem ficou sem saída e casas de passagem não levam parede.
		var holes:={}
		for h in s.get("holes",[]):
			holes[at+Vector2i(int(h[0]),int(h[1]))]=true
		var doors:=[]
		for p in s.pieces:
			if str(p.kind) in ["porta","portao"]:
				doors.append(Rect2i(at+Vector2i(int(p.x),int(p.y)),Vector2i(int(p.w),int(p.h))))
		for p in s.pieces:
			if left<=0:break
			var w:=int(p.w)
			var rect:=Rect2i(at+Vector2i(int(p.x),int(p.y)),Vector2i(w,int(p.h)))
			var seen:=rect.intersection(area)
			for y in range(seen.position.y,seen.end.y):
				for x in range(seen.position.x,seen.end.x):
					if (y-rect.position.y)*w+x-rect.position.x>=left:continue
					var cell:=Vector2i(x,y)
					if str(p.kind)!="teto":taken[cell]=true
					match str(p.kind):
						"chao":floors.append([cell,tone])
						"teto":roofs.append([cell,tone])
						"parede":
							if not holes.has(cell) and not doors.any(func(d):return d.has_point(cell)):
								walls[cell]=["parede",tone]
						_:walls[cell]=[str(p.kind),tone,cell.x-rect.position.x,w]
			left-=w*int(p.h)

func hides(foot:Vector2)->bool:
	return not taken.is_empty() and taken.has(Vector2i((foot/24.0).floor()))

func movers()->Array:
	var out:=[]
	for cell in walls:
		out.append([cell.y*24.0+22.0,cell,walls[cell]])
	return out

func draw_floor(c:CanvasItem):
	for f in floors:
		var tones:Array=TONES[f[1]]
		var at:Vector2=Vector2(f[0])*24.0
		c.draw_rect(Rect2(at,Vector2(24,24)),tones[0].darkened(0.3))
		c.draw_rect(Rect2(at+Vector2(0,11),Vector2(24,1)),tones[1])
		c.draw_rect(Rect2(at+Vector2(11 if (f[0].y+f[0].x)%2==0 else 5,0),Vector2(1,11)),tones[1])

func draw_wall(c:CanvasItem,o:Array):
	var cell:Vector2i=o[1]
	var tones:Array=TONES[o[2][1]]
	var at:=Vector2(cell)*24.0
	c.draw_rect(Rect2(at+Vector2(0,24-HIGH),Vector2(24,HIGH)),tones[0])
	c.draw_rect(Rect2(at+Vector2(0,24-HIGH-6),Vector2(24,6)),tones[2])
	c.draw_rect(Rect2(at+Vector2(0,23),Vector2(24,2)),tones[1])
	if o[2][0]=="portao":
		# Passagem larga: verga em cima, folhas abertas só nas pontas.
		var k:int=o[2][2]
		c.draw_rect(Rect2(at+Vector2(0,24-HIGH+4),Vector2(24,HIGH-4)),Color("241708"))
		c.draw_rect(Rect2(at+Vector2(0,24-HIGH+4),Vector2(24,2)),tones[1])
		if k==0:c.draw_rect(Rect2(at+Vector2(0,24-HIGH+4),Vector2(6,HIGH-4)),Color("6b4423"))
		if k==int(o[2][3])-1:c.draw_rect(Rect2(at+Vector2(18,24-HIGH+4),Vector2(6,HIGH-4)),Color("6b4423"))
		return
	if o[2][0]=="porta":
		c.draw_rect(Rect2(at+Vector2(5,9),Vector2(14,15)),Color("3b2413"))
		c.draw_rect(Rect2(at+Vector2(15,16),Vector2(2,2)),Color("e8c76a"))
		return
	c.draw_rect(Rect2(at+Vector2(0,14),Vector2(24,1)),tones[1])
	c.draw_rect(Rect2(at+Vector2(12,6),Vector2(1,8)),tones[1])
	c.draw_rect(Rect2(at+Vector2(5,15),Vector2(1,8)),tones[1])

# Teto translúcido: dá para ver quem está dentro.
func draw_roof(c:CanvasItem):
	for r in roofs:
		var tones:Array=TONES[r[1]]
		var at:Vector2=Vector2(r[0])*24.0-Vector2(0,HIGH-6)
		c.draw_rect(Rect2(at,Vector2(24,24)),Color(tones[1],0.38))
		c.draw_rect(Rect2(at+Vector2(0,21),Vector2(24,2)),Color(tones[2],0.45))
