---
type: poc-report
id: WI-035-REPORT
work_item: WI-035
title: WASI Application Adapter Generation Design & Experimental IR Extension Assessment
status: completed
date: '2027-01-01'
related_adrs:
  - ADR-001
  - ADR-013
  - ADR-014
  - ADR-018
  - ADR-019
  - ADR-020
---

# WI-035 — WASI Application Adapter Generation Design & Experimental IR Extension Assessment

## 1. Objective

Evaluate and select the deterministic architecture for generating and composing **Native WASI HTTP** (`wasi:http/incoming-handler@0.2.0`) and **WASI CLI** (`wasi:cli/run@0.2.0`) adapters over pure **Semantic IR v1.0** business components, without:

- coupling HTTP or CLI transport primitives into `Semantic IR v1.0` (`ADR-013`, `ADR-019`),
- requiring a Rust/Cargo toolchain or LLM at `wasma build` or runtime (`ADR-001`, `ADR-002`), or
- breaking backward compatibility with existing Function-based HTTP apps (`manifest_version: "1.0"`).

---

## 2. Comparison of Deterministic Adapter Generation & Composition Options (AC-01)

| Criterion | Option A: Host-Level Bridge (Current `function` mode) | Option B: Generated Rust Crate + `cargo build` + `wac` | Option C: Deterministic Built-in WASI Adapter + Pure-Rust Component Composition (**Selected**) |
|---|---|---|---|
| **Core Business Component Purity** | Pure Semantic IR v1.0 | Pure Semantic IR v1.0 | Pure Semantic IR v1.0 (byte-for-byte identical across HTTP & CLI) |
| **External WASI Host Interop** (`wasmtime serve`, Spin, etc.) | No (requires `wasma serve`) | Yes (`wasi:http/incoming-handler@0.2.0`) | Yes (`wasi:http/incoming-handler@0.2.0` & `wasi:cli/run@0.2.0`) |
| **Zero External Toolchain at `wasma build`** | Yes | No (needs `rustc`, `wasm32-wasip2`, `crates.io`) | Yes (`wasm-encoder` + `wit-component` already in `wasma-compiler`) |
| **Deterministic SHA-256 Builds** | Yes | Hard (Cargo paths, timestamps, crates) | Yes (canonical section ordering, zero timestamps) |
| **Build Latency** | `< 50 ms` | `10–60 s` | `< 100 ms` |
| **Offline / Air-Gapped Container Builds** | Yes | No | Yes |
| **Skill / Agent Ergonomics** | Simple YAML + IR | Complex multi-file Rust debugging | Declarative `wasma.app.yaml` + Semantic IR v1.0 |

### Composition Tooling Assessment (`wac` vs `wasm-compose` vs `wasm-encoder`)

1. **`wasm-compose`**: Officially deprecated by Bytecode Alliance in favor of `wac`. Rejected.
2. **`wac` / `wac-graph`**: Standard Component Model composition graph library; ideal for M4 (`INI-044`) arbitrary N-component DAG composition. However, adding the full `wac-graph` dependency tree for a 2-component (`adapter -> core`) composition adds unnecessary crate/compile overhead in `WI-036`.
3. **Direct `wasm-encoder` Component Model Assembly (`wasma-compiler`)**: `wasma-compiler` already depends on `wasm-encoder = "0.221.0"`, `wasmparser = "0.221.0"`, `wit-component = "0.219.2"`, and `wit-parser = "0.219.2"` (`crates/compiler/Cargo.toml`). Emitting a deterministic WASI adapter component (or composing a pre-verified `#![no_std]` adapter core module with the compiled Semantic IR business component via `wasm_encoder::ComponentBuilder`) requires **zero new workspace dependencies**, runs **100% offline**, and guarantees **bit-for-bit reproducible SHA-256 outputs**.

### Selected Architecture (Option C)

```text
Markdown Spec ──► [AI Agent / Developer]
                       │
                       ├──► component.json (Pure Semantic IR v1.0)
                       ├──► wasma.app.yaml (HTTP / CLI Profile + Routes + Limits)
                       └──► tests/suite.yaml (Acceptance Tests)
                                  │
                            [wasma build]  (100% deterministic, offline, no LLM)
                                  │
          ┌───────────────────────┴───────────────────────┐
          ▼                                               ▼
  dist/<comp>.wasm                          dist/<app>.wasi-http.wasm
  (Pure Business Core)                      (Composed: WASI HTTP Adapter + Core)
          │                                 Exports: wasi:http/incoming-handler@0.2.0
          │                                               │
          ▼                                               ├──► wasma serve (auto-detected)
  dist/<app>.wasi-cli.wasm                                └──► wasmtime serve / Spin
  (Composed: WASI CLI Adapter + Core)
  Exports: wasi:cli/run@0.2.0
```

---

## 3. Minimal Semantic IR Extension Assessment (AC-02)

### Inventory of `Semantic IR v1.0` (`crates/ir/src/model.rs`, `ADR-019`)

`Semantic IR v1.0` already provides:
- Primitives: `i32`, `i64`, `bool`, `string`.
- Algebraic & Compound Types: `record`, `result<T, E>`, `option<T>`, `list<T>`.
- Operations: checked arithmetic, business/fixed-point arithmetic & rounding, `let` immutable locals, string equality/concat/length/substring, bounded list construction/access/filter/map/fold.

### Decision: **Zero Changes to `Semantic IR v1.0`**

1. **No HTTP or CLI primitives in Semantic IR:** HTTP methods, paths, query strings, headers, status codes, JSON encoding/decoding, and `wasi:http/types` resource handles belong strictly to the **Adapter Layer** generated from `wasma.app.yaml`.
2. **100% Backward Compatibility:** `Semantic IR v1.0` remains frozen and stable (`ADR-019`). No `v1.1-experimental` extension is needed to deliver `WI-036` (WASI HTTP + CLI adapter generation) or `WI-037` (E2E WASI HTTP reference app & multi-host interop).
3. **Future `v1.1-experimental` Candidates (Deferred to M6 if justified by domain needs):**
   - `enum` / `variant` for rich typed domain error codes beyond `result<T, string>` / `result<T, i32>`.
   - Nested records / `list<record>` for multi-item cart/invoice payloads in the M6 Reference Commerce Application.

---

## 4. Technical Contract for `WI-036` (AC-03)

### 4.1. Additive HTTP Profile in `wasma.app.yaml` (`manifest_version: "1.0"`)

Backward-compatible optional `http` block in `ApplicationManifest` (`crates/runtime/src/app_manifest.rs`):

```yaml
manifest_version: "1.0"
name: "discount-service"
version: "0.1.0"
kind: http
entrypoint:
  component: "pricing"
  function: "compute_discount"
http:
  mode: wasi-http          # "function" (default when omitted) | "wasi-http"
  routes:
    - method: POST
      path: /discount
      function: compute_discount
      inputs:
        - name: subtotal_cents
          source: body     # body | path | query | header
          type: i32
        - name: discount_cents
          source: body
          type: i32
      response:
        status: 200
        content_type: application/json
components:
  - name: "pricing"
    source: "component.json"
limits:
  fuel: 100000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_external_calls: 0
  max_input_bytes: 65536
  max_output_bytes: 65536
  max_concurrency: 16
tests:
  - "tests/suite.yaml"
```

**Invariants:**
- Omitting `http:` keeps 100% compatibility with existing `manifest_version: "1.0"` manifests (`mode = "function"`).
- `path_params` extracted by `HttpRouter::match_route` in `crates/runtime/src/http.rs` must be bound to `source: path` inputs (fixing the current discard of `path_params` in `serve.rs`).
- Validation rejects unknown `source`, mismatched route `function` names not exported by the entrypoint component, or duplicate `(method, path)` routes at `wasma verify` time.

### 4.2. Deterministic `wasma build` Assembly Pipeline

1. **Verify & Compile Core Component(s):** Compile each `.json` component via `wasma_compiler::compile_ir_to_wasm_with_context` into `dist/<component>.wasm`.
2. **Generate WASI HTTP Adapter (`kind: http` + `http.mode: wasi-http`):**
   - Emit deterministic WASI HTTP adapter component `dist/<app>.wasi-http.wasm` implementing `wasi:http/incoming-handler@0.2.0` that parses incoming request method/path/query/headers/body per `http.routes`, invokes the compiled pure business function, and writes the JSON response with configured status & `content-type`.
   - Record SHA-256 of both `dist/<component>.wasm` and `dist/<app>.wasi-http.wasm` in `dist/<app>.integrity.json`.
3. **Generate WASI CLI Adapter (`kind: cli` or `--target cli`):**
   - Emit deterministic WASI CLI adapter component `dist/<app>.wasi-cli.wasm` implementing `wasi:cli/run@0.2.0` that parses CLI arguments/stdin, invokes the **exact same** pure business component (`dist/<component>.wasm`), and writes stdout/exit code.
4. **Runtime Auto-Detection (`wasma serve`):**
   - `wasma serve wasma.app.yaml` detects `http.mode: wasi-http` (or `dist/<app>.wasi-http.wasm`) and runs it on `WasiHttpHost` (`WI-032`), while preserving `--mode function` for existing manifests.

### 4.3. Official Wasma Skill Update Contract (`skills/wasma/`)

In `WI-036`, update `skills/wasma/` to:
- Bump `SKILL.md` compatibility metadata to `wasma_cli: ">=0.5.3"` and `semantic_ir: "1.0 (stable)"`.
- Document the **Application Workflow** (`wasma init --template http|cli`, `wasma.app.yaml` with `http:` profile, `wasma verify`, `wasma build`, `wasma test`, `wasma serve`, `wasma exec`) alongside the component workflow.
- Update `skills/wasma/context/semantic-ir.md` with `Semantic IR v1.0` stable types/opcodes.
- Update `skills/wasma/context/cli-reference.json` with `init`, `serve`, `exec`, and manifest-based `verify`/`build`.
- Add explicit guardrail: business rules always go in pure Semantic IR (`component.json`); HTTP routing/bindings go in `wasma.app.yaml` so the exact same component runs in both HTTP and CLI.

---

## 5. Exit Criteria Verification

- **AC-01:** Options A, B, and C + `wac` / `wasm-compose` / `wasm-encoder` evaluated and Option C selected above.
- **AC-02:** `Semantic IR v1.0` confirmed sufficient with zero breaking or premature extensions; HTTP remains decoupled in the adapter layer.
- **AC-03:** Full technical contract for `wasma.app.yaml` HTTP profile, `wasma build` deterministic assembly, and `skills/wasma/` updates specified above for immediate execution in `WI-036`.
