---
type: initiative
id: INI-018
title: Wasma Agent Context
status: completed
knowledge_level: K2
domains:
  - AI Agent Enablement
  - Documentation
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Canonical Semantic IR Agent Reference
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Referencia canónica versionada de Semantic IR (esquemas JSON, operaciones,
      tipos y limitaciones) para agentes de IA (P1).
    notes: >-
      GAP-06. Evitar que los agentes inventen operaciones de Semantic IR no
      soportadas.
    materialized_as: WI-010
horizon: Q1 2027 · Week 4
priority: high
epic: EP-012
removed_candidates:
  - id: WI-CANDIDATE-002
    title: WIT and Testing Agent Reference
    reason: >-
      Consolidated into WI-010 and delivered in commit 93f350f
      (skills/wasma/references/).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Wasma CLI Machine-Readable Reference
    reason: >-
      Consolidated into WI-010 and delivered in commit 93f350f
      (skills/wasma/references/).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Versioned Agent Context Pack
    reason: >-
      Consolidated into WI-010 and delivered in commit 93f350f
      (skills/wasma/references/).
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Versioned Wasma Agent Context Pack is published in
      skills/wasma/references/ covering Semantic IR, WIT/YAML testing, and CLI
      contracts.
    status: passed
    evidence: >-
      Published versioned Agent Context Pack in skills/wasma/references/ in
      commit 93f350f.
    reference: commit 93f350f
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

# Wasma Agent Context

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] Versioned Wasma Agent Context Pack is published in skills/wasma/references/ covering Semantic IR, WIT/YAML testing, and CLI contracts.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
