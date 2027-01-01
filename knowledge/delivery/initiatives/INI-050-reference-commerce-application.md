---
type: initiative
id: INI-050
title: Reference Commerce Application
status: completed
knowledge_level: K2
domains:
  - examples
  - commerce
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M6 (2-3 weeks)
priority: P2
epic: EP-022
candidates:
  - id: WI-CANDIDATE-001
    title: "Commerce Application Business Specification"
    type: docs
    suggested_knowledge_level: K2
    expected_value: "Especificación funcional autocontenida de reglas de comercio."
  - id: WI-CANDIDATE-002
    title: "Pricing and Discount Components"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Componentes reutilizables de precios y descuentos verificados."
  - id: WI-CANDIDATE-003
    title: "Shipping and Loyalty Components"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Componentes reutilizables de envío y fidelización."
  - id: WI-CANDIDATE-004
    title: "Commerce CLI Application"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Aplicación CLI consumiendo los componentes de negocio."
  - id: WI-CANDIDATE-005
    title: "Commerce HTTP API"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Aplicación HTTP reutilizando exactamente los mismos componentes de negocio."
  - id: WI-CANDIDATE-006
    title: "Commerce Application Integration Tests"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Pruebas E2E verificando paridad funcional entre CLI y HTTP."
---

# Reference Commerce Application

## Goal

Construir una aplicación de comercio de referencia que reutilice los mismos componentes de negocio desde CLI y HTTP.

## Scope

Especificación Markdown de comercio, componentes de precios/descuentos y envío/fidelización, interfaz CLI, API HTTP y pruebas de integración.

## Dependencies

M4, M5.

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K2`): Commerce Application Business Specification — Especificación funcional autocontenida de reglas de comercio.
- **WI-CANDIDATE-002** (`feature` / `K2`): Pricing and Discount Components — Componentes reutilizables de precios y descuentos verificados.
- **WI-CANDIDATE-003** (`feature` / `K2`): Shipping and Loyalty Components — Componentes reutilizables de envío y fidelización.
- **WI-CANDIDATE-004** (`feature` / `K2`): Commerce CLI Application — Aplicación CLI consumiendo los componentes de negocio.
- **WI-CANDIDATE-005** (`feature` / `K2`): Commerce HTTP API — Aplicación HTTP reutilizando exactamente los mismos componentes de negocio.
- **WI-CANDIDATE-006** (`chore` / `K2`): Commerce Application Integration Tests — Pruebas E2E verificando paridad funcional entre CLI y HTTP.
