param([switch]$Build, [switch]$Export, [switch]$NoBrowser)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$godot = $env:GODOT
if (!$godot) {
    $godot = (Get-Command godot4, godot -ErrorAction SilentlyContinue | Select-Object -First 1).Source
}
if (!$godot) {
    $godot = (Get-ChildItem "$HOME/Downloads/Godot*exe/*console.exe", "$HOME/Downloads/Godot*exe/*win64.exe" -ErrorAction SilentlyContinue | Select-Object -First 1).FullName
}
if (!$godot) { throw 'Defina GODOT com o caminho do Godot 4.8.' }
if (Test-Path D:/NexoriaBuild/cargo/bin/cargo.exe) {
    $env:Path = "D:\NexoriaBuild\cargo\bin;D:\NexoriaBuild\mingw64\bin;$env:Path"
    $env:RUSTUP_HOME = 'D:\NexoriaBuild\rust'
    $env:CARGO_HOME = 'D:\NexoriaBuild\cargo'
    $env:CARGO_TARGET_DIR = 'D:\NexoriaBuild\target'
    $env:TEMP = 'D:\NexoriaBuild'
    $env:TMP = $env:TEMP
}
$exe = Join-Path $PWD 'terra-viva-server.exe'
if ($Build -or !(Test-Path $exe)) {
    cargo build --locked
    if ($LASTEXITCODE) { throw 'Falha no cargo build.' }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    Copy-Item (Join-Path $target 'debug/world-server.exe') $exe -Force
}
$web = Join-Path $PWD 'web'
if ($Export -or !(Test-Path (Join-Path $web 'index.html'))) {
    New-Item -ItemType Directory -Path $web -Force | Out-Null
    $import = Start-Process $godot -ArgumentList '--headless --path apps/client-godot --import' -WindowStyle Hidden -Wait -PassThru
    if ($import.ExitCode) { throw 'Erro de importacao do Godot.' }
    $export = Start-Process $godot -ArgumentList '--headless --path apps/client-godot --export-release Web ../../web/index.html' -WindowStyle Hidden -Wait -PassThru
    if ($export.ExitCode -or !(Test-Path (Join-Path $web 'index.html'))) { throw 'Falha no export web. Instale os templates de exportacao do Godot 4.8.' }
}
$env:NEXORIA_PUBLIC = '1'
$env:NEXORIA_BIND = '0.0.0.0'
$env:NEXORIA_WEB = $web
if (!$env:NEXORIA_DB -and (Test-Path 'save-path.local')) {
    $save = (Get-Content 'save-path.local' -Raw).Trim()
    if (Test-Path -LiteralPath $save -PathType Leaf) { $env:NEXORIA_DB = $save }
}
Write-Host 'NEXORIA web em http://127.0.0.1:17342'
Write-Host 'No celular da mesma rede, use o IP deste computador na porta 17342.'
Write-Host 'Todos jogam no mesmo vale. Encontre o setor dos amigos. Ctrl+C para parar.'
if (!$NoBrowser) { Start-Process 'http://127.0.0.1:17342' }
& $exe
