---
type: initiative
id: INI-025
title: Website Positioning & Use Cases
status: completed
knowledge_level: K2
domains:
  - Product & Website
  - Developer Adoption
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: WI-002 Verification and Closure Reconciliation
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Verificación formal de criterios de aceptación y cierre canónico de WI-002
      (ya implementado en commit 3d95a4e) sin duplicar alcance (P1).
    notes: >-
      WI-002 ya entregó posicionamiento 'Build with AI. Verify with contracts.
      Run without AI.', 3 casos de uso con visuales SVG (UseCaseVisual.astro) y
      alineación de README. Solo falta verificar/cerrar en Kaddo.
    materialized_as: WI-016
horizon: Q1 2027 · Weeks 2-8
priority: high
epic: EP-014
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Website Documentation Navigation Improvements
    reason: >-
      Consolidated into WI-016 and delivered in commits 3d95a4e, cc066cd, and
      31f3994.
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Homepage and documentation communicate 'Build with AI. Verify with
      contracts. Run without AI.' and three concrete use cases with visuals and
      CTAs (Website CI green).
    status: passed
    evidence: >-
      Published homepage positioning, 3 use cases with SVG visuals, updated
      8-step diagram, and aligned docs in commits 3d95a4e, cc066cd, and 31f3994;
      Website CI green.
    reference: 'commits 3d95a4e, cc066cd, 31f3994'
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

# Website Positioning & Use Cases

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] Homepage and documentation communicate 'Build with AI. Verify with contracts. Run without AI.' and three concrete use cases with visuals and CTAs (Website CI green).

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
