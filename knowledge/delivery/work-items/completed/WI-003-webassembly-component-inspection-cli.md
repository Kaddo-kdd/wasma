---
type: feature
id: WI-003
title: WebAssembly Component Inspection CLI
knowledge_level: K3
status: completed
phase: now
initiative: INI-014
domains:
  - CLI
  - Runtime & Memory
code:
  - crates/runtime/src/inspect.rs
  - crates/cli/src/commands/inspect.rs
  - crates/cli/tests/inspect.rs
created_at: '2026-12-31'
completed_at: '2026-12-31'
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-014
affected_modules:
  - runtime
  - cli
---

# WebAssembly Component Inspection CLI

> Materialized from Initiative INI-014, candidate WI-CANDIDATE-001 (encompasses consolidated delivery of WI-CANDIDATE-001..004 in commit `ad188f4` and Wasma `v0.3.0`).

## Problem

Wasma CLI lacked a native static inspection command to discover Core WASM and Component Model imports, exports, interfaces, functions, parameters, and return types without executing guest code.

## Acceptance Criteria

- [x] `wasma inspect <component.wasm>` inspects Core WASM and Component Model artifacts statically without executing guest functions (`crates/runtime/src/inspect.rs`, `crates/cli/src/commands/inspect.rs`).
- [x] `wasma --format json inspect <component.wasm>` outputs deterministic machine-readable metadata (`crates/cli/tests/inspect.rs`).
- [x] Official CLI and execution documentation (`/docs/cli/`, `/docs/execution-and-fuel/`) includes real text and JSON inspection examples (`commits 7ad26a2, b4d027f`).

## Validation

- `cargo test --workspace --all-targets` passed on commit `ad188f4` and `Wasma v0.3.0` multi-platform release CI (run `53043716645`).
- Verified live against `examples/specification-to-wasm/dist/discount-calculator.wasm`.

## Learning

Static inspection via `Component::inspect(&self)` works cleanly across both Core WASM and Component Model without instantiating a guest Store.
