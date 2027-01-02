---
type: epic
id: EP-023
title: Application Platform Consolidation
status: completed
completed_at: '2027-01-02'
ci_evidence:
  - "CI run 53323052135 (commit 9277e48, 9/9 jobs success across ubuntu-latest, windows-latest, macos-latest)"
  - "Website run 53323052110 (commit 9277e48, 2/2 jobs success: website + documentation-smoke)"
outcome: >-
  Consolidar la plataforma de aplicaciones Wasma v0.6.1 hacia aplicaciones
  reales con transporte HTTP/HTTPS saliente productivo, cancelación y
  presupuestos efectivos en todo el ciclo de vida, adaptadores WASI HTTP/CLI
  multi-ruta tipados, perfil estricto de integridad/ciclo de vida productivo,
  benchmarks comparativos reproducibles y cuatro aplicaciones de referencia
  end-to-end.
plan: PLAN-003
milestone: M7
decisions:
  - ADR-013
  - ADR-015
  - ADR-019
  - ADR-020
  - ADR-021
  - ADR-022
  - ADR-023
  - ADR-024
candidate_adrs: []
related_initiatives:
  - INI-041
  - INI-042
  - INI-043
  - INI-050
  - INI-051
  - INI-052
success_criteria:
  - >-
    HTTP y HTTPS salientes operan sobre un cliente maduro con TLS verificado,
    Requested ∩ Granted, DNS pinning, política de redirecciones segura y
    paridad real/mock verificada desde CLI.
  - >-
    Los timeouts y presupuestos (fuel, memoria, streams, max_output_bytes,
    operaciones externas acumuladas) terminan efectivamente las invocaciones
    sin tareas huérfanas ni fugas de recursos.
  - >-
    wasma build genera determinísticamente adaptadores WASI HTTP multi-ruta y
    CLI tipados reutilizando el mismo componente de negocio puro sin acoplar
    HTTP/CLI al Semantic IR v1.0.
  - >-
    Existe un perfil estricto de producción con verificación de integridad de
    todos los artefactos, probes liveness/readiness/startup separados,
    graceful shutdown probado con SIGTERM real y observabilidad sanitizada.
  - >-
    Existen benchmarks comparativos reproducibles contra Wasmtime standalone,
    Node.js/Fastify y Rust/Axum, y cuatro aplicaciones de referencia reales
    validadas sin LLM en runtime y con al menos una corrida empírica de agente.
---

# EP-023 — Application Platform Consolidation (`PLAN-003` / `M7`)

## Contexto y decisión de reconciliación

`EP-019` (`PLAN-003` M3) fue cerrada formalmente tras completar `WI-031`..`WI-037` y publicar **Wasma `v0.6.1`**. Para no alterar el historial verificado de `EP-019` ni duplicar iniciativas existentes (`INI-041`, `INI-042`, `INI-043`), la fase de consolidación se organiza como **Milestone `M7` (`EP-023`)** en `PLAN-003`, reutilizando las iniciativas existentes y materializando los Work Items incrementales `WI-038`..`WI-043` en tres incrementos:

1. **Incremento 1 — Runtime Reliability (`P0`):** `WI-038` (`INI-042`), `WI-039` (`INI-043`).
2. **Incremento 2 — Application Expressiveness & Production Readiness (`P1`):** `WI-040` (`INI-041`), `WI-041` (`INI-043`).
3. **Incremento 3 — Empirical Validation & Adoption (`P1`):** `WI-042` (`INI-043`), `WI-043` (`INI-041` coordinada con `EP-022`/`INI-050`..`INI-052`).
