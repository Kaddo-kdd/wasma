---
type: initiative
id: INI-019
title: Wasma Agent Skill
status: completed
knowledge_level: K2
domains:
  - AI Agent Enablement
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Wasma Agent Skill Specification
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Especificación completa de la Wasma Agent Skill independiente del
      proveedor de LLM (Pareto #4, P1).
    notes: >-
      Flujo de 12 pasos con límites configurables de corrección, prohibición de
      fabricar resultados o debilitar pruebas. Sin servidor MCP inicial.
    materialized_as: WI-011
horizon: Q1 2027 · Week 4
priority: high
epic: EP-012
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Agent Skill Implementation
    reason: >-
      Consolidated into WI-011 and delivered in commit 93f350f
      (skills/wasma/SKILL.md).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Agent Skill Distribution
    reason: Consolidated into WI-011 and delivered in commit 93f350f (skills/wasma/).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Agent Skill Documentation
    reason: Consolidated into WI-011 and delivered in commit 93f350f (skills/wasma/).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-005
    title: Skill Version Compatibility
    reason: Consolidated into WI-011 and delivered in commit 93f350f (skills/wasma/).
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Provider-agnostic Wasma Agent Skill (skills/wasma/SKILL.md) documents the
      12-step autonomous workflow and guardrails without vendor lock-in.
    status: passed
    evidence: >-
      Published skills/wasma/SKILL.md in commit 93f350f and validated it
      end-to-end in EVAL-001 (10/10 independent cases, 0 repairs, commit
      47b4ced).
    reference: 'commits 93f350f, 47b4ced'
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

# Wasma Agent Skill

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] Provider-agnostic Wasma Agent Skill (skills/wasma/SKILL.md) documents the 12-step autonomous workflow and guardrails without vendor lock-in.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
