---
type: adr
id: ADR-023
title: Contrato de Adaptadores WASI HTTP Multi-ruta y CLI Tipados sin Acoplar el Semantic IR
status: accepted
date: '2027-01-02'
work_items:
  - WI-040
initiatives:
  - INI-041
related_adrs:
  - ADR-013
  - ADR-014
  - ADR-019
  - ADR-020
---

# ADR-023 — Contrato de Adaptadores WASI HTTP Multi-ruta y CLI Tipados sin Acoplar el Semantic IR

## Contexto

`WI-036` introdujo la composición determinista offline de adaptadores `wasi:http/incoming-handler@0.2.0` y `wasi:cli/run@0.2.0` sobre módulos de negocio compilados desde `Semantic IR v1.0`, pero la primera iteración solo permitía enlazar una única función `i32 -> i32` mediante los exports `eval(arity, a0..a3) -> i32` y `arity() -> i32`.

Para construir aplicaciones reales (`WI-040`, `WI-043`) se necesita soportar:
- Múltiples rutas HTTP (`>= 3`) asociadas a funciones exportadas distintas con métodos explícitos, bindings de `body`, `path`, `query` y `header`, validación estructural estricta de JSON y mapeo de status/`Content-Type`.
- Aplicaciones CLI con subcomandos, argumentos posicionales, opciones/flags tipados (`--flag value` / `--flag=value`), ayuda autogenerada y códigos de salida deterministas.
- Tipos escalares (`i32`, `i64`, `bool`) en adaptadores WASI compilados offline y tipos compuestos (`string`, `Record`, `list<T>`, `option<T>`, `result<T, E>`) preservados intactos en el núcleo de negocio y en la modalidad Function-based HTTP.

## Decisión

1. **Mantener `Semantic IR v1.0` 100% desacoplado de HTTP y CLI:** no se añade ninguna operación ni tipo de transporte HTTP/CLI al Semantic IR (`crates/ir`). El inventario de tipos de `Semantic IR v1.0` (`i32`, `i64`, `bool`, `string`, `Record`, `list<T>`, `option<T>`, `result<T, E>`) es suficiente para el núcleo de negocio sin requerir extensiones de protocolo en el IR.
2. **Declarar rutas HTTP y comandos CLI en `wasma.app.yaml` (`manifest_version: "1.0"` aditivo):**
   - `http.routes[]` soporta múltiples rutas con `method`, `path` (incluyendo parámetros `{id}` / `:id`), `function`, `inputs[]` (`body`, `path`, `query`, `header` con tipo explícito `i32`/`i64`/`bool`), `strict_body` y `response` (`status`, `content_type`).
   - Se añade la sección opcional aditiva `cli.commands[]` con `name`, `description`, `function` y `args[]` (`kind: positional | option`, `type: i32 | i64 | bool`, `required`, `default`).
   - El validador de manifiesto (`ApplicationManifest::validate`) rechaza rutas ambiguas (p. ej. `/items/{a}` y `/items/{b}` bajo el mismo método), comandos duplicados y tipos no soportados (*fail-explicit*, sin fallback silencioso).
3. **Tabla de despacho embebida determinista en el módulo puente `wasma_business`:**
   - `crates/compiler/src/adapter.rs` genera el módulo puente `wasma_business` exportando `eval_route(route_id: i32, a0: i64, a1: i64, a2: i64, a3: i64) -> i64`, `config_len() -> i32` y `config_byte(idx: i32) -> i32` (sin tocar la memoria lineal del módulo de negocio, evitando colisiones de memoria y garantizando salida idéntica byte a byte).
   - Los adaptadores precompilados `#![no_std]` (`wasi_http_adapter.core.wasm` y `wasi_cli_adapter.core.wasm`) leen la tabla de rutas/comandos en runtime, validan métodos, bindings, tipos y JSON estricto, despachan a `eval_route` y serializan la respuesta tipada (`bool`, `i32`, `i64`).
   - Se preserva retrocompatibilidad completa para manifiestos de función única y para tipos compuestos (`Record`, `list<T>`, `option<T>`, `result<T, E>`) en `HttpAppHost` (Function-based HTTP), `wasma run` y ejecución embebida.

## Consecuencias

- **Positivas:** compilación 100% offline y determinista byte a byte sin `rustc` en `wasma build`; reutilización del mismo `.wasm` de negocio puro desde HTTP, CLI y host embebido; cero acoplamiento de transporte en `Semantic IR v1.0`.
- **Limitaciones explícitas:** los adaptadores WASI `#![no_std]` multi-ruta cubren funciones escalares (`0..=4` parámetros `i32`/`i64`/`bool` retornando `i32`/`i64`/`bool`); funciones con firmas fuera de este perfil fallan explícitamente en `wasma build` (sin fallback silencioso), mientras que `Function-based HTTP` y `wasma run` soportan el conjunto completo de tipos compuestos WIT.
