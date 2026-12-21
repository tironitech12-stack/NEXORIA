#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
GODOT=${GODOT:-godot4}
cargo build --locked
"$GODOT" --headless --path apps/client-godot --import
"${CARGO_TARGET_DIR:-target}/debug/world-server" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
sleep 1
kill -0 "$pid"
"$GODOT" --path apps/client-godot
