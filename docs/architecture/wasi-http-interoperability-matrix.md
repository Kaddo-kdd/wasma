# WASI HTTP Multi-Host Interoperability & Runtime Guarantees Matrix (`WI-037`)

A compiled Wasma Native WASI HTTP component (`dist/<app>.wasi-http.wasm`, exporting `wasi:http/incoming-handler@0.2.0`) is a standard WebAssembly Component Model artifact that runs **without an LLM** on both **`wasma serve`** and external WASI HTTP Preview 2 hosts (such as **`wasmtime serve`** or Fermyon Spin).

Because security and resource-governance guarantees belong to the **host runtime** rather than the `.wasm` bytecode alone, operators must distinguish what **Wasma** enforces from what an **external host** enforces.

## Runtime Guarantees Matrix (`AC-03`)

| Capability / Guarantee | Wasma (`wasma serve` / `WasiHttpHost`) | External Host: `wasmtime serve` | External Host: Spin / Other WASI HTTP Hosts |
| :--- | :--- | :--- | :--- |
| **Standard `wasi:http/incoming-handler@0.2.0`** | Yes (auto-detected & explicit `--mode wasi-http`) | Yes (native) | Yes (native) |
| **Per-request ephemeral `Store` isolation** | **Guaranteed** (`ADR-005`, fresh `Store` per HTTP request) | Yes (per-request store) | Host-specific (verify host docs) |
| **Instruction Fuel Budgets (`--fuel` / manifest)** | **Guaranteed** (`strictest-wins` `min(manifest, flag)`) | Optional CLI flag (not manifest-bound) | Host-specific / not universally enforced |
| **Linear Memory Cap (`max_memory_bytes`)** | **Guaranteed** (`StoreLimits`, `strictest-wins`) | Optional CLI flag | Host-specific |
| **Bounded Accept & Concurrency (`503` backpressure)** | **Guaranteed** (`conn_semaphore` + `exec_semaphore` from `accept()`) | Host-managed (`hyper`/`tokio`) | Host-managed |
| **Deny-by-Default Capability Intersection (`Requested ∩ Granted`)** | **Guaranteed** (`ADR-004`, `HostPolicy::deny_all()` default) | CLI flags (`-S http`, etc.) — no `wasma.app.yaml` policy intersection | Host-specific (`spin.toml`) |
| **Outbound HTTP SSRF, DNS Private-IP & Redirect Guards** | **Guaranteed** (`WI-033`, blocks RFC1918, loopback, link-local, `169.254.169.254`, DNS rebinding & cross-host redirects) | **Not enforced by default** when `-S http` is enabled | Host-specific (`allowed_outbound_hosts`) |
| **External Call Quotas (`CapabilityBudget`)** | **Guaranteed** (call count, response size, wall-clock timeout) | Not built-in per-manifest | Host-specific |
| **Startup SHA-256 Integrity Verification** | **Guaranteed** (`WI-034`, rejects tampered `.wasm` against `<app>.integrity.json` before binding port) | Not built-in | Not built-in |
| **Independent `/healthz` & `/readyz` + Graceful Drain** | **Guaranteed** (`/readyz` -> `503` during `SIGTERM`/`SIGINT` drain) | Not built-in | Host-specific |
| **Zero LLM Dependency at Runtime** | **Guaranteed** | **Guaranteed** | **Guaranteed** |

## Verified Conformance Results

Verified automatically by:
1. **`crates/cli/tests/wasi_http_conformance_test.rs`** — runs the exact same `dist/wasi-http-reference.wasi-http.wasm` artifact on **both** `wasma serve` and an independent raw `wasmtime` + `wasmtime-wasi-http` Preview 2 proxy host, asserting identical `200 OK` (`1850`, `4250`) and `400 Bad Request` (`E_INVALID_REQUEST_ARGS`) responses.
2. **CI job `example-wasi-http-interop` (`.github/workflows/ci.yml` on `ubuntu-latest`)** — builds `examples/wasi-http-reference-app/wasma.app.yaml` with `wasma build`, runs the external **`wasmtime serve`** binary against `dist/wasi-http-reference.wasi-http.wasm`, verifies identical HTTP responses, and executes the real Docker container smoke test (`examples/wasi-http-reference-app/smoke-test.sh`).

## Controlled Cloud Deployment Gate

Cloud deployment (e.g., AWS App Runner, ECS Fargate, or Fly.io using `examples/wasi-http-reference-app/Dockerfile`) is **strictly gated on explicit human authorization**:

1. Verify `wasma verify wasma.app.yaml`, `wasma build`, and `wasma test` pass with 0 failures.
2. Run `examples/wasi-http-reference-app/smoke-test.sh` against the built image.
3. Obtain explicit human approval before pushing container images or creating cloud resources.
