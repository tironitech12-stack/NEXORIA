extends RefCounted
# Braços do próprio boneco: rig.gd recorta manga, antebraço e mão do sprite; aqui eles giram no ombro e dobram no cotovelo.
# k: 0 = braço da frente (+x do corpo), 1 = o de trás. A mão é um deslocamento a partir do ombro, com massa e mola.
const JOINTS=[Vector2(3,-12),Vector2(-3,-12)]
const HANG=[Vector2(1,4),Vector2(-1,4)]
const LONG=4.1 # do ombro ao meio da mão, como no desenho
const FAR=6.0  # braço todo esticado

# O ombro acompanha o alcance; o de trás gira com o tronco quando a mão cruza para a frente.
static func give(k:int,o:Vector2)->Vector2:
	return Vector2(clampf(o.x*0.18,-1,1)+(clampf((o.x-1)*0.6,0,3.5) if k==1 else 0.0),clampf(minf(o.y,0)*0.2,-1.2,0))

static func reach(k:int,o:Vector2)->Vector2:
	var s=give(k,o)
	return s+(o-s).limit_length(FAR)

# Mola da mão (massa, atraso e balanço). Passos curtos: igual a 30 ou 240 quadros.
static func drive(hands:Array,speeds:Array,k:int,to:Vector2,w:float,z:float,dt:float)->Vector2:
	to=reach(k,to)
	if dt<=0:return hands[k]
	if w<=0 or dt>0.2:
		hands[k]=to
		speeds[k]=Vector2.ZERO
		return to
	var n:=ceili(dt*240)
	var h:=dt/n
	var p:Vector2=hands[k]
	var v:Vector2=speeds[k]
	for i in n:
		v+=((to-p)*w*w-v*2*z*w)*h
		p+=v*h
	speeds[k]=v
	hands[k]=reach(k,p)
	return hands[k]

static var strip:=PackedInt32Array()

# Uma fita só, com a arte do braço, do ombro à ponta dos dedos: sem emenda no cotovelo.
static func paint(c:CanvasItem,rig,k:int,joint:Vector2,o:Vector2,color:=Color.WHITE,flip:=1.0):
	if not rig.arms:return
	var g:=give(k,o)
	var s:=Vector2(joint.x+g.x*flip,joint.y+g.y)
	var h:=Vector2(joint.x+o.x*flip,joint.y+o.y)
	var line:=h-s
	var far:=maxf(line.length(),0.8)
	var along:=line/far if line.length()>0.01 else Vector2.DOWN
	# O cotovelo pende para baixo e para trás; perto do prumo a dobra some aos poucos, sem salto.
	var side:=along.orthogonal()
	var bone:=maxf(LONG,far)*0.5
	var bend:=sqrt(maxf(0,bone*bone-far*far*0.25))*clampf(side.dot(Vector2(-0.35*flip,1))*3,-1,1)
	var e:=(s+h)*0.5+side*bend
	var up:=(e-s).normalized() if e!=s else along
	var fore:=(h-e).normalized() if h!=e else along
	var mid:=(up+fore).normalized() if up.dot(fore)>-0.9 else along
	var a:=s.lerp(e,0.6)
	var b:=e.lerp(h,0.4)
	var spots:=[s,a,e*0.6+(a+b)*0.2,b,h,h+fore*2]
	var ways:=[up,(up*2+mid).normalized(),mid,(fore*2+mid).normalized(),fore,fore]
	const ROWS=[0.0,1.2,2.0,2.8,4.0,6.0]
	var points:=PackedVector2Array()
	var uvs:=PackedVector2Array()
	var left:=60.0 if k==1 else 65.0
	# Coluna 0 da folha fica do lado de fora do corpo.
	var outer:=(1.0 if k==0 else -1.0)*flip
	for i in 6:
		var n:Vector2=Vector2(ways[i].y,-ways[i].x)*2*outer
		points.append(spots[i]+n)
		points.append(spots[i]-n)
		uvs.append(Vector2((left+0.02)/70,(ROWS[i]*0.995)/29))
		uvs.append(Vector2((left+3.98)/70,(ROWS[i]*0.995)/29))
	if strip.is_empty():
		for i in 5:strip.append_array([i*2,i*2+1,i*2+2,i*2+1,i*2+3,i*2+2])
	RenderingServer.canvas_item_add_triangle_array(c.get_canvas_item(),strip,points,PackedColorArray([color]),uvs,PackedInt32Array(),PackedFloat32Array(),rig.tex.get_rid())
