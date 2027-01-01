---
type: initiative
id: INI-030
title: Existing Scope Reconciliation
status: in-progress
knowledge_level: K2
domains:
  - semantic-ir
  - governance
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M0 (1 week)
priority: P0
epic: EP-015
candidates:
  - id: WI-CANDIDATE-001
    title: Audit WI-021 Implementation and Evidence
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Verificar evidencia de cierre de WI-021 (IR-P1..IR-P5) y release v0.4.0
      sin reabrir alcance completado.
  - id: WI-CANDIDATE-002
    title: Reconcile IR-P1..IR-P5 and Architectural Decisions
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Confirmar consistencia entre ADR-010/011/012, inventario del IR y tests
      del workspace.
  - id: WI-CANDIDATE-003
    title: Reconcile Product Capabilities and Technical State
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Sincronizar estado técnico del producto y preservar INI-013 e INI-026 sin
      duplicarlas.
  - id: WI-CANDIDATE-004
    title: Define Application Requirements to Semantic IR Traceability Matrix
    type: docs
    suggested_knowledge_level: K2
    expected_value: >-
      Mapear requisitos de aplicaciones CLI y HTTP a capacidades actuales y
      futuras del Semantic IR.
    materialized_as: WI-022
  - id: WI-CANDIDATE-005
    title: Application-Driven Semantic IR Gap Analysis
    type: spike
    suggested_knowledge_level: K2
    expected_value: >-
      Cross-cutting IR (reconciliado con WI-021): identificar brechas reales del
      IR derivadas de spikes CLI/HTTP.
  - id: WI-CANDIDATE-006
    title: WIT Resource Semantics and Ownership
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Cross-cutting IR: diseñar semántica de recursos WIT, ownership, borrowing
      y ciclo de vida de handles.
  - id: WI-CANDIDATE-007
    title: Capability Invocation Semantic Model
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Cross-cutting IR: modelar invocación de capacidades externas, efectos y
      manejo tipado de errores.
  - id: WI-CANDIDATE-008
    title: Structured Application Data and Serialization
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Cross-cutting IR: evaluar strings extendidos, listas de
      strings/bytes/compuestos, enums/variantes y tipos anidados.
    materialized_as: WI-029
  - id: WI-CANDIDATE-009
    title: Bounded Stream Semantics
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Cross-cutting IR: especificar operaciones acotadas sobre streams e
      iteraciones controladas.
  - id: WI-CANDIDATE-010
    title: Application Error and Effect Diagnostics
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Cross-cutting IR: extender diagnósticos estructurados para errores de
      capacidades y efectos.
  - id: WI-CANDIDATE-011
    title: Experimental IR Application Compatibility Suite
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Cross-cutting IR: suite regresiva de compatibilidad entre versiones del IR
      y aplicaciones.
---

# Existing Scope Reconciliation

## Goal

Reconciliar el estado del Semantic IR (WI-021 / v0.4.0), runtime, compilador, CLI, pruebas y conocimiento administrado por Kaddo sin duplicar trabajo ya entregado.

## Scope

Auditoría de WI-021 (IR-P1..IR-P5), reconciliación de capacidades estables/experimentales, matriz de trazabilidad entre requisitos de aplicaciones y Semantic IR, y gestión de candidatos transversales del IR impulsados por aplicaciones.

## Dependencies

PLAN-001, PLAN-002, WI-020, WI-021, ADR-010, ADR-011, ADR-012.

## Work Item Candidates

- **WI-CANDIDATE-001** (`chore` / `K2`): Audit WI-021 Implementation and Evidence — Verificar evidencia de cierre de WI-021 (IR-P1..IR-P5) y release v0.4.0 sin reabrir alcance completado.
- **WI-CANDIDATE-002** (`chore` / `K2`): Reconcile IR-P1..IR-P5 and Architectural Decisions — Confirmar consistencia entre ADR-010/011/012, inventario del IR y tests del workspace.
- **WI-CANDIDATE-003** (`chore` / `K2`): Reconcile Product Capabilities and Technical State — Sincronizar estado técnico del producto y preservar INI-013 e INI-026 sin duplicarlas.
- **WI-CANDIDATE-004** (`docs` / `K2`): Define Application Requirements to Semantic IR Traceability Matrix — Mapear requisitos de aplicaciones CLI y HTTP a capacidades actuales y futuras del Semantic IR.
- **WI-CANDIDATE-005** (`spike` / `K2`): Application-Driven Semantic IR Gap Analysis — Cross-cutting IR (reconciliado con WI-021): identificar brechas reales del IR derivadas de spikes CLI/HTTP.
- **WI-CANDIDATE-006** (`spike` / `K3`): WIT Resource Semantics and Ownership — Cross-cutting IR: diseñar semántica de recursos WIT, ownership, borrowing y ciclo de vida de handles.
- **WI-CANDIDATE-007** (`spike` / `K3`): Capability Invocation Semantic Model — Cross-cutting IR: modelar invocación de capacidades externas, efectos y manejo tipado de errores.
- **WI-CANDIDATE-008** (`feature` / `K2`): Structured Application Data and Serialization — Cross-cutting IR: evaluar strings extendidos, listas de strings/bytes/compuestos, enums/variantes y tipos anidados.
- **WI-CANDIDATE-009** (`spike` / `K3`): Bounded Stream Semantics — Cross-cutting IR: especificar operaciones acotadas sobre streams e iteraciones controladas.
- **WI-CANDIDATE-010** (`feature` / `K2`): Application Error and Effect Diagnostics — Cross-cutting IR: extender diagnósticos estructurados para errores de capacidades y efectos.
- **WI-CANDIDATE-011** (`chore` / `K2`): Experimental IR Application Compatibility Suite — Cross-cutting IR: suite regresiva de compatibilidad entre versiones del IR y aplicaciones.
