#!/bin/bash
# Usado pelo workflow de iOS: baixa o Godot 4.8 e os templates oficiais e confere os SHA-256.
set -euo pipefail
: "${RUNNER_TEMP:?só roda no GitHub Actions}" "${GITHUB_ENV:?só roda no GitHub Actions}"
release=https://github.com/godotengine/godot/releases/download/4.8-stable
app=Godot_v4.8-stable_macos.arm64.zip
app_sha=dfeed8673bc0795672fd895cec7ec0b0a7fe11185b1bff75cfe9883af6f1868a
tpz=Godot_v4.8-stable_export_templates.tpz
tpz_sha=b8469c093e25fab3b78c8e3e12474cd962550116ba363eac7bb83adc9c730c78
cd "$RUNNER_TEMP"
curl -fsSL --retry 3 -O "$release/$app"
curl -fsSL --retry 3 -O "$release/$tpz"
echo "$app_sha  $app" | shasum -a 256 -c -
echo "$tpz_sha  $tpz" | shasum -a 256 -c -
unzip -q "$app" -d godot
unzip -q "$tpz" templates/ios.zip templates/version.txt -d modelos
version="$(tr -d '[:space:]' < modelos/templates/version.txt)"
target="$HOME/Library/Application Support/Godot/export_templates/$version"
mkdir -p "$target"
mv modelos/templates/* "$target/"
rm "$app" "$tpz"
echo "GODOT=$RUNNER_TEMP/godot/Godot.app/Contents/MacOS/Godot" >> "$GITHUB_ENV"
