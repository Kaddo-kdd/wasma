---
type: feature
id: WI-002
title: Wasma Website — Use Cases & Value Proposition
status: completed
work_type: feature
knowledge_level: K2
created_at: '2026-12-28'
source:
  type: chat
  imported_at: '2026-12-28'
  source_format: markdown
  source_hash: dbec0cb7b8759e1c60d2de1ddef066c0093f0c5ecf132d95e297c244e5f66ad7
  inferred: false
generated_by: kaddo-admin
domains:
  - Product & Website
  - Documentation
affected_modules:
  - website/src/pages/index.astro
  - website/src/components/UseCaseVisual.astro
  - website/src/styles/site.css
  - website/src/content/docs/docs/index.md
  - README.md
code:
  - website/src/pages/index.astro
  - website/src/components/UseCaseVisual.astro
  - website/src/styles/site.css
  - website/src/content/docs/docs/index.md
  - README.md
scope_confidence: high
related_adrs:
  - ADR-001
  - ADR-002
  - ADR-004
  - ADR-005
  - ADR-008
summary: >-
  Fortalecer la propuesta de valor del sitio oficial de Wasma mediante casos de
  uso concretos que permitan a desarrolladores, arquitectos de software y
  usuarios de agentes de IA identificar cómo aplicar Wasma en sus propios
  proyectos.
telemetry_work_item_id: 7c71a52b-1aa9-49f8-a952-b40c35baf91c
original_snapshot:
  title: Wasma Website — Use Cases & Value Proposition
  description: >-
    Fortalecer la propuesta de valor del sitio oficial de Wasma mediante casos
    de uso concretos que permitan a desarrolladores, arquitectos de software y
    usuarios de agentes de IA identificar cómo aplicar Wasma en sus propios
    proyectos.
ready_at: '2026-12-28'
completed_at: '2027-01-02'
---

# Wasma Website — Use Cases & Value Proposition

## Objective

Fortalecer la propuesta de valor del sitio oficial de Wasma mediante casos de uso concretos que permitan a desarrolladores, arquitectos de software y usuarios de agentes de IA identificar cómo aplicar Wasma en sus propios proyectos.

## Type
Feature

## Priority
High — P1

## User Story

Como desarrollador o arquitecto de software, quiero identificar problemas y escenarios en los que puedo utilizar Wasma, para evaluar rápidamente su utilidad dentro de mis proyectos.

## Scope

### 1. Value Proposition
Incorporar el mensaje central:
"Build with AI. Verify with contracts. Run without AI."
Complementando "From spec to wasm." sin redundancia ni competencia visual.

### 2. Use Cases Section ("Where Wasma fits")
Tres casos de uso prioritarios en la homepage después del flujo visual y antes de las capacidades técnicas:
1. Motores de reglas de negocio (descuentos, comisiones, fidelización, tarifas, elegibilidad, validaciones) → CTA hacia el ejemplo de reglas de negocio (`/docs/examples/business-rules/`).
2. Desarrollo de software con agentes de IA (specification-driven development, generación, corrección basada en diagnósticos, evolución incremental, validación automatizada) → CTA hacia `/docs/ai-workflow/`.
3. Extensiones ejecutables bajo límites de recursos (extensiones, reglas por tenant, plugins, transformaciones de datos, componentes compatibles) → CTA hacia `/docs/runtime/` y `/docs/examples/embedded-host/`.

### 3. Visual Communication
Representación visual propia para cada caso de uso, consistente con la identidad de Wasma, sin exceso de texto y adaptable a temas claro y oscuro.

### 4. Homepage & Documentation Integration
Integrar en la homepage tras la sección 01 (flujo), distinguir capacidades implementadas, experimentales y aplicaciones potenciales, y mantener consistencia con `README.md` y documentación introductoria.

## Acceptance Criteria
- AC-01: La homepage incorpora "Build with AI. Verify with contracts. Run without AI."
- AC-02: Existe una sección dedicada a casos de uso accesible desde la homepage.
- AC-03: Caso de motores de reglas de negocio con ejemplos y beneficios concretos.
- AC-04: Caso de desarrollo asistido por agentes de IA.
- AC-05: Caso de extensiones ejecutables bajo límites de recursos.
- AC-06: Cada caso de uso tiene representación visual propia consistente con la marca.
- AC-07: Cada caso de uso incluye CTA hacia documentación o ejemplos relacionados.
- AC-08: Se distingue entre capacidades implementadas, experimentales y aplicaciones potenciales.
- AC-09: Responsive y accesible en móvil y escritorio.
- AC-10: Funciona correctamente en temas claro y oscuro.
- AC-11: Sin redundancia ni impacto negativo en navegación existente.
- AC-12: Enlaces, recursos visuales y pipelines de validación funcionan correctamente.

## Out of Scope
- Modificaciones al compilador o runtime, nuevos comandos CLI, nuevas aplicaciones de referencia, integraciones productivas con terceros, marketplace, SDKs, rediseño completo o cambios en compuertas de publicación.

## Refinement & Validation Plan
- **Current:** La homepage presenta `From spec to wasm.`, el diagrama de flujo (sección `01`), capacidades técnicas (`02`), tutorial rápido (`03`), prompt para agentes (`04`) y autor (`05`), pero no incluye el posicionamiento `Build with AI. Verify with contracts. Run without AI.` ni una sección visual de casos de uso concretos.
- **Target:** Incorporar el tagline `Build with AI. Verify with contracts. Run without AI.` complementando el hero sin competir con `From spec to wasm.`; añadir la sección `02 / Casos de uso` (*Where Wasma fits*) inmediatamente después del flujo (`01`) y antes de las capacidades (`03`), con 3 casos de uso, 3 diagramas SVG propios adaptables a modo claro/oscuro (`UseCaseVisual.astro`), distinción explícita entre capacidades implementadas y aplicaciones potenciales, y CTAs hacia `/docs/examples/business-rules/`, `/docs/ai-workflow/`, `/docs/runtime/`, `/docs/security/` y `/docs/examples/embedded-host/`. Sincronizar el mensaje en `README.md` y `website/src/content/docs/docs/index.md`.
- **Validation:** `node --experimental-strip-types --test scripts/checks.test.mjs`, `node scripts/test-docs.mjs`, Prettier check, y pipeline GitHub Actions `website.yml` (`astro check`, `build`, `check:links`, `check:content`).
