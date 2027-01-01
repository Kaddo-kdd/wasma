---
type: feature
id: WI-021
title: Semantic IR Evolution — Stabilization, Expressiveness and Verifiability
knowledge_level: K3
status: completed
completed_at: '2026-12-31'
phase: next
domains:
  - Semantic IR & Verification
  - Compiler
  - Runtime & Memory
  - AI Agent Enablement
code:
  - crates/ir/src/model.rs
  - crates/ir/src/verifier.rs
  - crates/ir/src/diagnostic.rs
  - crates/compiler/src/codegen.rs
  - crates/runtime/src/
  - crates/cli/src/
  - skills/wasma/
created_at: '2026-12-31'
source: chat
affected_modules:
  - ir
  - compiler
  - runtime
  - cli
  - skills
  - website
related_adrs:
  - ADR-001
  - ADR-002
  - ADR-003
  - ADR-004
  - ADR-005
---

# Semantic IR Evolution — Stabilization, Expressiveness and Verifiability

## 1. Current Behavior (Repository-Grounded Audit)

Inspected directly in `crates/ir/src/model.rs`, `crates/ir/src/verifier.rs`, `crates/compiler/src/codegen.rs`, and `skills/wasma/context/semantic-ir.md`:

- **Stable baseline (`ir_version: "0.5"`):**
  - Types: `i32`, `bool`, user-defined `Record` structs.
  - Expressions: arithmetic (`add`, `sub`, `mul`, `div`, `rem`), comparisons (`eq`, `ne`, `lt`, `le`, `gt`, `ge`), boolean (`and`, `or`, `not`), `if`, `record`, `field`, `call`, `import_call`, `param`, `const`.
  - No `i64`, no checked arithmetic (e.g. `discount-calculator` needed algebraic restructuring to avoid `i32` intermediate overflow), no `let` bindings, no `enum`/`variant`/`option`, no `list<T>`, no fixed-point decimal rules.
- **Experimental (`ir_version: "0.6"`, requires `--experimental`):**
  - Types: `string` (UTF-8) and `result<ok, err>` (flat payload: `i32`, `bool`, `string`, `Record`; nested `result<result<...>>` rejected).
  - Status: implemented in `crates/ir`, `crates/compiler`, `crates/runtime`, and YAML runner (`AN-048`/`AN-049`), but **not yet promoted to stable** and lacks a formal promotion ADR.

## 2. Target Behavior & Incremental Decomposition

This Work Item serves as the **umbrella specification** for Semantic IR evolution and MUST be executed as **5 independent, incremental Work Items** (never in a single PR):

| Sub-WI | Scope | Gate / Precondition |
| :--- | :--- | :--- |
| **IR-P1** | **IR Capability Audit & v0.6 Stabilization ADR** — Formal inventory of v0.5/v0.6, edge/negative/boundary tests for UTF-8 `string` & `result<T, E>`, WIT parity, v0.5 regression, and formal Promotion ADR. | **Completed** (`ADR-010`, `knowledge/tech/semantic-ir-capability-inventory.md`, `crates/ir/src/verifier.rs`, workspace tests green). |
| **IR-P2** | **Semantic IR v0.7 (`--experimental`)** — `i64`, checked arithmetic (`checked_add/sub/mul/div` returning `result<i64, string>`), immutable `let`/`local` bindings, and flat `option<T>` (`option.some/none/is_some/unwrap_or`). | **Completed** (`crates/ir`, `crates/compiler`, `crates/runtime/tests/ir_v07_runtime.rs`, workspace tests + clippy green). |
| **IR-P3** | **Business Arithmetic & Fixed-Point Design** — Explicit specification (`ADR-011`) for `i64` minor-unit monetary values, basis points, and explicit `mul_div_round` (`trunc` / `half_up`) returning `result<i64, string>`. | **Completed** (`ADR-011`, `mul_div_round` in `crates/ir`, `crates/compiler`, and `ir_v07_runtime.rs` green). |
| **IR-P4** | **Semantic IR v0.8 (`--experimental`)** — Typed `list<T>` (`i32`, `i64`, `bool`), `list.new`, `list.len`, safe `list.get -> option<T>`, bounded `list.sum` & `list.count_gte` without closures + `ADR-012` memory/fuel bounds. | **Completed** (`ADR-012`, `crates/ir`, `crates/compiler`, `crates/runtime/tests/ir_v08_runtime.rs` green). |
| **IR-P5** | **Agent Context Pack & Cross-Domain Benchmark** — Updated `skills/wasma/context/semantic-ir.md`, `skills/wasma/COMPATIBILITY.md`, `semantic-ir-capability-inventory.md`, and added `crates/runtime/tests/ir_evolution_benchmark.rs` across authorization (`v0.6`), commercial tax (`v0.7`), and e-commerce loyalty (`v0.8`). | **Completed** (`ir_evolution_benchmark.rs` + full workspace tests + clippy + website checks green). |

## 3. Affected Surfaces & Module Coverage

- **`crates/ir`**: `IrType`, `Expr`, `verifier.rs`, `diagnostic.rs`, versioned JSON schemas (`v0.5`, `v0.6`, `v0.7`, `v0.8`).
- **`crates/compiler`**: `codegen.rs`, Component Model canonical ABI lifting/lowering for new WIT types (`i64`, `option`, `enum`, `variant`, `list`).
- **`crates/runtime`**: `Val` conversion, `inspect.rs` type formatting, `ExecutionLimits` / `InstanceLimits` bounds for collections.
- **`crates/cli`**: `--args-json` typed parsing for new scalar/compound types, YAML test runner assertions, `wasma profile`.
- **`skills/wasma/` & `website/`**: `context/semantic-ir.md`, `context/wit-and-testing.md`, `COMPATIBILITY.md`, and portal docs clearly distinguishing stable vs experimental vs planned.

## 4. Acceptance Criteria (AC-01 .. AC-18)

- **AC-01:** Verifiable capability & limitation inventory of v0.5/v0.6 published.
- **AC-02:** Promotion of IR v0.6 backed by a formal ADR and boundary/regression evidence.
- **AC-03:** Each IR version (`0.5`, `0.6`, `0.7`, `0.8`) has independent specification and JSON Schema.
- **AC-04:** 100% backward compatibility with IR v0.5 preserved.
- **AC-05–AC-06:** Explicit semantics for every new type/operator and defined arithmetic error behavior.
- **AC-07–AC-08:** Full WIT Component Model parity and explicit memory/fuel policy for collections and bounded iteration.
- **AC-09–AC-11:** Coordinated verifier diagnostics, deterministic codegen, CLI, runtime, and YAML test runner support (no schema-only features).
- **AC-12–AC-14:** Unit, integration, negative, regression, and independent cross-domain comparative evaluations.
- **AC-15–AC-18:** Updated Agent Context Pack & Skill, clear stable/experimental docs, green multi-OS CI, and Kaddo ADRs/roadmap synchronized.

## 5. Approved Architectural Decisions (Human-Approved 2026-12-31)

1. **v0.6 stable (`IR-P1`):** Flat payload only (`i32`, `bool`, `string`, `Record`) in `result<T, E>`; nested `result`/`option` deferred to v0.7+.
2. **Checked arithmetic in v0.7 (`IR-P2`):** Return explicit `result<i64, string>` (ADR-004 fail-explicit, no silent traps).
3. **Business arithmetic (`IR-P3`):** Standardize on `i64` minor units (cents/basis points) + explicit scale/rounding operators.
4. **Execution cadence:** Implement `IR-P1` first and review before advancing to `IR-P2` (`v0.7`).
5. **Version separation:** Keep `wasma` CLI SemVer (`v0.3.x`/`v0.4.x`) strictly decoupled from `ir_version` (`0.5`/`0.6`/`0.7`/`0.8`).

## 6. Completion Summary

- **IR-P1 (`3ef7d71`):** Semantic IR `v0.6` (`string` UTF-8 + flat `result<T, E>`) promoted to stable per `ADR-010`; capability inventory published.
- **IR-P2 (`ff8c404`):** Semantic IR `v0.7` (`--experimental`) implemented end-to-end (`i64`, `checked_add/sub/mul/div`, `let`/`local`, flat `option<T>`).
- **IR-P3 (`eb6c712`):** `ADR-011` and `mul_div_round` (`trunc` / `half_up`) business arithmetic implemented and verified.
- **IR-P4 (`0a4bccc`):** `ADR-012` and Semantic IR `v0.8` (`--experimental`) bounded `list<T>` ops (`list.new`, `list.len`, safe `list.get`, `list.sum`, `list.count_gte`) implemented and fuel-verified.
- **IR-P5:** Agent Context Pack (`skills/wasma/`), capability inventory, and cross-domain benchmark (`ir_evolution_benchmark.rs`) completed with full workspace verification.
