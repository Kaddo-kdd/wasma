---
type: initiative
id: INI-010
title: Release Governance & Versioning
status: completed
knowledge_level: K2
domains:
  - Governance & Release
  - Distribution
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Release Governance & Versioning Reconciliation
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Reconciliar versiones Cargo/CLI/web/GitHub Releases y el estado formal de
      AN-075 y AN-076 sin publicación no autorizada.
    notes: >-
      P0 · Pareto #1 · Reconcilia AN-076 (draft) y desalineación Cargo 0.1.0 vs
      web 0.2.0 vs releases v0.1.0/v0.2.0.
    materialized_as: WI-004
horizon: Q1 2027 · Week 1
priority: high
epic: EP-010
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Release Artifact Inventory Audit
    reason: >-
      Consolidated into WI-004 and delivered in commits a5b3e10, e56ba50, and
      Wasma v0.3.0.
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Release Signing Readiness
    reason: >-
      Consolidated into WI-004 and delivered in commits a5b3e10, e56ba50, and
      Wasma v0.3.0.
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Installation and Release Smoke Tests
    reason: >-
      Consolidated into WI-004 and delivered in commits a5b3e10, e56ba50, and
      Wasma v0.3.0.
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      Release governance policy and artifact inventory are documented in
      knowledge/tech/release-governance.md.
    status: passed
    evidence: >-
      Published knowledge/tech/release-governance.md in commit a5b3e10
      documenting artifact inventory, signing readiness, and publication gates.
    reference: commit a5b3e10
    method: automated
    verified_at: '2026-12-31'
  - criterion: >-
      Workspace, CLI, website, and GitHub Release versions are reconciled at
      v0.3.0 with SHA-256 integrity manifests.
    status: passed
    evidence: >-
      Bumped workspace/CLI/website to 0.3.0 (commits e56ba50, 9b1d3dc) and
      published Wasma v0.3.0 with 7 native installers and INSTALLER_SHA256SUMS
      (CI run 53043716645).
    reference: 'commit e56ba50, release v0.3.0'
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

# Release Governance & Versioning

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] Release governance policy and artifact inventory are documented in knowledge/tech/release-governance.md.
- [ ] Workspace, CLI, website, and GitHub Release versions are reconciled at v0.3.0 with SHA-256 integrity manifests.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
