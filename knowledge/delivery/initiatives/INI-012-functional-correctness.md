---
type: initiative
id: INI-012
title: Functional Correctness
status: in-progress
knowledge_level: K2
domains:
  - Semantic IR & Verification
  - Examples
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Discount Calculator Numeric Boundary Hardening
    type: bugfix
    suggested_knowledge_level: K3
    expected_value: >-
      Reproducir y corregir el desbordamiento i32 en subtotal_cents *
      discount_pct en examples/specification-to-wasm sin debilitar pruebas.
    notes: >-
      P0 · GAP-03 verificado (overflow i32 cuando subtotal_cents > 107_374_182
      con 20%).
  - id: WI-CANDIDATE-002
    title: Arithmetic Overflow Behavior Validation
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Establecer y validar la semántica esperada ante overflow aritmético i32
      (valores límite MIN/MAX) en ejemplos y pruebas.
    notes: P0 · Documentar semántica y pruebas de frontera en YAML.
  - id: WI-CANDIDATE-003
    title: Reference Examples Regression Expansion
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Revisar y ampliar pruebas de regresión de frontera en business-rules y
      demás ejemplos oficiales.
    notes: P0 · Cubre examples/specification-to-wasm y examples/business-rules.
horizon: Q1 2027 · Week 1
priority: high
epic: EP-010
---

# Functional Correctness

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

_Observable outcomes that define completion (not just "all Work Items done")._

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
