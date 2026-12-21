param([switch]$Continuous,[switch]$Online,[switch]$Build,[switch]$Smoke,[switch]$Verify)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$godot = $env:GODOT
if (!$godot) {
    $godot = (Get-Command godot4,godot -ErrorAction SilentlyContinue | Select-Object -First 1).Source
}
if (!$godot) {
    $godot = (Get-ChildItem "$HOME/Downloads/Godot*exe/*win64.exe" -ErrorAction SilentlyContinue | Select-Object -First 1).FullName
}
if (!$godot) { throw 'Defina GODOT com o caminho do Godot 4.8.' }
$exe = Join-Path $PWD 'terra-viva-server.exe'
$pending = Join-Path $PWD 'terra-next.exe'
if ((Test-Path $pending) -and !(Get-Process terra-viva-server -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe })) {
    Move-Item -LiteralPath $pending -Destination $exe -Force
}
if ($Build -or !(Test-Path $exe)) {
    if (Test-Path D:/NexoriaBuild/cargo/bin/cargo.exe) {
        $env:Path="D:\NexoriaBuild\cargo\bin;D:\NexoriaBuild\mingw64\bin;$env:Path"
        $env:RUSTUP_HOME='D:\NexoriaBuild\rust'
        $env:CARGO_HOME='D:\NexoriaBuild\cargo'
        $env:CARGO_TARGET_DIR='D:\NexoriaBuild\target'
        $env:TEMP='D:\NexoriaBuild'
        $env:TMP=$env:TEMP
    }
    cargo build --locked
    if ($LASTEXITCODE) { throw 'Falha no cargo build.' }
    $target = if ($env:CARGO_TARGET_DIR) {$env:CARGO_TARGET_DIR} else {'target'}
    Copy-Item (Join-Path $target 'debug/world-server.exe') $exe -Force
}
if (!(Test-Path 'apps/client-godot/.godot/imported/vale.png-*.ctex')) {
    $import = Start-Process $godot -ArgumentList '--headless --path apps/client-godot --import' -WindowStyle Hidden -Wait -PassThru
    if ($import.ExitCode) { throw 'Erro de importacao do Godot.' }
}
$argsGame='--path apps/client-godot'
if ($Smoke) {
    $env:NEXORIA_TEST=1
    $env:NEXORIA_DB=Join-Path $env:TEMP ("nexoria-"+[guid]::NewGuid()+".sqlite")
    $argsGame+=' -- --smoke'
}
if (!$Smoke -and !$env:NEXORIA_DB -and (Test-Path 'save-path.local')) {
    $save=(Get-Content 'save-path.local' -Raw).Trim()
    if (!(Test-Path -LiteralPath $save -PathType Leaf)) {throw "Partida indisponivel em $save. Confira a unidade antes de abrir o jogo."}
}
$port = if ($Smoke) {17343} else {17342}
if (!$Smoke) { $env:NEXORIA_TEST=$null }
if ($Verify) { $argsGame='--headless --path apps/client-godot --script res://verify_connection.gd' }
function Test-TerraListener {
    $listeners=[Net.NetworkInformation.IPGlobalProperties]::GetIPGlobalProperties().GetActiveTcpListeners()
    return [bool]($listeners | Where-Object { $_.Port -eq $port -and $_.Address.ToString() -in '127.0.0.1','0.0.0.0','::' })
}
if (!$Smoke -and !$Verify -and (Test-Path "$env:LOCALAPPDATA/NEXORIA/openai.dpapi") -and (Test-Path "$env:APPDATA/Godot/app_userdata/Terra Viva/local.key")) { $Online=$true }
if ($Online -and !$Smoke) {
    $identity=Join-Path $env:APPDATA 'Godot\app_userdata\Terra Viva\local.key'
    if (!(Test-Path $identity)) {throw 'Abra Jogar.cmd uma vez para criar a identidade local.'}
    $env:NEXORIA_OWNER=(Get-Content -LiteralPath $identity -Raw).Trim()
    . "$PSScriptRoot\credential.ps1"
    $secure=Read-TerraKey
    if (!$secure -and !$env:OPENAI_API_KEY) {$secure=Request-TerraKey}
    if ($secure) {
        try {$env:OPENAI_API_KEY=[Net.NetworkCredential]::new('', $secure).Password}
        finally {$secure.Dispose()}
    }
} else {
    $env:NEXORIA_OWNER=$null
    $env:OPENAI_API_KEY=$null
}
if (Test-TerraListener) {
    $listener=Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue | Where-Object { $_.LocalAddress -in '127.0.0.1','0.0.0.0','::' } | Select-Object -First 1
    $existing=if ($listener) { Get-Process -Id $listener.OwningProcess -ErrorAction SilentlyContinue }
    if ($existing -and $existing.Path -eq (Join-Path $PWD 'world-server.exe')) {
        throw "O servidor antigo do NEXORIA ainda esta aberto (PID $($existing.Id)). Feche world-server.exe antes de jogar."
    }
    if (!$existing -or $existing.Path -ne $exe -or $Smoke) {
        throw "Porta $port em uso por outro processo. Nenhum servidor foi encerrado."
    }
    if ($Continuous) {throw 'O mundo ja esta ativo. Use Jogar.cmd para entrar.'}
    if ($Online -and !$Smoke) {
        try {
            if ($listener.LocalAddress -ne '127.0.0.1') {throw 'A chave requer servidor local.'}
            python "$PSScriptRoot\connect_local.py"
            if ($LASTEXITCODE) {throw 'Falha ao conectar a OpenAI ao mundo ativo. Confira a chave e a identidade local.'}
        } finally {
            $env:OPENAI_API_KEY=$null
            $env:NEXORIA_OWNER=$null
        }
    }
    $env:OPENAI_API_KEY=$null
    $env:NEXORIA_OWNER=$null
    $game=Start-Process $godot -ArgumentList $argsGame -Wait -PassThru
    exit $game.ExitCode
}
if ($Continuous) {
    Write-Host 'Mundo continuo ativo. Feche o jogo e mantenha esta janela aberta.'
    Write-Host 'Use Jogar.cmd para voltar. Pressione ENTER nesta janela para parar o mundo.'
}
$server=Start-Process $exe -WindowStyle Hidden -PassThru -RedirectStandardError terra-error.log
$env:OPENAI_API_KEY=$null
$env:NEXORIA_OWNER=$null
try {
    $deadline=[DateTime]::UtcNow.AddSeconds(10)
    do {
        Start-Sleep -Milliseconds 120
        if ($server.HasExited) {
            if (Select-String -Path terra-error.log -Pattern 'AddrInUse' -Quiet) {throw "A porta $port foi ocupada durante a abertura."}
            throw "O servidor saiu com codigo $($server.ExitCode). Confira terra-error.log."
        }
        if ([DateTime]::UtcNow -ge $deadline) {throw "Tempo esgotado aguardando a porta $port."}
    } until (Test-TerraListener)
    if ($Continuous) {
        Start-Process $godot -ArgumentList $argsGame
        Read-Host 'ENTER para salvar e parar' | Out-Null
        exit 0
    }
    $game=Start-Process $godot -ArgumentList $argsGame -Wait -PassThru
    if ($game.ExitCode) {throw 'Godot encerrou com erro.'}
} finally {
    if (!$server.HasExited) {Stop-Process -Id $server.Id}
}


