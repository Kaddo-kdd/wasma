---
type: spike
id: WI-031
title: WASI HTTP Compatibility Spike (wasmtime-wasi-http & Sync/Async Strategy)
status: completed
completed_at: '2027-01-01'
work_type: spike
priority: P0
knowledge_level: K3
initiative: INI-040
epic: EP-019
plan: PLAN-003
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-040
depends_on: []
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
affected_modules:
  - crates/runtime
created_at: '2027-01-01'
ready_at: '2027-01-01'
---

# WI-031 — WASI HTTP Compatibility Spike (`wasmtime-wasi-http` & Sync/Async Strategy)

## Contexto

`crates/runtime/Cargo.toml` fija `wasmtime = "29.0.1"` y `wasmtime-wasi = "=29.0.1"` bajo Rust `1.85.0`, pero aún no incorpora `wasmtime-wasi-http`. Antes de implementar `wasi:http/incoming-handler` (`WI-032`) y `wasi:http/outgoing-handler` (`WI-033`), es necesario validar empíricamente la compatibilidad exacta de versiones, features (`async` vs `sync`), enlace selectivo y compilación multiplataforma sin romper el núcleo síncrono actual (`ADR-013`, `ADR-020`).

## Alcance

1. Evaluar `wasmtime-wasi-http = "=29.0.1"` (y sus dependencias transitivas `http`, `hyper`, `tokio`) con `wasmtime = "29.0.1"` y Rust `1.85.0` en Linux, Windows y macOS.
2. Evaluar la estrategia `async` vs `sync` en `wasma-runtime` (impacto sobre `Engine::new`, `Store`, fuel, `StoreResourceLimiter`, epoch/timeout interruption y aislamiento detrás de feature o módulo dedicado).
3. Verificar que `wasmtime-wasi-http` permite enlace selectivo de `wasi:http/incoming-handler` y `wasi:http/outgoing-handler` sin registrar `wasi:sockets/*` ni ampliar privilegios del linker implícitamente.
4. Confirmar qué versión exacta de WIT `wasi:http@0.2.x` (`0.2.0` / `0.2.2`) soporta `wasmtime-wasi-http = "=29.0.1"` y documentar el contrato de compatibilidad.
5. Publicar reporte técnico del spike en `knowledge/delivery/poc-reports/` con la recomendación vinculante para `WI-032` y `WI-033`.

## Criterios de aceptación

- [x] **AC-01:** Reporte de spike publicado con matriz de compatibilidad exacta (`wasmtime`, `wasmtime-wasi`, `wasmtime-wasi-http`, Rust `1.85.0`, `wasi:http@0.2.x`) y decisión fundamentada sobre configuración `sync`/`async` (`knowledge/delivery/poc-reports/WI-031-wasi-http-compatibility-spike.md`).
- [x] **AC-02:** Prototipo mínimo y verificación reproducible (`crates/runtime/tests/wasi_http_spike.rs`) demuestran que `wasmtime-wasi-http = "=29.0.1"` compila con `--locked` sin romper `ADR-002` y sin habilitar `wasi:sockets/*` ni `outgoing-handler` por defecto (`3/3` tests, `0` warnings en `clippy --all-features`).
- [x] **AC-03:** Documentados explícitamente los riesgos de fuel/`epoch_deadline`/timeout/cancelación en modo `async` y el diseño de aislamiento `Store` + `WasiCtx` + `WasiHttpCtx` + `ResourceTable` por solicitud.

## Fuera de alcance

- Implementación completa en producción de `incoming-handler` (`WI-032`) o `outgoing-handler` (`WI-033`).
