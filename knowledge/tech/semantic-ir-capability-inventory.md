# Semantic IR Capability Inventory & Evolution Matrix (`WI-021 / IR-P1`)

Inventario verificable del estado actual de Semantic IR en Wasma, derivado directamente de `crates/ir/src/model.rs`, `crates/ir/src/verifier.rs` y `crates/compiler/src/codegen.rs`.

## 1. Matriz de tipos y correspondencia WIT

| Tipo Semantic IR | Versión IR | Estado | Tipo WIT | Notas / Fronteras |
| :--- | :---: | :---: | :--- | :--- |
| `i32` | `0.1`–`0.6` | **Estable** | `s32` | Entero 32-bit con signo; aritmética envolvente (sin overflow checked en v0.5/v0.6). |
| `bool` | `0.1`–`0.6` | **Estable** | `bool` | Booleano estándar. |
| `Record` | `0.4`–`0.6` | **Estable** | `record { ... }` | Campos de tipos soportados por la versión del documento. |
| `string` | `0.6` | **Estable (ADR-010)** | `string` | UTF-8 en memoria lineal guest; `string.len` devuelve longitud en bytes UTF-8. |
| `result<T, E>` | `0.6` | **Estable (ADR-010)** | `result<T, E>` | Payload **plano** (`i32`, `bool`, `string`, `Record`); anidamiento rechazado (`E_UNKNOWN_TYPE`). |
| `i64` | `0.7`–`0.8` | **Estable (ADR-016)** | `s64` | Aritmética comprobada (`checked_*`), `let`/`local`, y `mul_div_round` (ADR-011). |
| `option<T>` | `0.7`–`0.8` | **Estable (ADR-016)** | `option<T>` | Payload plano (`i32`, `i64`, `bool`, `string`, `Record`); `option.some/none/is_some/unwrap_or`. |
| `list<T>` | `0.8` | **Estable (ADR-016)** | `list<T>` | `T` en `i32`, `i64`, `bool`; `list.new`, `list.len`, `list.get -> option<T>`, `list.sum`, `list.count_gte` (ADR-012). |

## 2. Operadores soportados actualmente

- **v0.5 (estable):** `const`, `param`, `add`, `sub`, `mul`, `div`, `rem`, `eq`, `ne`, `lt`, `le`, `gt`, `ge`, `and`, `or`, `not`, `if`, `record`, `field`, `call`, `import_call`.
- **v0.6 (estable por ADR-010):** todo v0.5 + `string.len`, `string.concat`, comparación `eq`/`ne` sobre `string`, `result.ok`, `result.err`, `result.is_ok`, `result.unwrap_ok`, `result.unwrap_err`.
- **v0.7 (estable por ADR-016, ADR-011):** todo v0.6 + `i64`, `checked_add`, `checked_sub`, `checked_mul`, `checked_div`, `mul_div_round` (`trunc`/`half_up`), `let`, `local`, `option.some`, `option.none`, `option.is_some`, `option.unwrap_or`.
- **v0.8 (estable por ADR-016, ADR-012):** todo v0.7 + `list.new`, `list.len`, `list.get`, `list.sum`, `list.count_gte`.
- **v0.9 / v1.0 (estable por ADR-019, ADR-017):** todo v0.8 + `string.is_empty`, `string.starts_with`, `string.contains`; schema congelado en `crates/ir/schemas/ir.schema.v1.0.json` y WIT `package kaddo:wasma@1.0.0;`.

## 3. Limitaciones actuales documentadas

1. **Aritmética de 32 bits (`i32`):** cálculos monetarios grandes requieren reordenamiento algebraico (como en `discount-calculator`) hasta introducir `i64` y aritmética comprobada en `IR-P2` / `IR-P3`.
2. **Sin variables locales (`let`):** subexpresiones repetidas aumentan el tamaño del JSON y el fuel consumido hasta `IR-P2`.
3. **Sin colecciones (`list<T>`):** reglas sobre carritos o listas de ítems se difieren a `IR-P4` con iteración acotada.
4. **Payload plano en `result<T, E>`:** `result<result<...>>` se rechaza explícitamente en v0.6 estable.
