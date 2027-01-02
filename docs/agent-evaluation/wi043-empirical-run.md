# Empirical AI-Assisted Build & Verification Run (`WI-043` AC-03 / AC-11)

- **Date:** 2027-01-02
- **Agent / Skill:** Antigravity following `skills/wasma/SKILL.md`
- **Toolchain:** `wasma 0.6.1` (Rust `1.85.0`, Wasmtime `29.0.1`, `Semantic IR v1.0`)
- **Runtime LLM dependency:** None (`0` LLM calls at runtime)

## 1. Prompts Used

1. **Business Rules API:** *"Given `examples/business-rules-api/specification.md`, generate `wit/pricing.wit`, pure `Semantic IR v1.0` `component.json`, independent `tests/suite.yaml`, multi-route HTTP `wasma.app.yaml` (`wasi-http`), and multi-command CLI `wasma.cli.yaml` reusing the exact same component. Verify with `wasma verify`, `wasma build`, `wasma test`, and `wasma profile`."*
2. **External API Integration:** *"Given `examples/external-api-integration/specification.md`, generate FX quote rules with `wasi:http/outgoing-handler@0.2.0` requested under `Requested ∩ Granted` and explicit external call budgets."*
3. **CLI Data Processor:** *"Given `examples/cli-data-processor/specification.md`, generate a 3-subcommand typed WASI CLI application (`validate`, `normalize`, `score`) with defaults, `--json`, and `--help`."*
4. **Portable Policy Engine:** *"Given `examples/portable-policy-engine/specification.md`, generate a single reusable policy core executed via embedded `wasma run`, WASI CLI `wasma exec`, and WASI HTTP `wasma serve` / `wasmtime serve`."*

## 2. Observed Errors & Deterministic Repairs During Development

| Iteration | Tool / Command | Observed Diagnostic | Root Cause | Repair Applied |
| --- | --- | --- | --- | --- |
| 1 | `wasma-compiler` (`compile_ir_to_wasm`) | `E_UNSUPPORTED_OP: Unsupported operator 'div_i64' / 'ge'` | Agent initially emitted `div_i64`/`ge` instead of canonical `Semantic IR v1.0` opcodes `div_s`/`gte_s`. | Updated `component.json` to canonical `div_s`/`mul`/`gte_s` per `skills/wasma/context/semantic-ir.md`. |
| 2 | `wasma-compiler` (`compile_ir_to_wasm`) | `E_CONST_TYPE: Const expression 'type' must be 'i32' or 'bool'` | Missing `"type": "i32"` on integer constant node. | Added explicit `"type": "i32"` / `"type": "i64"` on all `const` nodes. |
| 3 | `wit-component` (`compose_wasi_http_routes_adapter`) | `locally-defined memories are not allowed define a local memory` | `Semantic IR v1.0` emitted unused local memory + `cabi_realloc` for scalar-only modules. | Stripped unused local memory & `cabi_realloc` in scalar bridge `crates/compiler/src/adapter.rs`. |
| 4 | `wasma build` (`build.rs`) | `E_ENTRYPOINT_FUNCTION_NOT_FOUND` for `compute_discount` | WIT component exports normalize to `kebab-case` (`compute-discount`) while manifest used `snake_case`. | Normalized `snake_case`/`kebab-case` matching in `crates/cli/src/commands/build.rs`. |

## 3. Verified Outcomes

All 4 reference applications pass `wasma verify`, `wasma build` (bit-for-bit deterministic SHA-256), `wasma test` (`100%` of positive, boundary, and negative business-error cases), `wasma profile`, and zero-LLM execution (`wasma run`, `wasma exec`, and `WasiHttpHost`), verified automatically in CI via `crates/cli/tests/wi043_reference_apps_test.rs`.
