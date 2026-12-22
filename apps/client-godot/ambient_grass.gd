extends RefCounted
# Capim de um pedaço do mapa. O vento fica por conta da placa (ambient_grass.gdshader); aqui só
# entram os tufos empurrados por quem passa, que voltam como mola amortecida até dormir.
const STIFF := 95.0
const DAMP := 5.5
const STRIDE := 16
var base := PackedVector2Array()
var tall := PackedFloat32Array()
var flip := PackedFloat32Array()
var bend := PackedFloat32Array()
var speed := PackedFloat32Array()
var awake := PackedInt32Array()
var up := PackedByteArray()
var starts := PackedInt32Array() # primeiro tufo de cada bloco do pedaço
var drafts: Array[PackedFloat32Array] = [PackedFloat32Array(), PackedFloat32Array()]
var meshes: Array[MultiMesh] = []
static var quad: ArrayMesh

static func shape() -> ArrayMesh:
	# Presa pela base: a mola inclina a ponta e o pé fica no lugar.
	if quad == null:
		var parts := []
		parts.resize(Mesh.ARRAY_MAX)
		parts[Mesh.ARRAY_VERTEX] = PackedVector2Array([Vector2(-.5, -1), Vector2(.5, -1), Vector2(.5, 0), Vector2(-.5, 0)])
		parts[Mesh.ARRAY_TEX_UV] = PackedVector2Array([Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 1)])
		parts[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2, 0, 2, 3])
		quad = ArrayMesh.new()
		quad.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, parts)
	return quad

func plant(p: Vector2, h: float, side: float, color: Color):
	drafts[base.size() & 1].append_array([
		side * 7.0, 0.0, 0.0, p.x, 0.0, h, 0.0, p.y,
		color.r, color.g, color.b, 1.0,
		fposmod(p.x * 0.021 + p.y * 0.008, TAU), side * h / 7.0, fposmod(p.x, TAU), 0.0])
	base.append(p)
	tall.append(h)
	flip.append(side)

func finish():
	var total := base.size()
	bend.resize(total)
	speed.resize(total)
	up.resize(total)
	for m in 2:
		var mm := MultiMesh.new()
		mm.transform_format = MultiMesh.TRANSFORM_2D
		mm.use_colors = true
		mm.use_custom_data = true
		mm.mesh = shape()
		mm.instance_count = drafts[m].size() / STRIDE
		if mm.instance_count > 0:
			mm.buffer = drafts[m]
		meshes.append(mm)
	drafts.clear()

func pose(i: int):
	var h := tall[i]
	var lean := bend[i]
	meshes[i & 1].set_instance_transform_2d(i >> 1, Transform2D(Vector2(flip[i] * 7.0, 0), Vector2(-lean * h, h * (1.0 - 0.28 * minf(1.6, lean * lean))), base[i]))

# Empurra os tufos do bloco `cell` (0..255) para longe de quem pisa em `p`.
func shove(cell: int, p: Vector2, radius: float, force: float):
	for i in range(starts[cell], starts[cell + 1]):
		var d := base[i] - p
		d.y *= 1.5
		var near := 1.0 - d.length() / radius
		if near <= 0.0:
			continue
		var side := 1.0 if d.x >= 0.0 else -1.0
		var goal := side * near * force
		if absf(goal) > absf(bend[i]) or signf(bend[i]) != side:
			bend[i] = goal
		speed[i] = 0.0
		if up[i] == 0:
			up[i] = 1
			awake.append(i)

# `step` traz a solução exata da mola para este dt: igual em qualquer taxa de quadros.
func tick(step: PackedFloat32Array):
	var j := 0
	while j < awake.size():
		var i := awake[j]
		var x := bend[i]
		var v := speed[i]
		bend[i] = step[0] * x + step[1] * v
		speed[i] = step[2] * x + step[3] * v
		if absf(bend[i]) < 0.02 and absf(speed[i]) < 0.2:
			bend[i] = 0.0
			speed[i] = 0.0
			up[i] = 0
			awake[j] = awake[awake.size() - 1]
			awake.resize(awake.size() - 1)
		else:
			j += 1
		pose(i)

static func solve(dt: float) -> PackedFloat32Array:
	var a := DAMP * 0.5
	var w := sqrt(STIFF - a * a)
	var e := exp(-a * dt)
	var c := cos(w * dt)
	var s := sin(w * dt) / w
	return PackedFloat32Array([e * (c + a * s), e * s, -e * STIFF * s, e * (c - a * s)])
