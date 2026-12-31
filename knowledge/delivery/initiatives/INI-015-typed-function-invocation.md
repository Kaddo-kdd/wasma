---
type: initiative
id: INI-015
title: Typed Function Invocation
status: in-progress
knowledge_level: K2
domains:
  - CLI
  - Runtime & Memory
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Contract-Aware Argument Parsing
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Conversión de argumentos CLI consciente de los tipos declarados en el
      contrato WIT del componente (Pareto #3, P1).
    notes: >-
      GAP-05. Resolver función desde contrato, validar cantidad/orden, manejar
      negativos y escalares soportados preservando compatibilidad.
  - id: WI-CANDIDATE-002
    title: Structured JSON Function Invocation
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Invocación de funciones mediante entrada JSON estructurada para evitar
      ambigüedad posicional o de tipos (P1).
    notes: >-
      Complementa argumentos posicionales sin romper retrocompatibilidad de
      wasma run.
  - id: WI-CANDIDATE-003
    title: Complex Argument Support Feasibility
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluación de factibilidad para argumentos compuestos (records, lists,
      options, variants) en invocación CLI (P2).
    notes: >-
      Determina alcance de tipos compuestos sin introducir complejidad
      especulativa en Semantic IR.
  - id: WI-CANDIDATE-004
    title: Typed Invocation Regression Tests
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Suite de regresión cubriendo invocación tipada posicional, JSON,
      negativos, errores de tipo y retrocompatibilidad (P1).
    notes: 'Cubre Core WASM y WebAssembly Component Model en Linux, macOS y Windows.'
  - id: WI-CANDIDATE-005
    title: Function Invocation Documentation
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Documentación actualizada de invocación tipada posicional y JSON con
      ejemplos de tipos escalares, negativos y errores (P1).
    notes: Actualiza /docs/execution-and-fuel/ y la referencia de comandos CLI.
horizon: Q1 2027 · Weeks 2-3
priority: high
epic: EP-011
---

# Typed Function Invocation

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
