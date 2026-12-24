param([switch]$Build, [switch]$Export, [switch]$NoBrowser, [switch]$Lan)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$env:PORT = '17342'
$url = 'http://127.0.0.1:17342'
$listener = Get-NetTCPConnection -LocalPort 17342 -State Listen -ErrorAction SilentlyContinue |
    Select-Object -First 1
if ($listener) {
    $owner = Get-Process -Id $listener.OwningProcess -ErrorAction SilentlyContinue
    if ($owner.Path -ne (Join-Path $PWD 'terra-viva-server.exe')) {
        throw "Porta 17342 ocupada por outro processo (PID $($listener.OwningProcess))."
    }
    if ($Lan -and $listener.LocalAddress -eq '127.0.0.1') {
        throw 'Servidor em modo local. Reinicie com -Lan para compartilhar na rede.'
    }
    try {
        $page = Invoke-WebRequest "$url/" -UseBasicParsing -TimeoutSec 5
        $pack = Invoke-WebRequest "$url/index.pck" -Method Head -UseBasicParsing -TimeoutSec 5
        if ($page.Content -notmatch 'GODOT_CONFIG' -or $pack.StatusCode -ne 200) {
            throw 'Cliente web ausente.'
        }
    } catch {
        throw 'O servidor do jogo esta ativo, mas o cliente web nao respondeu. Reinicie o servidor para atualizar.'
    }
    Write-Host "Servidor NEXORIA ja ativo. Reutilizando $url sem recompilar."
    if (!$NoBrowser) { Start-Process $url }
    return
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
# As musicas ficam fora do pacote e sao baixadas quando tocam.
Get-ChildItem 'apps/client-godot/audio/music/*.ogg' -Exclude caverna.ogg, misterio.ogg |
    ForEach-Object { Copy-Item $_.FullName (Join-Path $web "index.musica-$($_.Name)") -Force }
$env:NEXORIA_PUBLIC = if ($Lan) { '1' } else { '0' }
$env:NEXORIA_BIND = if ($Lan) { '0.0.0.0' } else { '127.0.0.1' }
$env:NEXORIA_WEB = $web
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
