---
type: feature
id: WI-029
title: Semantic IR v0.9 Experimental String Predicates (ADR-017 / Hito 2 IR v1.0)
knowledge_level: K2
status: completed
phase: now
initiative: INI-030
domains:
  - semantic-ir
  - compiler
  - runtime
code:
  - crates/ir/src/model.rs
  - crates/ir/src/verifier.rs
  - crates/compiler/src/codegen.rs
  - crates/runtime/tests/ir_v09_runtime.rs
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-008
source_initiative: INI-030
affected_modules:
  - crates/ir
  - crates/compiler
  - crates/runtime
---

# WI-029 — Semantic IR `v0.9` Experimental String Predicates (`ADR-017`)

## Acceptance Criteria

- [x] **AC-01 (`--experimental` gate):** `"ir_version": "0.9"` exige `--experimental` y devuelve `E_EXPERIMENTAL_IR_VERSION` sin opt-in.
- [x] **AC-02 (Operadores `string`):** `string.is_empty`, `string.starts_with` y `string.contains` verificados tipadamente en `crates/ir/src/verifier.rs` y compilados sin asignaciones en `crates/compiler/src/codegen.rs`.
- [x] **AC-03 (Fuel & E2E):** `crates/runtime/tests/ir_v09_runtime.rs` (2/2) verifica todos los casos frontera y `FuelExhausted` determinista en escaneo de cadena larga.
- [x] **AC-04 (`ADR-017`):** Documentado en `knowledge/tech/decisions/ADR-017-semantic-ir-v09-operaciones-string.md` e inventario actualizado.
