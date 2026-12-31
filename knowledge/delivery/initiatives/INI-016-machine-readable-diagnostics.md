---
type: initiative
id: INI-016
title: Machine-Readable Diagnostics
status: completed
knowledge_level: K2
domains:
  - CLI
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: CLI Diagnostic Contract
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Contrato estructurado de diagnósticos CLI con operation, success,
      error_code, category, artifact, function y metadata (P1).
    notes: >-
      Base para consumo por agentes de IA y herramientas de automatización;
      compatible hacia atrás con --format json.
    materialized_as: WI-008
horizon: Q1 2027 · Weeks 2-3
priority: high
epic: EP-011
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Structured Error Categories
    reason: Consolidated into WI-008 and delivered in commit 7ad26a2 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Machine-Readable Output Consistency
    reason: Consolidated into WI-008 and delivered in commit 7ad26a2 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Diagnostic Schema Versioning
    reason: Consolidated into WI-008 and delivered in commit 7ad26a2 (Wasma v0.3.0).
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      CLI emits structured JSON diagnostics with ErrorCategory, error code, and
      exit code while preserving backward compatibility.
    status: passed
    evidence: >-
      Implemented CliDiagnostic and ErrorCategory in crates/cli/src/output.rs
      (commit 7ad26a2); verified across CLI tests and shipped in Wasma v0.3.0.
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

# Machine-Readable Diagnostics

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] CLI emits structured JSON diagnostics with ErrorCategory, error code, and exit code while preserving backward compatibility.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
