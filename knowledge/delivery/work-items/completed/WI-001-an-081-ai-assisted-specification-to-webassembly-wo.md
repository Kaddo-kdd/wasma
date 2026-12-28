---
type: feature
id: WI-001
title: AN-081 — AI-Assisted Specification-to-WebAssembly Workflow
status: ready
work_type: feature
knowledge_level: K2
created_at: '2026-12-28'
source:
  type: chat
  imported_at: '2026-12-28'
  source_format: markdown
  source_hash: 9ba18e6ecb41e24f1e0aa2cac4602f6e6523cb8363024fd518e2e8084cbbd2d7
  inferred: false
generated_by: kaddo-admin
affected_modules:
  - examples/specification-to-wasm
  - website/src/pages/index.astro
  - website/src/components/WorkflowDemo.astro
  - website/src/content/docs/docs/ai-workflow.mdx
  - website/src/content/docs/docs/execution-and-fuel.md
  - website/src/content/docs/docs/index.md
  - website/src/content/docs/docs/first-component.md
  - website/src/content/docs/docs/cli.md
  - website/astro.config.mjs
  - website/scripts/check-content.mjs
  - website/scripts/test-docs.mjs
code:
  - examples/specification-to-wasm/
  - examples/README.md
  - website/src/pages/index.astro
  - website/src/components/WorkflowDemo.astro
  - website/src/content/docs/docs/ai-workflow.mdx
  - website/src/content/docs/docs/execution-and-fuel.md
  - website/src/content/docs/docs/index.md
  - website/src/content/docs/docs/first-component.md
  - website/src/content/docs/docs/cli.md
  - website/astro.config.mjs
  - website/src/layouts/Site.astro
  - website/src/styles/site.css
  - website/src/styles/docs.css
  - website/scripts/check-content.mjs
  - website/scripts/test-docs.mjs
scope_confidence: high
related_adrs:
  - ADR-001
  - ADR-002
  - ADR-003
  - ADR-004
  - ADR-005
summary: >-
  Integrar en el sitio web oficial de Wasma una experiencia educativa y
  demostrativa que explique cómo transformar una especificación funcional en
  componentes WebAssembly verificados, utilizando un LLM y Wasma CLI.
telemetry_work_item_id: 75e04aac-ea9f-4172-bdd1-bdce7bdf0630
original_snapshot:
  title: AN-081 — AI-Assisted Specification-to-WebAssembly Workflow
  description: >-
    Integrar en el sitio web oficial de Wasma una experiencia educativa y
    demostrativa que explique cómo transformar una especificación funcional en
    componentes WebAssembly verificados, utilizando un LLM y Wasma CLI.
ready_at: '2026-12-28'
---

# AN-081 — AI-Assisted Specification-to-WebAssembly Workflow

## Objective

Integrar en el sitio web oficial de Wasma una experiencia educativa y demostrativa que explique cómo transformar una especificación funcional en componentes WebAssembly verificados, utilizando un LLM y Wasma CLI.

El objetivo es comunicar la propuesta de valor de Wasma como plataforma de construcción y verificación de software dirigido por especificaciones.

## User Story

Como desarrollador interesado en construir software mediante inteligencia artificial, quiero comprender y reproducir el flujo completo desde una especificación Markdown hasta un componente WebAssembly validado, para identificar cómo Wasma aporta estructura, verificación y control al proceso de generación.

## Scope

### 1. Website Positioning

Incorporar en la página principal una sección que comunique el flujo:

From specification to verified WebAssembly.

Representar visualmente:

Markdown Specification → LLM → JSON + WIT + YAML → Wasma Verify → Wasma Build → Wasma Test → Verified WebAssembly

La sección debe explicar:
- El humano define la intención funcional.
- El LLM transforma la especificación en artefactos.
- JSON representa el modelo declarativo.
- WIT define los contratos de interfaz.
- YAML define las pruebas.
- Wasma ejecuta la construcción y verificación.
- WebAssembly constituye el artefacto ejecutable.

Incluir un CTA hacia la guía técnica completa: "Try the AI-assisted workflow".

### 2. AI-Assisted Workflow Guide

Crear una guía dedicada dentro de la documentación oficial de Wasma: "From Specification to WebAssembly with AI".

La guía debe incluir:
- Objetivo del flujo.
- Prerrequisitos.
- Responsabilidades del humano, el LLM y Wasma.
- Especificación Markdown de ejemplo.
- Prompt para la generación de artefactos.
- Artefactos generados y su propósito.
- Verificación, compilación, ejecución de pruebas y ejecución del componente resultante.
- Manejo de errores y limitaciones actuales.

### 3. Reproducible End-to-End Example

Crear un ejemplo autocontenido y reproducible dentro del repositorio en `examples/specification-to-wasm/` con reglas de negocio explícitas (descuentos, elegibilidad o precios), contratos WIT, casos exitosos, casos límite, manejo de errores, resultados esperados e instrucciones de ejecución.

### 4. Interactive Demonstration

Incorporar una demostración visual por etapas (Etapas 1..7: Specification, Prompt, Generated Artifacts, Verify, Build, Test, Run) en el sitio web, con explicación breve, copia de contenido, y distinción explícita entre resultados previamente generados/verificados y ejecución en vivo.

### 5. AI Agent Integration

Documentar un segundo escenario orientado a agentes de desarrollo con acceso a Wasma CLI (ciclo de 10 pasos con diagrama de retroalimentación y prompt reutilizable independiente del proveedor de LLM).

### 6. Error and Recovery Demonstration

Incluir al menos un escenario reproducible de detección, diagnóstico real, corrección del artefacto, nueva validación, compilación y pruebas, sin debilitar las pruebas ni alterar las reglas de negocio.

### 7. Developer Experience

Bloques copiables, prompts copiables, comandos diferenciados por plataforma, enlaces a GitHub, descarga del ejemplo, enlaces a instalación, resultados esperados por etapa y navegación progresiva.

### 8. Documentation and Navigation

Integrar en Homepage, Getting Started, Examples, documentación de generación asistida por IA y referencia de comandos CLI.

### 9. WebAssembly Component Inspection

Documentar cómo inspeccionar un componente WebAssembly generado mediante las capacidades actuales del CLI (sin depender de la especificación Markdown).

### 10. Component Execution with Wasma Run

Documentar cómo ejecutar una función exportada con `run`: selección de componente, función, parámetros, tipos soportados, interpretación de resultados y errores reales (función inexistente, parámetros insuficientes, tipos incompatibles, parámetros inválidos, agotamiento de fuel).

### 11. Fuel Management and Execution Control

Explicar fuel en WebAssembly y Wasma, metodología de estimación (11.1), demostración con fuel suficiente/limitado/agotado/ajustado (11.2), y gestión de fuel por agentes IA (11.3).

### 12. Execution and Consumption Reference

Guía de referencia rápida respondiendo las 7 preguntas clave sobre consumo, inspección, invocación y fuel, enlazada desde Getting Started, Examples y la demo principal.

## Acceptance Criteria

- AC-01 — Value Proposition: La página principal comunica visualmente el flujo desde Markdown hasta WebAssembly verificado y diferencia las responsabilidades del LLM y Wasma.
- AC-02 — Workflow Documentation: Existe una guía completa accesible desde la navegación oficial.
- AC-03 — Canonical Markdown Specification: Especificación Markdown autocontenida, versionada y con reglas de negocio explícitas.
- AC-04 — Artifact Generation Prompt: Prompt copiable que permite generar JSON, WIT y YAML a partir de la especificación.
- AC-05 — Generated Artifacts: Artefactos de referencia disponibles en el repositorio e inspeccionables desde la demo.
- AC-06 — Artifact Consistency: Artefactos usan formatos soportados por Wasma y son consistentes con la especificación.
- AC-07 — Verification: Artefactos pasan las verificaciones soportadas con evidencia reproducible.
- AC-08 — Successful Build: El ejemplo genera correctamente uno o más componentes WebAssembly mediante el CLI.
- AC-09 — Test Execution: Las suites declarativas se ejecutan y todos los casos esperados pasan.
- AC-10 — Component Execution: La documentación demuestra la ejecución de al menos una función exportada y su resultado esperado.
- AC-11 — Agent Workflow: Documentación del ciclo autónomo de validación, corrección, compilación y pruebas.
- AC-12 — Agent Prompt: Prompt reutilizable e independiente del proveedor de LLM.
- AC-13 — Error Recovery: Evidencia reproducible de al menos un ciclo de detección, corrección y nueva validación de un error real.
- AC-14 — Demo Transparency: Distinción clara entre resultados capturados y ejecuciones reales.
- AC-15 — Developer Experience: Prompts, ejemplos y comandos copiables o descargables fácilmente.
- AC-16 — Independent Validation: Casos de aceptación se mantienen independientemente de las correcciones del LLM.
- AC-17 — Website Quality: Responsive, accesible, consistente visualmente; enlaces y navegación funcionan.
- AC-18 — CI Validation: Pipeline del sitio web y pruebas aplicables finalizan exitosamente.
- AC-19 — Component Inspection: El desarrollador puede identificar funciones exportadas, contratos y parámetros mediante herramientas documentadas.
- AC-20 — Function Invocation: Ejemplo reproducible de `run` explicando función, argumentos e interpretación.
- AC-21 — Supported Data Types: Ejemplos de entrada y salida para los tipos soportados.
- AC-22 — Execution Errors: Errores reales de invocación documentados.
- AC-23 — Fuel Documentation: Explicación clara de fuel, propósito, configuración, consumo y limitaciones.
- AC-24 — Fuel Estimation: Metodología reproducible para estimar presupuesto de fuel.
- AC-25 — Fuel Exhaustion: Demostración de ejecución interrumpida por agotamiento de fuel y ejecución exitosa tras ajuste.
- AC-26 — Agent Execution: Prompt agéntico incorpora inspección, invocación y gestión controlada del fuel.
- AC-27 — End-to-End Completeness: Recorrido completo desde Markdown hasta ejecución controlada usando solo docs oficiales.
- AC-28 — Technical Accuracy: Todos los comandos, flags, formatos, diagnósticos y resultados corresponden a capacidades reales.

## Out of Scope

- Implementar un LLM dentro del navegador.
- Exponer claves de proveedores de IA.
- Ejecutar código generado por visitantes en servidores.
- Crear un playground remoto de compilación.
- Implementar nuevos comandos del CLI (nota de brecha: `agent-native` no incluye aún un subcomando `inspect`; se documenta inspección mediante contrato WIT + `wasm-tools component wit` y se registra la brecha como candidato independiente).
- Modificar formatos declarativos de Wasma.
- Crear integraciones específicas para cada agente.
- Publicar releases fuera del proceso autorizado.

## Refinement & Technical Baseline (Grounded)

### Current vs Target Behavior
- **Current:** El sitio web (`website/`, Astro 7 + Starlight en español) documenta el tutorial offline `identity.json` y los 5 subcomandos reales de `agent-native` (`build`, `verify`, `test`, `run`, `publish`). No existe un ejemplo `examples/specification-to-wasm/`, ni guía del flujo asistido por IA, ni demostración interactiva de 7 etapas, ni referencia consolidada de inspección, ejecución y gestión de fuel.
- **Target:**
  1. Ejemplo autocontenido y reproducible en `examples/specification-to-wasm/` (dominio: cálculo de descuentos y elegibilidad `discount-calculator`, Semantic IR v0.5 + contrato WIT `wasma:pricing/discount-calculator@0.1.0` + suite YAML de aceptación + escenario de error/recuperación real + evidencias capturadas con `agent-native`).
  2. Guía dedicada `website/src/content/docs/docs/ai-workflow.mdx` con demostración interactiva por etapas (`WorkflowDemo.astro`), flujo agéntico de 10 pasos con prompt agnóstico al proveedor de LLM, y escenario de recuperación de errores con diagnóstico real de `agent-native verify`.
  3. Referencia `website/src/content/docs/docs/execution-and-fuel.md` cubriendo inspección de `.wasm`, ejecución con `agent-native run` (tipos soportados y errores reales), gestión/estimación/agotamiento de fuel y referencia rápida de 7 preguntas.
  4. Posicionamiento en `website/src/pages/index.astro` con flujo visual de 7 pasos, reparto de responsabilidades (Humano / LLM / Wasma) y CTA hacia `/docs/ai-workflow/`.
  5. Validación automatizada extendida en `website/scripts/check-content.mjs` y `website/scripts/test-docs.mjs`.

### Technical Accuracy Notes (AC-28)
- El binario CLI real es `agent-native` (marca pública: Wasma). Todos los comandos publicados usan `agent-native`.
- `agent-native run` soporta argumentos posicionales `bool`, `i32`, `u32`, `i64`, `u64`, `f32`, `f64`, `string`, `--fuel`, `--max-memory-bytes`, `--max-table-elements`, `--format json|human`, y reporta `fuel_consumed` real cuando `--fuel` está configurado.
- Brecha identificada (fuera de alcance): `agent-native` aún no expone un subcomando `inspect`. La documentación lo explicita y muestra cómo inspeccionar con el contrato WIT y `wasm-tools component wit`.
