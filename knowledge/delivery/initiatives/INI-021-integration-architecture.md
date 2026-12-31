---
type: initiative
id: INI-021
title: Integration Architecture
status: completed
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
    materialized_as: WI-012
horizon: Q1 2027 · Weeks 5-7
priority: medium
epic: EP-013
removed_candidates:
  - id: WI-CANDIDATE-002
    title: WebAssembly Component Interoperability Evaluation
    reason: Consolidated into WI-012 and delivered in commit 9ef8595 (ADR-009).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Integration Architecture ADR
    reason: Consolidated into WI-012 and delivered in commit 9ef8595 (ADR-009).
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Integration architecture options and security guarantees are formally
      evaluated and recorded in ADR-009.
    status: passed
    evidence: >-
      Published ADR-009 in commit 9ef8595 comparing Rust embedded, N-API, jco,
      and controlled CLI subprocess mechanisms.
    reference: commit 9ef8595
    method: automated
    verified_at: '2026-12-31'
completed_at: '2026-12-31'
completion_decision:
  readiness: READY_TO_COMPLETE
  decided_at: '2026-12-31'
  reasons:
    - >-
      All success criteria are verified and committed scope is delivered. Human
      approval is still required to close.
  decided_by: Julian Dario Luna Patino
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

- [ ] Integration architecture options and security guarantees are formally evaluated and recorded in ADR-009.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
