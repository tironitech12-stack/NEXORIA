"""Attach a saved credential to a verified local Terra Viva listener."""
import os
import time

import room_check


def attach():
    room_check.HOST, room_check.PORT = "127.0.0.1", 17342
    with room_check.ws_connect() as sock:
        def call(op, **fields):
            return room_check.rpc(sock, dict(op=op, **fields))

        state = call("Hello", key=os.environ["NEXORIA_OWNER"], demo=False, room="LOCAL")
        if state.get("models"):
            return True
        if "ai_status" not in state or "Consultando" not in state["ai_status"]:
            state = call("Connect", token=os.environ["OPENAI_API_KEY"])
        for _ in range(65):
            if state.get("models"):
                return True
            if "Consultando" not in state.get("ai_status", ""):
                return False
            time.sleep(0.25)
            state = call("Poll")
        return False


if __name__ == "__main__":
    try:
        ok = attach()
    except Exception:
        ok = False
    raise SystemExit(0 if ok else 1)
