---
title: "Cómo construir componentes WebAssembly verificables con agentes de IA y Wasma"
description: "Aprende a transformar especificaciones Markdown en componentes WebAssembly deterministas con contratos WIT, pruebas YAML y cuotas de fuel usando wasma CLI."
date: 2026-12-27
tags: [WebAssembly, Agentes IA, WIT, Arquitectura]
---

Cuando un agente de IA genera código fuente directamente, el resultado suele verse
razonable a primera vista, pero mezcla tres responsabilidades distintas: interpretar
las reglas de negocio, estructurar el contrato y garantizar cómo se ejecuta en
producción. **Wasma** separa explícitamente esas fronteras para que la IA construya,
las reglas verifiquen y WebAssembly ejecute sin depender del modelo.

![Diagrama de arquitectura de Wasma: Fase 1 de construcción con LLM y Fase 2 determinista sin LLM en Wasma CLI y Runtime](/images/wasma-flow-diagram.jpg)

## El problema: código plausible no equivale a software verificable

Los modelos de lenguaje y los agentes con acceso a terminal son excelentes para
traducir una especificación humana en artefactos estructurados, pero cometen errores
sutiles: mezclar tipos en ramas condicionales, relajar casos límite o introducir
dependencias implícitas.

En lugar de confiar ciegamente en la salida del modelo, Wasma introduce un ciclo
cerrado con cuatro controles independientes antes de ejecutar nada:

1. **Especificación Markdown (`.md`)**: el humano define reglas de negocio, fronteras y criterios de aceptación.
2. **Artefactos declarativos (`JSON` + `WIT` + `YAML`)**: el LLM o agente genera Semantic IR v0.5, el contrato WebAssembly Component Model (WIT) y una suite de pruebas de aceptación independiente.
3. **Verificación y compilación determinista (`wasma verify` y `wasma build`)**: el verificador rechaza errores estructurales y de tipos antes de emitir una sola instrucción WebAssembly, y el compilador produce un `.wasm` reproducible con hash `SHA-256` idéntico bit a bit.
4. **Pruebas y ejecución acotada (`wasma test` y `wasma run`)**: las pruebas YAML validan el comportamiento y el runtime ejecuta el componente en un **Store efímero** con cuotas de `--fuel` y políticas *deny-by-default*.

## Un ejemplo real: detectar un error del LLM antes de compilar

En el ejemplo reproducible [`examples/specification-to-wasm`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/specification-to-wasm),
una regla de cálculo de descuentos (`discount-calculator`) devuelve `-1` cuando el
subtotal es negativo. Si un agente devuelve por error `false` (`bool`) en una rama y
un entero (`i32`) en la otra, `wasma verify` detiene el proceso de inmediato:

```sh
wasma verify recovery/broken-specification.json
```

```text
Verification FAILED: recovery/broken-specification.json
Found 1 error(s):
  [E_IF_BRANCH_TYPE] 'if' branches must return the same type, found then='bool' and else='i32'. (at $.functions[0].body)
```

El agente lee el código `E_IF_BRANCH_TYPE` y la ruta exacta `$.functions[0].body`,
corrige únicamente el IR sin tocar las reglas ni debilitar las pruebas YAML, y vuelve
a ejecutar el ciclo completo:

```sh
wasma verify generated/specification.json
wasma build generated/specification.json --output ./discount-calculator.wasm
wasma test --suite generated/tests/discount-calculator.yaml --component ./discount-calculator.wasm
```

El resultado es un componente WebAssembly de `1286 bytes`, `11/11` pruebas de
aceptación aprobadas y un hash `SHA-256` reproducible.

## Ejecución controlada con fuel (y sin LLM en runtime)

Una vez compilado, el componente no necesita ningún modelo de IA ni el compilador para
ejecutarse. Con `wasma run` puedes invocar una función exportada en WIT, obtener una
salida JSON estructurada y limitar el cómputo guest mediante `--fuel`:

```sh
wasma --format json run \
  --component ./discount-calculator.wasm \
  --function "wasma:pricing/calculator@0.1.0#calculate-quote" \
  --fuel 500 12000 true
```

En esta ejecución, `calculate-quote` devuelve `{ "discount-pct": 20, "discount-cents": 2400, "final-cents": 9600 }`
y reporta `fuel_consumed: 73`. Si el presupuesto es insuficiente (`--fuel 1`), el
runtime detiene la ejecución de forma controlada con `RuntimeError::FuelExhausted`
y código de salida `1`, sin contaminar ejecuciones posteriores.

> El fuel limita trabajo computacional determinista del guest; **no** equivale a
> milisegundos de reloj ni a bytes de memoria RAM (para memoria existe
> `--max-memory-bytes`).

## Pruébalo en tu máquina hoy

- **Descarga el instalador nativo** para Windows, macOS o Linux en la [página de descargas](/download/).
- **Comprueba la CLI en 1 minuto** con el tutorial offline [Primer componente](/docs/first-component/).
- **Explora la demo interactiva de 7 etapas** y copia el prompt para tu agente en [De especificación a WASM](/docs/ai-workflow/).
- **Profundiza en inspección, tipos y fuel** en [Inspección, ejecución y control de fuel](/docs/execution-and-fuel/) y [Seguridad](/docs/security/).
