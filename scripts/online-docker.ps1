# Liga o jogo em Docker e mostra o link publico. Para desligar: docker compose down
# Precisa do Docker Desktop aberto. A partida fica no volume "partida".
Set-Location (Split-Path $PSScriptRoot -Parent)
docker compose up -d tunel
if ($LASTEXITCODE -ne 0) { Write-Host "O Docker Desktop esta aberto?"; exit 1 }
$url = $null
for ($i = 0; $i -lt 60 -and -not $url; $i++) {
    Start-Sleep 1
    # So a linha em que o proprio cloudflared anuncia o link: pedidos de visitantes tambem vao ao registro.
    $url = [regex]::Match((docker compose logs --no-log-prefix tunel 2>&1 | Out-String), '(?m)^\S+ INF \|\s+(https://[a-z0-9-]+\.trycloudflare\.com)\s+\|\s*$', "RightToLeft").Groups[1].Value
}
if (-not $url) { Write-Host "O tunel nao respondeu: docker compose logs tunel"; exit 1 }
$env:NEXORIA_ORIGINS = $url
docker compose up -d --build jogo
if ($LASTEXITCODE -ne 0) { exit 1 }
Write-Host ""
Write-Host "LINK DO JOGO: $url" -ForegroundColor Green
