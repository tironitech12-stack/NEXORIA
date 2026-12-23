# Confere o que o Godot precisa para gerar o APK e, com tudo pronto, gera.
# Não baixa nem instala nada. Uso: scripts/android.ps1 [-Release] [-Conferir]
param([switch]$Release, [switch]$Conferir)
$ErrorActionPreference = 'Stop'
$OutputEncoding = [Console]::OutputEncoding = [Text.Encoding]::UTF8
$raiz = Split-Path $PSScriptRoot
$dados = Join-Path $env:APPDATA 'Godot'
$faltas = @()

function Read-EditorPath([string]$Chave) {
    # O Godot usa os caminhos das Configurações do Editor; por isso eles valem primeiro.
    $arquivo = Join-Path $dados "editor_settings-$serie.tres"
    if (!(Test-Path $arquivo)) { return $null }
    $linha = Select-String -Path $arquivo -SimpleMatch "export/android/$Chave = " | Select-Object -First 1
    if ($linha -and $linha.Line -match '= "(.+)"') { return $Matches[1] }
}
function Show-Item([bool]$Ok, [string]$Nome, [string]$Detalhe) {
    if ($Ok) { Write-Host "[ok]    $Nome  $Detalhe" -ForegroundColor Green }
    else { Write-Host "[falta] $Nome" -ForegroundColor Yellow; Write-Host "        $Detalhe" }
}

# Godot
$godot = $env:GODOT
if (!$godot) { $godot = (Get-Command godot4, godot -ErrorAction SilentlyContinue | Select-Object -First 1).Source }
if (!$godot) { $godot = (Get-ChildItem "$HOME/Downloads/Godot*exe/*console.exe" -ErrorAction SilentlyContinue | Select-Object -First 1).FullName }
if (!$godot -or !(Test-Path $godot)) { throw 'Godot 4.8 não encontrado. Defina GODOT com o caminho do executável.' }
$versao = (& $godot --version | Select-Object -Last 1).Trim()
if ($versao -notmatch '^((\d+\.\d+)(\.\d+)?\.[a-z]+\d*)') { throw "Não entendi a versão do Godot: $versao" }
$modelo = $Matches[1]
$serie = $Matches[2]
Show-Item $true 'Godot' $versao

# JDK
$jdk = Read-EditorPath 'java_sdk_path'
$locais = @($jdk, $env:JAVA_HOME) + @(Get-ChildItem "$env:ProgramFiles/Eclipse Adoptium/jdk-*", "$env:ProgramFiles/Java/jdk*", "$env:ProgramFiles/Microsoft/jdk-*", "$env:ProgramFiles/Android/Android Studio/jbr" -Directory -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName })
$java = $locais | Where-Object { $_ -and (Test-Path (Join-Path $_ 'bin/java.exe')) -and (Test-Path (Join-Path $_ 'bin/keytool.exe')) } | Select-Object -First 1
if (!$java) { $faltas += 'JDK'; Show-Item $false 'JDK 17' 'OpenJDK 17 da Eclipse Temurin, cerca de 190 MB: https://adoptium.net/temurin/releases/?version=17' }
elseif ($jdk -and $java -ne $jdk) { $faltas += 'caminho do JDK'; Show-Item $false 'Caminho do JDK no Godot' "Há um JDK em $java. No Godot: Editor > Configurações do Editor > Exportar > Android > Java SDK Path." }
else { Show-Item $true 'JDK' $java }

# SDK do Android
$conf = Read-EditorPath 'android_sdk_path'
$sdk = @($conf, $env:ANDROID_HOME, $env:ANDROID_SDK_ROOT, "$env:LOCALAPPDATA/Android/Sdk") | Where-Object { $_ -and (Test-Path (Join-Path $_ 'platform-tools/adb.exe')) } | Select-Object -First 1
if (!$sdk) { $faltas += 'SDK'; Show-Item $false 'SDK do Android' 'platform-tools (8 MB), build-tools 36.1.0 (60 MB) e platforms android-36 (66 MB). No Godot: Projeto > Setup Android Build... Ou: https://developer.android.com/studio' }
elseif ($conf -and $sdk -ne $conf) { $faltas += 'caminho do SDK'; Show-Item $false 'Caminho do SDK no Godot' "Há um SDK em $sdk. No Godot: Editor > Configurações do Editor > Exportar > Android > Android SDK Path." }
else {
    Show-Item $true 'SDK do Android' $sdk
    $assina = Get-ChildItem (Join-Path $sdk 'build-tools/*/apksigner.bat') -ErrorAction SilentlyContinue | Select-Object -Last 1
    if ($assina) { Show-Item $true 'build-tools' $assina.Directory.Name }
    else { $faltas += 'build-tools'; Show-Item $false 'build-tools' 'Instale build-tools 36.1.0 (60 MB) pelo gerenciador do SDK.' }
}

# Modelos de exportação
$pasta = Join-Path $dados "export_templates/$modelo"
$apk = if ($Release) { 'android_release.apk' } else { 'android_debug.apk' }
if (Test-Path (Join-Path $pasta $apk)) { Show-Item $true 'Modelos de exportação' $pasta }
else { $faltas += 'modelos'; Show-Item $false "Modelos de exportação $modelo" 'Cerca de 1,35 GB. No Godot: Editor > Gerenciar Modelos de Exportação. Ou: https://godotengine.org/download/archive/' }

# Assinatura. A chave de release vem só do ambiente e nunca entra no repositório.
if ($Release) {
    $semChave = 'PATH', 'USER', 'PASSWORD' | Where-Object { ![Environment]::GetEnvironmentVariable("GODOT_ANDROID_KEYSTORE_RELEASE_$_") }
    if ($semChave) { $faltas += 'chave'; Show-Item $false 'Chave de release' ('Defina: ' + (($semChave | ForEach-Object { "GODOT_ANDROID_KEYSTORE_RELEASE_$_" }) -join ', ')) }
    elseif (!(Test-Path $env:GODOT_ANDROID_KEYSTORE_RELEASE_PATH)) { $faltas += 'chave'; Show-Item $false 'Chave de release' 'O arquivo de GODOT_ANDROID_KEYSTORE_RELEASE_PATH não existe.' }
    else { Show-Item $true 'Chave de release' 'definida no ambiente' }
}

if ($faltas) {
    Write-Host "`nAinda não dá para gerar o APK. Falta: $($faltas -join ', '). Veja docs/ANDROID.md."
    exit 1
}
if ($Conferir) { Write-Host "`nTudo pronto para gerar o APK."; exit 0 }

$saida = Join-Path $raiz 'build/android'
New-Item -ItemType Directory -Force $saida | Out-Null
$env:JAVA_HOME = $java
$env:ANDROID_HOME = $sdk
if (!$Release -and !$env:GODOT_ANDROID_KEYSTORE_DEBUG_PATH) {
    # Chave de teste padrão do Android (senha pública "android"). Não serve para a loja.
    $teste = Join-Path $saida 'debug.keystore'
    if (!(Test-Path $teste)) {
        & (Join-Path $java 'bin/keytool.exe') -genkeypair -keystore $teste -storepass android -keypass android -alias androiddebugkey -keyalg RSA -validity 10000 -dname 'CN=Android Debug,O=Android,C=US'
        if ($LASTEXITCODE) { throw 'Não foi possível criar a chave de teste.' }
    }
    $env:GODOT_ANDROID_KEYSTORE_DEBUG_PATH = $teste
    $env:GODOT_ANDROID_KEYSTORE_DEBUG_USER = 'androiddebugkey'
    $env:GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD = 'android'
}
$projeto = Join-Path $raiz 'apps/client-godot'
$final = Join-Path $saida $(if ($Release) { 'NEXORIA.apk' } else { 'NEXORIA-teste.apk' })
if (Test-Path $final) { Remove-Item $final }
& $godot --headless --path $projeto --import
if ($LASTEXITCODE) { throw 'Erro de importação do Godot.' }
& $godot --headless --path $projeto $(if ($Release) { '--export-release' } else { '--export-debug' }) Android $final
if ($LASTEXITCODE -or !(Test-Path $final)) { throw 'A exportação falhou. Leia as mensagens do Godot acima.' }
Write-Host "`nAPK pronto: $final"
Write-Host "Instalar no celular com depuração USB: & '$(Join-Path $sdk 'platform-tools/adb.exe')' install -r '$final'"
