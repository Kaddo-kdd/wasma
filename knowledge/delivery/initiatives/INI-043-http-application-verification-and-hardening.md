---
type: initiative
id: INI-043
title: HTTP Application Verification and Hardening
status: completed
knowledge_level: K2
domains:
  - http
  - testing
  - security
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M3 (3-4 weeks)
priority: P1
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: "Declarative HTTP Request/Response Test Schema"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Esquema YAML para probar solicitudes/respuestas HTTP sin levantar sockets reales."
  - id: WI-CANDIDATE-002
    title: "HTTP Contract and Status Code Assertions"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Validar códigos de estado, headers, esquemas de body y errores controlados."
  - id: WI-CANDIDATE-003
    title: "External Service Failure Simulation"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Probar resiliencia ante 5xx, timeouts y respuestas truncadas de servicios externos."
  - id: WI-CANDIDATE-004
    title: "Request and Response Streaming Limits"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Verificar contención de cuerpos grandes y streams lentos."
  - id: WI-CANDIDATE-005
    title: "HTTP Concurrency and Instance Isolation"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Validar aislamiento por solicitud bajo concurrencia acotada."
  - id: WI-CANDIDATE-006
    title: "HTTP Integration and Negative Security Tests"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Suite negativa de SSRF, capacidades denegadas e interoperabilidad con host WASI HTTP adicional."
---

# HTTP Application Verification and Hardening

## Goal

Establecer pruebas declarativas y endurecimiento de seguridad, streaming y aislamiento para aplicaciones HTTP.

## Scope

Esquema YAML de pruebas HTTP, aserciones de status/contrato, simulación de fallos externos, límites de streaming, concurrencia/aislamiento e interoperabilidad con host externo.

## Dependencies

INI-041, INI-042, INI-036.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): Declarative HTTP Request/Response Test Schema — Esquema YAML para probar solicitudes/respuestas HTTP sin levantar sockets reales.
- **WI-CANDIDATE-002** (`feature` / `K2`): HTTP Contract and Status Code Assertions — Validar códigos de estado, headers, esquemas de body y errores controlados.
- **WI-CANDIDATE-003** (`feature` / `K2`): External Service Failure Simulation — Probar resiliencia ante 5xx, timeouts y respuestas truncadas de servicios externos.
- **WI-CANDIDATE-004** (`feature` / `K2`): Request and Response Streaming Limits — Verificar contención de cuerpos grandes y streams lentos.
- **WI-CANDIDATE-005** (`feature` / `K3`): HTTP Concurrency and Instance Isolation — Validar aislamiento por solicitud bajo concurrencia acotada.
- **WI-CANDIDATE-006** (`chore` / `K2`): HTTP Integration and Negative Security Tests — Suite negativa de SSRF, capacidades denegadas e interoperabilidad con host WASI HTTP adicional.
