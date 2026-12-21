function Get-TerraKeyPath {
    Join-Path $env:LOCALAPPDATA 'NEXORIA\openai.dpapi'
}

function Save-TerraKey([Security.SecureString]$Secret) {
    $path=Get-TerraKeyPath
    if ($Secret.Length -lt 12) {throw 'Chave incompleta. Nenhuma alteracao feita.'}
    $folder=Split-Path $path
    if (!(Test-Path -LiteralPath $folder)) {New-Item -ItemType Directory -Path $folder | Out-Null}
    $cipher=ConvertFrom-SecureString -SecureString $Secret
    $tmp=Join-Path $folder ([guid]::NewGuid().ToString()+'.tmp')
    [IO.File]::WriteAllText($tmp,$cipher)
    if ([IO.File]::Exists($path)) {[IO.File]::Replace($tmp,$path,($tmp+'.old')); [IO.File]::Delete($tmp+'.old')}
    else {[IO.File]::Move($tmp,$path)}
}

function Read-TerraKey {
    $path=Get-TerraKeyPath
    if (![IO.File]::Exists($path)) {return}
    try {ConvertTo-SecureString -String ([IO.File]::ReadAllText($path)) -ErrorAction Stop}
    catch {throw 'Nao foi possivel abrir a chave. Use Configurar OpenAI.cmd nesta conta do Windows.'}
}

function Request-TerraKey {
    $secret=Read-Host 'Cole a chave da API OpenAI (oculta). Enter sem chave cancela' -AsSecureString
    if (!$secret.Length) {$secret.Dispose(); return}
    $path=Get-TerraKeyPath
    $confirm=Read-Host "Salvar ou substituir a chave protegida pelo Windows em $path ? [S/N]"
    if ($confirm -eq 'S') {
        Save-TerraKey $secret
        Write-Host 'Chave salva. Use Jogar com OpenAI.cmd nas proximas vezes.'
    }
    return $secret
}
