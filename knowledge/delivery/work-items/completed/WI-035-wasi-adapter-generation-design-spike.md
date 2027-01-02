---
type: spike
id: WI-035
title: WASI Application Adapter Generation Design & Experimental IR Extension Assessment
status: completed
work_type: spike
priority: P1
knowledge_level: K3
initiative: INI-041
epic: EP-019
plan: PLAN-003
source: initiative
source_id: WI-CANDIDATE-002
source_initiative: INI-041
depends_on:
  - WI-032
related_adrs:
  - ADR-001
  - ADR-013
  - ADR-014
  - ADR-018
  - ADR-019
  - ADR-020
domains:
  - http
  - compiler
  - ir
  - wasi
affected_modules:
  - crates/ir
  - crates/compiler
  - crates/cli
created_at: '2027-01-01'
ready_at: '2027-01-01'
completed_at: '2027-01-01'
---

# WI-035 — WASI Application Adapter Generation Design & Experimental IR Extension Assessment

## Contexto

`ADR-013` y `ADR-020` exigen que los componentes de negocio compilados desde Semantic IR permanezcan puros y reutilizables entre HTTP y CLI, sin acoplar primitivas HTTP al núcleo de `Semantic IR v1.0` (`ADR-019`). Antes de implementar la generación determinista de adaptadores WASI HTTP/CLI (`WI-036`), este spike evalúa el diseño técnico óptimo para generar o componer adaptadores `wasi:http/incoming-handler` y `wasi:cli/command` y determina si existe alguna extensión estrictamente necesaria en una versión experimental del IR.

## Alcance

1. Evaluar opciones de generación determinista de adaptadores WASI HTTP (`wasi:http/incoming-handler@0.2.x`) y CLI (`wasi:cli/command@0.2.x`) desacoplados del componente de negocio puro.
2. Evaluar herramientas estándar de composición WebAssembly (`wac` / `wasm-compose` / `wit-component`) para ensamblar `<adaptador WASI> + <componente de negocio Semantic IR>` sin requerir backend manual externo.
3. Identificar qué extensiones del Semantic IR (si alguna) son estrictamente necesarias para el caso de referencia HTTP+CLI, preservando **100% compatibilidad con `Semantic IR v1.0`** y versionando cualquier extensión como experimental (`v1.1-experimental` o equivalente).
4. Definir los cambios requeridos en JSON Schema, verificador, compilador, perfil HTTP de `wasma.app.yaml` y en la skill oficial de Wasma (`skills/wasma/`).

## Criterios de aceptación

- [x] **AC-01:** Reporte de diseño/spike publicado en `knowledge/delivery/poc-reports/` comparando alternativas de generación/composición determinista de adaptadores WASI HTTP y CLI. (`knowledge/delivery/poc-reports/WI-035-wasi-adapter-generation-design.md` — compara Opción A/B/C y `wac`/`wasm-compose`/`wasm-encoder`, seleccionando Opción C).
- [x] **AC-02:** Decisión documentada sobre extensiones mínimas del IR (demostrando que `Semantic IR v1.0` permanece intacto y retrocompatible, y sin acoplar HTTP al núcleo semántico). (`Semantic IR v1.0` confirmado suficiente con 0 cambios requeridos para `WI-036`/`WI-037`).
- [x] **AC-03:** Contrato técnico especificado para `WI-036`: perfil HTTP del manifiesto, pipeline `wasma build` de ensamblado de adaptador y actualización de la skill oficial de Wasma. (Sección 4 de `WI-035-wasi-adapter-generation-design.md`).

## Fuera de alcance

- Implementación completa del generador y actualización productiva de la skill (`WI-036`).
