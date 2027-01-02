---
type: delivery-plan
id: PLAN-003
title: Wasma Verifiable Application Platform
status: in-progress
horizon: Q1–Q3 2027 (14–18 semanas estimadas)
depends_on:
  - PLAN-001
  - PLAN-002
objective: >-
  Evolucionar Wasma desde una toolchain de componentes hacia una plataforma
  WASI-first para construir, componer, verificar y ejecutar aplicaciones CLI y
  HTTP verificables sin dependencia de un LLM en runtime.
success_criteria:
  - Una especificación Markdown puede convertirse en una aplicación CLI ejecutable bajo contratos WASI estándar.
  - Una especificación Markdown puede convertirse en una aplicación HTTP ejecutable bajo contratos WASI HTTP.
  - Las aplicaciones utilizan Semantic IR, contratos WIT y pruebas declarativas sin requerir un LLM en runtime.
  - Las capacidades externas (filesystem, HTTP saliente, etc.) se solicitan y autorizan explícitamente bajo deny-by-default.
  - El consumo de recursos internos (fuel, memoria) y externos (cuotas, timeouts, tamaño de payload, concurrencia) puede limitarse independientemente.
  - Los componentes de negocio pueden reutilizarse y componerse entre CLI y HTTP rechazando contratos incompatibles antes de ejecutar.
  - Existe interoperabilidad WASI documentada, compatibilidad con componentes previos y pipelines multiplataforma en verde.
  - Existe evidencia reproducible de construcción autónoma mediante agentes IA y validación externa de adopción.
  - Semantic IR v1.0 promovido a estable con especificación congelada, JSON Schema versionado, compatibilidad retroactiva (v0.5–v1.0), suite de conformidad multi-dominio y ADR de promoción validada contra aplicaciones CLI, HTTP y compuestas.
milestones:
  - id: M0
    title: Technical Baseline & Plan Reconciliation
    priority: P0
    estimated_duration: 1 week
    exit_criteria:
      - El estado real de las versiones del Semantic IR (v0.5/v0.6 estables, v0.7/v0.8 experimentales) está documentado y reconciliado con WI-021.
      - Los trabajos existentes (PLAN-001, PLAN-002, WI-020, WI-021, ADRs 002–012) conservan su trazabilidad sin duplicación.
      - Se han identificado las capacidades adicionales del IR necesarias para aplicaciones CLI y HTTP.
      - Existe una decisión arquitectónica aprobada (ADR) para la plataforma de aplicaciones WASI-first.
  - id: M1
    title: Application & Capability Foundation
    priority: P0
    estimated_duration: 2 weeks
    exit_criteria:
      - Existe un manifiesto declarativo de aplicación validable y versionado.
      - El entrypoint y el WIT world pueden identificarse y verificarse estáticamente.
      - Las capacidades se resuelven mediante contratos y toda capacidad no concedida es rechazada (Requested ∩ Granted).
      - Las llamadas externas pueden simularse de forma determinista mediante pruebas declarativas.
      - Los límites externos (tiempo, invocaciones, tamaño, concurrencia) son independientes y complementarios al fuel.
  - id: M2
    title: WASI CLI Applications
    priority: P1
    estimated_duration: 2-3 weeks
    exit_criteria:
      - Una aplicación CLI generada desde Markdown puede compilarse con un entrypoint WASI Command compatible.
      - Recibe argumentos/variables autorizados, procesa entradas y produce salidas/errores según contrato.
      - El acceso a filesystem es explícito, acotado y denegado por defecto.
      - Dispone de pruebas declarativas reproducibles y se ejecuta bajo límites de recursos sin LLM en runtime.
  - id: M3
    title: WASI HTTP Applications
    priority: P1
    estimated_duration: 3-4 weeks
    exit_criteria:
      - Un componente Wasma atiende solicitudes mediante un contrato WASI HTTP y existe al menos una aplicación HTTP generada desde Markdown.
      - Las solicitudes HTTP salientes están sujetas a políticas explícitas (destinos, métodos, red privada/metadatos bloqueados, timeouts y límites de tamaño).
      - Los servicios externos pueden simularse en pruebas declarativas y las instancias mantienen aislamiento.
      - Se demuestra interoperabilidad con al menos un host WASI HTTP compatible adicional documentando sus garantías.
  - id: M4
    title: Application Composition & Verification
    priority: P1
    estimated_duration: 2-3 weeks
    exit_criteria:
      - Una aplicación puede ensamblarse a partir de múltiples componentes verificando compatibilidad WIT antes de ejecutar.
      - Se puede sustituir un componente compatible de forma controlada.
      - Las interacciones entre componentes son verificables y reportan consumo de fuel, capacidades y errores por componente.
      - El mismo componente de negocio se reutiliza desde HTTP y CLI.
  - id: M5
    title: Application Developer Experience
    priority: P1
    estimated_duration: 2 weeks
    exit_criteria:
      - Existen plantillas reproducibles para CLI y HTTP y flujo unificado de CLI (init, verify, build, test, inspect, profile, exec, serve).
      - Un agente IA puede construir y reparar aplicaciones siguiendo la skill oficial actualizada.
      - Las aplicaciones pueden empaquetarse con manifiesto de integridad y ejecutarse de forma portable.
  - id: M6
    title: Reference Applications & External Validation
    priority: P2
    estimated_duration: 2-3 weeks
    exit_criteria:
      - Existen aplicaciones de referencia CLI y HTTP completas y reproducibles reutilizando componentes de negocio.
      - Los agentes IA construyen y verifican aplicaciones sobre pruebas independientes.
      - Existe evidencia real de adopción por desarrolladores externos bajo la metodología de INI-026 / AN-075.
  - id: M7
    title: Application Platform Consolidation & Production Readiness
    priority: P0
    estimated_duration: 4-6 weeks
    exit_criteria:
      - HTTP y HTTPS salientes operan sobre cliente HTTP maduro con TLS verificado, Requested ∩ Granted, DNS pinning, política de redirecciones segura y paridad real/mock desde CLI (WI-038).
      - Cancelación efectiva, cero tareas huérfanas, límites en streaming, max_output_bytes y presupuestos acumulados verificados en todos los modos de ejecución (WI-039).
      - Generación determinista de adaptadores WASI HTTP multi-ruta y CLI tipados reutilizando el mismo componente de negocio puro sin acoplar HTTP/CLI al Semantic IR v1.0 (WI-040).
      - Perfil estricto de producción con verificación de integridad de todos los artefactos, probes liveness/readiness/startup separados, graceful shutdown probado con SIGTERM real y observabilidad sanitizada (WI-041).
      - Benchmarks comparativos reproducibles (Wasma dual-mode, Wasmtime, Fastify, Axum) y 4 aplicaciones de referencia reales verificadas sin LLM y con corrida empírica de agente (WI-042, WI-043).
risks:
  - "R-01 IR overengineering: mitigado mediante evolución impulsada exclusivamente por casos de referencia, spikes y criterios verificables."
  - "R-02 WASI compatibility: mitigado mediante inventarios explícitos de versiones, pruebas de interoperabilidad con componentes externos y ADRs."
  - "R-03 Capability escalation: mitigado mediante permisos explícitos deny-by-default (Requested ∩ Granted) y pruebas negativas de seguridad."
  - "R-04 External resource consumption: mitigado mediante cuotas independientes del fuel para llamadas externas, buffers, tiempo, concurrencia y operaciones del host."
  - "R-05 Loss of determinism: mitigado mediante proveedores deterministas para pruebas y separación estricta entre núcleo semántico puro y efectos externos."
  - "R-06 Excessive dependency coupling: mitigado mediante contratos WIT, separación de capas y proveedores de capacidades desacoplados del Semantic IR."
  - "R-07 AI-generated testing bias: mitigado mediante acceptance suites independientes, trazabilidad de requisitos y prohibición de debilitar expectativas."
references:
  - knowledge/delivery/plans/PLAN-001-wasma-production-runtime-release-delivery.md
  - knowledge/delivery/plans/PLAN-002-wasma-developer-experience-agent-readiness-adoption.md
  - knowledge/delivery/work-items/completed/WI-020-wasma-v03x-stabilization-dx-adoption.md
  - knowledge/delivery/work-items/completed/WI-021-semantic-ir-evolution-stabilization-expressiveness.md
  - knowledge/tech/semantic-ir-capability-inventory.md
  - knowledge/tech/decisions/ADR-002-runtime-independiente.md
  - knowledge/tech/decisions/ADR-004-seguridad-minima-transversal.md
  - knowledge/tech/decisions/ADR-005-store-efimero-invariantes-aislamiento.md
  - knowledge/tech/decisions/ADR-009-arquitectura-integracion-aplicaciones-nodejs-ts.md
  - knowledge/tech/decisions/ADR-010-estabilizacion-semantic-ir-v06.md
  - knowledge/tech/decisions/ADR-011-aritmetica-negocio-punto-fijo-i64.md
  - knowledge/tech/decisions/ADR-012-colecciones-acotadas-semantic-ir-v08.md
  - knowledge/tech/decisions/ADR-013-arquitectura-plataforma-aplicaciones-wasi-first.md
  - knowledge/tech/decisions/ADR-014-manifiesto-declarativo-aplicaciones-wasma.md
  - knowledge/tech/decisions/ADR-015-proveedores-capacidades-presupuestos-externos.md
  - knowledge/tech/decisions/ADR-016-estabilizacion-semantic-ir-v07-v08.md
  - knowledge/tech/decisions/ADR-017-semantic-ir-v09-operaciones-string.md
  - knowledge/tech/decisions/ADR-018-composicion-multicomponente-observabilidad.md
  - knowledge/tech/decisions/ADR-019-promocion-semantic-ir-v1-0-estable.md
  - knowledge/tech/decisions/ADR-020-arquitectura-http-dual-y-reconciliacion-wasi-http.md
  - knowledge/tech/decisions/ADR-021-transporte-http-https-saliente-hyper-rustls.md
  - knowledge/tech/decisions/ADR-022-cancelacion-efectiva-y-presupuestos-runtime.md
  - knowledge/tech/decisions/ADR-023-adaptadores-wasi-multiruta-y-cli-tipados.md
  - knowledge/tech/decisions/ADR-024-perfil-estricto-integridad-ciclo-vida-produccion.md
  - knowledge/tech/application-ir-traceability-matrix.md
---

# PLAN-003 — Wasma Verifiable Application Platform

## 1. Contexto y reconciliación inicial (baseline `v0.4.0`)

`PLAN-003` parte del estado real verificado tras la publicación de **Wasma `v0.4.0`**:

- **`PLAN-001`** consolidó el compilador determinista, runtime standalone (`Wasmtime 29.0.1`), seguridad/fuel/memoria, WASI Preview 2 (`AN-044`, `AN-045`, `AN-049`, `AN-050`) y benchmarks.
- **`PLAN-002`** cerró 17 de 19 iniciativas activas (`wasma inspect`, invocación tipada WIT, diagnósticos JSON, `wasma profile`, Wasma Agent Skill evaluada `10/10` en Antigravity/Claude Code/Codex, POC Node.js/TS `ADR-009`, Homebrew Tap, Scoop Bucket, `install.sh`). Permanecen abiertas únicamente `INI-013` (moderación final de WinGet PR `#511004`) e `INI-026` (piloto externo `AN-075`), que **se preservan y no se duplican**.
- **`WI-020`** estabilizó CI, consistencia de versiones internas (`scripts/check_internal_versions.py`) y pruebas ejecutables de documentación.
- **`WI-021`** completó `IR-P1..IR-P5`: **Semantic IR `v0.6` estable** por defecto (`ADR-010`), **`v0.7` experimental** (`i64`, aritmética comprobada, `mul_div_round` punto fijo `ADR-011`, `let`/`local`, `option<T>`) y **`v0.8` experimental** (`list<T>` acotado sin closures `ADR-012`), junto con el inventario canónico y la Agent Skill actualizada.

## 2. Principios arquitectónicos

WASI-first · WebAssembly Component Model · Explicit WIT contracts · Capability-based execution · Deny-by-default · Pure semantic core · Host independence · Composable applications · Verification by design · Progressive IR expressiveness · Independent runtime execution · Reproducible artifacts · Explicit resource budgets.

La lógica de negocio se mantiene desacoplada de HTTP, CLI y capacidades externas; no se incorporan primitivas específicas de proveedores cloud dentro del núcleo del Semantic IR.

## 3. Workstream transversal — Semantic IR Evolution (Meta: `Semantic IR v1.0` estable)

`WI-021` permanece cerrada como línea base entregada (`v0.6` estable, `v0.7`/`v0.8` experimentales). El objetivo transversal de `PLAN-003` es alcanzar **`Semantic IR v1.0` estable** validado contra aplicaciones reales:

- **`M0`:** definir el contrato de salida de `Semantic IR v1.0` y la matriz de trazabilidad Aplicaciones → IR (`WI-022`).
- **`M1`–`M2`:** validar y promover `v0.7` y `v0.8` a estables mediante aplicaciones CLI reales.
- **`M3`–`M4`:** incorporar en `v0.9` experimental únicamente las extensiones demostradas por spikes de HTTP y composición (p. ej. `enum`/`variant`, operaciones clave de `string`, listas de compuestos/bytes, invocación de capacidades/recursos WIT).
- **`M5`–`M6`:** congelar especificación, JSON Schema `v1.0`, compatibilidad retroactiva (`v0.5`–`v1.0`), Agent Skill, suite de conformidad y ADR formal de promoción a `Semantic IR v1.0`.

Las brechas candidatas se gestionan en `INI-030` (`WI-CANDIDATE-005..011`) y se materializan solo cuando un spike o aplicación de referencia demuestre su necesidad concreta.

## 4. Mapa de releases (reconciliado con `v0.4.0` publicada)

> **Reconciliación M3 / `EP-019` (`ADR-020`) y Consolidación M7 / `EP-023` (2027-01-02):** `EP-019` (`WI-031`..`WI-037`) fue cerrada formalmente en **Wasma `v0.6.1`** con evidencia CI verificada de arquitectura HTTP dual, `wasi:http/incoming-handler`, `wasi:http/outgoing-handler`, `hyper+tokio`, adaptadores deterministas e interoperabilidad con `wasmtime serve`. Para evolucionar hacia aplicaciones reales en producción sin reabrir el historial cerrado de `EP-019` ni duplicar `INI-041`..`INI-043`, se crea el Milestone de consolidación **`M7` (`EP-023`)** con 6 Work Items preparados en `ready/` (**`WI-038`..`WI-043`**) organizados en 3 incrementos: *Runtime Reliability* (`WI-038`, `WI-039`), *Expressiveness & Production Readiness* (`WI-040`, `WI-041`) y *Empirical Validation & Adoption* (`WI-042`, `WI-043`).

La versión del Semantic IR es independiente del SemVer de Wasma:

- **Wasma `v0.4.x`** (base actual `v0.4.0` publicada): Application and Capability Foundation (`M0`–`M1`).
- **Wasma `v0.5.x`:** CLI Application Preview (`M2`).
- **Wasma `v0.6.x`:** HTTP Application Preview (`M3`).
- **Wasma `v0.7.x`:** Application Composition and Verification (`M4`).
- **Wasma `v0.8.x`:** Application Developer Experience and Packaging (`M5`–`M6`).

## 5. Fuera de alcance

Lenguaje de propósito general, sistema operativo, servidor de bases de datos, ecosistema propietario de paquetes, IDE, hosting administrado, marketplace remoto, implementación de todos los estándares WASI, acceso irrestricto a filesystem/red, integraciones específicas por proveedor cloud y certificación formal de sistemas críticos.
