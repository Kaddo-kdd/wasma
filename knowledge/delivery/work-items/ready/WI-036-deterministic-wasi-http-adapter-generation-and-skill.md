---
type: feature
id: WI-036
title: Deterministic WASI HTTP Adapter Generation, HTTP Manifest Profile & Official Skill Support
status: ready
work_type: feature
priority: P1
knowledge_level: K3
initiative: INI-041
epic: EP-019
plan: PLAN-003
source: initiative
source_id: WI-CANDIDATE-003
source_initiative: INI-041
depends_on:
  - WI-035
related_adrs:
  - ADR-013
  - ADR-014
  - ADR-018
  - ADR-019
  - ADR-020
domains:
  - http
  - compiler
  - cli
  - skills
affected_modules:
  - crates/ir
  - crates/compiler
  - crates/runtime
  - crates/cli
  - skills/wasma
created_at: '2027-01-01'
ready_at: '2027-01-01'
---

# WI-036 — Deterministic WASI HTTP Adapter Generation, HTTP Manifest Profile & Official Skill Support

## Contexto

Materializar las conclusiones de `WI-035` para que un desarrollador o agente IA pueda generar, componer, verificar y ejecutar una aplicación **Native WASI HTTP** (y reutilizar el mismo componente de negocio desde CLI) partiendo de una especificación Markdown y `wasma.app.yaml`, sin escribir manualmente un backend externo y sin depender de un LLM en runtime.

## Alcance

1. **Perfil HTTP en `wasma.app.yaml`:** soportar declaración explícita de modalidad (`function` | `wasi-http`), rutas declarativas, extracción/binding de método, path params, query, headers y body (corrigiendo también el descarte actual de `path_params` en Function-based HTTP), manteniendo compatibilidad total con `manifest_version: "1.0"`.
2. **Generación/ensamblado determinista de adaptadores WASI:** generar o componer deterministamente el entrypoint `wasi:http/incoming-handler@0.2.x` (y reutilización en `wasi:cli/command@0.2.x`) sobre componentes de negocio puros compilados desde Semantic IR.
3. **Extensiones experimentales (solo si `WI-035` las justificó):** actualizar schemas, verificador, compilador y documentación versionando cualquier extensión como experimental y manteniendo `Semantic IR v1.0` congelado e intacto.
4. **Actualización de la skill oficial de Wasma (`skills/wasma/`):** incorporar el flujo completo para que un agente genere y verifique aplicaciones WASI HTTP y reutilice componentes de negocio en HTTP y CLI.

## Criterios de aceptación

- [ ] **AC-01:** Un agente puede generar una aplicación WASI HTTP a partir de una especificación Markdown siguiendo la skill oficial actualizada de Wasma.
- [ ] **AC-02:** La toolchain (`wasma build`) genera o ensambla deterministamente el adaptador `wasi:http/incoming-handler` correspondiente sin requerir escribir manualmente un backend externo para el caso de referencia.
- [ ] **AC-03:** El mismo componente de negocio compilado desde Semantic IR se reutiliza sin cambios desde HTTP (`wasi:http/incoming-handler`) y desde CLI (`wasi:cli/command`).
- [ ] **AC-04:** La aplicación resultante se verifica (`wasma verify` / `wasma test`) y ejecuta (`wasma serve`) de forma reproducible sin LLM en runtime.
- [ ] **AC-05:** `Semantic IR v1.0` y los manifiestos/aplicaciones Function-based HTTP existentes mantienen 100% compatibilidad retroactiva.
