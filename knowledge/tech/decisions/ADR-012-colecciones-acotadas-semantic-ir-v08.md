---
type: adr
id: ADR-012
status: accepted
date: 2026-12-31
related_work_items:
  - WI-021
code:
  - crates/ir/src/model.rs
  - crates/ir/src/verifier.rs
  - crates/compiler/src/codegen.rs
  - crates/runtime/tests/ir_v08_runtime.rs
---

# ADR-012 — Colecciones tipadas `list<T>` e iteración acotada en Semantic IR v0.8 (`--experimental`)

## Context

Muchas reglas de negocio (totales de carrito, umbrales por ítem, conteo de elementos elegibles, búsqueda segura por índice) operan sobre colecciones de longitud variable. Sin embargo, introducir closures, funciones de primera clase o bucles no acotados rompería la simplicidad del verificador y abriría riesgos de consumo no controlado de memoria y CPU.

## Decision

1. **Versión experimental explícita (`ir_version: "0.8"`, requiere `--experimental`):** hereda todo `v0.5`, `v0.6` y `v0.7`, y añade `list<T>` plano (`T` en `i32`, `i64`, `bool`).
2. **Sin closures ni funciones de primera clase:** las operaciones sobre colecciones son **combinadores declarativos acotados** con terminación garantizada en `O(n)` pasos por iteración lineal sobre la longitud de la lista:
   - `list.new`: construye una lista tipada desde un arreglo finito de expresiones homogéneas.
   - `list.len`: retorna la longitud (`i32`) en `O(1)`.
   - `list.get`: acceso seguro por índice `i32` que retorna `option<T>` (`option.none` si `index < 0 || index >= len`, sin traps de memoria).
   - `list.sum`: suma acotada sobre `list<i64>` → `i64` (o `list<i32>` → `i32`).
   - `list.count_gte`: cuenta elementos `>= threshold` en `list<i64>` o `list<i32>` → `i32`.
3. **Política de límites de recursos:**
   - **Memoria:** acotada por `InstanceLimits` (`--max-memory-bytes`) del runtime (ADR-005).
   - **CPU / iteración:** cada iteración consume fuel de Wasmtime proporcional a `len`, por lo que listas grandes se detienen de forma determinista con `RuntimeError::FuelExhausted` si exceden `--fuel`.
   - **Interoperabilidad WIT:** `list<T>` se mapea 1:1 a `list<s32>`, `list<s64>` y `list<bool>` del WebAssembly Component Model (par `(ptr, len)` en Canonical ABI).

## Consequences

- Los agentes de IA pueden expresar agregaciones y consultas sobre listas sin inventar bucles arbitrarios ni closures.
- Todo acceso fuera de rango es seguro por construcción (`option.none`).
- El fuel y los límites de memoria siguen siendo la barrera determinista de contención en el runtime.
