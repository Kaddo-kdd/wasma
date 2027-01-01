---
type: initiative
id: INI-035
title: Capability Resource Governance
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
    title: "Capability-Specific Resource Budget Model"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Definir presupuestos por capacidad independientes del fuel (cuotas, volumen, handles, concurrencia)."
  - id: WI-CANDIDATE-002
    title: "Host Call Timeout and Cancellation"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Implementar timeouts y cancelación determinista para llamadas a capacidades del host."
  - id: WI-CANDIDATE-003
    title: "Output and Input Size Limits"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Aplicar límites estrictos de bytes en lecturas/escrituras de streams y payloads."
  - id: WI-CANDIDATE-004
    title: "External Operation Quotas"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Contabilizar y limitar el número máximo de operaciones externas por invocación."
  - id: WI-CANDIDATE-005
    title: "Capability Isolation and Negative Security Tests"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Suite negativa verificando aislamiento entre invocaciones y rechazo ante exceso de cuotas."
---

# Capability Resource Governance

## Goal

Extender la gobernanza de recursos con cuotas independientes y complementarias al fuel para capacidades externas.

## Scope

Modelo de presupuestos por capacidad (invocaciones, tiempo, tamaño entrada/salida, volumen, recursos abiertos, concurrencia), timeouts/cancelación y pruebas negativas de seguridad.

## Dependencies

INI-034.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): Capability-Specific Resource Budget Model — Definir presupuestos por capacidad independientes del fuel (cuotas, volumen, handles, concurrencia).
- **WI-CANDIDATE-002** (`feature` / `K2`): Host Call Timeout and Cancellation — Implementar timeouts y cancelación determinista para llamadas a capacidades del host.
- **WI-CANDIDATE-003** (`feature` / `K2`): Output and Input Size Limits — Aplicar límites estrictos de bytes en lecturas/escrituras de streams y payloads.
- **WI-CANDIDATE-004** (`feature` / `K2`): External Operation Quotas — Contabilizar y limitar el número máximo de operaciones externas por invocación.
- **WI-CANDIDATE-005** (`chore` / `K2`): Capability Isolation and Negative Security Tests — Suite negativa verificando aislamiento entre invocaciones y rechazo ante exceso de cuotas.
