---
type: initiative
id: INI-032
title: Application Manifest
status: completed
knowledge_level: K2
domains:
  - application-model
  - cli
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M1 (2 weeks)
priority: P0
epic: EP-016
candidates:
  - id: WI-CANDIDATE-001
    title: Application Manifest Specification and ADR
    type: docs
    suggested_knowledge_level: K3
    expected_value: >-
      Definir contrato declarativo versionado de manifiesto de aplicación y su
      ADR.
  - id: WI-CANDIDATE-002
    title: Versioned Manifest Schema and Parser
    type: feature
    suggested_knowledge_level: K2
    expected_value: Implementar esquema versionado y parser estricto con errores accionables.
    materialized_as: WI-024
  - id: WI-CANDIDATE-003
    title: Application Manifest Semantic Verification
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Validar coherencia entre componentes, contratos WIT, entrypoint,
      capacidades y presupuestos.
  - id: WI-CANDIDATE-004
    title: Application Inspection and Diagnostics
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Extender wasma inspect y diagnósticos JSON para aplicaciones basadas en
      manifiesto.
---

# Application Manifest

## Goal

Diseñar e implementar un manifiesto declarativo y versionado para describir aplicaciones Wasma.

## Scope

Especificación, esquema JSON/YAML, parser, verificador semántico e inspección/diagnósticos del manifiesto (identidad, tipo, componentes, contratos, entrypoint, capacidades, límites, configuración y pruebas).

## Dependencies

INI-031 (M0).

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K3`): Application Manifest Specification and ADR — Definir contrato declarativo versionado de manifiesto de aplicación y su ADR.
- **WI-CANDIDATE-002** (`feature` / `K2`): Versioned Manifest Schema and Parser — Implementar esquema versionado y parser estricto con errores accionables.
- **WI-CANDIDATE-003** (`feature` / `K2`): Application Manifest Semantic Verification — Validar coherencia entre componentes, contratos WIT, entrypoint, capacidades y presupuestos.
- **WI-CANDIDATE-004** (`feature` / `K2`): Application Inspection and Diagnostics — Extender wasma inspect y diagnósticos JSON para aplicaciones basadas en manifiesto.
