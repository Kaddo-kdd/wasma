---
type: initiative
id: INI-017
title: Function Fuel Profiling
status: in-progress
knowledge_level: K2
domains:
  - CLI
  - Runtime & Memory
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Function Fuel Estimation Contract
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Definición del contrato de estimación de fuel por función y decisión entre
      extender run o crear subcomando profile (P2).
    notes: >-
      GAP-07. Documentar límites de estimación empírica vs garantías formales y
      preservar presupuestos autorizados.
  - id: WI-CANDIDATE-002
    title: Execution Fuel Profile Report
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Reporte estructurado de perfilado de fuel comparando escenarios
      representativos y reportando máximo observado + margen (P2).
    notes: >-
      Registra fuel consumido por escenario, detecta FuelExhausted y aplica
      margen configurable.
  - id: WI-CANDIDATE-003
    title: Fuel Budget Validation
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Validación automática de presupuestos de fuel contra escenarios definidos
      con fallos explícitos al superar umbrales (P2).
    notes: >-
      Garantiza que los presupuestos sugeridos sean verificables antes de
      usarlos en producción o CI.
  - id: WI-CANDIDATE-004
    title: Fuel Profiling Documentation
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Documentación de metodología de perfilado de fuel, interpretación de
      reportes y advertencias sobre estimación empírica (P2).
    notes: >-
      Aclara explícitamente que el fuel no equivale a milisegundos, memoria ni
      costo monetario.
  - id: WI-CANDIDATE-005
    title: Agent-Aware Execution Limits
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Guardrails de límites de ejecución para agentes que impiden escalar
      presupuestos de fuel indefinidamente o deshabilitar límites (P2).
    notes: >-
      Alineado con AC-26 y ADR-004: los agentes solo pueden ajustar fuel dentro
      de límites autorizados.
horizon: Q1 2027 · Weeks 2-3
priority: medium
epic: EP-011
---

# Function Fuel Profiling

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

_Observable outcomes that define completion (not just "all Work Items done")._

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
