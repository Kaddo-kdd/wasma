---
type: initiative
id: INI-043
title: HTTP Application Verification and Hardening
status: completed
completed_at: '2027-01-02'
knowledge_level: K3
domains:
  - http
  - testing
  - security
  - operations
related_capabilities:
  - HTTP Production Hardening
  - Interoperability & E2E Conformance
created_at: '2027-01-01'
reconciled_at: '2027-01-02'
external_links: []
horizon: M3 (3-4 weeks)
priority: P0
epic: EP-019
candidates:
  - id: WI-CANDIDATE-001
    title: "Declarative HTTP Request/Response Test Schema"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Esquema YAML para probar solicitudes/respuestas HTTP sin levantar sockets reales (base Rust en WI-028; integración E2E dual en WI-037)."
    materialized_as: WI-037
  - id: WI-CANDIDATE-002
    title: "HTTP Contract and Status Code Assertions"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Validar códigos de estado, headers, esquemas de body y errores controlados en ambas modalidades HTTP."
    materialized_as: WI-037
  - id: WI-CANDIDATE-003
    title: "External Service Failure Simulation"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Probar resiliencia ante 5xx, timeouts y respuestas truncadas de servicios externos."
    materialized_as: WI-037
  - id: WI-CANDIDATE-004
    title: "HTTP Production Hardening (Accept/Pool Bounds, Protocol Limits, Strictest-Wins, Signals, Integrity & Container Smoke)"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Cerrar las brechas operativas de WI-030 en wasma serve con pruebas reproducibles de saturación, apagado real y contenedor Docker."
    materialized_as: WI-034
  - id: WI-CANDIDATE-005
    title: "HTTP Concurrency and Instance Isolation (WI-030 baseline)"
    type: feature
    suggested_knowledge_level: K3
    expected_value: "Base inicial de concurrencia y /healthz entregada en WI-030; endurecimiento acotado desde aceptación en WI-034."
    materialized_as: WI-030
  - id: WI-CANDIDATE-006
    title: "Reference WASI HTTP App & Multi-Host Interoperability Conformance"
    type: chore
    suggested_knowledge_level: K3
    expected_value: "Aplicación HTTP de referencia verificada en Wasma y en al menos otro host WASI HTTP documentando garantías por runtime."
    materialized_as: WI-037
---

# HTTP Application Verification and Hardening

## Goal

Endurecer `wasma serve` para operación productiva verificada (concurrencia acotada desde aceptación, biblioteca HTTP madura, límites strictest-wins, readiness vs liveness, señales reales, integridad al arranque, pruebas de carga/soak y smoke test sobre imagen Docker real) y demostrar conformidad E2E e interoperabilidad multi-host con una aplicación HTTP de referencia (`ADR-020`).

## Scope

Endurecimiento productivo de `wasma serve`, evaluación de biblioteca HTTP madura en Rust, pruebas de carga/saturación/drenaje real, validación de contenedor Docker real, aplicación HTTP de referencia E2E y conformidad en Wasma + otro host WASI HTTP.

## Reconciliation (`ADR-020`, 2027-01-01)

Reabierta desde `completed` a `in-progress`: `WI-028` entregó `run_http_test_suite` offline y `WI-030` entregó una base inicial de `wasma serve` + `Dockerfile`, pero faltan el endurecimiento operativo completo (`WI-034`) y la conformidad E2E multi-host (`WI-037`).

## Dependencies

INI-040 (`WI-032`), INI-041 (`WI-036`), INI-042 (`WI-033`), INI-036, WI-030, ADR-020.

## Work Item Candidates & Materialized Work Items

- **WI-CANDIDATE-004** (`feature` / `K3` → **`WI-034`**, `completed`, `EP-019` / `v0.6.1`): HTTP Server Production Hardening (`hyper+tokio`, `strictest-wins`, integridad SHA-256 y Docker smoke).
- **WI-CANDIDATE-001 / 002 / 003 / 006** (`chore` / `K3` → **`WI-037`**, `completed`, `EP-019` / `v0.6.1`): Reference WASI HTTP Application & Multi-Host Interoperability Conformance (`wasma` + `wasmtime serve`).
- **WI-CANDIDATE-005** (`feature` / `K2` → **`WI-028`**, **`WI-030`**, `completed`, histórico): Línea base `run_http_test_suite` y `wasma serve` cloud-readiness inicial.
- **Consolidación `M7` / `EP-023` (2027-01-02):**
  - **`WI-039`** (`feature` / `K4`, **`completed`**, P0, `ADR-022`): Runtime Cancellation & Resource Budget Enforcement — `AbortOnDrop`, `engine.increment_epoch()`, cancelación de tareas salientes al hacer drop del estado, límites en streaming (`http_body_util::Limited`), `max_output_bytes`, presupuestos acumulados y pruebas de cero tareas huérfanas (`wi039_cancellation_and_budgets_test`, `wi038_wi039_cli_e2e_test`).
  - **`WI-041`** (`feature` / `K3`, **`completed`**, P1, `ADR-024`): Application Integrity & Production Lifecycle Hardening — perfil `--strict` verificando todos los artefactos en `.integrity.json`, soporte opcional Minisign, `/startupz`, `/readyz` (`503 draining`), `/metrics` y sanitización de logs (`wi041_strict_integrity_lifecycle_test`).
  - **`WI-042`** (`spike` / `K3`, **`completed`**, P1): Cross-Runtime Performance & Scalability Benchmarks — harness reproducible (`benchmarks/cross-runtime/`), datos brutos (`docs/benchmarks/cross-runtime-results.json`) e informe (`docs/benchmarks/cross-runtime-baseline.md`).
