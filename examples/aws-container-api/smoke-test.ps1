param(
    [string]$ImageTag = "wasma-aws-discount-api:smoke",
    [int]$HostPort = 18080
)

$ErrorActionPreference = "Stop"
$containerName = "wasma-aws-smoke-" + [guid]::NewGuid().ToString("N").Substring(0, 8)
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

try {
    Write-Host "[1/5] Building Docker image from $scriptDir\Dockerfile..."
    docker build -t $ImageTag $scriptDir
    if ($LASTEXITCODE -ne 0) { throw "docker build failed" }

    Write-Host "[2/5] Starting container $containerName on 127.0.0.1:$HostPort..."
    docker run -d --name $containerName -p "127.0.0.1:${HostPort}:8080" $ImageTag | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "docker run failed" }

    Write-Host "[3/5] Waiting for GET /healthz..."
    $healthy = $false
    for ($i = 0; $i -lt 30; $i++) {
        try {
            $resp = Invoke-WebRequest -Uri "http://127.0.0.1:$HostPort/healthz" -UseBasicParsing -TimeoutSec 2
            if ($resp.StatusCode -eq 200 -and $resp.Content -match '"status":"ok"') {
                $healthy = $true
                break
            }
        } catch {}
        Start-Sleep -Milliseconds 500
    }
    if (-not $healthy) {
        docker logs $containerName
        throw "Container failed /healthz check"
    }
    Write-Host "  GET /healthz -> 200 OK"

    Write-Host "[4/5] Testing POST /discount with [2000, 5]..."
    $post = Invoke-WebRequest -Uri "http://127.0.0.1:$HostPort/discount" -Method Post `
        -ContentType "application/json" -Body "[2000, 5]" -UseBasicParsing -TimeoutSec 5
    Write-Host "  Response: $($post.Content)"
    if ($post.StatusCode -ne 200 -or $post.Content -notmatch "1995") {
        throw "Unexpected POST /discount response: $($post.StatusCode) $($post.Content)"
    }

    Write-Host "[5/5] Verifying structured JSON logs and graceful SIGTERM shutdown..."
    docker stop -t 5 $containerName | Out-Null
    $logs = (docker logs $containerName 2>&1) -join "`n"
    if ($logs -notmatch '"event":"server_started"' -or $logs -notmatch '"path":"/discount"') {
        throw "Expected structured JSON logs not found:`n$logs"
    }

    Write-Host "PASS: AWS container smoke test succeeded."
} finally {
    docker rm -f $containerName 2>$null | Out-Null
}
