# Portable Policy Engine (`WI-043` — Reference Application 4)

Single pure `Semantic IR v1.0` policy component (`evaluate_access`, `risk_score`, `rate_limit_decision`) executed identically in **three** environments with zero LLM at runtime:

1. **Embedded / Direct Invocation:** `wasma run --component dist/app.wasm --function evaluate_access --fuel 100000 --args-json '[5, 3, true]'`
2. **WASI CLI (`wasi:cli/run@0.2.0`):** `wasma exec dist-cli/portable-policy-cli.wasi-cli.wasm --allow-stdio --fuel 500000 -- access 5 3 --mfa true --json`
3. **WASI HTTP (`wasi:http/incoming-handler@0.2.0`):** `wasma serve wasma.app.yaml --strict --bind 127.0.0.1:8080` or `wasmtime serve dist/portable-policy-engine.wasi-http.wasm`

```bash
wasma verify wasma.app.yaml
wasma verify wasma.cli.yaml
wasma build wasma.app.yaml --output dist
wasma build wasma.cli.yaml --output dist-cli
wasma test --component dist/app.wasm --suite tests/suite.yaml
wasma profile --component dist/app.wasm --suite tests/suite.yaml --fuel-ceiling 500000 --safety-margin 2.0
```
