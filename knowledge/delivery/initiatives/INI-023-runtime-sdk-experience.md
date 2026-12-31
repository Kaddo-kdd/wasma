---
type: initiative
id: INI-023
title: Runtime SDK Experience
status: completed
knowledge_level: K2
domains:
  - Application Integration
  - Runtime & Memory
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Runtime SDK Public Contract Assessment
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluación del contrato público de un Runtime SDK (load, inspect, invoke,
      limits, verify integrity) y necesidad real de SDK (P2).
    notes: >-
      Validar contrato de API pública, versionamiento y alineación con ADR-002 y
      ADR-004.
    materialized_as: WI-014
horizon: Q1 2027 · Weeks 5-7
priority: medium
epic: EP-013
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Typed Invocation API
    reason: >-
      Consolidated into WI-014 and delivered in commit 9ef8595 (ADR-009,
      examples/node-ts-integration/src/wasma-client.ts).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Runtime SDK Distribution Feasibility
    reason: Consolidated into WI-014 and delivered in commit 9ef8595 (ADR-009).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Integration Security Contract
    reason: Consolidated into WI-014 and delivered in commit 9ef8595 (ADR-009).
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Programmatic Runtime SDK public contract, distribution feasibility, and
      security boundaries are assessed and demonstrated in
      examples/node-ts-integration/src/wasma-client.ts.
    status: passed
    evidence: >-
      Documented SDK contract and distribution assessment in ADR-009 and
      implemented typed client wrapper in
      examples/node-ts-integration/src/wasma-client.ts (commit 9ef8595).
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

# Runtime SDK Experience

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] Programmatic Runtime SDK public contract, distribution feasibility, and security boundaries are assessed and demonstrated in examples/node-ts-integration/src/wasma-client.ts.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
