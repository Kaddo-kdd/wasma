---
type: initiative
id: INI-017
title: Function Fuel Profiling
status: completed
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
    materialized_as: WI-009
horizon: Q1 2027 · Weeks 2-3
priority: medium
epic: EP-011
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Execution Fuel Profile Report
    reason: Consolidated into WI-009 and delivered in commit 7ad26a2 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Fuel Budget Validation
    reason: Consolidated into WI-009 and delivered in commit 7ad26a2 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Fuel Profiling Documentation
    reason: Consolidated into WI-009 and delivered in commit 7ad26a2 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-005
    title: Agent-Aware Execution Limits
    reason: Consolidated into WI-009 and delivered in commit 7ad26a2 (Wasma v0.3.0).
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      wasma profile measures fuel consumption across representative scenarios,
      reports observed maximum + configurable safety margin, and documents
      empirical limits.
    status: passed
    evidence: >-
      Implemented crates/cli/src/commands/profile.rs (commit 7ad26a2), updated
      /docs/execution-and-fuel/, and shipped in Wasma v0.3.0.
    reference: commit 7ad26a2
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

- [ ] wasma profile measures fuel consumption across representative scenarios, reports observed maximum + configurable safety margin, and documents empirical limits.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
