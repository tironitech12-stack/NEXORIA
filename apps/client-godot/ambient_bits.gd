extends RefCounted
# Partículas com física simples, num pool fixo e numa única chamada de desenho (MultiMesh).
# Cada uma tem um ponto no chão (px, py) e uma altura (pz): na tela aparece em y - z.
# Arrasto e vento usam exp(-k·dt), então o resultado é o mesmo a 30 ou a 240 quadros.
enum { CHIP, LEAF, DUST, DROP, SMOKE, EMBER, MOTE }
#               lasca folha poeira gota fumaça brasa cisco
static var GRAVITY := PackedFloat32Array([300.0, 0.0, 0.0, 330.0, 0.0, 0.0, 0.0])
static var DRAG := PackedFloat32Array([0.9, 2.2, 3.2, 0.3, 1.6, 1.4, 1.2])
static var WIND := PackedFloat32Array([0.05, 0.75, 0.55, 0.12, 0.9, 0.8, 0.0])
static var LIFT := PackedFloat32Array([0.0, -17.0, 5.0, 0.0, 17.0, 26.0, 0.0])
const BOUNCE := 0.42
const MAX := 300
const CROWD := 110 # acima disto, metade anda em cada quadro, com o dobro do tempo
var host
var limit := MAX
var count := 0
var turn_of := 0
var glowing := 0 # quantas têm luz própria
var kind := PackedInt32Array()
var px := PackedFloat32Array()
var py := PackedFloat32Array()
var pz := PackedFloat32Array()
var vx := PackedFloat32Array()
var vy := PackedFloat32Array()
var vz := PackedFloat32Array()
var age := PackedFloat32Array()
var span := PackedFloat32Array()
var size := PackedFloat32Array()
var spin := PackedFloat32Array()
var rest := PackedByteArray() # 0 no ar, 1 no chão, 2 boiando
var tint := PackedColorArray()
var still := PackedByteArray() # 1 = parada e já escrita no lote; 2 = acabou de chegar neste lugar do lote
var solid: MultiMesh
var light: MultiMesh
var solid_buffer := PackedFloat32Array()
var light_buffer := PackedFloat32Array()

func _init():
	kind.resize(MAX); px.resize(MAX); py.resize(MAX); pz.resize(MAX)
	vx.resize(MAX); vy.resize(MAX); vz.resize(MAX); age.resize(MAX)
	span.resize(MAX); size.resize(MAX); spin.resize(MAX); rest.resize(MAX); tint.resize(MAX)
	still.resize(MAX)
	solid = mesh(MAX)
	light = mesh(MAX)
	solid_buffer.resize(MAX * 12)
	light_buffer.resize(MAX * 12)

static func mesh(total: int) -> MultiMesh:
	var mm := MultiMesh.new()
	mm.transform_format = MultiMesh.TRANSFORM_2D
	mm.use_colors = true
	var quad := QuadMesh.new()
	quad.size = Vector2.ONE
	mm.mesh = quad
	mm.instance_count = total
	mm.visible_instance_count = 0
	return mm

func clear():
	count = 0
	solid.visible_instance_count = 0
	light.visible_instance_count = 0

func add(k: int, p: Vector2, z: float, v: Vector2, up: float, life: float, s: float, color: Color):
	if count >= limit:
		return
	var i := count
	count += 1
	kind[i] = k
	px[i] = p.x
	py[i] = p.y
	pz[i] = z
	vx[i] = v.x
	vy[i] = v.y
	vz[i] = up
	age[i] = 0.0
	span[i] = life
	size[i] = s
	spin[i] = randf() * TAU
	rest[i] = 0
	tint[i] = color
	still[i] = 2

func remove(i: int):
	count -= 1
	var j := count
	if i == j:
		return
	kind[i] = kind[j]
	px[i] = px[j]
	py[i] = py[j]
	pz[i] = pz[j]
	vx[i] = vx[j]
	vy[i] = vy[j]
	vz[i] = vz[j]
	age[i] = age[j]
	span[i] = span[j]
	size[i] = size[j]
	spin[i] = spin[j]
	rest[i] = rest[j]
	tint[i] = tint[j]
	still[i] = 2

func tick(dt: float, breeze: float):
	var crowded := count > CROWD
	if crowded:
		dt *= 2.0
		turn_of = 1 - turn_of
	var keep := PackedFloat32Array()
	for k in DRAG.size():
		keep.append(exp(-DRAG[k] * dt))
	var slide := exp(-7.0 * dt)
	var i := 0
	var lights := 0
	while i < count:
		if crowded and i & 1 == turn_of and still[i] != 2:
			if kind[i] >= EMBER:
				lights += 1
			i += 1
			continue
		var old := age[i] + dt
		var left := span[i] - old
		if left <= 0.0:
			remove(i)
			continue
		age[i] = old
		if still[i] == 1 and left > 0.4:
			i += 1
			continue
		var k := kind[i]
		var z := pz[i]
		var state := rest[i]
		if state == 0:
			var d := keep[k]
			var push := breeze * WIND[k]
			vx[i] = push + (vx[i] - push) * d
			vy[i] *= d
			var g := GRAVITY[k]
			var up := vz[i]
			if g > 0.0:
				z += up * dt - 0.5 * g * dt * dt
				up -= g * dt
			else:
				var lift := LIFT[k]
				up = lift + (up - lift) * d
				z += up * dt
			if z <= 0.0 and up < 0.0:
				z = 0.0
				if k == CHIP and up < -28.0:
					# Quica: devolve parte da velocidade e perde o resto no chão.
					up = -up * BOUNCE
					vx[i] *= 0.6
					vy[i] *= 0.6
				else:
					up = 0.0
					rest[i] = host.landed(k, Vector2(px[i], py[i]))
					if rest[i] == 3:
						remove(i)
						continue
			vz[i] = up
			pz[i] = z
		elif state == 1:
			if vx[i] != 0.0:
				vx[i] = vx[i] * slide if absf(vx[i]) > 1.0 else 0.0
				vy[i] = vy[i] * slide if vx[i] != 0.0 else 0.0
		else:
			vx[i] = breeze * 0.18
			vy[i] = 9.0
		var x := px[i] + vx[i] * dt
		var y := py[i] + vy[i] * dt
		px[i] = x
		py[i] = y
		var w := size[i]
		var h := w
		var c := tint[i]
		var a := c.a * minf(1.0, left * 2.5)
		var turn := 0.0
		if k == CHIP:
			h = w * 0.7
			if state == 0:
				spin[i] += (6.0 + w) * dt
			turn = spin[i]
		elif k == LEAF:
			h = w * 0.6
			if state == 0:
				turn = sin(old * 3.0 + spin[i])
				x += turn * 5.0
			elif state == 2:
				z = sin(old * 2.4 + spin[i]) * 0.7
		elif k == DROP:
			h = w * 2.0
		elif k == DUST or k == SMOKE:
			w *= 1.0 + old * 1.6
			h = w
			a *= left / span[i]
		elif k == EMBER:
			x += sin(old * 7.0 + spin[i]) * 2.0
		else:
			x += sin(old * 0.8 + spin[i]) * 7.0
			z += sin(old * 0.55 + spin[i] * 2.0) * 5.0
			a *= minf(1.0, old) * (0.6 + 0.4 * sin(old * 2.0 + spin[i]))
		var o := i * 12
		still[i] = 0
		if k >= EMBER:
			solid_buffer[o + 11] = 0.0
			lights += 1
			light_buffer[o] = w
			light_buffer[o + 3] = x
			light_buffer[o + 5] = h
			light_buffer[o + 7] = y - z
			light_buffer[o + 8] = c.r
			light_buffer[o + 9] = c.g
			light_buffer[o + 10] = c.b
			light_buffer[o + 11] = a
		else:
			light_buffer[o + 11] = 0.0
			if state == 1 and k <= LEAF and vx[i] == 0.0:
				still[i] = 1
			var cs := 1.0
			var sn := 0.0
			if turn != 0.0:
				cs = cos(turn)
				sn = sin(turn)
			solid_buffer[o] = cs * w
			solid_buffer[o + 1] = -sn * h
			solid_buffer[o + 3] = x
			solid_buffer[o + 4] = sn * w
			solid_buffer[o + 5] = cs * h
			solid_buffer[o + 7] = y - z
			solid_buffer[o + 8] = c.r
			solid_buffer[o + 9] = c.g
			solid_buffer[o + 10] = c.b
			solid_buffer[o + 11] = a
		i += 1
	if count > 0:
		solid.buffer = solid_buffer
	solid.visible_instance_count = count
	if lights > 0:
		light.buffer = light_buffer
	light.visible_instance_count = count if lights > 0 else 0
	glowing = lights
