param(
    [string]$WasmaBin = "target\debug\wasma.exe",
    [string]$ExampleDir = "examples\aws-container-api",
    [int]$LoadRequests = 120,
    [int]$LoadConcurrency = 4,
    [int]$SoakRequests = 200
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Net.Http

if (-not (Test-Path $WasmaBin)) {
    throw "Wasma binary not found at $WasmaBin. Run 'cargo build -p wasma-cli' first."
}

$workDir = Join-Path $env:TEMP ("wasma-bench-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $workDir -Force | Out-Null
$distDir = Join-Path $workDir "dist"

try {
    $manifestPath = Join-Path $ExampleDir "wasma.app.yaml"
    & $WasmaBin build $manifestPath --output $distDir | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "wasma build failed" }

    $wasmPath = Join-Path $distDir "app.wasm"

    function Get-FreePort {
        $listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
        $listener.Start()
        $port = $listener.LocalEndpoint.Port
        $listener.Stop()
        return $port
    }

    function Wait-ForHealth([int]$Port) {
        $deadline = (Get-Date).AddSeconds(10)
        while ((Get-Date) -lt $deadline) {
            try {
                $r = Invoke-WebRequest -Uri "http://127.0.0.1:$Port/healthz" -UseBasicParsing -TimeoutSec 2
                if ($r.StatusCode -eq 200) { return }
            } catch {}
            Start-Sleep -Milliseconds 100
        }
        throw "Server on port $Port did not become healthy"
    }

    function Get-Percentile([double[]]$Sorted, [double]$P) {
        if ($Sorted.Count -eq 0) { return 0 }
        $idx = [Math]::Ceiling(($P / 100.0) * $Sorted.Count) - 1
        if ($idx -lt 0) { $idx = 0 }
        if ($idx -ge $Sorted.Count) { $idx = $Sorted.Count - 1 }
        return [Math]::Round($Sorted[$idx], 2)
    }

    # --- Phase 1: Concurrent Load Test ---
    $port = Get-FreePort
    $stderrLog = Join-Path $workDir "load-stderr.log"
    $stdoutLog = Join-Path $workDir "load-stdout.log"
    $proc = Start-Process -FilePath $WasmaBin `
        -ArgumentList @("serve", $wasmPath, "--route", "POST:/discount=compute_discount", "--bind", "127.0.0.1:$port", "--max-concurrency", "$LoadConcurrency") `
        -RedirectStandardError $stderrLog -RedirectStandardOutput $stdoutLog -PassThru -NoNewWindow

    try {
        Wait-ForHealth $port
        $readyResp = Invoke-WebRequest -Uri "http://127.0.0.1:$port/readyz" -UseBasicParsing -TimeoutSec 2
        $rssBeforeMb = [Math]::Round($proc.WorkingSet64 / 1MB, 2)
        $threadsBefore = $proc.Threads.Count

        $jobs = @()
        $perWorker = [Math]::Ceiling($LoadRequests / $LoadConcurrency)
        $swTotal = [System.Diagnostics.Stopwatch]::StartNew()
        for ($w = 0; $w -lt $LoadConcurrency; $w++) {
            $jobs += Start-Job -ScriptBlock {
                param($p, $n)
                Add-Type -AssemblyName System.Net.Http
                $latencies = @()
                $ok = 0; $s503 = 0; $err = 0
                $client = [System.Net.Http.HttpClient]::new()
                $client.Timeout = [TimeSpan]::FromSeconds(10)
                for ($i = 0; $i -lt $n; $i++) {
                    $sw = [System.Diagnostics.Stopwatch]::StartNew()
                    try {
                        $content = [System.Net.Http.StringContent]::new("[2000, 5]", [System.Text.Encoding]::UTF8, "application/json")
                        $resp = $client.PostAsync("http://127.0.0.1:$p/discount", $content).GetAwaiter().GetResult()
                        $body = $resp.Content.ReadAsStringAsync().GetAwaiter().GetResult()
                        $sw.Stop()
                        if ([int]$resp.StatusCode -eq 200 -and $body -match "1995") {
                            $ok++
                            $latencies += $sw.Elapsed.TotalMilliseconds
                        } elseif ([int]$resp.StatusCode -eq 503) {
                            $s503++
                        } else {
                            $err++
                        }
                    } catch {
                        $err++
                    }
                }
                $client.Dispose()
                [PSCustomObject]@{ Ok = $ok; S503 = $s503; Err = $err; Latencies = $latencies }
            } -ArgumentList $port, $perWorker
        }
        $results = $jobs | Wait-Job | Receive-Job
        $swTotal.Stop()
        $jobs | Remove-Job

        $proc.Refresh()
        $rssAfterLoadMb = [Math]::Round($proc.WorkingSet64 / 1MB, 2)
        $threadsAfterLoad = $proc.Threads.Count

        $allLat = @()
        $totalOk = 0; $total503 = 0; $totalErr = 0
        foreach ($r in $results) {
            $totalOk += $r.Ok; $total503 += $r.S503; $totalErr += $r.Err
            $allLat += $r.Latencies
        }
        $sortedLat = $allLat | Sort-Object
        $rps = [Math]::Round(($totalOk + $total503) / $swTotal.Elapsed.TotalSeconds, 1)

        # --- Phase 2: Soak / Stability Phase (same process) ---
        $soakOk = 0; $soakErr = 0
        $client = [System.Net.Http.HttpClient]::new()
        $swSoak = [System.Diagnostics.Stopwatch]::StartNew()
        for ($i = 0; $i -lt $SoakRequests; $i++) {
            $content = [System.Net.Http.StringContent]::new("[5000, 250]", [System.Text.Encoding]::UTF8, "application/json")
            $resp = $client.PostAsync("http://127.0.0.1:$port/discount", $content).GetAwaiter().GetResult()
            $body = $resp.Content.ReadAsStringAsync().GetAwaiter().GetResult()
            if ([int]$resp.StatusCode -eq 200 -and $body -match "4750") { $soakOk++ } else { $soakErr++ }
        }
        $swSoak.Stop()
        $client.Dispose()

        $proc.Refresh()
        $rssAfterSoakMb = [Math]::Round($proc.WorkingSet64 / 1MB, 2)
        $threadsAfterSoak = $proc.Threads.Count
    } finally {
        if (-not $proc.HasExited) { $proc.Kill(); $proc.WaitForExit() }
    }

    $logLines = @(Get-Content $stderrLog -ErrorAction SilentlyContinue)
    $validJsonLogs = 0
    foreach ($line in $logLines) {
        if ($line.Trim().StartsWith("{")) {
            try { $null = $line | ConvertFrom-Json; $validJsonLogs++ } catch {}
        }
    }

    # --- Phase 3: Saturation / Backpressure Test (--max-concurrency 1, 16 concurrent clients) ---
    $portSat = Get-FreePort
    $satErrLog = Join-Path $workDir "sat-stderr.log"
    $procSat = Start-Process -FilePath $WasmaBin `
        -ArgumentList @("serve", $wasmPath, "--route", "POST:/discount=compute_discount", "--bind", "127.0.0.1:$portSat", "--max-concurrency", "1") `
        -RedirectStandardError $satErrLog -PassThru -NoNewWindow

    try {
        Wait-ForHealth $portSat
        $satJobs = @()
        for ($w = 0; $w -lt 12; $w++) {
            $satJobs += Start-Job -ScriptBlock {
                param($p)
                Add-Type -AssemblyName System.Net.Http
                $ok = 0; $s503 = 0; $err = 0
                $client = [System.Net.Http.HttpClient]::new()
                $client.Timeout = [TimeSpan]::FromSeconds(10)
                for ($i = 0; $i -lt 5; $i++) {
                    try {
                        $content = [System.Net.Http.StringContent]::new("[2000, 5]", [System.Text.Encoding]::UTF8, "application/json")
                        $resp = $client.PostAsync("http://127.0.0.1:$p/discount", $content).GetAwaiter().GetResult()
                        $code = [int]$resp.StatusCode
                        if ($code -eq 200) { $ok++ }
                        elseif ($code -eq 503) { $s503++ }
                        else { $err++ }
                    } catch {
                        # Bounded connection semaphore drops excess TCP connections cleanly when > 2*max_concurrency
                        $err++
                    }
                }
                $client.Dispose()
                [PSCustomObject]@{ Ok = $ok; S503 = $s503; Err = $err }
            } -ArgumentList $portSat
        }
        $satRes = $satJobs | Wait-Job | Receive-Job
        $satJobs | Remove-Job

        $procSat.Refresh()
        $satThreads = $procSat.Threads.Count
        $satRssMb = [Math]::Round($procSat.WorkingSet64 / 1MB, 2)
        $satOk = ($satRes | Measure-Object -Property Ok -Sum).Sum
        $sat503 = ($satRes | Measure-Object -Property S503 -Sum).Sum
        $satErr = ($satRes | Measure-Object -Property Err -Sum).Sum

        # Verify server is still healthy after saturation burst
        $postSatHealth = (Invoke-WebRequest -Uri "http://127.0.0.1:$portSat/healthz" -UseBasicParsing -TimeoutSec 2).StatusCode
    } finally {
        if (-not $procSat.HasExited) { $procSat.Kill(); $procSat.WaitForExit() }
    }

    Write-Output "=== WASMA SERVE HARDENING BENCHMARK ==="
    Write-Output "Binary: $WasmaBin"
    Write-Output "Readyz Status: $($readyResp.StatusCode)"
    Write-Output "Load ($($totalOk + $total503 + $totalErr) reqs, concurrency=$LoadConcurrency): ok=$totalOk, 503=$total503, err=$totalErr, rps=$rps"
    Write-Output "Latency (ms): p50=$(Get-Percentile $sortedLat 50), p95=$(Get-Percentile $sortedLat 95), p99=$(Get-Percentile $sortedLat 99)"
    Write-Output "Memory (MB): before=$rssBeforeMb, after_load=$rssAfterLoadMb, after_soak=$rssAfterSoakMb"
    Write-Output "Threads: before=$threadsBefore, after_load=$threadsAfterLoad, after_soak=$threadsAfterSoak"
    Write-Output "Soak ($SoakRequests reqs): ok=$soakOk, err=$soakErr, elapsed_s=$([Math]::Round($swSoak.Elapsed.TotalSeconds, 2))"
    Write-Output "Structured JSON logs: $validJsonLogs / $($logLines.Count) lines valid JSON"
    Write-Output "Saturation (max_concurrency=1, 12 workers x 5 reqs): ok=$satOk, 503=$sat503, conn_rejected=$satErr, threads=$satThreads, rss_mb=$satRssMb, post_burst_healthz=$postSatHealth"
} finally {
    Remove-Item -Recurse -Force $workDir -ErrorAction SilentlyContinue
}
