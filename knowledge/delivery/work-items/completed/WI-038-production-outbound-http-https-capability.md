---
type: feature
id: WI-038
title: Production Outbound HTTP & HTTPS Capability Integration
status: completed
work_type: feature
priority: P0
increment: Incremento 1 — Runtime Reliability
knowledge_level: K3
initiative: INI-042
epic: EP-023
plan: PLAN-003
milestone: M7
depends_on:
  - WI-032
  - WI-033
related_adrs:
  - ADR-004
  - ADR-005
  - ADR-013
  - ADR-015
  - ADR-020
  - ADR-021
domains:
  - http
  - security
  - runtime
  - cli
affected_modules:
  - crates/runtime
  - crates/cli
  - examples
  - skills/wasma
  - website
created_at: '2027-01-02'
ready_at: '2027-01-02'
completed_at: '2027-01-02'
---

# WI-038 — Production Outbound HTTP & HTTPS Capability Integration

## Objetivo

Consolidar HTTP saliente como una capacidad estándar WASI (`wasi:http/outgoing-handler`) disponible desde aplicaciones ejecutadas con Wasma (`wasma serve` y manifiestos), incorporando comunicaciones HTTPS seguras con validación TLS real y gobernanza estricta mediante políticas explícitas.

## Alcance

- Evaluar y adoptar una biblioteca HTTP/HTTPS cliente madura y mantenida (comparando Hyper Client + Rustls frente a Reqwest por compatibilidad con `wasmtime-wasi-http 29.0.1`, seguridad, tamaño de binario y dependencias — registrar decisión en `ADR-021`), sustituyendo el transporte HTTP saliente manual.
- Soportar HTTP y HTTPS con validación estricta de certificados TLS y nombres de servidor (SNI/hostname).
- Integrar el proveedor saliente real con `wasma serve` y `wasma.app.yaml` permitiendo autorizaciones explícitas del operador y aplicando la intersección `Requested ∩ Granted` bajo `deny-by-default`.
- Aplicar políticas de destinos, esquemas, puertos, métodos y headers, validando IPs resueltas por DNS antes de conectar (IP pinning contra SSRF y DNS rebinding).
- Gestionar redirecciones bajo la misma política, evitando la transferencia indebida de credenciales (`Authorization`, `Cookie`, etc.) entre orígenes.
- Soportar correctamente framing HTTP (`Content-Length`, `Transfer-Encoding: chunked`, respuestas sin cuerpo `204`/`304`/`HEAD`).
- Gestionar timeouts, errores de transporte, cancelación y diagnósticos estructurados manteniendo `MockHttpProvider` para pruebas deterministas offline.

## Criterios de aceptación

- [x] **AC-01:** Una aplicación ejecutada mediante `wasma serve` puede realizar una solicitud HTTPS autorizada usando `wasi:http/outgoing-handler` (`crates/runtime/tests/wi038_outbound_https_test.rs::wi038_real_https_with_verified_tls_and_cert_and_hostname_rejection`, `crates/cli/tests/wi038_wi039_cli_e2e_test.rs::wi038_cli_serve_enforces_operator_outbound_http_grant_and_denial`).
- [x] **AC-02:** Los certificados inválidos y nombres de servidor incorrectos son rechazados (`wi038_real_https_with_verified_tls_and_cert_and_hostname_rejection`: CA no confiable y hostname mismatch).
- [x] **AC-03:** Solicitudes sin permisos explícitos son rechazadas antes de establecer conexiones (`wi038_cli_serve_enforces_operator_outbound_http_grant_and_denial`, `crates/runtime/tests/wasi_http_outgoing_test.rs`).
- [x] **AC-04:** Las pruebas negativas verifican controles SSRF, DNS rebinding, redirecciones (incluido stripping de credenciales cross-origin) y destinos no autorizados (`wi038_cross_origin_redirect_strips_sensitive_credentials`, `wasi_http_outgoing_test.rs`).
- [x] **AC-05:** El transporte interpreta correctamente respuestas HTTP con distintos mecanismos de framing (`Content-Length`, `chunked`, respuestas sin cuerpo `204`) (`wi038_http_framing_chunked_and_204_no_body`).
- [x] **AC-06:** Se aplican límites de tiempo, tamaño, concurrencia y cantidad de solicitudes externas (`crates/runtime/src/wasi_http.rs`, `crates/cli/src/commands/serve.rs`).
- [x] **AC-07:** El mismo componente puede utilizar proveedores reales y mock sin modificar su lógica de negocio (`OutgoingHttpBackend::Mock` vs `OutgoingHttpBackend::RealWithTls` sobre `wasi_http_outbound.wasm`).
- [x] **AC-08:** Existen pruebas E2E reproducibles desde el CLI (`crates/cli/tests/wi038_wi039_cli_e2e_test.rs`).
- [x] **AC-09:** Se actualizan documentación técnica/pública (`website/src/content/docs/docs/cli.md`, `website/src/content/docs/docs/security.md`), `ADR-021` y skill oficial (`skills/wasma/SKILL.md`).
- [x] **AC-10:** No se introducen regresiones en Function-based HTTP ni Native WASI HTTP entrante (`cargo test --locked --workspace` en verde).

## Estrategia de validación

- Servidor de prueba local HTTP/1.1 + HTTPS (certificado válido de prueba, certificado expirado/autofirmado no confiable y hostname mismatch) + endpoint `chunked` + endpoint `204` + redirección cross-origin verificando ausencia de `Authorization`/`Cookie`.
- Pruebas negativas SSRF/DNS/política/presupuestos + paridad offline con `MockHttpProvider` + `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace`.

## Fuera de alcance

- Implementar un cliente HTTP propietario.
- Incorporar operaciones específicas HTTP en el Semantic IR.
- Permitir acceso irrestricto a la red.
- Incorporar WebSockets, HTTP/3 o gRPC en esta iteración.
