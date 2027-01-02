# Business Rules API (`WI-043` — Reference Application 1)

Pure `Semantic IR v1.0` commerce rules engine (`compute_discount`, `compute_tax`, `is_vip_eligible`) compiled once and reused identically from:
- **Multi-route Native WASI HTTP** (`wasma.app.yaml` → `dist/business-rules-api.wasi-http.wasm`)
- **Typed Multi-command WASI CLI** (`wasma.cli.yaml` → `dist/business-rules-cli.wasi-cli.wasm`)
- **External WASI HTTP host** (`wasmtime serve dist/business-rules-api.wasi-http.wasm`)

## Quickstart (Zero LLM at Runtime)

```bash
# 1. Verify manifest and Semantic IR
wasma verify wasma.app.yaml
wasma verify wasma.cli.yaml

# 2. Build deterministic HTTP and CLI adapters from the exact same component.json
wasma build wasma.app.yaml --output dist
wasma build wasma.cli.yaml --output dist-cli

# 3. Run independent YAML acceptance tests (positive, boundary, negative/business errors)
wasma test --component dist/app.wasm --suite tests/suite.yaml

# 4. Profile empirical fuel budgets
wasma profile --component dist/app.wasm --suite tests/suite.yaml --fuel-ceiling 500000 --safety-margin 2.0

# 5. Serve strictly verified HTTP API (probes: /healthz, /startupz, /readyz, /metrics)
wasma serve wasma.app.yaml --strict --bind 127.0.0.1:8080

# 6. Invoke the 3 routes
curl -X POST http://127.0.0.1:8080/discount -H "Content-Type: application/json" -d '{"subtotal_cents":10000,"tier_pct":10}'
curl "http://127.0.0.1:8080/tax/100000?rate=19"
curl -X POST http://127.0.0.1:8080/vip -H "Content-Type: application/json" -H "x-orders: 5" -d '{"active":true}'

# 7. Reuse the exact same business logic from CLI
wasma exec dist-cli/business-rules-cli.wasi-cli.wasm --allow-stdio --fuel 500000 -- discount 10000 --tier 10 --json
wasma exec dist-cli/business-rules-cli.wasi-cli.wasm --allow-stdio --fuel 500000 -- vip 5 --active true

# 8. Interoperability with Wasmtime standalone
wasmtime serve dist/business-rules-api.wasi-http.wasm
```
