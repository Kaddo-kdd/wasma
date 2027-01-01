---
type: feature
id: WI-033
title: Real Outgoing HTTP Provider (wasi:http/outgoing-handler), DNS/Redirect SSRF Guards & External Budgets
status: ready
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

- [ ] **AC-01:** Un componente WASI realiza una solicitud HTTP saliente autorizada a un servidor HTTP local de prueba controlado y recibe status, headers y body reales.
- [ ] **AC-02:** Cualquier solicitud sin capacidad concedida (`Requested ∩ Granted`), hacia destino/esquema/puerto/método/header no permitido, o hacia redes privadas/metadatos (directa, vía resolución DNS o vía redirección `301`/`302`/`307`) es rechazada explícitamente antes de establecer conexión no autorizada.
- [ ] **AC-03:** Los presupuestos externos (máximo de llamadas, conexiones, bytes de cuerpo y timeouts) se aplican independientemente del fuel y cancelan/liberan recursos limpiamente al excederse.
- [ ] **AC-04:** Existen pruebas positivas y negativas verificando políticas, DNS/redirecciones, timeouts y límites de tamaño contra servidores de prueba locales.
- [ ] **AC-05:** Las suites offline sustituyen el proveedor real por `MockHttpProvider` sin requerir acceso a Internet ni romper las pruebas existentes de `WI-028`.
