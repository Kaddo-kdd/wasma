---
type: initiative
id: INI-033
title: Build and Entrypoint Model
status: completed
knowledge_level: K2
domains:
  - compiler
  - application-model
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M1 (2 weeks)
priority: P0
epic: EP-016
candidates:
  - id: WI-CANDIDATE-001
    title: Application Entrypoint Design
    type: docs
    suggested_knowledge_level: K3
    expected_value: >-
      Especificar cómo se enlazan entrypoints WASI Command y WASI HTTP con
      componentes de negocio.
  - id: WI-CANDIDATE-002
    title: WIT World Resolution and Validation
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Resolver y validar WIT worlds objetivo contra imports/exports de los
      componentes.
  - id: WI-CANDIDATE-003
    title: Application Build Pipeline
    type: feature
    suggested_knowledge_level: K2
    expected_value: Construir artefactos de aplicación reproducibles a partir del manifiesto.
    materialized_as: WI-025
  - id: WI-CANDIDATE-004
    title: Application Artifact Metadata and Integrity
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Emitir manifiestos de integridad SHA-256 y proveniencia para artefactos de
      aplicación.
---

# Build and Entrypoint Model

## Goal

Definir cómo la toolchain transforma componentes y manifiestos en aplicaciones ejecutables verificables.

## Scope

Diseño de entrypoints de aplicación, resolución/validación de WIT worlds, pipeline de build de aplicaciones y metadatos de integridad SHA-256.

## Dependencies

INI-032.

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K3`): Application Entrypoint Design — Especificar cómo se enlazan entrypoints WASI Command y WASI HTTP con componentes de negocio.
- **WI-CANDIDATE-002** (`feature` / `K2`): WIT World Resolution and Validation — Resolver y validar WIT worlds objetivo contra imports/exports de los componentes.
- **WI-CANDIDATE-003** (`feature` / `K2`): Application Build Pipeline — Construir artefactos de aplicación reproducibles a partir del manifiesto.
- **WI-CANDIDATE-004** (`feature` / `K2`): Application Artifact Metadata and Integrity — Emitir manifiestos de integridad SHA-256 y proveniencia para artefactos de aplicación.
