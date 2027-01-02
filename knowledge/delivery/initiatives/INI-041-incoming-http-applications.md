---
type: initiative
id: INI-041
title: Incoming HTTP Applications
status: completed
completed_at: '2027-01-02'
knowledge_level: K3
domains:
  - http
  - compiler
  - cli
related_capabilities:
  - Function-based HTTP Serving
  - Native WASI HTTP Runtime
  - WASI Application Adapter Generation
created_at: '2027-01-01'
reconciled_at: '2027-01-02'
external_links: []
horizon: M3 (3-4 weeks)
priority: P1
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: "HTTP Application Manifest Profile"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Definir perfil de manifiesto para aplicaciones HTTP (modalidad function|wasi-http, rutas, contratos, límites)."
    materialized_as: WI-036
  - id: WI-CANDIDATE-002
    title: "WASI Application Adapter Generation Design & IR Extension Assessment"
    type: spike
    suggested_knowledge_level: K3
    expected_value: "Evaluar generación determinista de adaptadores WASI HTTP/CLI, composición WASM y extensiones mínimas experimentales sin romper IR v1.0."
    materialized_as: WI-035
  - id: WI-CANDIDATE-003
    title: "Deterministic WASI HTTP Adapter Generation & Official Skill Support"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Generar/ensamblar adaptadores wasi:http/incoming-handler reutilizando componentes de negocio en HTTP y CLI, actualizando la skill oficial."
    materialized_as: WI-036
  - id: WI-CANDIDATE-004
    title: "Method, Path, Header and Body Handling"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Soportar extracción y validación real de método, path params, query, headers y body en ambas modalidades HTTP."
    materialized_as: WI-036
  - id: WI-CANDIDATE-005
    title: "HTTP Application Routing (Function-based baseline)"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Despacho determinista de rutas (entregado en WI-028 para Function-based HTTP; extendido a manifiesto en WI-036)."
    materialized_as: WI-028
  - id: WI-CANDIDATE-006
    title: "Wasma HTTP Serving Command (Function-based baseline)"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Comando wasma serve (entregado en WI-028 y ampliado en WI-030; modo dual en WI-032 y hardening en WI-034)."
    materialized_as: WI-028
---

# Incoming HTTP Applications

## Goal

Habilitar la generación determinista de adaptadores WASI HTTP/CLI, perfil declarativo de manifiesto HTTP y reutilización de componentes de negocio en HTTP y CLI, preservando la modalidad Function-based HTTP (`ADR-020`).

## Scope

Diseño y generación determinista de adaptadores `wasi:http/incoming-handler` y CLI, composición WebAssembly, evaluación de extensiones experimentales mínimas del IR (preservando IR `v1.0`), perfil HTTP del manifiesto, manejo real de path/query/headers/body y actualización de la skill oficial de Wasma.

## Reconciliation (`ADR-020`, 2027-01-01)

Reabierta desde `completed` a `in-progress`: `WI-028` y `WI-030` entregaron `HttpRouter`, `HttpAppHost` y `wasma serve` para Function-based HTTP, pero no generación de adaptadores WASI HTTP, perfil HTTP del manifiesto ni soporte en la skill oficial.

## Dependencies

INI-040 (`WI-032`), ADR-019, ADR-020.

## Work Item Candidates & Materialized Work Items

- **WI-CANDIDATE-002** (`spike` / `K3` → **`WI-035`**, `completed`, `EP-019` / `v0.6.1`): WASI Application Adapter Generation Design & Experimental IR Extension Assessment.
- **WI-CANDIDATE-001 / 003 / 004** (`feature` / `K3` → **`WI-036`**, `completed`, `EP-019` / `v0.6.1`): Deterministic WASI HTTP Adapter Generation, HTTP Manifest Profile & Official Skill Support.
- **WI-CANDIDATE-005 / 006** (`feature` / `K2` → **`WI-028`**, **`WI-030`**, `completed`, histórico): Línea base Function-based HTTP (`HttpRouter`, `wasma serve`).
- **Consolidación `M7` / `EP-023` (2027-01-02):**
  - **`WI-040`** (`feature` / `K4`, **`completed`**, P1, `ADR-023`): Typed Multi-route WASI HTTP & CLI Adapter Generation — despacho multi-ruta (`eval_route`/`config_byte`), bindings `body`/`path`/`query`/`header`, JSON estricto, CLI multi-comando con opciones tipadas y `--help` (`wi040_typed_multiroute_adapters_test`).
  - **`WI-043`** (`feature` / `K3`, **`completed`**, P1): Real-world Application Reference Implementations — 4 aplicaciones end-to-end verificadas (`business-rules-api`, `external-api-integration`, `cli-data-processor`, `portable-policy-engine`) + corrida empírica (`docs/agent-evaluation/wi043-empirical-run.md`, `wi043_reference_apps_test`).
