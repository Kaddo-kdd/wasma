---
type: initiative
id: INI-045
title: Application-Level Testing
status: completed
knowledge_level: K2
domains:
  - testing
  - composition
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M4 (2-3 weeks)
priority: P1
epic: EP-020
candidates:
  - id: WI-CANDIDATE-001
    title: "Application Integration Test Schema"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Definir formato YAML de pruebas end-to-end para aplicaciones compuestas."
  - id: WI-CANDIDATE-002
    title: "Multi-Component Test Runner"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Ejecutar suites de aceptación contra grafos de componentes ensamblados."
  - id: WI-CANDIDATE-003
    title: "Capability Mock Injection"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Inyectar mocks deterministas de capacidades en pruebas de aplicación."
  - id: WI-CANDIDATE-004
    title: "Component Interaction Assertions"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Verificar interacciones contractuales entre componentes internos."
  - id: WI-CANDIDATE-005
    title: "End-to-End Behavioral Verification"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Validar comportamiento observable completo en CLI y HTTP."
  - id: WI-CANDIDATE-006
    title: "Application Regression and Compatibility Tests"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Suite regresiva garantizando compatibilidad con componentes previos."
---

# Application-Level Testing

## Goal

Extender la verificación declarativa desde componentes individuales hacia aplicaciones multi-componente.

## Scope

Esquema de pruebas de integración de aplicaciones, runner multi-componente, inyección de mocks de capacidades, aserciones de interacción y regresión E2E.

## Dependencies

INI-044, INI-036.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): Application Integration Test Schema — Definir formato YAML de pruebas end-to-end para aplicaciones compuestas.
- **WI-CANDIDATE-002** (`feature` / `K2`): Multi-Component Test Runner — Ejecutar suites de aceptación contra grafos de componentes ensamblados.
- **WI-CANDIDATE-003** (`feature` / `K2`): Capability Mock Injection — Inyectar mocks deterministas de capacidades en pruebas de aplicación.
- **WI-CANDIDATE-004** (`feature` / `K2`): Component Interaction Assertions — Verificar interacciones contractuales entre componentes internos.
- **WI-CANDIDATE-005** (`feature` / `K2`): End-to-End Behavioral Verification — Validar comportamiento observable completo en CLI y HTTP.
- **WI-CANDIDATE-006** (`chore` / `K2`): Application Regression and Compatibility Tests — Suite regresiva garantizando compatibilidad con componentes previos.
