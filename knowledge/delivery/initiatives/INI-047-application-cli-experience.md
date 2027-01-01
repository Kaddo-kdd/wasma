---
type: initiative
id: INI-047
title: Application CLI Experience
status: completed
knowledge_level: K2
domains:
  - cli
  - dx
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M5 (2 weeks)
priority: P1
epic: EP-021
candidates:
  - id: WI-CANDIDATE-001
    title: "Application Project Initialization"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Implementar wasma init reutilizando convenciones del CLI existente."
  - id: WI-CANDIDATE-002
    title: "CLI and HTTP Project Templates"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Plantillas reproducibles para proyectos CLI y HTTP con pruebas incluidas."
  - id: WI-CANDIDATE-003
    title: "Unified Application Validate and Build Experience"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Integrar manifiestos de aplicación en wasma verify y wasma build."
  - id: WI-CANDIDATE-004
    title: "Application Inspect and Test Experience"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Integrar inspección de aplicaciones y ejecución de suites en wasma inspect/test."
  - id: WI-CANDIDATE-005
    title: "Application Profile and Resource Budget Reporting"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Extender wasma profile para reportar presupuestos de fuel y cuotas de capacidades."
  - id: WI-CANDIDATE-006
    title: "Application Execution Documentation"
    type: docs
    suggested_knowledge_level: K2
    expected_value: "Documentación oficial en portal y README alineada con comandos reales."
---

# Application CLI Experience

## Goal

Ofrecer una experiencia CLI unificada y consistente para inicializar, verificar, compilar, probar y ejecutar aplicaciones.

## Scope

Inicialización de proyectos (wasma init --template cli|http), integración con verify/build/test/inspect/profile/exec/serve y documentación de ejecución.

## Dependencies

M2, M3, M4.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): Application Project Initialization — Implementar wasma init reutilizando convenciones del CLI existente.
- **WI-CANDIDATE-002** (`feature` / `K2`): CLI and HTTP Project Templates — Plantillas reproducibles para proyectos CLI y HTTP con pruebas incluidas.
- **WI-CANDIDATE-003** (`feature` / `K2`): Unified Application Validate and Build Experience — Integrar manifiestos de aplicación en wasma verify y wasma build.
- **WI-CANDIDATE-004** (`feature` / `K2`): Application Inspect and Test Experience — Integrar inspección de aplicaciones y ejecución de suites en wasma inspect/test.
- **WI-CANDIDATE-005** (`feature` / `K2`): Application Profile and Resource Budget Reporting — Extender wasma profile para reportar presupuestos de fuel y cuotas de capacidades.
- **WI-CANDIDATE-006** (`docs` / `K2`): Application Execution Documentation — Documentación oficial en portal y README alineada con comandos reales.
