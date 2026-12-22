extends SceneTree
var socket := WebSocketPeer.new()
var sent := false
var deadline := Time.get_ticks_msec()+8000

func _initialize():
	socket.inbound_buffer_size=16777216
	socket.connect_to_url("ws://127.0.0.1:17342")

func _process(_dt):
	socket.poll()
	if socket.get_ready_state()==WebSocketPeer.STATE_OPEN:
		if not sent:
			socket.send_text(JSON.stringify({"op":"Hello","demo":false,"key":Crypto.new().generate_random_bytes(32).hex_encode()}))
			sent=true
		if socket.get_available_packet_count()>0:
			var state=JSON.parse_string(socket.get_packet().get_string_from_utf8())
			if state is Dictionary and state.get("v")==1 and state.get("tiles",[]).size()==204800 and state.error=="":
				print("Conexão validada na porta 17342")
				socket.close()
				quit(0)
				return false
	if Time.get_ticks_msec()>deadline:
		quit(1)
	return false
