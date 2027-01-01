---
type: initiative
id: INI-042
title: Outgoing HTTP Capability
status: completed
knowledge_level: K2
domains:
  - http
  - security
  - runtime
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M3 (3-4 weeks)
priority: P1
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: "WASI HTTP Outgoing Handler"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Implementar proveedor wasi:http/outgoing-handler bloqueado por defecto."
  - id: WI-CANDIDATE-002
    title: "Outbound Destination Authorization"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Allowlist explícita de hosts/puertos/esquemas autorizados por política."
  - id: WI-CANDIDATE-003
    title: "Request Method and Header Policies"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Restringir métodos HTTP y headers permitidos en solicitudes salientes."
  - id: WI-CANDIDATE-004
    title: "DNS, Redirect and Network Boundary Controls"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Bloquear IPs privadas, loopback, link-local/metadatos cloud y redirecciones no autorizadas."
  - id: WI-CANDIDATE-005
    title: "HTTP Timeout and Response Size Budgets"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Aplicar timeouts de conexión/lectura y límites máximos de tamaño de respuesta."
  - id: WI-CANDIDATE-006
    title: "Outgoing HTTP Mock Provider"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Proveedor determinista de mocks HTTP salientes para suites YAML offline."
---

# Outgoing HTTP Capability

## Goal

Permitir solicitudes HTTP salientes estrictamente autorizadas hacia servicios externos con protección contra SSRF.

## Scope

WASI HTTP outgoing-handler, allowlist de destinos, políticas de métodos/headers, controles DNS/redirecciones/redes privadas/metadatos, timeouts/tamaños y mock provider.

## Dependencies

INI-040, INI-034, INI-035.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): WASI HTTP Outgoing Handler — Implementar proveedor wasi:http/outgoing-handler bloqueado por defecto.
- **WI-CANDIDATE-002** (`feature` / `K2`): Outbound Destination Authorization — Allowlist explícita de hosts/puertos/esquemas autorizados por política.
- **WI-CANDIDATE-003** (`feature` / `K2`): Request Method and Header Policies — Restringir métodos HTTP y headers permitidos en solicitudes salientes.
- **WI-CANDIDATE-004** (`feature` / `K3`): DNS, Redirect and Network Boundary Controls — Bloquear IPs privadas, loopback, link-local/metadatos cloud y redirecciones no autorizadas.
- **WI-CANDIDATE-005** (`feature` / `K2`): HTTP Timeout and Response Size Budgets — Aplicar timeouts de conexión/lectura y límites máximos de tamaño de respuesta.
- **WI-CANDIDATE-006** (`feature` / `K2`): Outgoing HTTP Mock Provider — Proveedor determinista de mocks HTTP salientes para suites YAML offline.
