---
type: chore
id: WI-019
title: Cross-Agent Evaluation Protocol
knowledge_level: K3
status: completed
completed_at: '2026-12-31'
phase: now
initiative: INI-020
domains: []
code: []
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-020
affected_modules: []
---

# Cross-Agent Evaluation Protocol

> Materialized from Initiative INI-020, candidate WI-CANDIDATE-001.

## Problem

_Expected value:_ Protocolo reproducible para evaluar el flujo autónomo en múltiples agentes (Claude Code, Codex, OpenCode, Antigravity) (P1).

## Acceptance Criteria

- [x] Evaluated 3 distinct AI agents independently against shipping-fee-independent.yaml: Antigravity (10/10), Claude Code 2.1.104 (10/10), and OpenAI Codex v0.180.0 (10/10), 0 repairs, 0 fabricated results.

## Out of scope

_Not included in this Work Item._

## Validation

Verified independently via wasma test and wasma profile on all 3 artifacts and documented in docs/agent-evaluation/compatibility-report.md.

## Learning

_What did we learn? Update after completion._
