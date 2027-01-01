---
type: chore
id: WI-037
title: End-to-End WASI HTTP Reference Application & Cross-Host Interoperability Conformance
status: ready
work_type: chore
priority: P1
knowledge_level: K3
initiative: INI-043
epic: EP-019
plan: PLAN-003
source: initiative
source_id: WI-CANDIDATE-006
source_initiative: INI-043
depends_on:
  - WI-032
  - WI-033
  - WI-034
  - WI-036
related_adrs:
  - ADR-013
  - ADR-015
  - ADR-018
  - ADR-019
  - ADR-020
domains:
  - http
  - wasi
  - testing
  - operations
affected_modules:
  - examples
  - crates/runtime
  - crates/cli
  - website
created_at: '2027-01-01'
ready_at: '2027-01-01'
---

# WI-037 — End-to-End WASI HTTP Reference Application & Cross-Host Interoperability Conformance

## Contexto

Demostrar empíricamente el cierre real de `PLAN-003` M3 (`EP-019` / `ADR-020`) mediante una aplicación HTTP de referencia completa verificada en **Wasma** y en **al menos otro host WASI HTTP compatible** (p. ej. `wasmtime serve` o Spin), cubriendo manejo de errores, solicitudes salientes autorizadas, composición de componentes, compatibilidad retroactiva, ejecución sin LLM, empaquetado en contenedor y (sujeto a autorización explícita) despliegue cloud controlado.

## Alcance

1. Construir una aplicación HTTP de referencia completa con: especificación Markdown, contratos WIT, Semantic IR, pruebas declarativas independientes (incluyendo fallo de servicios externos y casos negativos SSRF) y manifiesto `wasma.app.yaml`.
2. Verificar ejecución de la aplicación de referencia en **Wasma** (`wasma serve`, modalidad Native WASI HTTP) y en **al menos otro host WASI HTTP compatible** (p. ej. `wasmtime serve`), comparando respuestas, status codes, headers y manejo de errores.
3. Verificar solicitudes HTTP salientes autorizadas (proveedor real contra servicio de prueba local + mocks deterministas en suite offline) y composición multicomponente reutilizando lógica de negocio.
4. Documentar explícitamente y por separado las **garantías particulares de cada runtime** (p. ej. fuel, `Requested ∩ Granted`, guards SSRF/DNS/redirecciones y presupuestos externos de Wasma frente a las garantías del host externo).
5. Verificar compatibilidad con aplicaciones Function-based HTTP existentes, ejecución 100% sin LLM y empaquetado/smoke test en imagen de contenedor real.
6. Preparar y documentar el despliegue cloud controlado, ejecutándolo **únicamente bajo autorización humana explícita** (sin despliegues ni publicaciones automáticas).

## Criterios de aceptación

- [ ] **AC-01:** La aplicación HTTP de referencia ejecuta con éxito tanto en **Wasma** como en al menos un **segundo host WASI HTTP compatible**, con respuestas y manejo de errores consistentes y reproducibles.
- [ ] **AC-02:** Se verifican solicitudes salientes autorizadas y rechazadas (incluyendo SSRF/DNS/redirecciones) y composición de componentes reutilizando lógica de negocio sin LLM en runtime.
- [ ] **AC-03:** Existe una matriz documentada de garantías por runtime separando claramente lo que garantiza Wasma de lo que garantiza el host externo.
- [ ] **AC-04:** Todas las aplicaciones y pruebas Function-based HTTP existentes continúan en verde sin regresiones.
- [ ] **AC-05:** La aplicación de referencia cuenta con empaquetado en contenedor y smoke test real ejecutado con evidencia reproducible; cualquier despliegue cloud real queda estrictamente condicionado a autorización explícita previa.
