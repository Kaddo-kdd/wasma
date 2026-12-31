---
type: initiative
id: INI-023
title: Runtime SDK Experience
status: in-progress
knowledge_level: K2
domains:
  - Application Integration
  - Runtime & Memory
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Runtime SDK Public Contract Assessment
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluación del contrato público de un Runtime SDK (load, inspect, invoke,
      limits, verify integrity) y necesidad real de SDK (P2).
    notes: >-
      Validar contrato de API pública, versionamiento y alineación con ADR-002 y
      ADR-004.
  - id: WI-CANDIDATE-002
    title: Typed Invocation API
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Diseño e implementación de API programática de invocación tipada con
      validación de argumentos y resultados estructurados (P2).
    notes: Preserva aislamiento por invocación (ADR-005) y límites de ejecución.
  - id: WI-CANDIDATE-003
    title: Runtime SDK Distribution Feasibility
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluación de empaquetado, versionamiento, distribución (npm/crates) y
      compatibilidad multiplataforma de un posible Runtime SDK (P2).
    notes: >-
      Decidir si el SDK se distribuye como paquete independiente o se mantiene
      como librería/patrón de referencia.
  - id: WI-CANDIDATE-004
    title: Integration Security Contract
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Contrato formal de seguridad para integraciones de host (políticas
      deny-by-default, límites de fuel/memoria e integridad) (P2).
    notes: >-
      Asegura que cualquier SDK o patrón de integración documente explícitamente
      qué garantías preserva y cuáles no.
horizon: Q1 2027 · Weeks 5-7
priority: medium
epic: EP-013
---

# Runtime SDK Experience

## Goal

_What outcome does this Initiative pursue?_

## Expected Value

_Why it matters._

## Scope

_What this Initiative covers._

## Out of Scope

_What it explicitly does not cover._

## Success Criteria

_Observable outcomes that define completion (not just "all Work Items done")._

## Dependencies

_Other Initiatives, modules, or external work this depends on._

## Work Item Candidates

_Candidates live in frontmatter `candidates`; summarize them here as they evolve._

## Open Questions

_Unresolved questions for this Initiative._

## Learning

_Captured on completion: what was delivered, what stayed out of scope, outcome reached._
