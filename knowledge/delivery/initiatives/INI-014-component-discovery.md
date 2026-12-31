---
type: initiative
id: INI-014
title: Component Discovery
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
    title: WebAssembly Component Inspection CLI
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Comando nativo wasma inspect <component.wasm> que inspecciona componentes
      sin ejecutar funciones guest (Pareto #2, P1).
    notes: >-
      GAP-04. Debe reportar tipo de artefacto, imports, exports, interfaces,
      funciones, parámetros y tipos sin invocar guest.
    materialized_as: WI-003
horizon: Q1 2027 · Weeks 2-3
priority: high
epic: EP-011
removed_candidates:
  - id: WI-CANDIDATE-002
    title: Component Import and Export Discovery
    reason: Consolidated into WI-003 and delivered in commit ad188f4 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-003
    title: Machine-Readable Component Metadata
    reason: Consolidated into WI-003 and delivered in commit ad188f4 (Wasma v0.3.0).
    removed_at: '2026-12-31'
  - id: WI-CANDIDATE-004
    title: Component Inspection Documentation
    reason: Consolidated into WI-003 and delivered in commits 7ad26a2 and b4d027f.
    removed_at: '2026-12-31'
outcome_verifications:
  - criterion: >-
      `wasma inspect <component.wasm>` inspects Core WASM and Component Model
      artifacts statically without executing guest functions.
    status: passed
    evidence: >-
      Implemented Component::inspect(&self) in crates/runtime/src/inspect.rs and
      CLI handler in crates/cli/src/commands/inspect.rs (commit ad188f4);
      verified by cargo test --workspace --all-targets and shipped in Wasma
      v0.3.0.
    reference: commit ad188f4
    method: automated
    verified_at: '2026-12-31'
  - criterion: >-
      `wasma --format json inspect <component.wasm>` emits deterministic
      machine-readable metadata including imports, exports, functions,
      parameters, and return types.
    status: passed
    evidence: >-
      Verified JSON output schema and deterministic metadata serialization in
      crates/cli/tests/inspect.rs (commit ad188f4) and live execution against
      discount-calculator.wasm.
    reference: commit ad188f4
    method: automated
    verified_at: '2026-12-31'
  - criterion: >-
      Official documentation (`/docs/cli/`, `/docs/execution-and-fuel/`)
      documents `wasma inspect` with real text and JSON examples.
    status: passed
    evidence: >-
      Updated website/src/content/docs/docs/cli.md and
      website/src/content/docs/docs/execution-and-fuel.md in commits 7ad26a2 and
      b4d027f; Website CI green.
    reference: 'commits 7ad26a2, b4d027f'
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

# Component Discovery

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

- [ ] `wasma inspect <component.wasm>` inspects Core WASM and Component Model artifacts statically without executing guest functions.
- [ ] `wasma --format json inspect <component.wasm>` emits deterministic machine-readable metadata including imports, exports, functions, parameters, and return types.
- [ ] Official documentation (`/docs/cli/`, `/docs/execution-and-fuel/`) documents `wasma inspect` with real text and JSON examples.

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
