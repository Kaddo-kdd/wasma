---
type: initiative
id: INI-036
title: Deterministic Capability Testing
status: completed
knowledge_level: K2
domains:
  - testing
  - runtime
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M1 (2 weeks)
priority: P0
epic: EP-017
candidates:
  - id: WI-CANDIDATE-001
    title: "Capability Mock and Stub Specification"
    type: docs
    suggested_knowledge_level: K2
    expected_value: "Definir contrato YAML determinista para stubs y mocks de capacidades externas."
  - id: WI-CANDIDATE-002
    title: "Declarative External Call Assertions"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Permitir verificar orden, argumentos y conteo de llamadas externas en suites YAML."
  - id: WI-CANDIDATE-003
    title: "External Failure Scenario Testing"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Simular timeouts, errores de red/I/O y respuestas inválidas sin dependencias reales."
  - id: WI-CANDIDATE-004
    title: "Capability Denial and Budget Testing"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Verificar en pruebas declarativas el comportamiento ante capacidades denegadas o cuotas agotadas."
---

# Deterministic Capability Testing

## Goal

Ampliar el ejecutor declarativo YAML para simular y verificar interacciones con capacidades externas de forma determinista.

## Scope

Especificación de mocks/stubs de capacidades, aserciones declarativas sobre llamadas externas, simulación de fallos externos y pruebas de denegación/presupuestos.

## Dependencies

INI-034, INI-035, AN-049.

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K2`): Capability Mock and Stub Specification — Definir contrato YAML determinista para stubs y mocks de capacidades externas.
- **WI-CANDIDATE-002** (`feature` / `K2`): Declarative External Call Assertions — Permitir verificar orden, argumentos y conteo de llamadas externas en suites YAML.
- **WI-CANDIDATE-003** (`feature` / `K2`): External Failure Scenario Testing — Simular timeouts, errores de red/I/O y respuestas inválidas sin dependencias reales.
- **WI-CANDIDATE-004** (`feature` / `K2`): Capability Denial and Budget Testing — Verificar en pruebas declarativas el comportamiento ante capacidades denegadas o cuotas agotadas.
