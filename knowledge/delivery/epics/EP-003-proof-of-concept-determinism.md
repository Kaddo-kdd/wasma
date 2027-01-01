---
type: epic
id: EP-003
title: Autonomous Runtime Engine & Acceptance Regression
status: completed
plan: PLAN-001
milestone: M3
outcome: >-
  Materializar el motor de ejecución autónomo basado en Wasmtime con
  tipificación de errores, controles deny-by-default, línea base inicial de
  latencia, resolver de dependencias y el executor declarativo de pruebas de
  aceptación YAML.
depends_on:
  - EP-002
success_criteria:
  - >-
    Motor de ejecución crates/runtime (wasma-runtime) autónomo, sin dependencias
    de compilador ni LLM (auditado por lint CI de ADR-002).
  - >-
    Propagación de errores tipados fail-explicit (RuntimeError) y controles
    deny-by-default pre-instantiate a tres niveles verificados.
  - >-
    Línea base técnica de latencia inicial (cold start, warm invocation,
    cache-hit) publicada en documentación técnica.
  - >-
    Resolver de componentes content-addressed con capacidad de limpieza de caché
    (reset()) implementado.
  - >-
    Executor de aceptación YAML operativo y cierre técnico de M3 alcanzado bajo
    la matriz de equivalencia POC (0 exactas, 6 parciales, 4 aplazadas).
outcome_verifications:
  - criterion: >-
      Motor de ejecución crates/runtime (wasma-runtime) autónomo, sin
      dependencias de compilador ni LLM (auditado por lint CI de ADR-002).
    status: passed
    evidence: >-
      wasma-runtime has zero compiler or LLM dependencies; verified by CI
      boundary checks (ADR-002).
    reference: crates/runtime/Cargo.toml
    verified_at: '2027-01-01'
    verified_by: CI ADR-002 check
  - criterion: >-
      Propagación de errores tipados fail-explicit (RuntimeError) y controles
      deny-by-default pre-instantiate a tres niveles verificados.
    status: passed
    evidence: >-
      Typed RuntimeError and three-level pre-instantiate deny-by-default
      HostPolicy verified in crates/runtime.
    reference: crates/runtime/src/lib.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
  - criterion: >-
      Línea base técnica de latencia inicial (cold start, warm invocation,
      cache-hit) publicada en documentación técnica.
    status: passed
    evidence: Latency baselines published under docs/benchmarks/ and knowledge/tech/.
    reference: docs/benchmarks/
    verified_at: '2027-01-01'
    verified_by: docs audit
  - criterion: >-
      Resolver de componentes content-addressed con capacidad de limpieza de
      caché (reset()) implementado.
    status: passed
    evidence: >-
      Content-addressed component resolver with reset() cache invalidation
      implemented and tested in crates/runtime.
    reference: crates/runtime/src/
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
  - criterion: >-
      Executor de aceptación YAML operativo y cierre técnico de M3 alcanzado
      bajo la matriz de equivalencia POC (0 exactas, 6 parciales, 4 aplazadas).
    status: passed
    evidence: >-
      YAML acceptance test runner operational in wasma test with M3 equivalence
      matrix closed (9/9 WIs completed).
    reference: crates/cli/src/commands/test.rs
    verified_at: '2027-01-01'
    verified_by: cargo test --workspace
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

# EP-003: Autonomous Runtime Engine & Acceptance Regression

Extracción e implementación del motor de ejecución runtime autónomo desacoplado de compiladores y LLMs, garantizando contención estricta deny-by-default, gestión tipada de errores del anfitrión, medición inicial de latencia y verificación regresiva mediante suites declarativas YAML.
