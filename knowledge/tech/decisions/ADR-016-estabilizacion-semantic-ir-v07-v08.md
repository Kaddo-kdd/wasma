# ADR-016: Promoción de Semantic IR `v0.7` y `v0.8` a Estables por Defecto

- **Estado:** Aceptado (`PLAN-003` M2 — Hito 1 hacia `Semantic IR v1.0`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `EP-018` (`INI-030`)
- **Relacionado con:** `ADR-010`, `ADR-011`, `ADR-012`, `WI-021`, `WI-022`

---

## 1. Contexto

Durante `WI-021`, Semantic IR `v0.7` (`i64`, aritmética comprobada `checked_*`, aritmética de negocio de punto fijo `mul_div_round`, bindings inmutables `let`/`local`, `option<T>` plano) y Semantic IR `v0.8` (`list<T>` acotado sin closures para `i32`, `i64`, `bool`) fueron implementados de extremo a extremo (IR, verificador, codegen, WIT, runtime y pruebas) detrás del flag `--experimental`.

En `WI-022` se fijó la promoción de `v0.7` y `v0.8` a estables como **Hito 1 hacia `Semantic IR v1.0`** durante `M1`–`M2`.

## 2. Decisión

Se promueven **Semantic IR `v0.7` y `v0.8` a estables por defecto** en `crates/ir/src/verifier.rs`:

- `verify_ir` y `compile_ir_to_wasm` aceptan `"0.7"` y `"0.8"` sin requerir `--experimental`.
- El flag `--experimental` queda reservado para las próximas extensiones impulsadas por `M3`–`M4` (`v0.9`: `enum`/`variant`, operaciones extendidas de `string`, listas de `string`/`Record` y capacidades/recursos WIT).
- Se preserva 100% de retrocompatibilidad con `v0.1`–`v0.6`.

## 3. Evidencia de promoción

- Pruebas E2E `crates/runtime/tests/ir_v07_runtime.rs` (3/3), `crates/runtime/tests/ir_v08_runtime.rs` (2/2, incluyendo `FuelExhausted` determinista en listas de 200 elementos) y `crates/runtime/tests/ir_evolution_benchmark.rs` (multi-dominio `v0.6`/`v0.7`/`v0.8`) aprobadas sin `--experimental`.
