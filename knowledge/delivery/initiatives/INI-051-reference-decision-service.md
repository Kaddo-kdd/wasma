---
type: initiative
id: INI-051
title: Reference Decision Service
status: completed
knowledge_level: K2
domains:
  - examples
  - business-rules
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M6 (2-3 weeks)
priority: P2
epic: EP-022
candidates:
  - id: WI-CANDIDATE-001
    title: "Generic Eligibility Specification"
    type: docs
    suggested_knowledge_level: K2
    expected_value: "Especificación funcional genérica de evaluación de elegibilidad."
  - id: WI-CANDIDATE-002
    title: "Decision Engine Components"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Componentes declarativos deterministas de evaluación de reglas."
  - id: WI-CANDIDATE-003
    title: "External Data Capability Integration"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Consulta HTTP saliente autorizada a fuente de datos externa simulable."
  - id: WI-CANDIDATE-004
    title: "Structured Decisions and Reason Codes"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Salida estructurada auditable con códigos de motivo deterministas."
  - id: WI-CANDIDATE-005
    title: "Decision Service CLI and HTTP Interfaces"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Exposición dual CLI y HTTP sobre el mismo motor de decisiones."
  - id: WI-CANDIDATE-006
    title: "Independent Decision Acceptance Suite"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Suite independiente de aceptación cubriendo casos límite y fallos externos."
---

# Reference Decision Service

## Goal

Construir un servicio genérico de evaluación de decisiones basado en reglas con capacidad externa simulable.

## Scope

Especificación genérica de elegibilidad (sin datos confidenciales), motor de decisiones, integración con capacidad externa autorizada, reason codes, interfaces CLI/HTTP y suite independiente.

## Dependencies

M4, M5, INI-042.

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K2`): Generic Eligibility Specification — Especificación funcional genérica de evaluación de elegibilidad.
- **WI-CANDIDATE-002** (`feature` / `K2`): Decision Engine Components — Componentes declarativos deterministas de evaluación de reglas.
- **WI-CANDIDATE-003** (`feature` / `K2`): External Data Capability Integration — Consulta HTTP saliente autorizada a fuente de datos externa simulable.
- **WI-CANDIDATE-004** (`feature` / `K2`): Structured Decisions and Reason Codes — Salida estructurada auditable con códigos de motivo deterministas.
- **WI-CANDIDATE-005** (`feature` / `K2`): Decision Service CLI and HTTP Interfaces — Exposición dual CLI y HTTP sobre el mismo motor de decisiones.
- **WI-CANDIDATE-006** (`chore` / `K2`): Independent Decision Acceptance Suite — Suite independiente de aceptación cubriendo casos límite y fallos externos.
