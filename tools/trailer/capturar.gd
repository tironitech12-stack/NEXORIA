extends SceneTree
# Grava, sem janela, tudo o que o servidor manda para um cliente: uma linha "ms<TAB>pacote" por resposta.
# Uso: godot --headless --path apps/client-godot --script <este arquivo> -- ws://127.0.0.1:17420 saida.log segundos demo|roteiro.json
# Roteiro: {"criar":{campos da criação},"falas":[[segundo,{pedido ao servidor}],…]}. Em "who", um nome vira número.
const Delta=preload("res://delta.gd")
const KEY="7a11e5c0de7a11e5c0de7a11e5c0de7a11e5c0de7a11e5c0de7a11e5c0de0001"
var ws:=WebSocketPeer.new()
var out:FileAccess
var state={}
var rev=0
var begin=0
var seconds=0.0
var player=false
var hello=false
var waiting=false
var next=0
var roteiro={}
var told={}

func _initialize():
	var a=OS.get_cmdline_user_args()
	ws.inbound_buffer_size=1<<26
	ws.connect_to_url(a[0])
	out=FileAccess.open(a[1],FileAccess.WRITE)
	seconds=float(a[2])
	player=a[3]!="demo"
	if player:roteiro=JSON.parse_string(FileAccess.get_file_as_string(a[3]))
	begin=Time.get_ticks_msec()

# O JSON lido volta com 1.0 no lugar de 1, e o servidor recusa.
func whole(v):
	if v is float:return int(v)
	if v is Array:return v.map(whole)
	if v is Dictionary:
		for k in v:v[k]=whole(v[k])
	return v

func send(msg):
	ws.send_text(JSON.stringify(whole(msg)))
	waiting=true

func _process(_dt):
	var now=Time.get_ticks_msec()
	ws.poll()
	OS.delay_msec(4)
	if ws.get_ready_state()==WebSocketPeer.STATE_CLOSED:
		printerr("Conexão encerrada em ",now-begin," ms")
		return true
	if ws.get_ready_state()!=WebSocketPeer.STATE_OPEN:return false
	if not hello:
		hello=true
		begin=now
		send({"op":"Hello","key":KEY,"demo":not player,"room":"LOCAL"})
	while ws.get_available_packet_count()>0:
		var text=ws.get_packet().get_string_from_utf8()
		waiting=false
		next=now+90
		out.store_line("%d\t%s"%[now-begin,text])
		var raw=JSON.parse_string(text)
		state=Delta.apply(state,raw.delta) if raw.has("delta") else raw
		rev=int(raw.rev)
		if player and act(now):return false
	if not waiting and now>=next:send({"op":"Poll","have":rev})
	if now-begin>seconds*1000:
		out.close()
		print("Captura pronta · tick ",state.tick)
		return true
	return false

# Nasce, depois faz cada pedido no segundo marcado. Anota na saída o que o vale respondeu.
func act(now):
	var t=(now-begin)/1000.0
	for e in state.get("plots",{}).get("events",[]):
		var line=str(e.text)
		if not told.has(line):
			told[line]=true
			print("%.1f s · %s · %s"%[t,e.act,line])
	if state.me==null:
		var ask={"op":"Create","name":"Flora","profile":0,"look":0,"traits":[0,0,0,2,1,2],"identity":{"points":[2,2,2,3,3,2,3,3,3,1,3,3],"goal":1,"value":3,"belief":"Compartilhar fortalece o grupo."},"sex":0,"style":{"gender":0,"wear":[2,2],"sprite":""},"model":"","prompt":""}
		ask.merge(roteiro.get("criar",{}),true)
		if roteiro.has("modelo"):
			# O mesmo que escolher um modelo pronto no editor de desenho do jogo.
			var px=load("res://pixels.gd")
			ask.style.sprite=px.encode(px.from_image(load("res://art/models/"+roteiro.modelo+".png").get_image()))
		send(ask)
		return true
	if str(state.get("error",""))!="" and not told.has(state.error):
		told[state.error]=true
		print("%.1f s · erro: %s"%[t,state.error])
	if roteiro.has("modelo") and not told.has("desenho"):
		told.desenho=true
		send({"op":"Sprites","ids":[int(state.id)]})
		return true
	if roteiro.falas.is_empty() or t<roteiro.falas[0][0]:return false
	var ask=roteiro.falas.pop_front()[1]
	if ask.get("who") is String:
		for i in state.people.size():
			if state.people[i][3]==ask.who:ask.who=i
	print("%.1f s · pedido %s"%[t,JSON.stringify(ask)])
	send(ask)
	return true
