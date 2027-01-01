---
type: epic
id: EP-006
title: 'Deep Runtime Security, Resource Limits & Integrity Verification'
status: completed
plan: PLAN-001
milestone: M6
outcome: >-
  Endurecer la seguridad operativa y el control de recursos del runtime:
  políticas de capabilities manifest-driven, presupuesto de CPU vía fuel,
  contención de memoria con ResourceLimiter, aislamiento multi-tenant y
  verificación de integridad en carga.
depends_on:
  - EP-003
  - EP-005
success_criteria:
  - >-
    Policy loader manifest-driven con control deny-by-default y validación
    estricta de capabilities al cargar componentes.
  - >-
    Contención determinista de CPU vía fuel accounting con recuperación limpia
    de traps en Linux, macOS y Windows MSVC (Wasmtime 29.0.1).
  - >-
    Límites de memoria lineal y tablas gobernados mediante ResourceLimiter con
    tests de agotamiento y contención de blast radius.
  - >-
    Invariante de aislamiento multi-tenant garantizada mediante ciclo de vida de
    Store e instancias limpias por invocación (sin reutilización cruzada).
  - >-
    Subcomando wasma run --verify con validación de hash SHA-256 y verificación
    de firma Minisign en tiempo de carga.
  - >-
    Fixtures de bajo nivel de estrés extremo (recursión profunda, allocación
    masiva y trampas) superados sin caídas de proceso.
outcome_verifications:
  - criterion: >-
      Policy loader manifest-driven con control deny-by-default y validación
      estricta de capabilities al cargar componentes.
    status: passed
    evidence: >-
      Manifest-driven policy loader and deny-by-default HostPolicy capability
      validation implemented and tested in crates/runtime.
    reference: crates/runtime/src/lib.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
  - criterion: >-
      Contención determinista de CPU vía fuel accounting con recuperación limpia
      de traps en Linux, macOS y Windows MSVC (Wasmtime 29.0.1).
    status: passed
    evidence: >-
      Deterministic CPU fuel accounting with clean trap recovery verified across
      Linux, macOS, and Windows CI.
    reference: crates/runtime/tests/
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
  - criterion: >-
      Límites de memoria lineal y tablas gobernados mediante ResourceLimiter con
      tests de agotamiento y contención de blast radius.
    status: passed
    evidence: >-
      Linear memory and table limits enforced via ResourceLimiter with
      exhaustion and blast-radius tests.
    reference: crates/runtime/tests/
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
  - criterion: >-
      Invariante de aislamiento multi-tenant garantizada mediante ciclo de vida
      de Store e instancias limpias por invocación (sin reutilización cruzada).
    status: passed
    evidence: >-
      Per-invocation ephemeral Store isolation enforced per ADR-005 and verified
      by multi-tenant isolation tests.
    reference: crates/runtime/src/lib.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
  - criterion: >-
      Subcomando wasma run --verify con validación de hash SHA-256 y
      verificación de firma Minisign en tiempo de carga.
    status: passed
    evidence: wasma run --verify validates SHA-256 and Minisign signatures at load time.
    reference: crates/cli/src/commands/run.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
  - criterion: >-
      Fixtures de bajo nivel de estrés extremo (recursión profunda, allocación
      masiva y trampas) superados sin caídas de proceso.
    status: passed
    evidence: >-
      Deep recursion, memory exhaustion, and trap stress fixtures pass cleanly
      without host process crash.
    reference: crates/runtime/tests/
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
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

# EP-006: Deep Runtime Security, Resource Limits & Integrity Verification

Fortalecimiento de las defensas y gobernanza de ejecución en producción, introduciendo contención cuantitativa de CPU y memoria, políticas granulares de capacidades de host por manifiesto, garantías de aislamiento estricto entre inquilinos y comprobación criptográfica previa a la instanciación.
