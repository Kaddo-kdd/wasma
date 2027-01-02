---
type: feature
id: WI-040
title: Typed Multi-route WASI HTTP & CLI Adapter Generation
status: ready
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
candidate_adrs:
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

- [ ] **AC-01:** Se genera una aplicación HTTP con al menos tres rutas asociadas a funciones diferentes.
- [ ] **AC-02:** Los adaptadores respetan contratos WIT con tipos compuestos dentro del perfil soportado.
- [ ] **AC-03:** Los errores de tipos y estructuras inválidas son rechazados reproduciblemente.
- [ ] **AC-04:** Las rutas, métodos y bindings definidos en el manifiesto son respetados.
- [ ] **AC-05:** Se generan aplicaciones CLI con argumentos y opciones tipadas.
- [ ] **AC-06:** El mismo componente de negocio puede reutilizarse desde HTTP, CLI y ejecución embebida.
- [ ] **AC-07:** Dos compilaciones con las mismas entradas y toolchain producen artefactos idénticos byte a byte.
- [ ] **AC-08:** Las configuraciones no soportadas generan errores explícitos, sin fallback silencioso.
- [ ] **AC-09:** El Semantic IR continúa desacoplado de HTTP y CLI.
- [ ] **AC-10:** Las aplicaciones existentes mantienen compatibilidad.
- [ ] **AC-11:** Se documenta un flujo completo desde Markdown hasta una aplicación WASM ejecutable.

## Estrategia de validación

- Pruebas de determinismo SHA-256 repetido en `wasma build`, pruebas positivas/negativas de rutas, bindings, tipos compuestos y rechazo de rutas ambiguas, reutilización HTTP+CLI+embebido del mismo `.wasm` de negocio y validación en `wasma` + `wasmtime serve`.

## Restricción arquitectónica

Este WI no debe convertir el Semantic IR en un framework HTTP o CLI; el comportamiento de transporte y presentación permanece en adaptadores y contratos de aplicación.
