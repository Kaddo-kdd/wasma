---
type: epic
id: EP-008
title: Cross-OS Performance Benchmarking & Bounded Concurrency
status: completed
plan: PLAN-001
milestone: M8
outcome: >-
  Caracterizar formalmente el rendimiento del runtime mediante benchmarks
  objetivos y reproducibles en Linux, Windows y macOS, evaluar rigurosamente la
  viabilidad del warm pool y habilitar concurrencia host-side mediante workers
  acotados con backpressure.
depends_on:
  - EP-005
  - EP-007
success_criteria:
  - >-
    Harness de benchmarks formal basado en Criterion con soporte multiplataforma
    y generación reproducible de artefactos en CI.
  - >-
    Línea base pública de rendimiento cross-OS con distribuciones de latencia
    p50/p95/p99 publicada en docs/benchmarks/ para tres sistemas operativos.
  - >-
    Evaluación técnica experimental de warm pool concluida con decisión formal y
    justificada de no-adopción para preservar el aislamiento de Store.
  - >-
    Concurrencia host-side mediante workers acotados de instancia fresca con
    control de backpressure, gestión de fallos y pruebas de saturación.
outcome_verifications:
  - criterion: >-
      Harness de benchmarks formal basado en Criterion con soporte
      multiplataforma y generación reproducible de artefactos en CI.
    status: passed
    evidence: >-
      Criterion benchmark harness implemented in crates/runtime/benches/ with
      cross-OS CI artifact generation.
    reference: crates/runtime/benches/
    verified_at: '2027-01-01'
    verified_by: CI benchmark suite
  - criterion: >-
      Línea base pública de rendimiento cross-OS con distribuciones de latencia
      p50/p95/p99 publicada en docs/benchmarks/ para tres sistemas operativos.
    status: passed
    evidence: >-
      Cross-OS p50/p95/p99 performance baseline published in docs/benchmarks/
      for Linux, Windows, and macOS.
    reference: docs/benchmarks/
    verified_at: '2027-01-01'
    verified_by: docs audit
  - criterion: >-
      Evaluación técnica experimental de warm pool concluida con decisión formal
      y justificada de no-adopción para preservar el aislamiento de Store.
    status: passed
    evidence: >-
      Warm pool spike completed with formal non-adoption decision preserving
      ephemeral Store isolation (ADR-005).
    reference: knowledge/decisions/ADR-005.md
    verified_at: '2027-01-01'
    verified_by: ADR review
  - criterion: >-
      Concurrencia host-side mediante workers acotados de instancia fresca con
      control de backpressure, gestión de fallos y pruebas de saturación.
    status: passed
    evidence: >-
      Bounded fresh-instance host-side worker concurrency with backpressure and
      saturation tests verified in crates/runtime.
    reference: crates/runtime/src/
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

# EP-008: Cross-OS Performance Benchmarking & Bounded Concurrency

Caracterización empírica y optimización controlada del motor de ejecución en múltiples sistemas operativos, consolidando mediciones estadísticas reproducibles de latencia, fundamentando la preservación de instancias frescas frente a modelos de pooling inseguros y habilitando ejecución concurrente acotada en el anfitrión.
