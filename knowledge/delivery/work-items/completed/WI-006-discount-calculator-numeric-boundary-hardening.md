---
type: bugfix
id: WI-006
title: Discount Calculator Numeric Boundary Hardening
knowledge_level: K3
status: completed
completed_at: '2026-12-31'
phase: now
initiative: INI-012
domains: []
code: []
created_at: '2026-12-31'
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-012
affected_modules: []
---

# Discount Calculator Numeric Boundary Hardening

> Materialized from Initiative INI-012, candidate WI-CANDIDATE-001.

## Problem

_Expected value:_ Reproducir y corregir el desbordamiento i32 en subtotal_cents * discount_pct en examples/specification-to-wasm sin debilitar pruebas.

## Acceptance Criteria

- [x] Fixed i32 intermediate overflow in examples/specification-to-wasm/generated/specification.json and expanded regression suites to 16/16 (discount-calculator) and 26/26 (business-rules).

## Out of scope

_Not included in this Work Item._

## Validation

Verified in commit(s) `a5b3e10`: Fixed i32 intermediate overflow in examples/specification-to-wasm/generated/specification.json and expanded regression suites to 16/16 (discount-calculator) and 26/26 (business-rules).

## Learning

_What did we learn? Update after completion._
