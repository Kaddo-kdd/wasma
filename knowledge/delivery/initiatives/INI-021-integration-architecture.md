---
type: initiative
id: INI-021
title: Integration Architecture
status: in-progress
knowledge_level: K2
domains:
  - Application Integration
  - Architecture
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Application Integration Architecture Assessment
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluación comparativa de mecanismos de integración (Rust embebido,
      bindings, adaptadores, jco/Component Model, procesos controlados) (P2).
    notes: >-
      GAP-08. Comparar seguridad, límites de ejecución, rendimiento,
      portabilidad y DX sin asumir que todo runtime preserva garantías de Wasma.
  - id: WI-CANDIDATE-002
    title: WebAssembly Component Interoperability Evaluation
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluación técnica de interoperabilidad de WebAssembly Component Model y
      herramientas WIT en ecosistemas JS/TS (P2).
    notes: >-
      Evaluar jco, N-API/napi-rs con wasmtime embebido y subproceso controlado
      contra garantías de aislamiento y límites.
  - id: WI-CANDIDATE-003
    title: Integration Architecture ADR
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      ADR formal documentando la arquitectura elegida para integración con
      aplicaciones convencionales (JS/TS y otros hosts) (P2).
    notes: >-
      Complementa ADR-001..ADR-008 preservando independencia del runtime y
      límites explícitos de seguridad.
horizon: Q1 2027 · Weeks 5-7
priority: medium
epic: EP-013
---

# Integration Architecture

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
