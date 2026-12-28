---
title: Inspección, ejecución y control de fuel
description: Cómo inspeccionar un componente WebAssembly, ejecutarlo con agent-native run, interpretar errores y gestionar presupuestos de fuel.
---

Esta guía explica cómo trabajar con un componente `.wasm` generado por Wasma
(`agent-native` CLI), desde identificar sus funciones exportadas hasta ejecutarlo
con cuotas deterministas de fuel. Todos los ejemplos usan el componente
`discount-calculator.wasm` del flujo [De la especificación a WebAssembly con IA](/docs/ai-workflow/).

## 1. Inspección de un componente WebAssembly

> **Estado actual de la CLI:** `agent-native` dispone hoy de cinco subcomandos
> (`build`, `verify`, `test`, `run`, `publish`) y **todavía no incluye un subcomando
> `inspect`**. Esta brecha se mantiene separada como mejora futura del CLI.

Para inspeccionar un `.wasm` sin depender de la especificación Markdown original,
utiliza dos mecanismos soportados hoy:

### A. Inspección directa del binario `.wasm` con `wasm-tools`

Todo componente generado por Wasma cumple el **WebAssembly Component Model** e
incrusta sus tipos WIT. Con [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools):

```sh
wasm-tools component wit ./discount-calculator.wasm
```

Esto muestra el paquete, el `world`, las interfaces importadas/exportadas, las
funciones disponibles, los parámetros requeridos y los tipos de entrada y salida:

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

### B. Inspección del contrato WIT y el manifiesto de publicación

Si dispones del contrato fuente (`generated/wit/discount-calculator.wit`) o del
manifiesto generado por `agent-native publish`, el nombre completo de cada función
exportada sigue la forma estándar del Component Model:

```text
<package>/<interface>@<version>#<function-kebab-case>
```

Por ejemplo:
- `wasma:pricing/calculator@0.1.0#discount-percent`
- `wasma:pricing/calculator@0.1.0#calculate-quote`

## 2. Ejecución con `agent-native run`

### Anatomía del comando

```sh
agent-native [--format human|json] run \
  --component <ruta-al-componente.wasm> \
  --function "<nombre-de-funcion>" \
  [--fuel <presupuesto>] \
  [--max-memory-bytes <bytes>] \
  [--max-table-elements <elementos>] \
  [--] <arg0> <arg1> ...
```

- **`--component`**: ruta al archivo `.wasm`.
- **`--function`**: nombre exacto de la exportación (nombre simple en Core WASM o `package/interface@version#function` en Component Model).
- **Argumentos posicionales**: se pasan en el mismo orden declarado en el contrato WIT.
- **Separador `--` para números negativos**: si un argumento empieza con `-` (por ejemplo `-100`), coloca `--` antes de los argumentos posicionales para que el parser no lo confunda con una flag.

### Tipos de datos soportados en la CLI actual

`agent-native run` convierte cada argumento posicional en el orden `bool` → `i32` → `u32` → `i64` → `u64` → `f32` → `f64` → `string` (`crates/cli/src/commands/run.rs`):

| Tipo WIT / IR | Ejemplo de argumento CLI | Salida JSON (`--format json`) |
| --- | --- | --- |
| `s32` (`i32`) | `12000` o `-- -100` | `20` o `-1` |
| `bool` | `true` / `false` | `true` / `false` |
| `string` *(IR v0.6 `--experimental`)* | `"world"` | `"hello, world"` |
| `record` *(retorno)* | — | `{ "discount-pct": 20, "discount-cents": 2400, "final-cents": 9600 }` |
| `result<T, E>` *(retorno IR v0.6)* | — | `{ "ok": 5 }` o `{ "err": "division by zero" }` |

### Ejemplos de ejecución exitosa

Salida humana (`discount-percent`):

```sh
agent-native run --component ./discount-calculator.wasm \
  --function "wasma:pricing/calculator@0.1.0#discount-percent" \
  --fuel 100000 12000 true
```

```text
Function 'wasma:pricing/calculator@0.1.0#discount-percent' returned 1 value(s):
  [0]: S32(20)

Fuel consumed: 12 units
```

Salida JSON con retorno `record` (`calculate-quote`) y entrada inválida de negocio (`-100`):

```sh
agent-native --format json run --component ./discount-calculator.wasm \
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

Todos los errores siguientes fueron capturados ejecutando `agent-native run` contra `discount-calculator.wasm`:

| Escenario | Comando | Diagnóstico real | Exit code |
| --- | --- | --- | :---: |
| Función inexistente | `--function "wasma:pricing/calculator@0.1.0#missing" 12000 true` | `exported function 'wasma:pricing/calculator@0.1.0#missing' not found` | `1` |
| Parámetros insuficientes | `--function "wasma:pricing/calculator@0.1.0#discount-percent" 12000` | `function '...' expects 2 args, got 1` | `1` |
| Tipo incompatible | `--function "wasma:pricing/calculator@0.1.0#discount-percent" not-a-number true` | `argument 0 of function '...' expected S32, found string` | `1` |
| Negativo sin `--` | `--function "...#calculate-quote" -100 true` | `error: unexpected argument '-1' found` | `2` |
| Fuel agotado | `--function "...#calculate-quote" --fuel 1 12000 true` | `Execution failed: Computational fuel exhausted (budget: 1 units)` | `1` |

## 3. Gestión y control de fuel

### ¿Qué es el fuel?

El **fuel** es un contador determinista de unidades de cómputo ejecutadas por el código
guest dentro de Wasmtime. Cada instrucción WebAssembly consume unidades de fuel de un
presupuesto asignado a un **Store efímero** (ADR-005).

- **Qué limita:** trabajo de CPU guest y bucles infinitos o recursión descontrolada.
- **Qué NO representa:** el fuel **no** equivale directamente a milisegundos de reloj,
  ni a bytes de memoria RAM (para eso existe `--max-memory-bytes`), ni a un costo monetario.
- **Asignado vs consumido:** `--fuel <N>` fija el techo máximo permitido para esa
  invocación; `fuel_consumed` (reportado en texto y JSON cuando `--fuel` está activo)
  indica cuántas unidades se consumieron realmente antes de retornar.
- **Al agotarse:** Wasmtime interrumpe la ejecución con un trap controlado, Wasma
  traduce el fallo a `RuntimeError::FuelExhausted` y la CLI termina con código `1`.
- **Sin `--fuel`:** la invocación corre en modo heredado sin cuota de fuel. No uses
  ejecuciones sin `--fuel` ni `--max-memory-bytes` para código no confiable.

### Metodología de estimación de fuel

Una estimación empírica **no es una garantía formal** del máximo consumo posible para
entradas no probadas, pero permite fijar presupuestos acotados y reproducibles:

1. Identifica la función exportada a medir.
2. Define entradas representativas y de frontera (por ejemplo: camino largo, camino corto, caso límite).
3. Ejecuta con un presupuesto inicial controlado (por ejemplo `--fuel 10000`) y `--format json`.
4. Registra `fuel_consumed` en cada ejecución.
5. Repite con los distintos escenarios de negocio.
6. Toma el mayor `fuel_consumed` observado (`max_observed`).
7. Aplica un margen de seguridad configurable (por ejemplo `3×` a `5×`, siempre dentro de la política autorizada).
8. Valida el presupuesto resultante volviendo a ejecutar los casos principales y de frontera.

### Demostración real de fuel (`discount-calculator.wasm`)

1. **Presupuesto amplio (`--fuel 100000`):**
   - `discount-percent 12000 true` → éxito, `fuel_consumed: 12`.
   - `calculate-quote 12000 true` → éxito, `fuel_consumed: 73`.
   - `calculate-quote -- -100 true` → éxito, `fuel_consumed: 21`.
2. **Presupuesto insuficiente (`--fuel 1`):**
   ```sh
   agent-native --format json run --component ./discount-calculator.wasm \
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
3. **Presupuesto ajustado (`--fuel 500`, margen ~6.8× sobre `73`):**
   ```sh
   agent-native --format json run --component ./discount-calculator.wasm \
     --function "wasma:pricing/calculator@0.1.0#calculate-quote" \
     --fuel 500 12000 true
   ```
   Resultado: `success: true`, `fuel_consumed: 73`, código de salida `0`.

### Fuel y agentes de IA

Un agente con acceso a `agent-native` puede automatizar la inspección del contrato WIT,
la invocación con `--format json`, la lectura de `fuel_consumed` y el ajuste del
presupuesto dentro de los límites de política. Regla estricta de seguridad:

- **Nunca** debe deshabilitar `--fuel` ni incrementar el presupuesto indefinidamente
  para ocultar un bucle o un error de diseño; si el consumo supera el techo autorizado,
  debe reportarlo como fallo de dominio.

## 4. Referencia rápida de ejecución y consumo

| Pregunta | Respuesta directa |
| --- | --- |
| **Tengo un archivo `.wasm`, ¿qué puedo hacer con él?** | Inspeccionar su contrato WIT (`wasm-tools component wit`), validar integridad (`agent-native run --verify`), ejecutar pruebas (`agent-native test`) o invocar una exportación (`agent-native run`). |
| **¿Qué funciones expone este componente?** | Ejecuta `wasm-tools component wit <archivo.wasm>` o consulta el contrato `.wit` asociado. |
| **¿Qué parámetros requiere una función?** | Revisa la firma `func(param: tipo, ...) -> retorno` en el contrato WIT; el orden posicional en `agent-native run` coincide exactamente con esa firma. |
| **¿Cómo ejecuto una función?** | `agent-native run --component <archivo.wasm> --function "<export>" --fuel <N> <args...>` (usa `--` antes de argumentos negativos). |
| **¿Qué devuelve la función?** | Con `--format human` imprime cada valor formateado y `Fuel consumed`; con `--format json` devuelve `success`, `results`, `results_formatted` y `fuel_consumed`. |
| **¿Cuánto fuel requiere la ejecución?** | Ejecuta con `--format json --fuel <presupuesto_inicial>`, lee `fuel_consumed` en escenarios representativos y aplica un margen controlado. |
| **¿Qué ocurre si excede su presupuesto de fuel?** | El runtime detiene la ejecución con `RuntimeError::FuelExhausted`, devuelve `success: false` y código de salida `1`, sin contaminar ejecuciones posteriores. |
