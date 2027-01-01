---
title: Semantic IR (v1.0)
description: Referencia oficial del lenguaje declarativo Semantic IR v1.0 de Wasma — tipos, operadores, correspondencia WIT, aritmética de negocio, colecciones acotadas y compatibilidad.
---

**Semantic IR** es la representación intermedia declarativa y tipada que conecta una especificación funcional en Markdown con un componente **WebAssembly Component Model** verificable.

A diferencia del código imperativo libre, un documento Semantic IR es un archivo JSON pequeño, auditable y determinista que `wasma verify` valida estáticamente antes de compilar a `.wasm`. Desde **Wasma `v0.5.0`**, **`Semantic IR v1.0`** está congelado y estable por defecto ([ADR-019](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-019-promocion-semantic-ir-v1-0-estable.md), [JSON Schema `v1.0`](https://github.com/Kaddo-kdd/wasma/blob/main/crates/ir/schemas/ir.schema.v1.0.json)).

---

## Por qué existe Semantic IR

- **Verificable antes de compilar:** tipos, aridad, nombres de campos, versiones y contratos WIT se validan estáticamente con diagnósticos estructurados (`--format json`).
- **Determinista y acotado:** sin bucles arbitrarios, sin estado mutable compartido y con consumo de CPU gobernado por `--fuel`.
- **Agnóstico al LLM:** cualquier agente (o un humano) puede producir el mismo JSON y obtener el mismo binario `.wasm` bit a bit con el mismo hash `SHA-256`.
- **Núcleo semántico puro:** la lógica de negocio vive separada de HTTP, CLI y capacidades externas (`ADR-013`).

---

## Tipos soportados en `v1.0` y correspondencia WIT

| Tipo en Semantic IR | Tipo WIT | Estado | Detalles y fronteras |
| :--- | :--- | :---: | :--- |
| `i32` | `s32` | **Estable** | Entero de 32 bits con signo. |
| `i64` | `s64` | **Estable** | Entero de 64 bits con signo; base para aritmética comprobada y punto fijo (`ADR-011`). |
| `bool` | `bool` | **Estable** | Booleano estándar (`true` / `false`). |
| `string` | `string` | **Estable** | Cadena UTF-8 en memoria lineal guest (`ADR-010`). |
| `Record` | `record { ... }` | **Estable** | Estructura declarada en `types` con campos tipados. |
| `result<T, E>` | `result<T, E>` | **Estable** | Resultado tipado **plano** (`i32`, `i64`, `bool`, `string`, `Record`); sin anidamiento `result<result<...>>`. |
| `option<T>` | `option<T>` | **Estable** | Valor opcional **plano** (`i32`, `i64`, `bool`, `string`, `Record`). |
| `list<T>` | `list<T>` | **Estable** | Lista homogénea acotada para `T` en `i32`, `i64` o `bool` (`ADR-012`). |

---

## Catálogo de operadores (`v1.0`)

### 1. Valores, variables locales y control de flujo

| Operador | Campos principales | Retorno | Descripción |
| :--- | :--- | :--- | :--- |
| `const` | `type`, `value` | `T` | Constante escalar (`i32`, `i64`, `bool`, `string`). |
| `param` | `name` | `T` | Lee un parámetro declarado de la función. |
| `let` | `name`, `value`, `body` | tipo de `body` | Binding local inmutable disponible dentro de `body`. |
| `local` | `name` | `T` | Lee una variable declarada con `let`. |
| `if` | `condition`, `then`, `else` | `T` | Rama condicional tipada (`then` y `else` deben tener el mismo tipo). |
| `call` | `function`, `args` | `T` | Invoca otra función declarada en el mismo documento IR. |
| `call_import` | `module`, `name`, `args` | `T` | Invoca un import WIT declarado explícitamente (requiere autorización en `HostPolicy`). |

### 2. Aritmética entera, lógica y comparación

- **Entera (`i32` / `i64`):** `add`, `sub`, `mul`, `div_s`
- **Comparación:** `eq` (escalares y `string`), `lt_s`, `gte_s`
- **Lógica (`bool`):** `and`, `or`, `not`

### 3. Aritmética comprobada y de negocio (punto fijo `i64`)

Diseñada para dinero (centavos), tasas y porcentajes en puntos básicos sin traps silenciosos ni floats imprecisos (`ADR-011`):

| Operador | Campos principales | Retorno | Comportamiento ante fallo |
| :--- | :--- | :--- | :--- |
| `checked_add` | `left`, `right` (`i64`) | `result<i64, string>` | Retorna `err("overflow")` en desbordamiento. |
| `checked_sub` | `left`, `right` (`i64`) | `result<i64, string>` | Retorna `err("overflow")` en desbordamiento. |
| `checked_mul` | `left`, `right` (`i64`) | `result<i64, string>` | Retorna `err("overflow")` en desbordamiento. |
| `checked_div` | `left`, `right` (`i64`) | `result<i64, string>` | Retorna `err("division_by_zero")` o `err("overflow")`. |
| `mul_div_round` | `value`, `numerator`, `denominator`, `rounding` (`"trunc"` \| `"half_up"`) | `result<i64, string>` | Calcula `(value * numerator) / denominator` con redondeo explícito, sin overflow intermedio de 64 bits. |

### 4. Cadenas UTF-8 (`string`)

| Operador | Campos principales | Retorno | Descripción |
| :--- | :--- | :--- | :--- |
| `string.len` | `value` | `i32` | Longitud en bytes UTF-8. |
| `string.concat` | `left`, `right` | `string` | Concatena dos cadenas en memoria lineal guest. |
| `string.is_empty` | `value` | `bool` | `true` si la longitud es `0` (`O(1)`). |
| `string.starts_with` | `value`, `prefix` | `bool` | Comparación byte a byte acotada por `--fuel`. |
| `string.contains` | `value`, `needle` | `bool` | Búsqueda determinista de subcadena acotada por `--fuel`. |

### 5. Resultados (`result<T, E>`) y opcionales (`option<T>`)

- **Results:** `result.ok`, `result.err`, `result.is_ok`, `result.unwrap_ok`, `result.unwrap_err`.
- **Options:** `option.some`, `option.none`, `option.is_some`, `option.unwrap_or`.

### 6. Registros y colecciones acotadas (`list<T>`)

- **Records:** `record.construct`, `record.get`.
- **Lists (`ADR-012`, sin closures, gobernadas por `--fuel` y `--max-memory-bytes`):**
  - `list.new` (`type`, `items`)
  - `list.len` (`value`) → `i32`
  - `list.get` (`value`, `index`) → `option<T>` *(acceso seguro sin panic fuera de rango)*
  - `list.sum` (`value`) → `i32` / `i64`
  - `list.count_gte` (`value`, `threshold`) → `i32`

---

## Ejemplo reproducible en `Semantic IR v1.0`

Guarda este archivo como `order_pricing.json` — suma un carrito `list<i64>` y aplica un 15% de descuento VIP (`mul_div_round` con redondeo `half_up`) cuando el código promocional empieza por `"VIP-"`:

```json
{
  "ir_version": "1.0",
  "spec_version": 1,
  "functions": [
    {
      "name": "compute_order_total",
      "export": true,
      "params": [
        { "name": "prices", "type": "list<i64>" },
        { "name": "promo", "type": "string" }
      ],
      "returns": "result<i64, string>",
      "requirements": ["COM-01"],
      "body": {
        "op": "let",
        "name": "subtotal",
        "value": { "op": "list.sum", "value": { "op": "param", "name": "prices" } },
        "body": {
          "op": "if",
          "condition": {
            "op": "string.starts_with",
            "value": { "op": "param", "name": "promo" },
            "prefix": { "op": "const", "type": "string", "value": "VIP-" }
          },
          "then": {
            "op": "mul_div_round",
            "value": { "op": "local", "name": "subtotal" },
            "numerator": { "op": "const", "type": "i64", "value": 8500 },
            "denominator": { "op": "const", "type": "i64", "value": 10000 },
            "rounding": "half_up"
          },
          "else": {
            "op": "result.ok",
            "type": "result<i64, string>",
            "value": { "op": "local", "name": "subtotal" }
          }
        }
      }
    }
  ]
}
```

Verifica y compila directamente (sin `--experimental`):

```sh
wasma verify order_pricing.json
wasma build order_pricing.json --output order_pricing.wasm
wasma inspect order_pricing.wasm
```

---

## Evolución y compatibilidad retroactiva

El versionamiento del **Semantic IR** es independiente del SemVer de `wasma` CLI. Wasma conserva 100% de compatibilidad con versiones anteriores (`v0.1`–`v1.0`):

| Versión IR | Estado | Qué incorporó | ADR |
| :--- | :---: | :--- | :--- |
| `0.5` | Estable | Component Model, `Record`, contratos WIT e imports autorizados | `ADR-001` |
| `0.6` | Estable | `string` UTF-8 y `result<T, E>` plano | `ADR-010` |
| `0.7` | Estable | `i64`, `checked_*`, `mul_div_round`, `let`/`local`, `option<T>` | `ADR-011`, `ADR-016` |
| `0.8` | Estable | Colecciones acotadas `list<T>` sin closures | `ADR-012`, `ADR-016` |
| `0.9` | Estable | Predicados deterministas `string.is_empty`, `starts_with`, `contains` | `ADR-017` |
| **`1.0`** | **Estable (actual)** | **Especificación y JSON Schema congelados (`kaddo:wasma@1.0.0`)** | `ADR-019` |

---

## Qué NO es Semantic IR (límites de diseño)

Semantic IR **no busca ser un lenguaje de programación de propósito general**. Quedan explícitamente fuera de `v1.0`:

- Bucles no acotados (`while`/`loop` arbitrarios), recursión general o closures de primera clase.
- Primitivas de red, HTTP, filesystem, relojes o proveedores cloud dentro del IR (esas capacidades viven en adaptadores WASI y políticas `HostPolicy`, ver [Seguridad](/docs/security/) y [Runtime](/docs/runtime/)).
- Estado global mutable entre invocaciones (cada ejecución corre en un Store efímero aislado).
