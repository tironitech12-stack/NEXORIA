#!/bin/bash
# capturar.sh <pasta de trabalho> <nome> <porta> <segundos> <demo|roteiro.json> <godot>
# NEXORIA_VALE escolhe o cenário (docs/MORADIAS.md)
# Sobe um servidor só para isto, grava o que ele manda e encerra o que abriu.
set -e
cd "$1"; mkdir -p "s_$2" appdata
AQUI=$(cygpath -m "$(dirname "$(realpath "${BASH_SOURCE[0]}")")")
( cd "s_$2"; exec env -u OPENAI_API_KEY PORT=$3 NEXORIA_BIND=127.0.0.1 NEXORIA_TEST=1 NEXORIA_DB="../$2.sqlite" ../servidor.exe ) > "s_$2.txt" 2>&1 &
SERVIDOR=$!
trap 'kill $SERVIDOR 2>/dev/null' EXIT
sleep 3
MODO=$5; [ "$MODO" = demo ] || MODO=$(cygpath -m "$(realpath "$MODO")")
APPDATA=$(cygpath -w "$PWD/appdata") "$6" --headless --path "$AQUI/../../apps/client-godot" --script "$AQUI/capturar.gd" -- ws://127.0.0.1:$3 "$(cygpath -m "$PWD")/$2.log" $4 "$MODO"
