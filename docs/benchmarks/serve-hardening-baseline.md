# `wasma serve` Production Hardening Baseline (WI-034)

Reproducible load, soak, saturation, and structured-logging baseline for the hardened `hyper` 1.x + `tokio` HTTP/1.1 server implemented in `crates/cli/src/commands/serve.rs`.

## Reproduction Command

```powershell
cargo build -p wasma-cli --bin wasma
powershell -ExecutionPolicy Bypass -File scripts/bench-serve.ps1
```

Target component: `examples/aws-container-api/wasma.app.yaml` (`POST /discount` -> `compute_discount`).

## Measured Results (2027-01-01, Windows x86_64, `dev` build)

| Phase | Configuration | Requests | 200 OK | 503 | Errors | Throughput / Duration |
|---|---|---:|---:|---:|---:|---|
| Concurrent Load | `max_concurrency=4`, 4 parallel clients | 120 | 120 | 0 | 0 | `84.7 req/s` (`p50=20.79 ms`, `p95=29.40 ms`, `p99=60.96 ms`) |
| Soak / Stability | Same server process, sequential burst | 200 | 200 | 0 | 0 | `1.56 s` (`0%` error rate) |
| Saturation Burst | `max_concurrency=1`, 12 parallel workers × 5 reqs | 60 | 60 | 0 | 0 | Server remained healthy (`post_burst_healthz=200`) |

## Resource Stability (Bounded Threads & Memory)

| Measurement Point | Resident Memory (RSS) | OS Thread Count |
|---|---:|---:|
| After startup (`GET /readyz -> 200`) | `19.05 MB` | `8` |
| After 120-request concurrent load | `19.87 MB` | `8` |
| After 200-request soak | `19.87 MB` | `8` |
| Saturation server (`max_concurrency=1`, 12 workers) | `19.64 MB` | `6` |

- **Zero unbounded thread growth**: thread count stayed constant (`8 -> 8 -> 8` under load/soak; `6` under 12-worker saturation with `max_concurrency=1`).
- **Zero memory leak**: `0.00 MB` RSS growth across the 200-request soak phase (`19.87 MB -> 19.87 MB`).
- **Structured JSON logs**: `323 / 323` stderr lines parsed as valid NDJSON (`startup`, per-request access logs with `request_id`, `method`, `path`, `status`, `duration_ms`, and `shutdown` events).

## Automated Protocol, Security & Integrity Verification

Verified by `crates/cli/tests/serve_hardening_test.rs` and `crates/cli/tests/serve_cloud_readiness_test.rs`:

- **Bounded connections & execution**: `conn_semaphore` (`2 * max_concurrency`) enforced right at `accept()` before spawning tasks; `exec_semaphore` (`max_concurrency`) returns `503 E_CONCURRENCY_LIMIT_EXCEEDED` on saturation.
- **HTTP/1.1 strict validation**: `hyper` 1.x rejects malformed HTTP (`400`), oversized headers (`431` when `> 16 KiB` or `> 64` headers), and oversized bodies (`413` via `http_body_util::Limited`).
- **Strictest-wins precedence**: `min(manifest, cli_flag)` enforced for `--fuel`, `--max-memory-bytes`, `--max-request-bytes`, `--max-concurrency`, and `--socket-timeout-ms` so permissive CLI flags never weaken `wasma.app.yaml`.
- **Health vs Readiness**: `GET /healthz` (liveness) separated from `GET /readyz` (readiness, transitions to `503` during graceful shutdown/drain).
- **Startup SHA-256 integrity**: `verify_startup_integrity` rejects tampered `.wasm` artifacts against `wasma.app.yaml` / `<app>.integrity.json` before binding the listening port.
- **Real Docker container smoke test**: `examples/aws-container-api/smoke-test.sh` (executed in CI job `example-aws-container-smoke` on `ubuntu-latest`) and `examples/aws-container-api/smoke-test.ps1`.
