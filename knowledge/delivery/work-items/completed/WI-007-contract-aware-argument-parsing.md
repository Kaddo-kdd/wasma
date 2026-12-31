---
type: feature
id: WI-007
title: Contract-Aware Argument Parsing
knowledge_level: K3
status: completed
completed_at: '2026-12-31'
phase: now
initiative: INI-015
domains: []
code: []
created_at: '2026-12-31'
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-015
affected_modules: []
---

# Contract-Aware Argument Parsing

> Materialized from Initiative INI-015, candidate WI-CANDIDATE-001.

## Problem

_Expected value:_ Conversión de argumentos CLI consciente de los tipos declarados en el contrato WIT del componente (Pareto #3, P1).

## Acceptance Criteria

- [x] Implemented contract-aware argument parsing, allow_negative_numbers=true, and --args-json (array or named object) in crates/cli/src/commands/run.rs with regression tests in crates/cli/tests/typed_invocation.rs; shipped in Wasma v0.3.0.

## Out of scope

_Not included in this Work Item._

## Validation

Verified in commit(s) `a7c41a1`: Implemented contract-aware argument parsing, allow_negative_numbers=true, and --args-json (array or named object) in crates/cli/src/commands/run.rs with regression tests in crates/cli/tests/typed_invocation.rs; shipped in Wasma v0.3.0.

## Learning

_What did we learn? Update after completion._
