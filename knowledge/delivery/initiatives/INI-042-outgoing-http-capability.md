---
type: initiative
id: INI-042
title: Outgoing HTTP Capability
status: completed
completed_at: '2027-01-02'
knowledge_level: K3
domains:
  - http
  - security
  - runtime
related_capabilities:
  - Authorized Outgoing HTTP Capability
created_at: '2027-01-01'
reconciled_at: '2027-01-02'
external_links: []
horizon: M3 (3-4 weeks)
priority: P0
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: "WASI HTTP Outgoing Handler (Real Provider)"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Implementar proveedor real wasi:http/outgoing-handler bloqueado por defecto bajo Requested ∩ Granted."
    materialized_as: WI-033
  - id: WI-CANDIDATE-002
    title: "Outbound Destination Authorization"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Allowlist explícita de hosts/puertos/esquemas aplicada al transporte real (base sintáctica en WI-028, integración real en WI-033)."
    materialized_as: WI-033
  - id: WI-CANDIDATE-003
    title: "Request Method and Header Policies"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Restringir métodos HTTP y headers permitidos en solicitudes salientes reales."
    materialized_as: WI-033
  - id: WI-CANDIDATE-004
    title: "DNS, Redirect and Network Boundary Controls"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Verificar IPs resueltas por DNS y redirecciones bajo la misma política bloqueando redes privadas, loopback y metadatos cloud."
    materialized_as: WI-033
  - id: WI-CANDIDATE-005
    title: "HTTP Timeout, Connection and Response Size Budgets"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Aplicar límites de llamadas, conexiones, timeouts y bytes independientes del fuel con cancelación y limpieza de recursos."
    materialized_as: WI-033
  - id: WI-CANDIDATE-006
    title: "Outgoing HTTP Mock Provider"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Proveedor determinista de mocks HTTP salientes para suites offline (entregado en WI-028; paridad sustituible con proveedor real en WI-033)."
    materialized_as: WI-028
---

# Outgoing HTTP Capability

## Goal

Implementar un proveedor HTTP saliente real integrado con `wasi:http/outgoing-handler`, autorización efectiva `Requested ∩ Granted`, protección SSRF en DNS y redirecciones, presupuestos externos independientes del fuel y sustitución transparente por mocks deterministas en pruebas offline (`ADR-020`).

## Scope

Proveedor real `wasi:http/outgoing-handler`, allowlists de destinos/esquemas/puertos/métodos/headers, validación de IPs resueltas por DNS y redirecciones, bloqueo de redes privadas/metadatos, presupuestos de llamadas/conexiones/bytes/timeouts, cancelación y paridad con `MockHttpProvider`.

## Reconciliation (`ADR-020`, 2027-01-01)

Reabierta desde `completed` a `in-progress`: `WI-028` entregó únicamente `OutgoingHttpPolicy` (validación sintáctica de URL) y `MockHttpProvider` offline; no existe todavía un proveedor HTTP saliente real conectado a `wasi:http/outgoing-handler` ni verificación post-DNS o de redirecciones.

## Dependencies

INI-040 (`WI-031`), INI-034, INI-035, ADR-020.

## Work Item Candidates & Materialized Work Items

- **WI-CANDIDATE-001..005** (`feature` / `K3` → **`WI-033`**, `completed`, `EP-019` / `v0.6.1`): Real Outgoing HTTP Provider (`wasi:http/outgoing-handler`), DNS/Redirect SSRF Guards & External Budgets.
- **WI-CANDIDATE-006** (`feature` / `K2` → **`WI-028`**, `completed`, histórico): `OutgoingHttpPolicy` sintáctica y `MockHttpProvider` offline.
- **Consolidación `M7` / `EP-023` (2027-01-02):**
  - **`WI-038`** (`feature` / `K3`, **`completed`**, P0, `ADR-021`): Production Outbound HTTP & HTTPS Capability Integration — transporte `hyper` 1.x + `tokio-rustls` (`webpki-roots`), validación TLS/SNI, IP pinning post-DNS, stripping de credenciales cross-origin, framing completo (`Content-Length`, `chunked`, `204`), flags CLI de operador en `wasma serve` (`Requested ∩ Granted`) y pruebas E2E (`wi038_outbound_https_test`, `wi038_wi039_cli_e2e_test`).
