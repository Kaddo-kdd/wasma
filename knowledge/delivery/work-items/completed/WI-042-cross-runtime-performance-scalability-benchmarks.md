---
type: spike
id: WI-042
title: Cross-Runtime Performance & Scalability Benchmarks
status: completed
work_type: spike
priority: P1
increment: Incremento 3 — Empirical Validation & Adoption
knowledge_level: K3
initiative: INI-043
epic: EP-023
plan: PLAN-003
milestone: M7
depends_on:
  - WI-038
  - WI-039
  - WI-040
  - WI-041
related_adrs:
  - ADR-005
  - ADR-013
  - ADR-020
domains:
  - performance
  - http
  - runtime
  - benchmarking
affected_modules:
  - docs/benchmarks
  - examples
  - website
created_at: '2027-01-02'
ready_at: '2027-01-02'
completed_at: '2027-01-02'
---

# WI-042 — Cross-Runtime Performance & Scalability Benchmarks

## Objetivo

Construir una línea base reproducible y metodológicamente rigurosa que caracterice el rendimiento, consumo de recursos y comportamiento operativo de Wasma frente a runtimes y frameworks relevantes (coordinada con la metodología de `INI-008` / `knowledge/tech/baselines/benchmark-methodology.md`).

## Implementaciones comparadas

1. Wasma Function-based HTTP (`wasma serve`, `mode: function`).
2. Wasma Native WASI HTTP (`wasma serve`, `mode: wasi-http`).
3. Wasmtime standalone (`wasmtime serve`).
4. Node.js con Fastify.
5. Rust con Axum.

## Escenarios y métricas

- **Escenarios:** función de negocio simple, motor de reglas de negocio, JSON estructurado, HTTP multi-ruta, integración HTTP saliente controlada, carga concurrente, saturación, ejecución prolongada (soak), cold start, warm execution y ejecución en contenedores.
- **Métricas:** throughput, latencias p50/p95/p99, tiempo de arranque, CPU, memoria residente (RSS), tamaño de binarios/artefactos, tasa de errores, saturación y recuperación, tiempo/recursos de compilación, fuel por operación en Wasma y overhead de adaptadores y políticas de seguridad.

## Metodología obligatoria

- Lógica de negocio funcionalmente equivalente verificada por pruebas de equivalencia antes de medir.
- Versiones fijadas, condiciones controladas, separación explícita entre warm-up y medición, múltiples repeticiones, publicación de scripts y datos brutos, y distinción estricta entre resultados observados e hipótesis (sin afirmaciones comerciales ni generalizaciones desde un solo escenario).

## Criterios de aceptación

- [x] **AC-01:** Existe un conjunto reproducible de benchmarks versionados (`benchmarks/cross-runtime/`).
- [x] **AC-02:** Las implementaciones medidas superan pruebas automatizadas de equivalencia funcional (`verifyEquivalence` en `run_benchmarks.mjs`).
- [x] **AC-03:** Se documentan hardware, sistema operativo y versiones utilizadas (`docs/benchmarks/cross-runtime-results.json`, `docs/benchmarks/cross-runtime-baseline.md`).
- [x] **AC-04:** Se publican métricas de rendimiento y consumo de recursos (cold start, throughput RPS, p50/p95/p99, tamaño de artefacto, soak).
- [x] **AC-05:** Se documenta el comportamiento ante carga y recuperación post-carga (`post_load_recovery_ok: true`, `0` errores).
- [x] **AC-06:** Se ejecutan pruebas de estabilidad prolongada (*soak*) con duración y carga explícitas (`5 s`, `c=4`, `4,154`–`24,935` solicitudes, `0` errores; parametrizable vía `--soak-seconds`).
- [x] **AC-07:** Se identifica el overhead introducido por el aislamiento por solicitud (`Store` efímero + `ResourceTable` + fuel + `--strict`) frente a un isolate compartido.
- [x] **AC-08:** Los resultados pueden reproducirse localmente (`benchmarks/cross-runtime/README.md`).
- [x] **AC-09:** Se publica un informe técnico con fortalezas, limitaciones y oportunidades de optimización (`docs/benchmarks/cross-runtime-baseline.md`).
- [x] **AC-10:** No se establecen conclusiones generales de superioridad a partir de un único escenario y se reportan explícitamente los runtimes no instalados en el host (`wasmtime-standalone`, `rust-axum`).

## Estrategia de validación

- Suite de equivalencia funcional automatizada ejecutada sobre las 5 implementaciones + ejecución reproducible del harness con artefactos de salida versionados en `docs/benchmarks/`.
