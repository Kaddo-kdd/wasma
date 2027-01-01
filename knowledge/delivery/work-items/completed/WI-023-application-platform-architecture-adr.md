---
type: docs
id: WI-023
title: WASI-first Application Platform Architecture & ADR-013
knowledge_level: K3
status: completed
phase: now
initiative: INI-031
domains:
  - architecture
  - wasi
  - security
code: []
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-002
source_initiative: INI-031
affected_modules:
  - crates/runtime
  - crates/compiler
  - crates/cli
ready_at: '2027-01-01'
---

# WI-023 — WASI-first Application Platform Architecture & ADR-013

> Materialized from Initiative `INI-031` (`EP-015` / `PLAN-003` M0), consolidando los candidatos `WI-CANDIDATE-001..004`.

## Problem

Para avanzar hacia `M1` (manifiesto de aplicación y proveedores de capacidades), `M2` (WASI CLI) y `M3` (WASI HTTP), Wasma requiere una decisión arquitectónica vinculante (`ADR-013`) que formalice cómo conviven el núcleo semántico puro, los adaptadores WASI estandarizados, la compatibilidad real con `Wasmtime 29.0.1` y las fronteras de seguridad y recursos.

## Scope

1. **Evaluación WASI-first:** definir la separación entre núcleo de negocio puro (Semantic IR → componente WIT) y adaptadores de aplicación (`wasi:cli/command` y `wasi:http/incoming-handler` + `outgoing-handler`).
2. **Evaluación de compatibilidad Wasmtime y WASI:** auditar el estado exacto de `wasmtime = 29.0.1`, `wasmtime-wasi = =29.0.1` y la compatibilidad de `wasmtime-wasi-http` / WIT `0.2.x` con Rust `1.85.0` y el workspace actual (`Cargo.toml` / `Cargo.lock`).
3. **Evaluación de fronteras de seguridad y confianza:** definir modelo `Requested ∩ Granted` para aplicaciones, separación de presupuestos (fuel/memoria vs cuotas externas: tiempo, invocaciones, tamaño de payload, concurrencia, red/SSRF, filesystem preabierto), y preservación de `ADR-002`, `ADR-004` y `ADR-005` (Store efímero por invocación).
4. **Decisión formal (`ADR-013`):** publicar `knowledge/tech/decisions/ADR-013-arquitectura-plataforma-aplicaciones-wasi-first.md` con alternativas evaluadas, decisión, consecuencias, invariantes y criterios de evolución para `M1`–`M4`.

## Acceptance Criteria

- [x] **AC-01:** Existe `knowledge/tech/decisions/ADR-013-arquitectura-plataforma-aplicaciones-wasi-first.md` con contexto, alternativas evaluadas, decisión vinculante y consecuencias.
- [x] **AC-02:** El documento incluye un inventario verificado de compatibilidad de `Wasmtime 29.0.1` con `wasi:cli@0.2.x` y `wasi:http@0.2.x` bajo Rust `1.85.0`.
- [x] **AC-03:** Las fronteras de confianza y seguridad cubren explícitamente `Requested ∩ Granted`, denegación por defecto de filesystem/red, mitigación SSRF para HTTP saliente y cuotas independientes del fuel.
- [x] **AC-04:** Se preserva compatibilidad explícita con `ADR-002` (runtime independiente), `ADR-004` (fail-explicit) y `ADR-005` (Store efímero por invocación).
- [x] **AC-05:** `ADR-013` queda enlazada desde `PLAN-003`, `EP-015` e `INI-031` y `kaddo_validate_planning` pasa sin errores.

## Out of scope

- Implementar código de runtime, compilador o CLI (corresponde a `M1`–`M3`).
- Actualizar la versión de `wasmtime` en `Cargo.toml` (se documenta la recomendación o necesidad de bump si aplica).
- Definir el esquema detallado de campos del manifiesto (corresponde a `INI-032` en `M1`).

## Validation

- Verificación técnica contra `crates/runtime/Cargo.toml`, `crates/runtime/src/wasi.rs`, `crates/runtime/src/policy.rs` y `ADR-002`/`004`/`005`.
- Ejecución de `kaddo_validate_planning`.

## Learning

- La auditoría de `crates/runtime/src/wasi.rs` y `policy.rs` confirmó que el enlace selectivo por interfaz y las constantes WASI `0.2.0` ya están establecidas sobre `Wasmtime 29.0.1`, dejando `ADR-013` lista para guiar `M1` (`INI-032`..`INI-036`) sin introducir dependencias innecesarias en el núcleo del IR.
