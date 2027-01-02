---
type: feature
id: WI-032
title: Native WASI HTTP Incoming Runtime (wasi:http/incoming-handler & Dual-Mode Host)
status: completed
completed_at: '2027-01-01'
work_type: feature
priority: P0
knowledge_level: K3
initiative: INI-040
epic: EP-019
plan: PLAN-003
source: initiative
source_id: WI-CANDIDATE-004
source_initiative: INI-040
depends_on:
  - WI-031
related_adrs:
  - ADR-002
  - ADR-004
  - ADR-005
  - ADR-013
  - ADR-020
domains:
  - http
  - wasi
  - runtime
  - cli
affected_modules:
  - crates/runtime
  - crates/cli
created_at: '2027-01-01'
ready_at: '2027-01-01'
---

# WI-032 — Native WASI HTTP Incoming Runtime (`wasi:http/incoming-handler` & Dual-Mode Host)

## Contexto

Consolidar la Modalidad 2 (**Native WASI HTTP**) definida en `ADR-020`: ejecutar componentes WebAssembly Component Model que exportan `wasi:http/incoming-handler@0.2.x` con aislamiento estricto por solicitud, preservando intacta la Modalidad 1 (**Function-based HTTP**).

## Alcance

1. Integrar `wasmtime-wasi-http` con versión fijada (según conclusión de `WI-031`) en `wasma-runtime`.
2. Implementar soporte real para `wasi:http/incoming-handler@0.2.x` gestionando recursos WIT estándar (`incoming-request`, `response-outparam`, `outgoing-response`, `fields`, `incoming-body`, `outgoing-body`, streams) y su ciclo de vida completo.
3. Garantizar `Store`, `WasiCtx`, `WasiHttpCtx` y `ResourceTable` independientes por cada solicitud HTTP, liberando todos los handles/recursos al finalizar o ante error/trap.
4. Enlazar únicamente las interfaces explícitamente autorizadas (`Requested ∩ Granted`); el linker nunca debe ampliar privilegios ni exponer `wasi:sockets/*` o `wasi:http/outgoing-handler` sin autorización explícita.
5. Integrar la modalidad nativa con `wasma serve` (detección/selección explícita de modalidad sin romper Function-based HTTP) sujeta a fuel, memoria lineal, límites de payload y presupuestos del host.
6. Incorporar una prueba de interoperabilidad con un **componente WASI HTTP compilado externamente** (fixture verificable no generado desde Semantic IR).

## Criterios de aceptación

- [x] **AC-01:** Wasma ejecuta un componente `wasi:http/incoming-handler@0.2.2` compilado externamente (`crates/runtime/tests/fixtures/wasi_http_echo.wasm`, 31 KB `#![no_std]` `wasm32-wasip2`) y retorna la respuesta producida por el componente (`wasi_http_incoming_test` + `serve_wasi_http_test`).
- [x] **AC-02:** El componente controla explícitamente status code (`201`/`404`/`200`), headers (`x-wasma-guest`, `x-guest-counter`) y body, recibiendo método, ruta, query, headers y body vía recursos WASI HTTP estándar.
- [x] **AC-03:** Cada solicitud usa `Store`, `WasiCtx`, `WasiHttpCtx` y `ResourceTable` independientes; 6 solicitudes concurrentes retornan `counter == 1` demostrando cero fuga de estado.
- [x] **AC-04:** La ejecución nativa respeta presupuestos de fuel (`500` controlado al agotar fuel), memoria (`StoreLimits`), tamaño de payload (`413`) y tamaño de respuesta (`502`).
- [x] **AC-05:** El enlace de interfaces es estrictamente selectivo (`Requested ∩ Granted`); componentes que importan `wasi:filesystem/*`, `wasi:sockets/*` o `wasi:http/outgoing-handler` sin permiso son rechazados antes de instanciar.
- [x] **AC-06:** Toda la suite existente de Function-based HTTP (`http_platform` 3/3, `serve_cloud_readiness_test` 1/1) + `cargo fmt --check` + `cargo clippy --workspace --all-targets --all-features -- -D warnings` pasan sin regresiones.
