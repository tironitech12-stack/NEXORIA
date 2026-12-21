$ErrorActionPreference='Stop'
. "$PSScriptRoot\credential.ps1"
$path=Get-TerraKeyPath
Write-Host "NEXORIA - OpenAI | $path"
Write-Host '1 - Cadastrar ou trocar a chave'
Write-Host '2 - Esquecer a chave neste computador'
Write-Host 'Enter - Sair'
switch (Read-Host 'Escolha') {
    '1' {
        $secret=Request-TerraKey
        if ($secret) {$secret.Dispose()}
    }
    '2' {
        if ((Test-Path -LiteralPath $path) -and (Read-Host 'Apagar a chave salva? [S/N]') -eq 'S') {
            Remove-Item -LiteralPath $path
            Write-Host 'Chave local removida. Feche o servidor para encerrar a sessao atual.'
        }
    }
}
