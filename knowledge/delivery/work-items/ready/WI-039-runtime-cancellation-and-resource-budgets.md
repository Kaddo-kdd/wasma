---
type: feature
id: WI-039
title: Runtime Cancellation & Resource Budget Enforcement
status: ready
work_type: feature
priority: P0
increment: Incremento 1 — Runtime Reliability
knowledge_level: K4
initiative: INI-043
epic: EP-023
plan: PLAN-003
milestone: M7
depends_on:
  - WI-032
  - WI-033
  - WI-034
related_adrs:
  - ADR-004
  - ADR-005
  - ADR-013
  - ADR-015
  - ADR-020
candidate_adrs:
  - ADR-022
domains:
  - runtime
  - http
  - security
  - operations
affected_modules:
  - crates/runtime
  - crates/cli
  - website
created_at: '2027-01-02'
ready_at: '2027-01-02'
---

# WI-039 — Runtime Cancellation & Resource Budget Enforcement

## Objetivo

Garantizar que los presupuestos de ejecución de Wasma se apliquen efectivamente durante todo el ciclo de vida de una invocación —incluyendo operaciones guest y capacidades externas— con terminación real ante timeout, cero tareas huérfanas y liberación determinista de recursos.

## Alcance

- Auditar y endurecer la cancelación de tareas Tokio en el runtime WASI HTTP, Function-based HTTP y CLI (`ADR-022`).
- Evaluar e integrar mecanismos de cancelación efectiva (abort handles, cancellation tokens, Wasmtime epoch interruption y fuel) para garantizar terminación real al superar deadlines sin dejar tareas huérfanas tras errores, timeouts o desconexiones del cliente.
- Garantizar la liberación incondicional de `Store`, `ResourceTable`, conexiones TCP/HTTP y permisos de concurrencia en éxito, error y cancelación.
- Aplicar límites de payload durante la lectura y escritura de streams (sin recopilar cuerpos completos en memoria antes de verificar límites) y aplicar efectivamente `max_output_bytes` del manifiesto en todos los modos aplicables.
- Diferenciar presupuestos por operación, por invocación y globales, controlando el consumo acumulado de capacidades externas para impedir evasión fragmentando llamadas.
- Reforzar que los flags CLI nunca puedan debilitar los límites de seguridad del manifiesto (`strictest-wins`) en todos los modos de ejecución.
- Incorporar métricas estructuradas de recursos consumidos y causa exacta de terminación (`fuel`, `memory`, `deadline`, `output_bytes`, `external_quota`, `cancelled`).

### Presupuestos mínimos evaluados

Fuel · memoria lineal · tiempo de ejecución guest · tiempo de operaciones externas · deadline total de invocación · bytes de entrada · bytes de salida · cantidad de operaciones externas · concurrencia · recursos y handles abiertos · buffers mantenidos por el host.

## Criterios de aceptación

- [ ] **AC-01:** Una invocación que supera su deadline termina efectivamente y libera sus recursos.
- [ ] **AC-02:** No quedan tareas huérfanas después de responder con un error de timeout o ante desconexión del cliente.
- [ ] **AC-03:** Una operación externa lenta o bloqueada puede cancelarse efectivamente.
- [ ] **AC-04:** Los límites de payload se aplican durante el procesamiento de streams y no únicamente al finalizar.
- [ ] **AC-05:** `max_output_bytes` se aplica efectivamente en Function-based HTTP, Native WASI HTTP y CLI.
- [ ] **AC-06:** Los permisos de concurrencia se liberan tras éxito, error o cancelación.
- [ ] **AC-07:** Los presupuestos externos acumulados no pueden eludirse distribuyendo operaciones entre varias llamadas.
- [ ] **AC-08:** Se demuestra estabilidad mediante pruebas repetidas de saturación, timeout y cancelación.
- [ ] **AC-09:** Se documenta explícitamente qué recursos controla `fuel` y cuáles requieren presupuestos adicionales.
- [ ] **AC-10:** Las pruebas existentes continúan pasando sin regresiones.

## Estrategia de validación

- Fixtures de bucle lento/bloqueante y servidores upstream lentos (drip/stalled streams) verificando terminación dentro del deadline, contador de tareas activas volviendo a `0`, permisos de semáforo restaurados y rechazo en streaming antes de buffering completo.
- Pruebas repetidas (stress/soak corto determinista) + `cargo test --workspace` y `cargo clippy --workspace --all-targets -- -D warnings`.
