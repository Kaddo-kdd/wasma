# External API Integration (`WI-043` — Reference Application 2)

Demonstrates Wasma's `Requested ∩ Granted` outbound HTTP/HTTPS security model (`ADR-021`, `WI-038`) combined with pure `Semantic IR v1.0` FX pricing rules (`apply_fx_quote`, `approve_quote_spread`).

## Security Model

- `wasma.app.yaml` declares `capabilities.wit_interfaces: ["wasi:http/outgoing-handler@0.2.0"]` and `limits.max_external_calls: 2` — this is an **untrusted request** (`Requested`), never auto-granted.
- Outbound HTTPS works **only** when the operator explicitly grants destinations at runtime:

```bash
wasma verify wasma.app.yaml
wasma build wasma.app.yaml --output dist
wasma test --component dist/app.wasm --suite tests/suite.yaml

# Deny-by-default (no outbound hosts granted):
wasma serve wasma.app.yaml --strict --bind 127.0.0.1:8080

# Explicit HTTPS grant (Requested ∩ Granted, TLS verified, DNS pinned, SSRF blocked):
wasma serve wasma.app.yaml --strict \
  --bind 127.0.0.1:8080 \
  --allow-http-host rates.example.com \
  --allow-http-scheme https \
  --allow-http-method GET \
  --max-external-calls 2
```

For deterministic offline outbound tests without Internet, `WasiHttpHost::from_bytes_with_outgoing` supports `OutgoingHttpBackend::Mock(Arc<MockHttpProvider>)` (verified in `crates/runtime/tests/wasi_http_outgoing_test.rs` and `crates/runtime/tests/wi038_outbound_https_test.rs`).
