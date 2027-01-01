---
type: initiative
id: INI-037
title: WASI Command Execution
status: completed
knowledge_level: K2
domains:
  - cli
  - wasi
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M2 (2-3 weeks)
priority: P1
epic: EP-018
candidates:
  - id: WI-CANDIDATE-001
    title: Public WASI Command Runner
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Exponer ejecución pública de componentes WASI Command (evaluar subcomando
      wasma exec).
    materialized_as: WI-027
  - id: WI-CANDIDATE-002
    title: CLI Application Entrypoint Generation
    type: feature
    suggested_knowledge_level: K2
    expected_value: Generar componentes con entrypoint WASI Command compatible desde Wasma.
  - id: WI-CANDIDATE-003
    title: Explicit Argument and Environment Injection
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Inyectar únicamente argumentos y variables de entorno explícitamente
      autorizados.
  - id: WI-CANDIDATE-004
    title: Standard Input/Output and Error Reporting
    type: feature
    suggested_knowledge_level: K2
    expected_value: >-
      Gestionar stdin/stdout/stderr y códigos de salida estructurados bajo
      límites de I/O.
  - id: WI-CANDIDATE-005
    title: WASI Command Execution Regression Suite
    type: chore
    suggested_knowledge_level: K2
    expected_value: Suite regresiva multiplataforma para ejecución WASI Command.
---

# WASI Command Execution

## Goal

Reutilizar AN-050 y exponer una experiencia pública para construir y ejecutar aplicaciones CLI bajo WASI Command.

## Scope

Runner público de WASI Command (evaluar wasma exec), generación de entrypoint CLI, inyección explícita de args/env, stdout/stderr/exit code y suite regresiva.

## Dependencies

M1 (INI-032..INI-036), AN-044, AN-045, AN-050.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): Public WASI Command Runner — Exponer ejecución pública de componentes WASI Command (evaluar subcomando wasma exec).
- **WI-CANDIDATE-002** (`feature` / `K2`): CLI Application Entrypoint Generation — Generar componentes con entrypoint WASI Command compatible desde Wasma.
- **WI-CANDIDATE-003** (`feature` / `K2`): Explicit Argument and Environment Injection — Inyectar únicamente argumentos y variables de entorno explícitamente autorizados.
- **WI-CANDIDATE-004** (`feature` / `K2`): Standard Input/Output and Error Reporting — Gestionar stdin/stdout/stderr y códigos de salida estructurados bajo límites de I/O.
- **WI-CANDIDATE-005** (`chore` / `K2`): WASI Command Execution Regression Suite — Suite regresiva multiplataforma para ejecución WASI Command.
