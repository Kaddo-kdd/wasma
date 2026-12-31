---
type: initiative
id: INI-012
title: Functional Correctness
status: completed
knowledge_level: K2
domains:
  - Semantic IR & Verification
  - Examples
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Discount Calculator Numeric Boundary Hardening
    type: bugfix
    suggested_knowledge_level: K3
    expected_value: >-
      Reproducir y corregir el desbordamiento i32 en subtotal_cents *
      discount_pct en examples/specification-to-wasm sin debilitar pruebas.
    notes: >-
      P0 · GAP-03 verificado (overflow i32 cuando subtotal_cents > 107_374_182
      con 20%).
    materialized_as: WI-006
horizon: Q1 2027 · Week 1
priority: high
epic: EP-010
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Arithmetic Overflow Behavior Validation
    reason: Consolidated into WI-006 and delivered in commit a5b3e10.
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Reference Examples Regression Expansion
    reason: Consolidated into WI-006 and delivered in commit a5b3e10.
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Reference business-rules regression suite passes all expanded boundary
      cases (26/26 passing).
    status: passed
    evidence: >-
      Expanded and verified 26/26 acceptance tests in examples/business-rules/
      in commit a5b3e10.
    reference: commit a5b3e10
    method: automated
    verified_at: '2026-12-31'
  - criterion: >-
      discount-calculator avoids intermediate i32 overflow on boundary values
      without weakening existing tests (16/16 passing).
    status: passed
    evidence: >-
      Fixed intermediate i32 overflow in
      examples/specification-to-wasm/generated/specification.json (commit
      a5b3e10) and verified 16/16 acceptance tests passing with wasma test.
    reference: commit a5b3e10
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

# Functional Correctness

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] discount-calculator avoids intermediate i32 overflow on boundary values without weakening existing tests (16/16 passing).
- [ ] Reference business-rules regression suite passes all expanded boundary cases (26/26 passing).

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
