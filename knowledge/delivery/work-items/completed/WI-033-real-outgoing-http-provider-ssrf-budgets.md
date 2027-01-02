---
type: feature
id: WI-033
title: Real Outgoing HTTP Provider (wasi:http/outgoing-handler), DNS/Redirect SSRF Guards & External Budgets
status: completed
completed_at: '2027-01-01'
work_type: feature
priority: P0
knowledge_level: K3
initiative: INI-042
epic: EP-019
plan: PLAN-003
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-042
depends_on:
  - WI-031
related_adrs:
  - ADR-004
  - ADR-005
  - ADR-013
  - ADR-015
  - ADR-020
domains:
  - http
  - security
  - runtime
affected_modules:
  - crates/runtime
created_at: '2027-01-01'
ready_at: '2027-01-01'
---

# WI-033 — Real Outgoing HTTP Provider (`wasi:http/outgoing-handler`), DNS/Redirect SSRF Guards & External Budgets

## Contexto

`WI-028` implementó únicamente `OutgoingHttpPolicy` (validación sintáctica de URL) y `MockHttpProvider` offline. Para cumplir `ADR-013`, `ADR-015` y `ADR-020`, Wasma requiere un proveedor HTTP saliente real conectado a `wasi:http/outgoing-handler@0.2.x` con autorización efectiva `Requested ∩ Granted`, defensa SSRF real tras resolución DNS y en redirecciones, presupuestos externos independientes del fuel y sustituibilidad determinista por mocks en suites offline.

## Alcance

1. Implementar un proveedor HTTP saliente real en `wasma-runtime` e integrarlo con `wasi:http/outgoing-handler@0.2.x` (bloqueado por defecto).
2. Reutilizar y endurecer `OutgoingHttpPolicy` aplicando autorización efectiva `Requested ∩ Granted` (allowlists de destinos, esquemas, puertos, métodos y headers).
3. Verificar las **IPs resueltas por DNS** antes de conectar (mitigando DNS rebinding) y validar cada **salto de redirección** bajo la misma política (bloqueando redirecciones por defecto salvo configuración explícita y acotada).
4. Bloquear accesos no autorizados a loopback, RFC1918, CGNAT, IPv6 ULA/link-local, IPv4-mapped IPv6 y endpoints de metadatos cloud (`169.254.169.254`, `metadata.google.internal`).
5. Aplicar presupuestos externos independientes del fuel (`CapabilityBudget`): máximo de llamadas salientes, conexiones simultáneas, bytes de request/response y timeouts de conexión/lectura/totales, con cancelación efectiva y liberación de recursos ante errores o timeouts.
6. Mantener una interfaz enchufable que permita sustituir el proveedor real por `MockHttpProvider` determinista en suites offline sin depender de Internet.

## Criterios de aceptación

- [x] **AC-01:** Un componente WASI externo (`crates/runtime/tests/fixtures/wasi_http_outbound.wasm`) realiza una solicitud HTTP saliente autorizada contra un servidor HTTP local controlado y recibe status, headers y body reales (`wi033_real_authorized_outbound_http_succeeds_against_local_server`).
- [x] **AC-02:** Cualquier solicitud sin capacidad concedida (`Requested ∩ Granted`), destino/esquema/puerto/método/header no permitido, o red privada/metadatos (directa, IP resuelta por DNS o redirección `302` hacia `169.254.169.254`) es rechazada explícitamente antes de conectar (`wi033_ssrf_resolved_ips_and_unauthorized_redirects_are_blocked`).
- [x] **AC-03:** Los presupuestos externos (`max_external_calls`, `max_concurrency`, `max_output_bytes`, `timeout_ms`) se aplican independientemente del fuel y cancelan/liberan recursos limpiamente al excederse (`wi033_enforces_external_call_quota_response_size_and_timeout_budgets`).
- [x] **AC-04:** Pruebas positivas y negativas contra servidores HTTP locales pasando (`wasi_http_outgoing_test` 4/4, `wasi_http_incoming_test` 4/4, `cargo fmt --check`, `cargo clippy --all-features -- -D warnings`).
- [x] **AC-05:** `OutgoingHttpBackend::Mock(Arc<MockHttpProvider>)` sustituye el transporte real en el mismo componente WASI sin acceso a red y sin romper `http_platform` (3/3).
