# Specification — Portable Policy Engine

## Problem Statement

Provide a reusable, deterministic authorization & risk policy component that executes identically across:
- **Embedded Host** (`wasma run` / `wasma-runtime` Rust API),
- **WASI CLI** (`wasma.cli.yaml` -> `wasi:cli/run@0.2.0`),
- **WASI HTTP** (`wasma.app.yaml` -> `wasi:http/incoming-handler@0.2.0`, portable to `wasmtime serve`).

### Exported Rules
1. `evaluate_access(role_level: i32, resource_sensitivity: i32, mfa_verified: bool) -> bool`:
   - Allow iff `role_level >= resource_sensitivity` AND (`resource_sensitivity < 3` OR `mfa_verified == true`).
2. `risk_score(failed_attempts: i32, new_device: bool) -> i32`:
   - `failed_attempts * 15 + (if new_device { 25 } else { 0 })`, clamped to `0` minimum for negative attempts.
3. `rate_limit_decision(requests_in_window: i32, quota_limit: i32) -> bool`:
   - Allow (`true`) iff `quota_limit > 0 && requests_in_window >= 0 && requests_in_window < quota_limit`.
