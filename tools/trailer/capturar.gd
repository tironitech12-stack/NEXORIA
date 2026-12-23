extends SceneTree
# Grava, sem janela, tudo o que o servidor manda para um cliente: uma linha "ms<TAB>pacote" por resposta.
# Uso: godot --headless --path apps/client-godot --script <este arquivo> -- ws://127.0.0.1:17420 saida.log segundos demo|jogador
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
var stage=0
var stage_at=0
var friend=-1
var hunter=false
# Ordens de trabalho do caçador: [segundo, tarefa]. São as mesmas do menu "Ações" do jogo.
const ORDERS=[[2,"caçar"],[95,"madeira"],[150,"lenha"]]

func _initialize():
	var a=OS.get_cmdline_user_args()
	ws.inbound_buffer_size=1<<26
	ws.connect_to_url(a[0])
	out=FileAccess.open(a[1],FileAccess.WRITE)
	seconds=float(a[2])
	player=a[3]!="demo"
	hunter=a[3]=="cacador"
	begin=Time.get_ticks_msec()

func send(msg):
	ws.send_text(JSON.stringify(msg))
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

# Roteiro do jogador: nasce, chega perto de alguém, chama e conversa.
func act(now):
	var wait=now-stage_at
	if hunter:
		if stage<ORDERS.size() and now-begin>ORDERS[stage][0]*1000:
			send({"op":"Work","action":ORDERS[stage][1],"project":""})
			stage+=1
			return true
		return false
	match stage:
		0:
			if state.me!=null and state.me.hp>0:stage=1
			else:
				go(1,now)
				send({"op":"Create","name":"Viajante","profile":0,"look":0,"traits":[0,0,0,2,1,2],"identity":{"points":[2,2,2,3,3,2,3,3,3,1,3,3],"goal":1,"value":3,"belief":"Compartilhar fortalece o grupo."},"sex":0,"style":{"gender":0,"wear":[2,3],"sprite":""},"model":"","prompt":""})
				return true
		1:
			if state.me!=null and wait>3000:
				friend=nearest()
				if friend<0:return false
				go(2,now)
				print("Chamando ",state.people[friend][3])
				send({"op":"Hail","who":friend})
				return true
		2:
			if str(state.me.get("hail",""))!="" and wait>1200:
				go(3,now)
				send({"op":"Talk","text":"Onde tem água?"})
				return true
			elif wait>25000:go(1,now)
		3:
			if wait>9000:
				go(4,now)
				send({"op":"Talk","text":"Siga-me"})
				return true
		4:
			if wait>9000:
				go(5,now)
				send({"op":"Talk","text":"Obrigado"})
				return true
	return false

func go(n,now):
	stage=n
	stage_at=now

func nearest():
	var best=-1
	var low=1e9
	var me=int(state.me.pos)
	for i in state.people.size():
		var p=state.people[i]
		if i==int(state.id) or not p[2] or p[6]:continue
		var d=absi(int(p[0])%64-me%64)+absi(int(p[0])/64-me/64)
		if d<low:
			low=d
			best=i
	return best
