---
type: initiative
id: INI-016
title: Machine-Readable Diagnostics
status: in-progress
knowledge_level: K2
domains:
  - CLI
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: CLI Diagnostic Contract
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Contrato estructurado de diagnósticos CLI con operation, success,
      error_code, category, artifact, function y metadata (P1).
    notes: >-
      Base para consumo por agentes de IA y herramientas de automatización;
      compatible hacia atrás con --format json.
  - id: WI-CANDIDATE-002
    title: Structured Error Categories
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Categorías de error tipadas y códigos estables para fallos de
      verificación, compilación, pruebas e invocación (P1).
    notes: Alineado con ADR-004 (fail-explicit) y códigos de salida consistentes.
  - id: WI-CANDIDATE-003
    title: Machine-Readable Output Consistency
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Consistencia de salida --format json en todos los subcomandos (build,
      verify, test, run, publish, inspect) (P1).
    notes: >-
      Preserva retrocompatibilidad de contratos existentes mientras estandariza
      campos de diagnóstico.
  - id: WI-CANDIDATE-004
    title: Diagnostic Schema Versioning
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Versionamiento formal del esquema de diagnósticos CLI con política de
      compatibilidad y pruebas de contrato (P1).
    notes: >-
      Evita romper agentes o scripts automatizados al evolucionar el formato de
      salida estructurada.
horizon: Q1 2027 · Weeks 2-3
priority: high
epic: EP-011
---

# Machine-Readable Diagnostics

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
