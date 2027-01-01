---
title: Inspección, ejecución y control de fuel
description: Cómo inspeccionar un componente WebAssembly, ejecutarlo con wasma run, interpretar errores y gestionar presupuestos de fuel.
---

Esta guía explica cómo trabajar con un componente `.wasm` generado por **Wasma**
(`wasma` CLI), desde identificar sus funciones exportadas hasta ejecutarlo con cuotas
deterministas de fuel. Todos los ejemplos usan `discount-calculator.wasm` de la guía
[De especificación a WASM](/docs/ai-workflow/).

## 1. Inspección de un componente WebAssembly

`wasma` incluye el subcomando nativo **`wasma inspect`** para inspeccionar artefactos
**WebAssembly Component Model** y **Core WASM** directamente desde sus tablas de tipos,
**sin instanciar el componente ni ejecutar código guest**:

### A. Inspección nativa con `wasma inspect`

```sh
wasma inspect ./discount-calculator.wasm
```

```text
Component:     ./discount-calculator.wasm
Artifact Type: component-model
Size:          1336 bytes
SHA-256:       da6826449e5fd22c49cc2dc55df28c0be719af4eba020e3988cbd3eb425b107e

Imports (0):
  (none)

Exports (1):
  - wasma:pricing/calculator@0.1.0 [instance]

Callable Functions (2):
  - wasma:pricing/calculator@0.1.0#calculate-quote(subtotal-cents: s32, is-member: bool) -> record { discount-pct: s32, discount-cents: s32, final-cents: s32 }
  - wasma:pricing/calculator@0.1.0#discount-percent(subtotal-cents: s32, is-member: bool) -> s32
```

Para consumo por scripts o agentes de IA, usa `--format json` (esquema versionado `"schema_version": "1.0"`):

```sh
wasma --format json inspect ./discount-calculator.wasm
```

*(Si además necesitas imprimir el texto WIT completo del componente, puedes usar opcionalmente `wasm-tools component wit ./discount-calculator.wasm`.)*

### B. Contrato WIT y nombre completo de función

El nombre completo de cada exportación en Component Model sigue la forma:

```text
<package>/<interface>@<version>#<function-kebab-case>
```

Por ejemplo:
- `wasma:pricing/calculator@0.1.0#discount-percent`
- `wasma:pricing/calculator@0.1.0#calculate-quote`

*(Cuando un nombre corto como `calculate-quote` o `calculate_quote` no es ambiguo en el componente, `wasma run` también puede resolverlo automáticamente desde el contrato.)*

## 2. Ejecución con `wasma run`

```sh
wasma [--format human|json] run \
  --component <ruta-al-componente.wasm> \
  --function "<nombre-de-funcion>" \
  [--fuel <presupuesto>] \
  [--max-memory-bytes <bytes>] \
  [--max-table-elements <elementos>] \
  [--args-json '<JSON>' | <arg0> <arg1> ...]
```

- **`--component`**: ruta al archivo `.wasm`.
- **`--function`**: nombre completo (`package/interface@version#function`) o nombre corto único de la función exportada.
- **Argumentos posicionales tipados**: `wasma run` inspecciona la firma declarada del componente y convierte cada argumento estrictamente según su tipo WIT/Core (admite números negativos directos como `-100 true` sin necesitar `--`).
- **Entrada JSON estructurada (`--args-json`)**: acepta un arreglo ordenado (`'[12000, true]'`) o un objeto con nombres de parámetro en `kebab-case` o `snake_case` (`'{"subtotal-cents": 12000, "is-member": true}'`), sin conversiones silenciosas entre tipos.

### Tipos de datos soportados

`wasma run` valida y convierte cada argumento estrictamente según el tipo declarado en el contrato del componente (`bool`, `s8`/`u8`/`s16`/`u16`/`s32`/`u32`/`s64`/`u64`, `i32`/`i64`, `f32`/`f64`, `char`, `string`):

| Tipo WIT / IR | Ejemplo posicional | Ejemplo `--args-json` | Salida JSON (`--format json`) |
| --- | --- | --- | --- |
| `s32` (`i32`) | `12000` o `-100` | `12000` o `-100` | `20` o `-1` |
| `bool` | `true` / `false` | `true` / `false` | `true` / `false` |
| `string` *(IR v0.6 `--experimental`)* | `"42"` o `"world"` | `"world"` | `"hello, world"` |
| `record` *(retorno)* | — | — | `{ "discount-pct": 20, "discount-cents": 2400, "final-cents": 9600 }` |
| `result<T, E>` *(retorno IR v0.6)* | — | — | `{ "ok": 5 }` o `{ "err": "division by zero" }` |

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

Con salida JSON, `--args-json` nombrado y entrada negativa de negocio:

```sh
wasma --format json run --component ./discount-calculator.wasm \
  --function calculate-quote \
  --fuel 500 --args-json '{"subtotal-cents": -100, "is-member": true}'
```

```json
{
  "success": true,
  "component_path": "./discount-calculator.wasm",
  "function_name": "calculate-quote",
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
| Función inexistente | `--function "missing" 12000 true` | `Function not found: 'missing' (available: ...)` | `1` |
| Parámetros insuficientes | `--function "discount-percent" 12000` | `Arity mismatch for function '...': expected 2 argument(s), got 1` | `2` |
| Tipo incompatible | `--function "discount-percent" --args-json '["12000", true]'` | `Invalid JSON argument #0 ('subtotal-cents') ... expected type 's32'` | `2` |
| Clave desconocida en JSON | `--function "discount-percent" --args-json '{"extra": 1}'` | `Unknown parameter 'extra' in --args-json ...` | `2` |
| Fuel agotado | `--function "calculate-quote" --fuel 1 12000 true` | `Execution failed: Computational fuel exhausted (budget: 1 units)` | `1` |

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

### Perfilado automático con `wasma profile`

Para medir el consumo de fuel de todas las funciones contra una suite YAML y calcular un presupuesto recomendado con margen configurable:

```sh
wasma --format json profile \
  --component ./discount-calculator.wasm \
  --suite ./generated/tests/discount-calculator.yaml \
  --fuel-ceiling 100000 \
  --safety-margin 3.0 \
  --max-budget 5000
```

Cada caso corre en un `Store` aislado. Si algún caso agota `--fuel-ceiling` o el presupuesto recomendado supera `--max-budget`, el comando finaliza con código `1`.

### Demostración real (`discount-calculator.wasm`)

1. **Presupuesto amplio (`--fuel 100000`):** `discount-percent 12000 true` consume `12` units; `calculate-quote 12000 true` consume `85` units; `calculate-quote -100 true` consume `21` units.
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
3. **Presupuesto ajustado (`--fuel 500`):** retorna `success: true`, `fuel_consumed: 85`, exit code `0`.

> **Agentes IA y fuel:** un agente puede medir `fuel_consumed` con `--format json` y
> ajustar el presupuesto dentro de la política autorizada, pero **nunca** debe
> deshabilitar `--fuel` ni elevarlo indefinidamente. Una estimación empírica no es
> una garantía formal del máximo consumo posible.

### Qué controla y qué NO controla el fuel

| Dimensión | Mecanismo en Wasma | Relación con `--fuel` |
| --- | --- | --- |
| **Trabajo de CPU guest** | `--fuel <N>` / `ExecutionLimits::with_fuel(N)` | **Controlado directamente** de forma determinista por instrucción guest. |
| **Tiempo real (wall-clock)** | Timeout del proceso/host externo | **No controlado por fuel:** el mismo fuel puede tardar distinta latencia según CPU. |
| **Memoria lineal guest** | `--max-memory-bytes` / `InstanceLimits` | **Separado del fuel:** limita páginas de memoria WebAssembly (`MemoryLimitExceeded`). |
| **Permisos e I/O** | `HostPolicy` (*deny-by-default*) | **Separado del fuel:** los imports no autorizados se rechazan antes de instanciar. |

### Manejo en aplicaciones host y recálculo de presupuesto

- **En Rust embebido (`wasma-runtime`):** captura `Err(RuntimeError::FuelExhausted { limit })` sin reintentar con un presupuesto infinito; el `Store` efímero se descarta automáticamente (ADR-005).
- **En integraciones CLI / Node.js:** valida `result.success === false` y el diagnóstico estructurado (`category: "runtime"` / exit code `1`).
- **Cuándo recalcular el presupuesto:** vuelve a ejecutar `wasma profile` cada vez que cambie el Semantic IR, cambie la versión del compilador o de Wasmtime, o se incorporen nuevos casos de frontera representativos. El margen de seguridad (`--safety-margin`, por ejemplo `3.0`) es una política configurable, no una garantía formal universal.

## 4. Referencia rápida: 10 pasos ante un componente desconocido

1. **Inspecciona el `.wasm`:** `wasma --format json inspect ./componente.wasm` (sin ejecutar código guest).
2. **Identifica interfaces exportadas:** revisa `exports[]` en la salida.
3. **Lista funciones disponibles:** consulta `functions[].full_name`.
4. **Revisa contratos WIT:** verifica tipos e imports requeridos (`imports[]`).
5. **Interpreta parámetros y tipos:** revisa `params[]` (`name` y `type`).
6. **Verifica el orden de argumentos:** usa `--args-json '{...}'` para evitar errores posicionales.
7. **Mide el fuel inicial:** ejecuta `wasma profile` o un `wasma run --fuel 100000` sobre entradas de frontera.
8. **Ejecuta con `wasma run`:** pasa `--component`, `--function`, `--fuel` y argumentos tipados.
9. **Interpreta el resultado:** revisa `results`, `results_formatted` y `fuel_consumed` en `--format json`.
10. **Gestiona errores:** clasifica códigos de salida (`1` runtime/verificación, `2` argumentos/CLI) y aplica políticas explícitas.

| Pregunta | Respuesta directa |
| --- | --- |
| **Tengo un `.wasm`, ¿qué puedo hacer con él?** | Inspeccionarlo sin ejecutarlo (`wasma inspect`), validar integridad (`wasma run --verify`), ejecutar pruebas (`wasma test`) o invocar una exportación (`wasma run`). |
| **¿Qué funciones expone este componente?** | Ejecuta `wasma inspect <archivo.wasm>` o `wasma --format json inspect <archivo.wasm>`. |
| **¿Qué parámetros requiere una función?** | `wasma inspect` muestra nombre y tipo exacto de cada parámetro y retorno. |
| **¿Cómo ejecuto una función?** | `wasma run --component <archivo.wasm> --function "<export>" --fuel <N> --args-json '{...}'` (o argumentos posicionales tipados). |
| **¿Qué devuelve la función?** | `--format human` muestra valores y `Fuel consumed`; `--format json` devuelve `success`, `results`, `results_formatted` y `fuel_consumed`. |
| **¿Cuánto fuel requiere la ejecución?** | Mide `fuel_consumed` con `--format json --fuel <inicial>` en casos representativos y aplica un margen controlado. |
| **¿Qué pasa si excede el presupuesto?** | El runtime detiene la ejecución con `RuntimeError::FuelExhausted` (`success: false`, exit code `1`), sin contaminar llamadas posteriores. |
