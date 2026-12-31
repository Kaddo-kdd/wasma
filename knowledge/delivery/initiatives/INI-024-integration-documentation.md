---
type: initiative
id: INI-024
title: Integration Documentation
status: completed
knowledge_level: K2
domains:
  - Application Integration
  - Documentation
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Application Integration Reference Example
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Ejemplo reproducible end-to-end de integración de un componente Wasma en
      una aplicación convencional (P2).
    notes: >-
      Reutilizar ejemplo Rust embebido existente y sumar el ejemplo JS/TS
      validado en INI-022.
    materialized_as: WI-015
horizon: Q1 2027 · Weeks 5-7
priority: medium
epic: EP-013
removed_candidates:
  - id: WI-CANDIDATE-002
    title: JavaScript and TypeScript Integration Guide
    reason: >-
      Consolidated into WI-015 and delivered in commit 47b4ced
      (/docs/examples/node-ts/).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Runtime Integration Documentation
    reason: >-
      Consolidated into WI-015 and delivered in commit 47b4ced
      (/docs/examples/node-ts/).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Integration CI Smoke Tests
    reason: >-
      Consolidated into WI-015 and delivered in commit 47b4ced
      (website/scripts/test-docs.mjs).
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Application integration documentation (/docs/examples/node-ts/) is
      published and validated by CI smoke tests in
      website/scripts/test-docs.mjs.
    status: passed
    evidence: >-
      Published website/src/content/docs/docs/examples/node-ts.md and CI smoke
      test in website/scripts/test-docs.mjs (commit 47b4ced); Website CI green.
    reference: commit 47b4ced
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

# Integration Documentation

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] Application integration documentation (/docs/examples/node-ts/) is published and validated by CI smoke tests in website/scripts/test-docs.mjs.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
