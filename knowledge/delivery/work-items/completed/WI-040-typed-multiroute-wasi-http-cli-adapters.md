---
type: feature
id: WI-040
title: Typed Multi-route WASI HTTP & CLI Adapter Generation
status: completed
work_type: feature
priority: P1
increment: Incremento 2 — Application Expressiveness & Production Readiness
knowledge_level: K4
initiative: INI-041
epic: EP-023
plan: PLAN-003
milestone: M7
depends_on:
  - WI-035
  - WI-036
  - WI-039
related_adrs:
  - ADR-001
  - ADR-013
  - ADR-014
  - ADR-018
  - ADR-019
  - ADR-020
  - ADR-023
domains:
  - ir
  - compiler
  - http
  - cli
  - skills
affected_modules:
  - crates/ir
  - crates/compiler
  - crates/runtime
  - crates/cli
  - skills/wasma
  - website
created_at: '2027-01-02'
ready_at: '2027-01-02'
completed_at: '2027-01-02'
---

# WI-040 — Typed Multi-route WASI HTTP & CLI Adapter Generation

## Objetivo

Evolucionar la generación determinista de adaptadores WASI en `wasma build` para soportar aplicaciones HTTP multi-ruta y CLI con subcomandos, contratos tipados y estructuras de datos expresivas, preservando el núcleo de `Semantic IR v1.0` desacoplado de HTTP y CLI.

## Alcance

### Análisis y evolución controlada del Semantic IR (`ADR-023`)
- Inventariar los tipos existentes en `Semantic IR v1.0` y su correspondencia con WIT, diferenciando capacidades ya soportadas en IR de limitaciones del compilador o del generador de adaptadores.
- Incorporar extensiones experimentales al IR únicamente cuando exista una necesidad semántica demostrable, preservando 100% retrocompatibilidad con `v1.0` y sin introducir conceptos de infraestructura.

### Sistema de tipos en adaptadores
- Evaluar e incorporar soporte para: booleanos, enteros de distintos tamaños, punto flotante con semántica explícita (cuando corresponda), strings, records, lists, `option`, `result`, y `enum`/`variant` cuando estén soportados por Semantic IR y WIT.

### Aplicaciones HTTP
- Generación determinista de adaptadores con múltiples rutas asociadas a distintas funciones exportadas y métodos HTTP explícitos.
- Bindings declarativos para body, path params, query params y headers, con validación estructural JSON conforme al contrato (rechazo de campos faltantes, inválidos o adicionales cuando corresponda).
- Serialización de respuestas tipadas, mapeo declarativo de resultados y errores a códigos HTTP, headers/content types declarativos y rechazo en verificación/compilación de configuraciones ambiguas.

### Aplicaciones CLI
- Comandos y subcomandos, argumentos posicionales, flags/opciones tipadas obligatorias y opcionales, validación de entradas, salida estructurada, exit codes y ayuda generada desde contratos.

### Toolchain y Skill
- Mantener `wasma build` determinista (idéntico byte a byte), permitir ejecutar separadamente el componente de negocio puro, y actualizar schemas, validadores, diagnósticos y `skills/wasma/`.

## Criterios de aceptación

- [x] **AC-01:** Se genera una aplicación HTTP con al menos tres rutas asociadas a funciones diferentes (`crates/cli/tests/wi040_typed_multiroute_adapters_test.rs`: `POST /discount`, `GET /tax/{amount}`, `POST /vip`).
- [x] **AC-02:** Los adaptadores respetan contratos WIT con tipos dentro del perfil soportado (`i32`, `i64`, `bool` en adaptadores WASI `#![no_std]` y tipos compuestos `Record`/`list`/`option`/`result` preservados en `Function-based HTTP` y núcleo de negocio — `ADR-023`).
- [x] **AC-03:** Los errores de tipos y estructuras inválidas son rechazados reproduciblemente (`E_UNEXPECTED_FIELD`, `E_TYPE_MISMATCH`, exit code no-cero en CLI).
- [x] **AC-04:** Las rutas, métodos y bindings (`body`, `path`, `query`, `header`, `status`, `strict_body`) definidos en el manifiesto son respetados (`405`, `404`, `201`).
- [x] **AC-05:** Se generan aplicaciones CLI con subcomandos, argumentos posicionales, opciones tipadas (`--discount`, `--active`), `--json` y `--help`.
- [x] **AC-06:** El mismo componente de negocio (`component.json`) se reutiliza desde HTTP, CLI y ejecución embebida (`wi040_typed_multiroute_adapters_test.rs`).
- [x] **AC-07:** Dos compilaciones con las mismas entradas y toolchain producen artefactos idénticos byte a byte (`wasm_a == wasm_b` y `sha256_hex` idénticos).
- [x] **AC-08:** Las configuraciones no soportadas o ambiguas generan errores explícitos (`E_AMBIGUOUS_HTTP_ROUTE`, `E_UNSUPPORTED_HTTP_INPUT_TYPE`, `E_UNSUPPORTED_CLI_ARG_TYPE`), sin fallback silencioso.
- [x] **AC-09:** El Semantic IR (`crates/ir`) continúa 100% desacoplado de HTTP y CLI.
- [x] **AC-10:** Las aplicaciones existentes mantienen compatibilidad (`wi036_*`, `serve_wasi_http_test`, `serve_hardening_test` en verde).
- [x] **AC-11:** Documentación, `ADR-023` y skill oficial (`skills/wasma/SKILL.md`) actualizados.

## Estrategia de validación

- Pruebas de determinismo SHA-256 repetido en `wasma build`, pruebas positivas/negativas de rutas, bindings, tipos compuestos y rechazo de rutas ambiguas, reutilización HTTP+CLI+embebido del mismo `.wasm` de negocio y validación en `wasma` + `wasmtime serve`.

## Restricción arquitectónica

Este WI no debe convertir el Semantic IR en un framework HTTP o CLI; el comportamiento de transporte y presentación permanece en adaptadores y contratos de aplicación.
