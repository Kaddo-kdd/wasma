---
type: initiative
id: INI-046
title: Application Observability
status: completed
knowledge_level: K2
domains:
  - observability
  - runtime
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M4 (2-3 weeks)
priority: P1
epic: EP-020
candidates:
  - id: WI-CANDIDATE-001
    title: "Structured Application Execution Report"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Emitir reporte JSON estructurado de ejecución a nivel de aplicación."
  - id: WI-CANDIDATE-002
    title: "Per-Component Fuel Attribution"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Atribuir consumo de fuel a cada componente participante en una invocación."
  - id: WI-CANDIDATE-003
    title: "Capability Usage Reporting"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Registrar conteos y cuotas consumidas por cada capacidad externa."
  - id: WI-CANDIDATE-004
    title: "Application Error Attribution"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Identificar componente origen, contrato y categoría del fallo."
  - id: WI-CANDIDATE-005
    title: "Structured Logging and Correlation"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Trazas estructuradas con correlation ID sin exponer secretos."
  - id: WI-CANDIDATE-006
    title: "Application Performance Baseline"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Medir latencia y overhead de composición y adaptadores WASI."
---

# Application Observability

## Goal

Proporcionar observabilidad estructurada del comportamiento, fuel, capacidades y errores por componente.

## Scope

Reporte estructurado de ejecución de aplicación, atribución de fuel por componente, uso de capacidades, atribución de errores, logging estructurado con correlación y baseline de rendimiento.

## Dependencies

INI-044, INI-035.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): Structured Application Execution Report — Emitir reporte JSON estructurado de ejecución a nivel de aplicación.
- **WI-CANDIDATE-002** (`feature` / `K2`): Per-Component Fuel Attribution — Atribuir consumo de fuel a cada componente participante en una invocación.
- **WI-CANDIDATE-003** (`feature` / `K2`): Capability Usage Reporting — Registrar conteos y cuotas consumidas por cada capacidad externa.
- **WI-CANDIDATE-004** (`feature` / `K2`): Application Error Attribution — Identificar componente origen, contrato y categoría del fallo.
- **WI-CANDIDATE-005** (`feature` / `K2`): Structured Logging and Correlation — Trazas estructuradas con correlation ID sin exponer secretos.
- **WI-CANDIDATE-006** (`chore` / `K2`): Application Performance Baseline — Medir latencia y overhead de composición y adaptadores WASI.
