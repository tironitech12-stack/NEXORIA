param([switch]$Build, [switch]$Export, [switch]$NoBrowser, [switch]$Lan)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$env:PORT = '17342'
if (Get-NetTCPConnection -LocalPort 17342 -State Listen -ErrorAction SilentlyContinue) {
    throw 'Porta 17342 em uso. Feche o servidor atual antes de iniciar o modo web.'
}
$godot = $env:GODOT
if (!$godot) {
    $godot = (Get-Command godot4, godot -ErrorAction SilentlyContinue | Select-Object -First 1).Source
}
if (!$godot) {
    $godot = (Get-ChildItem "$HOME/Downloads/Godot*exe/*console.exe", "$HOME/Downloads/Godot*exe/*win64.exe" -ErrorAction SilentlyContinue | Select-Object -First 1).FullName
}
if (!$godot -and $Export) { throw 'Defina GODOT com o caminho do Godot 4.8.' }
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
if ($Export -or !(Test-Path (Join-Path $web 'index.pck')) -or !(Test-Path (Join-Path $web 'index.wasm'))) {
    if (!$godot) { throw 'Defina GODOT com o caminho do Godot 4.8.' }
    New-Item -ItemType Directory -Path $web -Force | Out-Null
    $import = Start-Process $godot -ArgumentList '--headless --path apps/client-godot --import' -WindowStyle Hidden -Wait -PassThru
    if ($import.ExitCode) { throw 'Erro de importacao do Godot.' }
    $export = Start-Process $godot -ArgumentList '--headless --path apps/client-godot --export-release Web ../../web/index.html' -WindowStyle Hidden -Wait -PassThru
    if ($export.ExitCode -or !(Test-Path (Join-Path $web 'index.html'))) { throw 'Falha no export web. Instale os templates de exportacao do Godot 4.8.' }
}
$env:NEXORIA_PUBLIC = '1'
$env:NEXORIA_BIND = if ($Lan) { '0.0.0.0' } else { '127.0.0.1' }
$env:NEXORIA_WEB = $web
$url = 'http://127.0.0.1:17342'
$server = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru -RedirectStandardError 'terra-web-error.log'
try {
    $ready = $false
    for ($i=0; $i -lt 60 -and !$server.HasExited; $i++) {
        try {
            $reply = Invoke-WebRequest "$url/health" -UseBasicParsing -TimeoutSec 1
            if ($reply.StatusCode -eq 200) { $ready = $true; break }
        } catch { Start-Sleep -Milliseconds 250 }
    }
    if (!$ready -or $server.HasExited) { throw 'Falha ao iniciar. Veja terra-web-error.log.' }
    Write-Host "NEXORIA web em $url. Ctrl+C para parar."
    if ($Lan) { Write-Host 'Na rede local, use o IP deste computador na porta 17342.' }
    if (!$NoBrowser) { Start-Process $url }
    Wait-Process -Id $server.Id
} finally {
    if (!$server.HasExited) { Stop-Process -Id $server.Id }
}
