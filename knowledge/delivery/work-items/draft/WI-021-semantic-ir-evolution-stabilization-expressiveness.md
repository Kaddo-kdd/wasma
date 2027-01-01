---
type: feature
id: WI-021
title: Semantic IR Evolution — Stabilization, Expressiveness and Verifiability
knowledge_level: K3
status: draft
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
| **IR-P1** | **IR Capability Audit & v0.6 Stabilization ADR** — Formal inventory of v0.5/v0.6, edge/negative/boundary tests for UTF-8 `string` & `result<T, E>`, WIT parity, v0.5 regression, and formal Promotion ADR. | Evidence-backed ADR before removing `--experimental` for v0.6. |
| **IR-P2** | **Semantic IR v0.7 (`--experimental`)** — `i64`, checked arithmetic (`checked_add/sub/mul/div` with explicit overflow/underflow/div-by-zero semantics), immutable `let` bindings, `option<T>`, `enum`, `variant`, and basic string equality/length. | Separate schema `v0.7`, explicit semantic spec per op, full verifier + codegen + runtime + CLI + YAML runner support. |
| **IR-P3** | **Business Arithmetic & Fixed-Point Design** — Explicit specification (ADR) for monetary/percentage/rate/rounding semantics, precision, overflow behavior, and WIT representation (integer minor units vs fixed-point record). | ADR approved before any decimal/rounding opcodes are added. |
| **IR-P4** | **Semantic IR v0.8 (`--experimental`)** — Typed `list<T>`, bounded construction/indexing/length/filter/map/fold without closures or first-class functions, with explicit memory & fuel resource policy. | Explicit memory/fuel bounds spec and ADR before implementation. |
| **IR-P5** | **Agent Context Pack & Cross-Domain Benchmark** — Update `skills/wasma/`, JSON schemas, actionable diagnostics, and run independent multi-domain evaluations (e-commerce, credit, logistics, authorization, loyalty) measuring JSON size, tokens, repairs, `.wasm` size, and fuel. | Independent suites preserved; no weakening of acceptance cases. |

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

## 5. Open Decisions & Risks (Require Human Approval Before Implementation)

1. **v0.6 promotion criteria:** Should `result<T, E>` in v0.6 stable remain flat-payload only or allow nested `result`/`option` before promotion?
2. **Checked arithmetic representation in v0.7:** Return `result<i64, arithmetic-error>` vs explicit trapping opcodes? (Returning `result` aligns best with ADR-004 fail-explicit and avoids guest traps.)
3. **Monetary/fixed-point representation (IR-P3):** Standardize on scaled `i64` minor units + explicit rounding helpers, or introduce a dedicated `decimal` record type in WIT?
4. **Collection iteration without closures (IR-P4):** Declarative bounded combinators (e.g. `sum_by`, `count_where`, `any`, `all` with inline predicate expressions) vs bounded `for` accumulator expression with static/runtime max length.
5. **Version separation:** Keep `wasma` CLI SemVer (`v0.3.x`/`v0.4.x`) strictly decoupled from `ir_version` (`0.5`/`0.6`/`0.7`/`0.8`).

## 6. Scope Confidence

- **Status:** Refined (`draft`), ready for human review of the 5 open decisions and decomposition into incremental Work Items (`IR-P1`..`IR-P5`). **Not implemented.**
