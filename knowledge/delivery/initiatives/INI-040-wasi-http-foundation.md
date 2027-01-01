---
type: initiative
id: INI-040
title: WASI HTTP Foundation
status: in-progress
knowledge_level: K3
domains:
  - http
  - wasi
  - runtime
related_capabilities:
  - Native WASI HTTP Runtime
  - Function-based HTTP Serving
created_at: '2027-01-01'
reconciled_at: '2027-01-01'
external_links: []
horizon: M3 (3-4 weeks)
priority: P0
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: WASI HTTP Compatibility Spike
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Validar soporte de wasmtime-wasi-http con la versión de Wasmtime del
      workspace y definir estrategia sync/async.
    materialized_as: WI-031
  - id: WI-CANDIDATE-002
    title: HTTP Resource Bindings and Ownership
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Gestionar recursos WIT HTTP (request, response, fields, streams) y su
      ciclo de vida.
    materialized_as: WI-032
  - id: WI-CANDIDATE-003
    title: WASI HTTP Runtime Provider (Function-based baseline)
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Línea base Function-based HTTP (HttpAppHost/HttpRouter) entregada en
      WI-028; el proveedor nativo WASI HTTP se completa en WI-032.
    materialized_as: WI-028
  - id: WI-CANDIDATE-004
    title: Incoming Handler Component Execution
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Ejecutar componentes wasi:http/incoming-handler con Store y ResourceTable
      efímeros por solicitud.
    materialized_as: WI-032
  - id: WI-CANDIDATE-005
    title: External WASI HTTP Component Interoperability Tests
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Ejecutar un componente WASI HTTP compilado externamente antes de generarlo
      desde Semantic IR.
    materialized_as: WI-032
---

# WASI HTTP Foundation

## Goal

Validar e implementar la base real de WASI HTTP nativo en `wasma-runtime` (`wasmtime-wasi-http`, `wasi:http/incoming-handler`, ciclo de vida de recursos WIT) demostrando primero interoperabilidad con componentes externos, preservando la modalidad Function-based HTTP (`ADR-020`).

## Scope

Spike de compatibilidad `Wasmtime 29.0.1` + `wasmtime-wasi-http`, bindings y ownership de recursos HTTP, ejecución nativa de `wasi:http/incoming-handler` con enlace selectivo y pruebas con componentes compilados externamente.

## Reconciliation (`ADR-020`, 2027-01-01)

Reabierta desde `completed` a `in-progress`: `WI-028` entregó la línea base Function-based HTTP, pero no integró `wasmtime-wasi-http` ni ejecutó componentes `wasi:http/incoming-handler`.

## Dependencies

M1 (INI-032..INI-036), INI-031, ADR-020.

## Work Item Candidates & Materialized Work Items

- **WI-CANDIDATE-001** (`spike` / `K3` → **`WI-031`**, `ready`, P0): WASI HTTP Compatibility Spike (`wasmtime-wasi-http` y estrategia sync/async).
- **WI-CANDIDATE-002 / 004 / 005** (`feature` / `K3` → **`WI-032`**, `ready`, P0): Native WASI HTTP Incoming Runtime (`wasi:http/incoming-handler`, recursos WIT, integración dual y componente externo).
- **WI-CANDIDATE-003** (`feature` / `K2` → **`WI-028`**, `completed`, histórico): Línea base Function-based HTTP (`HttpAppHost`/`HttpRouter`).
