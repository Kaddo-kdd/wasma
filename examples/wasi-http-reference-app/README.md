# WASI HTTP & CLI Reference Application (`WI-037`)

End-to-end reference application demonstrating:

1. **Pure Semantic IR business logic** (`component.json`) compiled once and reused byte-for-byte across **Native WASI HTTP** (`wasma.app.yaml`) and **Native WASI CLI** (`wasma.cli.yaml`).
2. **Deterministic offline WASI adapter composition** (`wasma build` emits `dist/wasi-http-reference.wasi-http.wasm` and `dist/wasi-cli-reference.wasi-cli.wasm` with SHA-256 recorded in `integrity.json`).
3. **Cross-host WASI HTTP interoperability**: the exact same `.wasi-http.wasm` binary runs identically on **`wasma serve`** and **`wasmtime serve`**.
4. **Zero LLM at runtime** and reproducible **Docker container packaging** (`Dockerfile` + `smoke-test.sh`).

## Quickstart

```bash
# 1. Verify, build, and run independent acceptance tests (0 LLM)
wasma verify examples/wasi-http-reference-app/wasma.app.yaml
wasma build examples/wasi-http-reference-app/wasma.app.yaml --output examples/wasi-http-reference-app/dist
wasma test --component examples/wasi-http-reference-app/dist/pricing.wasm --suite examples/wasi-http-reference-app/tests/suite.yaml

# 2. Run on Wasma (hardened hyper+tokio + fuel/memory/integrity guards)
wasma serve examples/wasi-http-reference-app/wasma.app.yaml --bind 127.0.0.1:8080

# 3. Or run the exact same .wasm binary on an external WASI HTTP host (wasmtime serve)
wasmtime serve -S common --addr 127.0.0.1:8081 examples/wasi-http-reference-app/dist/wasi-http-reference.wasi-http.wasm

# 4. Test either host
curl -s -X POST -H "Content-Type: application/json" -d '[2000,150]' http://127.0.0.1:8080/discount
# {"result":1850}
curl -s http://127.0.0.1:8080/discount/5000/750
# {"result":4250}

# 5. Reuse the exact same pure component as a WASI CLI command
wasma build examples/wasi-http-reference-app/wasma.cli.yaml --output examples/wasi-http-reference-app/dist-cli
wasma exec examples/wasi-http-reference-app/dist-cli/wasi-cli-reference.wasi-cli.wasm --allow-stdio --allow-env -- 2000 150
# 1850
```

## Runtime Guarantees Matrix

See [docs/architecture/wasi-http-interoperability-matrix.md](../../docs/architecture/wasi-http-interoperability-matrix.md) for the explicit separation between Wasma's security/resource guarantees and external WASI HTTP host guarantees.

## Container Smoke Test

```bash
bash examples/wasi-http-reference-app/smoke-test.sh
```

> Cloud deployment (AWS App Runner / ECS Fargate) uses the same verified `Dockerfile` and is strictly conditioned on explicit human authorization.
