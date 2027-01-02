---
type: feature
id: WI-043
title: Real-world Application Reference Implementations
status: ready
work_type: feature
priority: P1
increment: Incremento 3 — Empirical Validation & Adoption
knowledge_level: K3
initiative: INI-041
epic: EP-023
plan: PLAN-003
milestone: M7
coordinated_with:
  - EP-022
  - INI-050
  - INI-051
  - INI-052
depends_on:
  - WI-038
  - WI-039
  - WI-040
  - WI-041
related_adrs:
  - ADR-013
  - ADR-014
  - ADR-015
  - ADR-019
  - ADR-020
domains:
  - examples
  - dx
  - http
  - cli
  - skills
affected_modules:
  - examples
  - skills/wasma
  - website
  - docs
created_at: '2027-01-02'
ready_at: '2027-01-02'
---

# WI-043 — Real-world Application Reference Implementations

## Objetivo

Demostrar las capacidades consolidadas de Wasma mediante cuatro aplicaciones de referencia representativas de problemas reales y evaluar empíricamente el flujo completo asistido por IA desde una especificación Markdown hasta artefactos WASM verificables y ejecutables sin LLM.

## Aplicaciones de referencia

1. **Business Rules API:** precios, descuentos, impuestos y elegibilidad — múltiples rutas, records y listas, validación de parámetros, errores de negocio, pruebas declarativas y reutilización HTTP + CLI.
2. **External API Integration:** consulta a servicio externo autorizado + reglas de negocio — HTTP/HTTPS saliente vía WASI, políticas de capacidades, manejo de errores, timeouts, presupuestos externos y pruebas deterministas con mocks.
3. **CLI Data Processor:** validación y transformación de datos estructurados — comandos/subcomandos, argumentos tipados, entrada autorizada, errores estructurados, exit codes y ejecución bajo límites de recursos.
4. **Portable Policy Engine:** evaluación de políticas reutilizable — mismo componente de negocio ejecutado desde host embebido, CLI y HTTP, portabilidad e interoperabilidad WASI sin LLM y restricción de capacidades/recursos.

## Artefactos y flujo obligatorio por ejemplo

- Estructura base en `examples/<application>/`: `README.md`, `specification.md`, `component.json`, `wit/`, `tests/suite.yaml`, `wasma.app.yaml` y `Dockerfile` (ajustada al tipo de aplicación y convenciones del repo).
- Flujo completo: Markdown → interpretación asistida por agente/LLM → generación de Semantic IR/WIT/pruebas/manifiesto → `wasma verify` → corrección → `wasma build` → `wasma test` → perfilado de presupuestos → ejecución sin LLM → contenedor cuando aplique → interoperabilidad con host externo cuando aplique.

## Criterios de aceptación

- [ ] **AC-01:** Las cuatro aplicaciones están disponibles como ejemplos reproducibles.
- [ ] **AC-02:** Cada aplicación parte de una especificación Markdown independiente.
- [ ] **AC-03:** Se documentan los prompts y la interacción del agente con Wasma CLI.
- [ ] **AC-04:** Los contratos y casos de prueba permiten verificar el comportamiento esperado independientemente de la implementación.
- [ ] **AC-05:** Las aplicaciones ejecutan sin utilizar un LLM en runtime.
- [ ] **AC-06:** Se incluyen pruebas positivas, negativas y de errores de negocio.
- [ ] **AC-07:** Se documenta cómo calcular y establecer presupuestos de fuel y otros recursos.
- [ ] **AC-08:** Se documentan comandos de ejecución, funciones exportadas y parámetros.
- [ ] **AC-09:** Los ejemplos aplicables demuestran portabilidad entre hosts (`wasma` + host WASI externo).
- [ ] **AC-10:** Los ejemplos se integran en la documentación oficial (`website/`) y la skill de Wasma (`skills/wasma/`).
- [ ] **AC-11:** Se registra al menos una ejecución empírica real del flujo asistido por un agente IA, con los errores, correcciones y resultados obtenidos.

## Estrategia de validación

- Pruebas automatizadas en CI ejecutando `wasma verify`, `wasma build`, `wasma test` y ejecución/smoke de los 4 ejemplos (con mocks offline y verificación multi-host cuando aplique) + registro trazable de la corrida empírica asistida por agente.
