---
type: initiative
id: INI-040
title: WASI HTTP Foundation
status: completed
knowledge_level: K2
domains:
  - http
  - wasi
  - runtime
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M3 (3-4 weeks)
priority: P1
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: WASI HTTP Compatibility Spike
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Validar soporte de wasmtime-wasi-http con la versión de Wasmtime del
      workspace.
  - id: WI-CANDIDATE-002
    title: HTTP Resource Bindings and Ownership
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Gestionar recursos WIT HTTP (request, response, fields, streams) y su
      ciclo de vida.
  - id: WI-CANDIDATE-003
    title: WASI HTTP Runtime Provider
    type: feature
    suggested_knowledge_level: K2
    expected_value: Implementar proveedor de capacidades WASI HTTP en wasma-runtime.
    materialized_as: WI-028
  - id: WI-CANDIDATE-004
    title: Incoming Handler Component Execution
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Ejecutar componentes wasi:http/incoming-handler con Store efímero por
      solicitud.
  - id: WI-CANDIDATE-005
    title: External WASI HTTP Component Interoperability Tests
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Ejecutar un componente WASI HTTP compilado externamente antes de generarlo
      desde Semantic IR.
---

# WASI HTTP Foundation

## Goal

Validar e implementar la base de WASI HTTP en Wasma demostrando primero interoperabilidad con componentes externos.

## Scope

Spike de compatibilidad WASI HTTP, bindings y ownership de recursos HTTP, proveedor runtime WASI HTTP, ejecución de incoming-handler y pruebas con componentes externos.

## Dependencies

M1 (INI-032..INI-036), INI-031.

## Work Item Candidates

- **WI-CANDIDATE-001** (`spike` / `K3`): WASI HTTP Compatibility Spike — Validar soporte de wasmtime-wasi-http con la versión de Wasmtime del workspace.
- **WI-CANDIDATE-002** (`feature` / `K3`): HTTP Resource Bindings and Ownership — Gestionar recursos WIT HTTP (request, response, fields, streams) y su ciclo de vida.
- **WI-CANDIDATE-003** (`feature` / `K2`): WASI HTTP Runtime Provider — Implementar proveedor de capacidades WASI HTTP en wasma-runtime.
- **WI-CANDIDATE-004** (`feature` / `K2`): Incoming Handler Component Execution — Ejecutar componentes wasi:http/incoming-handler con Store efímero por solicitud.
- **WI-CANDIDATE-005** (`chore` / `K2`): External WASI HTTP Component Interoperability Tests — Ejecutar un componente WASI HTTP compilado externamente antes de generarlo desde Semantic IR.
