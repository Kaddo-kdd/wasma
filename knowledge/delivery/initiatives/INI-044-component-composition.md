---
type: initiative
id: INI-044
title: Component Composition
status: completed
knowledge_level: K2
domains:
  - composition
  - compiler
  - wit
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M4 (2-3 weeks)
priority: P1
epic: EP-020
candidates:
  - id: WI-CANDIDATE-001
    title: "Component Composition Architecture ADR"
    type: docs
    suggested_knowledge_level: K3
    expected_value: "Evaluar herramientas estándar del ecosistema (wac/wasm-tools compose) antes de código propio."
  - id: WI-CANDIDATE-002
    title: "Component Import and Export Compatibility"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Rechazar contratos WIT incompatibles antes de ensamblar o ejecutar."
  - id: WI-CANDIDATE-003
    title: "Declarative Component Dependency Graph"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Declarar conexiones entre componentes en el manifiesto sin ciclos."
  - id: WI-CANDIDATE-004
    title: "Component Resolution and Integrity Lock"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Fijar versiones y hashes SHA-256 de todos los componentes ensamblados."
  - id: WI-CANDIDATE-005
    title: "Composition Build Pipeline"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Generar componente o bundle compuesto reproducible."
  - id: WI-CANDIDATE-006
    title: "Component Replacement Compatibility Tests"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Demostrar sustitución controlada de un componente compatible y reutilización entre CLI y HTTP."
---

# Component Composition

## Goal

Diseñar e implementar la composición de múltiples componentes independientes mediante contratos WIT.

## Scope

ADR de composición, verificación de compatibilidad imports/exports, grafo declarativo de dependencias, resolución/lock de integridad, pipeline de composición y pruebas de reemplazo.

## Dependencies

M1 (INI-032..INI-033), M2/M3.

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K3`): Component Composition Architecture ADR — Evaluar herramientas estándar del ecosistema (wac/wasm-tools compose) antes de código propio.
- **WI-CANDIDATE-002** (`feature` / `K2`): Component Import and Export Compatibility — Rechazar contratos WIT incompatibles antes de ensamblar o ejecutar.
- **WI-CANDIDATE-003** (`feature` / `K2`): Declarative Component Dependency Graph — Declarar conexiones entre componentes en el manifiesto sin ciclos.
- **WI-CANDIDATE-004** (`feature` / `K2`): Component Resolution and Integrity Lock — Fijar versiones y hashes SHA-256 de todos los componentes ensamblados.
- **WI-CANDIDATE-005** (`feature` / `K2`): Composition Build Pipeline — Generar componente o bundle compuesto reproducible.
- **WI-CANDIDATE-006** (`chore` / `K2`): Component Replacement Compatibility Tests — Demostrar sustitución controlada de un componente compatible y reutilización entre CLI y HTTP.
