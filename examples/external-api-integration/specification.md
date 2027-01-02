# Specification — External API Integration

## Problem Statement

Combine an authorized outbound HTTP/HTTPS capability (`wasi:http/outgoing-handler@0.2.0`) with deterministic business rules:
1. Pure business core (`component.json`):
   - `apply_fx_quote(amount_cents: i64, fx_rate_bps: i64) -> i64`: converts an amount using a basis-point FX quote (`10000` = `1.0000`), returning `-1` if `amount_cents < 0` or `fx_rate_bps <= 0` or `fx_rate_bps > 1_000_000`.
   - `approve_quote_spread(spread_bps: i32, max_spread_bps: i32) -> bool`: returns `true` iff `spread_bps >= 0 && spread_bps <= max_spread_bps`.
2. Outbound capability governance (`wasma.app.yaml`):
   - Manifest declares `capabilities.wit_interfaces: ["wasi:http/outgoing-handler@0.2.0"]` (`Requested`) and `limits.max_external_calls: 2`, `limits.timeout_ms: 3000`.
   - Effective outbound access is granted ONLY when the operator explicitly authorizes destinations via `wasma serve --allow-http-host ... --allow-http-scheme https --max-external-calls 2` (`Requested ∩ Granted`, deny-by-default).
   - Offline tests use `MockHttpProvider` without Internet access.
