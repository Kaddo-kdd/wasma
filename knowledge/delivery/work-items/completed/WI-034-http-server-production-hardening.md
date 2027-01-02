---
type: feature
id: WI-034
title: HTTP Server Production Hardening (Bounded Accept/Pool, Mature HTTP Library, Strictest-Wins, Signals, Integrity & Container Smoke)
status: completed
work_type: feature
priority: P0
knowledge_level: K3
initiative: INI-043
epic: EP-019
plan: PLAN-003
source: initiative
source_id: WI-CANDIDATE-004
source_initiative: INI-043
depends_on:
  - WI-030
related_adrs:
  - ADR-004
  - ADR-005
  - ADR-006
  - ADR-013
  - ADR-015
  - ADR-020
domains:
  - http
  - security
  - operations
  - cli
affected_modules:
  - crates/cli
  - crates/runtime
  - examples/aws-container-api
created_at: '2027-01-01'
ready_at: '2027-01-01'
completed_at: '2027-01-01'
---

# WI-034 — HTTP Server Production Hardening (`wasma serve`)

## Contexto

`WI-030` introdujo concurrencia inicial, `/healthz`, timeouts básicos, logs JSON y `examples/aws-container-api/`, pero la auditoría de `ADR-020` identificó brechas operativas reales en `crates/cli/src/commands/serve.rs`: creación ilimitada de hilos OS por conexión aceptada, parser HTTP/1.1 manual sin límites de headers/request-line, precedencia de flags CLI capaz de debilitar límites del manifiesto, `/readyz` acoplado a `/healthz`, falta de pruebas con señales OS reales, falta de verificación de integridad al arranque, falta de pruebas de carga/estabilidad y ausencia de smoke test sobre una imagen Docker real.

## Alcance

1. **Evaluación e integración de biblioteca HTTP madura en Rust** (p. ej. `hyper` sobre `tokio`, compartiendo base con `WI-031`/`WI-032`) reemplazando el parser manual de `serve.rs`, con validación estricta de HTTP/1.1 y límites explícitos de request-line, cantidad/tamaño de headers y body.
2. **Concurrencia y conexiones acotadas desde `accept()`:** limitar conexiones activas, conexiones pendientes y ejecuciones simultáneas mediante pool/semáforo acotado (prohibido crear hilos sin cota por conexión) con backpressure verificable (`503`).
3. **Timeouts duales y cancelación efectiva:** separar timeouts de transporte (lectura/escritura/header) y timeout de ejecución por solicitud, garantizando cancelación controlada de operaciones externas y liberación de recursos al exceder presupuestos.
4. **Precedencia de seguridad `strictest-wins`:** garantizar que los flags CLI (`--fuel`, `--max-memory-bytes`, `--max-request-bytes`, `--max-concurrency`, `--socket-timeout-ms`) puedan restringir, pero **nunca debilitar** los límites de seguridad declarados en `wasma.app.yaml`.
5. **Readiness independiente de Liveness:** `/healthz` (liveness del proceso) separado de `/readyz` (retorna `503` durante apagado/drenaje o indisponibilidad operativa).
6. **Integridad al arranque:** validar hash SHA-256 (y manifiesto de integridad cuando aplique) del componente/aplicación antes de abrir el puerto de escucha.
7. **Graceful shutdown probado con señales reales:** pruebas automatizadas enviando señales reales del SO (`SIGTERM`/`SIGINT` en Unix; control equivalente en Windows) demostrando drenaje completo de solicitudes in-flight antes de terminar.
8. **Observabilidad estructurada, carga/estabilidad y smoke test Docker real:** publicar resultados reproducibles de rendimiento/saturación/estabilidad y ejecutar un smoke test real construyendo y corriendo la imagen de `examples/aws-container-api/Dockerfile`.

## Criterios de aceptación

- [x] **AC-01:** Las conexiones activas, pendientes y ejecuciones simultáneas permanecen estrictamente acotadas desde la aceptación; bajo saturación el servidor responde `503` sin crecimiento descontrolado de hilos ni memoria. (`crates/cli/src/commands/serve.rs` `conn_semaphore` + `exec_semaphore`; `wi034_bounded_concurrency_survives_burst_load_without_errors`; `scripts/bench-serve.ps1` hilos constantes `8 -> 8 -> 8`, RSS `19.87 MB -> 19.87 MB`).
- [x] **AC-02:** El servidor valida estrictamente el protocolo HTTP/1.1 y rechaza con códigos apropiados (`400`/`413`/`431`/`408`) request-lines excesivas, headers malformados o excesivos y cuerpos que superen el límite. (`hyper` 1.x + `http_body_util::Limited` + límites `16 KiB`/64 headers en `crates/cli/src/commands/serve.rs`; `wi034_strictest_wins_and_protocol_validation_400_413_431_and_probes`).
- [x] **AC-03:** Las pruebas negativas demuestran que pasar flags CLI más permisivos que `wasma.app.yaml` no debilita los límites de seguridad (`min(manifest, flag)` / strictest-wins). (`strictest_opt` en `crates/cli/src/commands/serve.rs`; verificado en `wi034_strictest_wins_and_protocol_validation_400_413_431_and_probes` pasando `--max-request-bytes 65536` sobre un manifiesto de `32` bytes -> `413`).
- [x] **AC-04:** `/readyz` cambia a `503` al iniciar el apagado mientras `/healthz` mantiene semántica de liveness, y las pruebas con señal real demuestran drenaje completo de solicitudes en vuelo. (`GET /healthz` y `GET /readyz` independientes con `shutting_down` atomic + graceful drain con `SIGTERM`/`SIGINT` en `crates/cli/src/commands/serve.rs`; verificado en `serve_hardening_test` y `serve_cloud_readiness_test`).
- [x] **AC-05:** Un componente alterado respecto a su hash/manifiesto de integridad es rechazado al arranque de `wasma serve` antes de aceptar tráfico. (`verify_startup_integrity` en `crates/cli/src/commands/serve.rs`; verificado en `wi034_startup_integrity_rejects_tampered_wasm_before_binding`).
- [x] **AC-06:** Existen resultados reproducibles publicados de pruebas de carga, saturación y estabilidad (soak), además de logs JSON estructurados verificados. (`scripts/bench-serve.ps1` + `docs/benchmarks/serve-hardening-baseline.md`, `323/323` líneas NDJSON válidas).
- [x] **AC-07:** Existe y se ha ejecutado un smoke test reproducible sobre una imagen de contenedor real construida desde `examples/aws-container-api/Dockerfile`. (`examples/aws-container-api/smoke-test.sh`, `examples/aws-container-api/smoke-test.ps1`, y job CI `example-aws-container-smoke` en `.github/workflows/ci.yml` ejecutado sobre `ubuntu-latest`).
