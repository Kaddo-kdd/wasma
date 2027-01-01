---
type: initiative
id: INI-034
title: Capability Contracts and Providers
status: completed
knowledge_level: K2
domains:
  - runtime
  - security
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M1 (2 weeks)
priority: P0
epic: EP-017
candidates:
  - id: WI-CANDIDATE-001
    title: Capability Provider Architecture ADR
    type: docs
    suggested_knowledge_level: K3
    expected_value: >-
      Formalizar arquitectura extensible de proveedores de capacidades
      desacoplada del Semantic IR.
  - id: WI-CANDIDATE-002
    title: WIT Resource and Handle Lifecycle Assessment
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluar tablas de handles, ciclo de vida y liberación determinista al
      finalizar cada invocación.
  - id: WI-CANDIDATE-003
    title: Capability Registry and Provider Interface
    type: feature
    suggested_knowledge_level: K2
    expected_value: Definir trait/registro de proveedores de capacidades en wasma-runtime.
    materialized_as: WI-026
  - id: WI-CANDIDATE-004
    title: Requested versus Granted Application Policies
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Garantizar que declarar una capacidad en el manifiesto nunca la autorice
      automáticamente.
  - id: WI-CANDIDATE-005
    title: Runtime Capability Resolution
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Enlazar proveedores autorizados en el Linker rechazando explícitamente
      capacidades no concedidas.
---

# Capability Contracts and Providers

## Goal

Establecer una arquitectura extensible de proveedores de capacidades del host bajo deny-by-default.

## Scope

ADR de proveedores de capacidades, ciclo de vida de recursos/handles WIT, registro de proveedores, evaluación estricta Requested ∩ Granted y resolución en runtime.

## Dependencies

INI-031, INI-032, ADR-004, ADR-005.

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K3`): Capability Provider Architecture ADR — Formalizar arquitectura extensible de proveedores de capacidades desacoplada del Semantic IR.
- **WI-CANDIDATE-002** (`spike` / `K3`): WIT Resource and Handle Lifecycle Assessment — Evaluar tablas de handles, ciclo de vida y liberación determinista al finalizar cada invocación.
- **WI-CANDIDATE-003** (`feature` / `K2`): Capability Registry and Provider Interface — Definir trait/registro de proveedores de capacidades en wasma-runtime.
- **WI-CANDIDATE-004** (`feature` / `K2`): Requested versus Granted Application Policies — Garantizar que declarar una capacidad en el manifiesto nunca la autorice automáticamente.
- **WI-CANDIDATE-005** (`feature` / `K2`): Runtime Capability Resolution — Enlazar proveedores autorizados en el Linker rechazando explícitamente capacidades no concedidas.
