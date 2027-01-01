---
type: epic
id: EP-007
title: 'Console I/O, Authorized WASI & IR v0.6 String Extensions'
status: completed
plan: PLAN-001
milestone: M7
outcome: >-
  Habilitar capacidades de I/O autorizadas mediante un adaptador en memoria WASI
  Preview 2 gobernado por políticas, extender Semantic IR a v0.6 para soportar
  cadenas de texto y tipos de error, y enriquecer el executor YAML con stubs de
  consola.
depends_on:
  - EP-006
success_criteria:
  - >-
    Adaptador WASI Preview 2 (wasi:cli/stdio) determinista en memoria con
    autorización granular bajo principio Requested ∩ Granted.
  - >-
    Extensión experimental de Semantic IR a v0.6 incorporando tipos string y
    result<T, E> bajo flag --experimental sin romper v0.5.
  - >-
    Executor YAML enriquecido con stubs deterministas de consola (stdin, stdout,
    stderr) y soporte de tipos v0.6.
  - >-
    Soporte de componentes y binarios reales compilados a wasm32-wasip2 bajo
    política deny-by-default.
outcome_verifications:
  - criterion: >-
      Adaptador WASI Preview 2 (wasi:cli/stdio) determinista en memoria con
      autorización granular bajo principio Requested ∩ Granted.
    status: passed
    evidence: >-
      In-memory deterministic WASI Preview 2 stdio adapter with Requested ∩
      Granted policy verified in crates/runtime/src/wasi.rs.
    reference: crates/runtime/src/wasi.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-runtime
  - criterion: >-
      Extensión experimental de Semantic IR a v0.6 incorporando tipos string y
      result<T, E> bajo flag --experimental sin romper v0.5.
    status: passed
    evidence: >-
      Semantic IR v0.6 string and result<T, E> extensions implemented (and
      subsequently promoted to stable in WI-021 / ADR-012) without breaking
      v0.5.
    reference: crates/ir/schemas/ir.schema.v0.6.json
    verified_at: '2027-01-01'
    verified_by: cargo test --workspace
  - criterion: >-
      Executor YAML enriquecido con stubs deterministas de consola (stdin,
      stdout, stderr) y soporte de tipos v0.6.
    status: passed
    evidence: >-
      YAML test runner supports deterministic stdin/stdout/stderr console stubs
      and v0.6 string/result types.
    reference: crates/cli/src/commands/test.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
  - criterion: >-
      Soporte de componentes y binarios reales compilados a wasm32-wasip2 bajo
      política deny-by-default.
    status: passed
    evidence: >-
      Real wasm32-wasip2 components executed under deny-by-default policy
      verified in runtime and wasma exec tests.
    reference: crates/cli/src/commands/exec.rs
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

# EP-007: Console I/O, Authorized WASI & IR v0.6 String Extensions

Incorporación controlada de entrada y salida estándar conforme a la especificación WASI Preview 2, expandiendo el sistema de tipos de Semantic IR para el manejo de cadenas y errores sin comprometer el determinismo, bajo estricta autorización de flujos por el host.
