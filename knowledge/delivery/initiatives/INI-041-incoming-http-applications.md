---
type: initiative
id: INI-041
title: Incoming HTTP Applications
status: completed
knowledge_level: K2
domains:
  - http
  - compiler
  - cli
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M3 (3-4 weeks)
priority: P1
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: "HTTP Application Manifest Profile"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Definir perfil de manifiesto para aplicaciones HTTP (rutas, contratos, límites)."
  - id: WI-CANDIDATE-002
    title: "Incoming HTTP Handler Generation"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Generar componentes WASI HTTP incoming-handler desde Semantic IR y contratos WIT."
  - id: WI-CANDIDATE-003
    title: "HTTP Request and Response Binding"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Mapear solicitudes y respuestas HTTP tipadas hacia funciones de negocio."
  - id: WI-CANDIDATE-004
    title: "Method, Path, Header and Body Handling"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Soportar extracción y validación de método, path params, query, headers y body."
  - id: WI-CANDIDATE-005
    title: "HTTP Application Routing"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Despacho determinista de rutas declaradas en el contrato de aplicación."
  - id: WI-CANDIDATE-006
    title: "Wasma HTTP Serving Command"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Implementar servidor local controlado (evaluar wasma serve --manifest app.yaml)."
---

# Incoming HTTP Applications

## Goal

Habilitar la generación, enrutamiento y ejecución local de aplicaciones HTTP entrantes desde contratos Wasma.

## Scope

Perfil de manifiesto HTTP, generación de incoming-handler, binding de request/response (método, ruta, headers, body), enrutamiento y comando de servidor (evaluar wasma serve).

## Dependencies

INI-040.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): HTTP Application Manifest Profile — Definir perfil de manifiesto para aplicaciones HTTP (rutas, contratos, límites).
- **WI-CANDIDATE-002** (`feature` / `K2`): Incoming HTTP Handler Generation — Generar componentes WASI HTTP incoming-handler desde Semantic IR y contratos WIT.
- **WI-CANDIDATE-003** (`feature` / `K2`): HTTP Request and Response Binding — Mapear solicitudes y respuestas HTTP tipadas hacia funciones de negocio.
- **WI-CANDIDATE-004** (`feature` / `K2`): Method, Path, Header and Body Handling — Soportar extracción y validación de método, path params, query, headers y body.
- **WI-CANDIDATE-005** (`feature` / `K2`): HTTP Application Routing — Despacho determinista de rutas declaradas en el contrato de aplicación.
- **WI-CANDIDATE-006** (`feature` / `K2`): Wasma HTTP Serving Command — Implementar servidor local controlado (evaluar wasma serve --manifest app.yaml).
