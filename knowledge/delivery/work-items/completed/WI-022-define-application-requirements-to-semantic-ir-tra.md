---
type: docs
id: WI-022
title: M0 Baseline Reconciliation & Application-to-IR Traceability Matrix
knowledge_level: K2
status: completed
phase: now
initiative: INI-030
domains:
  - semantic-ir
  - governance
code: []
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-004
source_initiative: INI-030
affected_modules:
  - crates/ir
  - crates/compiler
  - crates/runtime
  - crates/cli
ready_at: '2027-01-01'
---

# WI-022 — M0 Baseline Reconciliation & Application-to-IR Traceability Matrix

> Materialized from Initiative `INI-030` (`EP-015` / `PLAN-003` M0), consolidando los candidatos `WI-CANDIDATE-001..004`.

## Problem

Antes de diseñar manifiestos de aplicaciones y soporte WASI CLI/HTTP en `PLAN-003` (`M1`–`M3`), es necesario reconciliar el estado técnico real tras la publicación de **Wasma `v0.4.0`** y el cierre de `WI-021` (`IR-P1..IR-P5`), y establecer una matriz verificable que mapee qué requisitos de aplicaciones ya están cubiertos por Semantic IR `v0.5`/`v0.6` (estables) y `v0.7`/`v0.8` (experimentales) frente a las brechas reales que deberán abordarse mediante spikes.

## Scope

1. Auditar y registrar la evidencia reconciliada de `WI-021` (`IR-P1..IR-P5`), `ADR-010`, `ADR-011`, `ADR-012` y la release `v0.4.0` sin reabrir trabajo completado.
2. Reconciliar el estado técnico del producto y preservar la trazabilidad de `PLAN-001` y `PLAN-002` (manteniendo abiertas sin duplicar `INI-013` e `INI-026`).
3. Publicar la matriz de trazabilidad en `knowledge/tech/application-ir-traceability-matrix.md` cubriendo:
   - Aplicaciones CLI (argumentos, env, stdin/stdout/stderr, exit codes, filesystem acotado).
   - Aplicaciones HTTP entrantes y salientes (método, ruta, headers, body, status codes, errores tipados, streaming acotado).
   - Composición de componentes (contratos WIT, recursos/handles, ownership).
   - Clasificación explícita por requisito: **cubierto (estable)**, **cubierto (experimental)**, **en capa adaptador/host (no en IR)** o **brecha candidata de IR** (vinculada a `INI-030` `WI-CANDIDATE-005..011`).

## Acceptance Criteria

- [x] **AC-01:** Existe `knowledge/tech/application-ir-traceability-matrix.md` contrastada con el código real de `crates/ir`, `crates/compiler`, `crates/runtime` y `knowledge/tech/semantic-ir-capability-inventory.md`.
- [x] **AC-02:** Cada capacidad del Semantic IR está etiquetada con su estado real (`v0.5`/`v0.6` estable, `v0.7`/`v0.8` `--experimental`, o brecha pendiente) con referencia a su ADR y suite de pruebas.
- [x] **AC-03:** La matriz distingue explícitamente qué responsabilidades pertenecen al núcleo semántico puro (Semantic IR) y cuáles a adaptadores WASI/host (sin contaminar el IR con primitivas de infraestructura).
- [x] **AC-04:** Se preserva el estado cerrado de `WI-021` y la trazabilidad de `INI-013` e `INI-026` sin duplicación.
- [x] **AC-05:** `kaddo_validate_planning` finaliza sin errores sobre `PLAN-003`.

## Out of scope

- Modificaciones al compilador, verificador o runtime.
- Implementar nuevas versiones del Semantic IR (se evalúan solo tras los spikes de `M1`–`M3`).
- Reabrir `WI-020` o `WI-021`.

## Validation

- Revisión cruzada contra `crates/ir/src/model.rs`, `crates/ir/src/verifier.rs`, `knowledge/tech/semantic-ir-capability-inventory.md` y `ADR-010`/`011`/`012`.
- Ejecución de `kaddo_validate_planning` y verificación de enlaces en documentación afectada.

## Learning

- Se definió el contrato formal de salida hacia **`Semantic IR v1.0`** dentro de `knowledge/tech/application-ir-traceability-matrix.md`, alineando la promoción de `v0.7`/`v0.8` con `M1`–`M2` y las extensiones `v0.9` por demanda con `M3`–`M4`.
