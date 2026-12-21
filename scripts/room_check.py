import json, os, socket, base64, hashlib, struct, time

HOST = os.environ.get("NEXORIA_HOST", "127.0.0.1")
PORT = int(os.environ.get("NEXORIA_PORT", "17342"))


def ws_connect():
    sock = socket.create_connection((HOST, PORT), 5)
    key = base64.b64encode(os.urandom(16)).decode()
    req = (
        f"GET / HTTP/1.1\r\nHost: {HOST}:{PORT}\r\nUpgrade: websocket\r\n"
        f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    )
    sock.sendall(req.encode())
    data = b""
    while b"\r\n\r\n" not in data:
        chunk = sock.recv(4096)
        if not chunk:
            raise RuntimeError("handshake failed")
        data += chunk
    if b"101" not in data.split(b"\r\n", 1)[0]:
        raise RuntimeError(data.decode(errors="replace"))
    return sock


def send_text(sock, text):
    payload = text.encode()
    mask = os.urandom(4)
    header = bytearray([0x81])
    n = len(payload)
    if n < 126:
        header.append(0x80 | n)
    elif n < 65536:
        header.append(0x80 | 126)
        header.extend(struct.pack("!H", n))
    else:
        raise RuntimeError("payload too large")
    header.extend(mask)
    masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
    sock.sendall(header + masked)


def recv_text(sock):
    def read_exact(n):
        buf = b""
        while len(buf) < n:
            chunk = sock.recv(n - len(buf))
            if not chunk:
                raise RuntimeError("socket closed")
            buf += chunk
        return buf

    hdr = read_exact(2)
    opcode = hdr[0] & 0x0F
    length = hdr[1] & 0x7F
    if length == 126:
        length = struct.unpack("!H", read_exact(2))[0]
    elif length == 127:
        length = struct.unpack("!Q", read_exact(8))[0]
    payload = read_exact(length)
    if opcode != 1:
        raise RuntimeError(f"unexpected opcode {opcode}")
    return payload.decode()


def rpc(sock, msg):
    send_text(sock, json.dumps(msg))
    return json.loads(recv_text(sock))


def main():
    health = socket.create_connection((HOST, PORT), 5)
    health.sendall(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
    body = b""
    while True:
        chunk = health.recv(4096)
        if not chunk:
            break
        body += chunk
    health.close()
    assert b"ok" in body, body

    a = ws_connect()
    key_a = "aa" * 32
    hello = rpc(a, {"op": "Hello", "key": key_a, "demo": False, "room": "LOCAL"})
    assert hello["error"] == "", hello
    denied = rpc(a, {"op": "CreateRoom"})
    assert "mesmo vale" in denied.get("error", ""), denied
    made = rpc(
        a,
        {
            "op": "Create",
            "name": "Lia",
            "profile": 0,
            "look": 0,
            "traits": [0, 0, 0, 0, 0, 0],
            "identity": {"points": [2] * 12, "goal": 0, "value": 0, "belief": ""},
        },
    )
    assert made["error"] == "" and made["me"]["name"] == "Lia", made

    b = ws_connect()
    key_b = "bb" * 32
    hello_b = rpc(b, {"op": "Hello", "key": key_b, "demo": False, "room": "OUTRA"})
    assert hello_b["error"] == "" and hello_b["room"] == "LOCAL", hello_b
    made_b = rpc(
        b,
        {
            "op": "Create",
            "name": "Noa",
            "profile": 1,
            "look": 1,
            "traits": [1, 1, 1, 1, 1, 1],
            "identity": {"points": [2] * 12, "goal": 0, "value": 0, "belief": ""},
        },
    )
    assert made_b["error"] == "" and made_b["me"]["name"] == "Noa", made_b
    names = [p[3] for p in made_b["people"]]
    assert "Lia" in names and "Noa" in names, names
    folk = {p["name"]: p["cell"] for p in made_b.get("folk", [])}
    assert "Lia" in folk and "Noa" in folk, folk
    seek = rpc(b, {"op": "Talk", "text": "Vá até Lia"})
    assert seek["error"] == "", seek
    assert seek["me"].get("seek") == "Lia" or "Lia" in seek["me"].get("action", ""), seek["me"]
    print("VALE OK", folk)
    a.close()
    b.close()


if __name__ == "__main__":
    main()
