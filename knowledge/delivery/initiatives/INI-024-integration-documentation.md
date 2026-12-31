---
type: initiative
id: INI-024
title: Integration Documentation
status: in-progress
knowledge_level: K2
domains:
  - Application Integration
  - Documentation
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Application Integration Reference Example
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Ejemplo reproducible end-to-end de integración de un componente Wasma en
      una aplicación convencional (P2).
    notes: >-
      Reutilizar ejemplo Rust embebido existente y sumar el ejemplo JS/TS
      validado en INI-022.
  - id: WI-CANDIDATE-002
    title: JavaScript and TypeScript Integration Guide
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Guía técnica de integración JavaScript y TypeScript cubriendo carga,
      invocación, errores, políticas y limitaciones (P2).
    notes: >-
      Alineada con la alternativa decidida en el ADR de INI-021 y la POC de
      INI-022.
  - id: WI-CANDIDATE-003
    title: Runtime Integration Documentation
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Documentación consolidada de integración del runtime (arquitectura, Rust
      embebido, políticas, versionamiento y seguridad) (P2).
    notes: >-
      Integra la documentación existente de runtime con el nuevo ejemplo JS/TS
      sin duplicar contenido.
  - id: WI-CANDIDATE-004
    title: Integration CI Smoke Tests
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Smoke tests en CI que verifican los ejemplos de integración (Rust embebido
      y JS/TS) contra regresiones (P2).
    notes: >-
      Garantiza que los ejemplos documentados permanezcan ejecutables en cada
      release candidate.
horizon: Q1 2027 · Weeks 5-7
priority: medium
epic: EP-013
---

# Integration Documentation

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
