---
title: Inspección, ejecución y control de fuel
description: Cómo inspeccionar un componente WebAssembly, ejecutarlo con wasma run, interpretar errores y gestionar presupuestos de fuel.
---

Esta guía explica cómo trabajar con un componente `.wasm` generado por **Wasma**
(`wasma` CLI), desde identificar sus funciones exportadas hasta ejecutarlo con cuotas
deterministas de fuel. Todos los ejemplos usan `discount-calculator.wasm` del flujo
[De la especificación a WebAssembly con IA](/docs/ai-workflow/).

## 1. Inspección de un componente WebAssembly

> **Estado actual de la CLI:** `wasma` dispone hoy de cinco subcomandos
> (`build`, `verify`, `test`, `run`, `publish`) y **todavía no incluye un subcomando
> `inspect`**. Esta brecha se mantiene registrada como mejora independiente.

Para inspeccionar un `.wasm` sin depender de la especificación Markdown original:

### A. Inspección directa del binario `.wasm` con `wasm-tools`

Todo componente generado por Wasma cumple el **WebAssembly Component Model** e
incrusta sus tipos WIT. Con [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools):

```sh
wasm-tools component wit ./discount-calculator.wasm
```

```wit
package wasma:pricing@0.1.0;

interface calculator {
  record price-quote {
    discount-pct: s32,
    discount-cents: s32,
    final-cents: s32,
  }

  discount-percent: func(subtotal-cents: s32, is-member: bool) -> s32;
  calculate-quote: func(subtotal-cents: s32, is-member: bool) -> price-quote;
}

world discount-calculator {
  export calculator;
}
```

### B. Contrato WIT y nombre completo de función

El nombre completo de cada exportación en Component Model sigue la forma:

```text
<package>/<interface>@<version>#<function-kebab-case>
```

Por ejemplo:
- `wasma:pricing/calculator@0.1.0#discount-percent`
- `wasma:pricing/calculator@0.1.0#calculate-quote`

## 2. Ejecución con `wasma run`

```sh
wasma [--format human|json] run \
  --component <ruta-al-componente.wasm> \
  --function "<nombre-de-funcion>" \
  [--fuel <presupuesto>] \
  [--max-memory-bytes <bytes>] \
  [--max-table-elements <elementos>] \
  [--] <arg0> <arg1> ...
```

- **`--component`**: ruta al archivo `.wasm`.
- **`--function`**: nombre exacto de la exportación (nombre simple en Core WASM o `package/interface@version#function` en Component Model).
- **Argumentos posicionales**: en el mismo orden declarado en WIT. Coloca `--` antes de números negativos (por ejemplo `-- -100 true`) para que el parser no los trate como flags.

### Tipos de datos soportados

`wasma run` convierte cada argumento posicional en el orden `bool` → `i32` → `u32` → `i64` → `u64` → `f32` → `f64` → `string`:

| Tipo WIT / IR | Ejemplo de argumento CLI | Salida JSON (`--format json`) |
| --- | --- | --- |
| `s32` (`i32`) | `12000` o `-- -100` | `20` o `-1` |
| `bool` | `true` / `false` | `true` / `false` |
| `string` *(IR v0.6 `--experimental`)* | `"world"` | `"hello, world"` |
| `record` *(retorno)* | — | `{ "discount-pct": 20, "discount-cents": 2400, "final-cents": 9600 }` |
| `result<T, E>` *(retorno IR v0.6)* | — | `{ "ok": 5 }` o `{ "err": "division by zero" }` |

### Ejemplos de ejecución exitosa

```sh
wasma run --component ./discount-calculator.wasm \
  --function "wasma:pricing/calculator@0.1.0#discount-percent" \
  --fuel 100000 12000 true
```

```text
Function 'wasma:pricing/calculator@0.1.0#discount-percent' returned 1 value(s):
  [0]: S32(20)

Fuel consumed: 12 units
```

Con salida JSON y entrada negativa de negocio (`-- -100 true`):

```sh
wasma --format json run --component ./discount-calculator.wasm \
  --function "wasma:pricing/calculator@0.1.0#calculate-quote" \
  --fuel 500 -- -100 true
```

```json
{
  "success": true,
  "component_path": "./discount-calculator.wasm",
  "function_name": "wasma:pricing/calculator@0.1.0#calculate-quote",
  "results": [
    {
      "discount-cents": 0,
      "discount-pct": -1,
      "final-cents": -1
    }
  ],
  "results_formatted": [
    "Record([(\"discount-pct\", S32(-1)), (\"discount-cents\", S32(0)), (\"final-cents\", S32(-1))])"
  ],
  "fuel_consumed": 21
}
```

### Errores reales de ejecución

| Escenario | Comando | Diagnóstico real | Exit code |
| --- | --- | --- | :---: |
| Función inexistente | `--function "wasma:pricing/calculator@0.1.0#missing" 12000 true` | `exported function 'wasma:pricing/calculator@0.1.0#missing' not found` | `1` |
| Parámetros insuficientes | `--function "wasma:pricing/calculator@0.1.0#discount-percent" 12000` | `function '...' expects 2 args, got 1` | `1` |
| Tipo incompatible | `--function "wasma:pricing/calculator@0.1.0#discount-percent" not-a-number true` | `argument 0 of function '...' expected S32, found string` | `1` |
| Negativo sin `--` | `--function "...#calculate-quote" -100 true` | `error: unexpected argument '-1' found` | `2` |
| Fuel agotado | `--function "...#calculate-quote" --fuel 1 12000 true` | `Execution failed: Computational fuel exhausted (budget: 1 units)` | `1` |

## 3. Gestión y control de fuel

El **fuel** es un contador determinista de unidades de cómputo guest dentro de un
**Store efímero** (ADR-005). Limita trabajo de CPU y bucles descontrolados; **no**
equivale a milisegundos, ni a bytes de RAM (`--max-memory-bytes`), ni a costo monetario.

```mermaid
flowchart LR
  I["Entradas representativas\ny frontera"] --> M["wasma --format json run\n--fuel 10000"]
  M --> O["Registrar max(fuel_consumed)"]
  O --> B["Aplicar margen (3x-5x)\ndentro de política"]
  B --> V{"Validar casos\ncon --fuel ajustado"}
  V -- "exit 0" --> OK["Presupuesto listo"]
  V -- "FuelExhausted" --> ERR["Revisar lógica o\nescalar límite autorizado"]
```

### Demostración real (`discount-calculator.wasm`)

1. **Presupuesto amplio (`--fuel 100000`):** `discount-percent 12000 true` consume `12` units; `calculate-quote 12000 true` consume `73` units; `calculate-quote -- -100 true` consume `21` units.
2. **Presupuesto agotado (`--fuel 1`):**
   ```sh
   wasma --format json run --component ./discount-calculator.wasm \
     --function "wasma:pricing/calculator@0.1.0#calculate-quote" \
     --fuel 1 12000 true
   ```
   ```json
   {
     "success": false,
     "component_path": "./discount-calculator.wasm",
     "function_name": "wasma:pricing/calculator@0.1.0#calculate-quote",
     "results": [],
     "results_formatted": [],
     "error": "Execution failed: Computational fuel exhausted (budget: 1 units)"
   }
   ```
   *(Exit code: `1`)*
3. **Presupuesto ajustado (`--fuel 500`):** retorna `success: true`, `fuel_consumed: 73`, exit code `0`.

> **Agentes IA y fuel:** un agente puede medir `fuel_consumed` con `--format json` y
> ajustar el presupuesto dentro de la política autorizada, pero **nunca** debe
> deshabilitar `--fuel` ni elevarlo indefinidamente. Una estimación empírica no es
> una garantía formal del máximo consumo posible.

## 4. Referencia rápida de ejecución y consumo

| Pregunta | Respuesta directa |
| --- | --- |
| **Tengo un `.wasm`, ¿qué puedo hacer con él?** | Inspeccionar su WIT (`wasm-tools component wit`), validar integridad (`wasma run --verify`), ejecutar pruebas (`wasma test`) o invocar una exportación (`wasma run`). |
| **¿Qué funciones expone este componente?** | Ejecuta `wasm-tools component wit <archivo.wasm>` o revisa el contrato `.wit`. |
| **¿Qué parámetros requiere una función?** | Revisa `func(param: tipo, ...) -> retorno` en WIT; `wasma run` respeta ese orden posicional. |
| **¿Cómo ejecuto una función?** | `wasma run --component <archivo.wasm> --function "<export>" --fuel <N> <args...>` (usa `--` antes de negativos). |
| **¿Qué devuelve la función?** | `--format human` muestra valores y `Fuel consumed`; `--format json` devuelve `success`, `results`, `results_formatted` y `fuel_consumed`. |
| **¿Cuánto fuel requiere la ejecución?** | Mide `fuel_consumed` con `--format json --fuel <inicial>` en casos representativos y aplica un margen controlado. |
| **¿Qué pasa si excede el presupuesto?** | El runtime detiene la ejecución con `RuntimeError::FuelExhausted` (`success: false`, exit code `1`), sin contaminar llamadas posteriores. |
