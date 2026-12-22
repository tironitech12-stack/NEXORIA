#!/bin/bash
# Exporta o projeto Xcode do NEXORIA e compila. Só funciona num Mac com Xcode.
#   scripts/ios.sh projeto     gera build/ios/NEXORIA.xcodeproj
#   scripts/ios.sh simulador   gera o projeto e compila para o simulador, sem assinatura
#   scripts/ios.sh ipa         gera o projeto, assina e cria o .ipa em build/ios/saida
# Variáveis: GODOT (executável), IOS_VERSION, IOS_BUILD. No modo ipa também:
#   IOS_TEAM_ID, IOS_PROFILE (nome do perfil de distribuição) e, para mandar ao TestFlight,
#   IOS_UPLOAD=true com ASC_KEY_PATH, ASC_KEY_ID e ASC_ISSUER_ID.
set -euo pipefail
mode="${1:-}"
case "$mode" in projeto|simulador|ipa) ;; *) sed -n '2,9p' "$0"; exit 2 ;; esac
[ "$(uname)" = Darwin ] || { echo "Este script precisa de um Mac com Xcode." >&2; exit 1; }
root="$(cd "$(dirname "$0")/.." && pwd)"
godot="${GODOT:-/Applications/Godot.app/Contents/MacOS/Godot}"
client="$root/apps/client-godot"
out="$root/build/ios"
presets="$client/export_presets.cfg"
bundle="com.tironitech.nexoria"
if [ "$mode" = ipa ]; then
	: "${IOS_TEAM_ID:?defina IOS_TEAM_ID}" "${IOS_PROFILE:?defina IOS_PROFILE}"
fi

# O Godot exige um team id até para gerar o projeto. Ele entra só durante a exportação
# e o arquivo original volta no fim, para nunca parar no git.
backup="$(mktemp)"
cp "$presets" "$backup"
trap 'cp "$backup" "$presets"; rm -f "$backup"' EXIT
PRESETS="$presets" python3 - <<'PY'
import os, re
path = os.environ["PRESETS"]
text = open(path, encoding="utf-8", newline="").read()
values = {
    "application/app_store_team_id": os.environ.get("IOS_TEAM_ID") or "0000000000",
    "application/short_version": os.environ.get("IOS_VERSION"),
    "application/version": os.environ.get("IOS_BUILD"),
}
rules = {
    "application/app_store_team_id": r"[A-Z0-9]{10}",
    "application/short_version": r"\d+\.\d+\.\d+",
    "application/version": r"\d+(\.\d+){0,2}",
}
head, name, rest = text.partition('name="iOS"')
if not name:
    raise SystemExit("Preset iOS não encontrado.")
for key, value in values.items():
    if not value:
        continue
    if not re.fullmatch(rules[key], value):
        raise SystemExit("Valor inválido para " + key)
    rest, count = re.subn(r'(?m)^' + re.escape(key) + r'="[^"]*"', f'{key}="{value}"', rest, count=1)
    if count != 1:
        raise SystemExit("Opção ausente no preset: " + key)
open(path, "w", encoding="utf-8", newline="").write(head + name + rest)
PY

rm -rf "$out"
mkdir -p "$out"
kind=release
[ "$mode" = simulador ] && kind=debug
"$godot" --headless --path "$client" --import
"$godot" --headless --path "$client" "--export-$kind" iOS "$out/NEXORIA.ipa"
# O Godot pode terminar com código 0 mesmo após um erro: conferir o que saiu.
for file in NEXORIA.xcodeproj/project.pbxproj NEXORIA.pck NEXORIA/NEXORIA-Info.plist PrivacyInfo.xcprivacy; do
	[ -s "$out/$file" ] || { echo "Exportação incompleta: falta $file" >&2; exit 1; }
done
plutil -lint "$out/NEXORIA/NEXORIA-Info.plist" "$out/PrivacyInfo.xcprivacy"
[ "$mode" = projeto ] && exit 0

if [ "$mode" = simulador ]; then
	# O template oficial pode trazer a biblioteca do simulador só em x86_64: usar o que existir.
	lib="$(find "$out" -path '*simulator*' -name '*.a' | head -n 1)"
	[ -n "$lib" ] || { echo "Biblioteca do simulador não encontrada no template." >&2; exit 1; }
	have="$(lipo -archs "$lib")"
	arch=x86_64
	case " $have " in *" arm64 "*) arch=arm64 ;; esac
	echo "Simulador: biblioteca com [$have], compilando $arch"
	xcodebuild -project "$out/NEXORIA.xcodeproj" -scheme NEXORIA -configuration Debug \
		-sdk iphonesimulator -destination 'generic/platform=iOS Simulator' \
		-derivedDataPath "$out/derivado" \
		ARCHS="$arch" VALID_ARCHS="$arch" ONLY_ACTIVE_ARCH=NO \
		CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO CODE_SIGN_IDENTITY= build
	app="$out/derivado/Build/Products/Debug-iphonesimulator/NEXORIA.app"
	[ -d "$app" ] || { echo "O .app do simulador não foi gerado." >&2; exit 1; }
	echo "Pronto: $app"
	exit 0
fi

xcodebuild -project "$out/NEXORIA.xcodeproj" -scheme NEXORIA -configuration Release \
	-sdk iphoneos -destination 'generic/platform=iOS' -archivePath "$out/NEXORIA.xcarchive" \
	CODE_SIGN_STYLE=Manual CODE_SIGN_IDENTITY="Apple Distribution" DEVELOPMENT_TEAM="$IOS_TEAM_ID" \
	PROVISIONING_PROFILE= PROVISIONING_PROFILE_SPECIFIER="$IOS_PROFILE" archive

BUNDLE="$bundle" OUT="$out" python3 - <<'PY'
import os, plistlib
upload = os.environ.get("IOS_UPLOAD") == "true"
with open(os.environ["OUT"] + "/exportar.plist", "wb") as file:
    plistlib.dump({
        "method": "app-store-connect",
        "destination": "upload" if upload else "export",
        "teamID": os.environ["IOS_TEAM_ID"],
        "signingStyle": "manual",
        "signingCertificate": "Apple Distribution",
        "provisioningProfiles": {os.environ["BUNDLE"]: os.environ["IOS_PROFILE"]},
    }, file)
PY
auth=()
if [ "${IOS_UPLOAD:-}" = true ]; then
	auth=(-authenticationKeyPath "${ASC_KEY_PATH:?}" -authenticationKeyID "${ASC_KEY_ID:?}" -authenticationKeyIssuerID "${ASC_ISSUER_ID:?}")
fi
# ${auth[@]+...}: o bash 3.2 do macOS falha com lista vazia sob "set -u".
xcodebuild -exportArchive -archivePath "$out/NEXORIA.xcarchive" -exportPath "$out/saida" \
	-exportOptionsPlist "$out/exportar.plist" ${auth[@]+"${auth[@]}"}
