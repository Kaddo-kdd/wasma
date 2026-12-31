---
type: feature
id: WI-008
title: CLI Diagnostic Contract
knowledge_level: K3
status: completed
completed_at: '2026-12-31'
phase: now
initiative: INI-016
domains: []
code: []
created_at: '2026-12-31'
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-016
affected_modules: []
---

# CLI Diagnostic Contract

> Materialized from Initiative INI-016, candidate WI-CANDIDATE-001.

## Problem

_Expected value:_ Contrato estructurado de diagnósticos CLI con operation, success, error_code, category, artifact, function y metadata (P1).

## Acceptance Criteria

- [x] Implemented structured CliDiagnostic and ErrorCategory contract in crates/cli/src/output.rs across CLI subcommands with --format json; shipped in Wasma v0.3.0.

## Out of scope

_Not included in this Work Item._

## Validation

Verified in commit(s) `7ad26a2`: Implemented structured CliDiagnostic and ErrorCategory contract in crates/cli/src/output.rs across CLI subcommands with --format json; shipped in Wasma v0.3.0.

## Learning

_What did we learn? Update after completion._
