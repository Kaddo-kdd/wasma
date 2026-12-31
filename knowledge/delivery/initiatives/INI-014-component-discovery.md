---
type: initiative
id: INI-014
title: Component Discovery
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
    title: WebAssembly Component Inspection CLI
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Comando nativo wasma inspect <component.wasm> que inspecciona componentes
      sin ejecutar funciones guest (Pareto #2, P1).
    notes: >-
      GAP-04. Debe reportar tipo de artefacto, imports, exports, interfaces,
      funciones, parámetros y tipos sin invocar guest.
  - id: WI-CANDIDATE-002
    title: Component Import and Export Discovery
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Descubrimiento completo de imports, exports, interfaces, funciones,
      parámetros y tipos de retorno del componente (P1).
    notes: >-
      Soporta Core WASM y WebAssembly Component Model; incluye contratos WIT
      disponibles cuando aplique.
  - id: WI-CANDIDATE-003
    title: Machine-Readable Component Metadata
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Salida JSON versionada y determinista (wasma --format json inspect)
      consumible por agentes y herramientas (P1).
    notes: >-
      Incluye artifact_type, imports, exports, interfaces, functions, params,
      returns y metadata de compatibilidad.
  - id: WI-CANDIDATE-004
    title: Component Inspection Documentation
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Documentación oficial de wasma inspect con ejemplos reales en texto y JSON
      y enlaces desde Getting Started (P1).
    notes: >-
      Actualiza /docs/execution-and-fuel/ eliminando la dependencia obligatoria
      de wasm-tools para inspección básica.
horizon: Q1 2027 · Weeks 2-3
priority: high
epic: EP-011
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

_Observable outcomes that define completion (not just "all Work Items done")._

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
