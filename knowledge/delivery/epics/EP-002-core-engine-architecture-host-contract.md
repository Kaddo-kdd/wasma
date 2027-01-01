---
type: epic
id: EP-002
title: Autonomous Semantic IR & Component Compiler
status: completed
plan: PLAN-001
milestone: M2
outcome: >-
  Extraer e implementar el modelo de Semantic IR v0.5, su motor de verificación
  determinista, y el compilador autónomo que transforma especificaciones IR en
  componentes WebAssembly reproducibles con verificación SHA-256.
depends_on:
  - EP-001
success_criteria:
  - >-
    Modelo de datos Semantic IR v0.5 y verificador determinista con diagnósticos
    localizados en crates/ir (wasma-ir).
  - >-
    Suite de regresión histórica de la POC (8 tests originales de irtool)
    reproducida satisfactoriamente.
  - >-
    Compilador determinista crates/compiler (wasma-compiler, IR → WASM
    Component) con cálculo canónico de SHA-256.
  - >-
    Convención normativa de contratos WIT estructurada (public, internal,
    fixtures) sin acoplamiento a contratos implícitos.
  - >-
    Fundamentación técnica del modelo de memoria lineal y ciclo de vida bajo
    Canonical ABI respaldada por la materialización de ADR-005 (con aceptación
    formal pendiente).
outcome_verifications:
  - criterion: >-
      Modelo de datos Semantic IR v0.5 y verificador determinista con
      diagnósticos localizados en crates/ir (wasma-ir).
    status: passed
    evidence: >-
      Implemented and verified in crates/ir (wasma-ir) across v0.1.0..v0.5.0
      with full unit and regression tests.
    reference: crates/ir/src/lib.rs
    verified_at: '2027-01-01'
    verified_by: cargo test --workspace
  - criterion: >-
      Suite de regresión histórica de la POC (8 tests originales de irtool)
      reproducida satisfactoriamente.
    status: passed
    evidence: >-
      All 8 original irtool POC regression tests ported and passing in crates/ir
      and crates/compiler.
    reference: crates/ir/tests/
    verified_at: '2027-01-01'
    verified_by: cargo test --workspace
  - criterion: >-
      Compilador determinista crates/compiler (wasma-compiler, IR → WASM
      Component) con cálculo canónico de SHA-256.
    status: passed
    evidence: >-
      Deterministic IR-to-WASM Component compiler with SHA-256 digest
      calculation verified in crates/compiler.
    reference: crates/compiler/src/lib.rs
    verified_at: '2027-01-01'
    verified_by: cargo test --workspace
  - criterion: >-
      Convención normativa de contratos WIT estructurada (public, internal,
      fixtures) sin acoplamiento a contratos implícitos.
    status: passed
    evidence: >-
      Normative WIT contract hierarchy established under wit/ and verified by
      compiler and runtime tests.
    reference: wit/
    verified_at: '2027-01-01'
    verified_by: workspace audit
  - criterion: >-
      Fundamentación técnica del modelo de memoria lineal y ciclo de vida bajo
      Canonical ABI respaldada por la materialización de ADR-005 (con aceptación
      formal pendiente).
    status: passed
    evidence: >-
      ADR-005 materialized and accepted in knowledge/decisions/ documenting
      linear memory and ephemeral Store lifecycle.
    reference: knowledge/decisions/ADR-005.md
    verified_at: '2027-01-01'
    verified_by: Kaddo ADR audit
completed_at: '2027-01-01'
completion_decision:
  readiness: READY_TO_COMPLETE
  decided_at: '2027-01-01'
  reasons:
    - >-
      All success criteria are verified and committed work is complete. Human
      approval is still required to close.
  decided_by: user-approved
---

# EP-002: Autonomous Semantic IR & Component Compiler

Construcción del núcleo del pipeline de representación intermedia y compilación autónoma, formalizando el modelo de datos de Semantic IR v0.5, las reglas de verificación sin dependencias de runtime y la emisión reproducible de componentes WebAssembly con contratos WIT estandarizados.
