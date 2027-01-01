# ADR-019: Promoción de Semantic IR `v1.0` a Versión Estable Congelada

- **Estado:** Aceptado (`PLAN-003` M6 — Meta transversal `Semantic IR v1.0`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `EP-022` (`INI-030`, `INI-050`, `INI-051`)
- **Relacionado con:** `ADR-003`, `ADR-010`, `ADR-011`, `ADR-012`, `ADR-016`, `ADR-017`, `WI-021`, `WI-022`

---

## 1. Contexto

A lo largo de `WI-021` y `PLAN-003` (`M0`–`M6`), Semantic IR evolucionó incrementalmente desde `v0.5` hasta `v0.9`, validando cada bloque contra compilación determinista a WebAssembly Component Model, contratos WIT, pruebas de frontera, contención de fuel y aplicaciones reales (CLI, HTTP y compuestas).

## 2. Decisión

Se congela y promueve **`Semantic IR v1.0`** (`"ir_version": "1.0"`, WIT `package kaddo:wasma@1.0.0;`) como **versión estable por defecto**:

- **Tipos estables (`v1.0`):** `i32`, `i64`, `bool`, `string` (UTF-8), `Record`, `result<T, E>` (plano), `option<T>` (plano), `list<T>` (`i32`, `i64`, `bool`).
- **Operadores estables (`v1.0`):**
  - Base (`v0.5`): `const`, `param`, `add`, `sub`, `mul`, `div_s`, `eq`, `lt_s`, `gte_s`, `and`, `or`, `not`, `if`, `call`, `call_import`, `record.construct`, `record.get`.
  - Strings & Results (`v0.6` + `v0.9`): `string.len`, `string.concat`, `string.is_empty`, `string.starts_with`, `string.contains`, `result.ok`, `result.err`, `result.is_ok`, `result.unwrap_ok`, `result.unwrap_err`.
  - Aritmética de negocio, locales y opcionales (`v0.7`): `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `mul_div_round` (`trunc` / `half_up`), `let`, `local`, `option.some`, `option.none`, `option.is_some`, `option.unwrap_or`.
  - Colecciones acotadas (`v0.8`): `list.new`, `list.len`, `list.get`, `list.sum`, `list.count_gte`.
- **Retrocompatibilidad:** las versiones `v0.1`–`v0.9` continúan siendo soportadas sin cambios silenciosos de semántica.
- **Schema congelado:** `crates/ir/schemas/ir.schema.v1.0.json` (preservando schemas históricos).
- **Fuera de `v1.0`:** bucles no acotados, closures, primitivas de red/filesystem/cloud dentro del IR y estado mutable entre invocaciones.

## 3. Evidencia

- Suite de conformidad multi-versión (`v0.5`..`v1.0`) y aplicaciones de referencia CLI/HTTP (`INI-050` Comercio + `INI-051` Servicio de Decisiones) en `crates/runtime/tests/ir_v1_0_conformance.rs`.
- `skills/wasma/context/semantic-ir.md` y `skills/wasma/COMPATIBILITY.md` sincronizados con `Semantic IR v1.0`.
