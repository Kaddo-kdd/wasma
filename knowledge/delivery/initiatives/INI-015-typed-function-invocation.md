---
type: initiative
id: INI-015
title: Typed Function Invocation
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
    title: Contract-Aware Argument Parsing
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Conversión de argumentos CLI consciente de los tipos declarados en el
      contrato WIT del componente (Pareto #3, P1).
    notes: >-
      GAP-05. Resolver función desde contrato, validar cantidad/orden, manejar
      negativos y escalares soportados preservando compatibilidad.
    materialized_as: WI-007
horizon: Q1 2027 · Weeks 2-3
priority: high
epic: EP-011
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Structured JSON Function Invocation
    reason: Consolidated into WI-007 and delivered in commit a7c41a1 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Complex Argument Support Feasibility
    reason: Consolidated into WI-007 and delivered in commit a7c41a1 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Typed Invocation Regression Tests
    reason: Consolidated into WI-007 and delivered in commit a7c41a1 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-005
    title: Function Invocation Documentation
    reason: Consolidated into WI-007 and delivered in commits 7ad26a2 and b4d027f.
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      wasma run resolves parameter types from component contracts and supports
      negative numbers and --args-json (array or named object).
    status: passed
    evidence: >-
      Implemented contract-aware argument parsing, allow_negative_numbers=true,
      and --args-json in crates/cli/src/commands/run.rs (commit a7c41a1);
      shipped in Wasma v0.3.0.
    reference: commit a7c41a1
    method: automated
    verified_at: '2026-12-31'
  - criterion: >-
      Typed invocation regression tests pass in
      crates/cli/tests/typed_invocation.rs and release CI.
    status: passed
    evidence: >-
      All regression tests in crates/cli/tests/typed_invocation.rs pass in cargo
      test --workspace --all-targets and Wasma v0.3.0 release CI (run
      53043716645).
    reference: 'commit a7c41a1, CI 53043716645'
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

# Typed Function Invocation

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] wasma run resolves parameter types from component contracts and supports negative numbers and --args-json (array or named object).
- [ ] Typed invocation regression tests pass in crates/cli/tests/typed_invocation.rs and release CI.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
