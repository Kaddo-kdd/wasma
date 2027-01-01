---
type: initiative
id: INI-038
title: CLI Resource Capabilities
status: completed
knowledge_level: K2
domains:
  - runtime
  - wasi
  - security
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M2 (2-3 weeks)
priority: P1
epic: EP-018
candidates:
  - id: WI-CANDIDATE-001
    title: "Authorized Filesystem Access"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Habilitar lectura/escritura controlada en filesystem denegada por defecto."
  - id: WI-CANDIDATE-002
    title: "Preopened Directory and Path Policy"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Restringir acceso a directorios preabiertos con prevención de path traversal."
  - id: WI-CANDIDATE-003
    title: "Bounded Stream Processing"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Procesamiento determinista de archivos y flujos bajo límites de memoria y tamaño."
  - id: WI-CANDIDATE-004
    title: "CLI Capability Permission Tests"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Pruebas negativas de permisos de filesystem, env y límites de stream."
  - id: WI-CANDIDATE-005
    title: "Interactive Terminal Assessment"
    type: spike
    suggested_knowledge_level: K2
    expected_value: "Evaluar si se requiere soporte de TTY interactivo o puede diferirse."
---

# CLI Resource Capabilities

## Goal

Habilitar capacidades controladas de filesystem y streams acotados para aplicaciones CLI bajo deny-by-default.

## Scope

Acceso autorizado a filesystem, directorios preabiertos y política de rutas, procesamiento de streams acotados, pruebas de permisos y evaluación de terminal interactiva.

## Dependencies

INI-034, INI-035, INI-037.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): Authorized Filesystem Access — Habilitar lectura/escritura controlada en filesystem denegada por defecto.
- **WI-CANDIDATE-002** (`feature` / `K2`): Preopened Directory and Path Policy — Restringir acceso a directorios preabiertos con prevención de path traversal.
- **WI-CANDIDATE-003** (`feature` / `K2`): Bounded Stream Processing — Procesamiento determinista de archivos y flujos bajo límites de memoria y tamaño.
- **WI-CANDIDATE-004** (`chore` / `K2`): CLI Capability Permission Tests — Pruebas negativas de permisos de filesystem, env y límites de stream.
- **WI-CANDIDATE-005** (`spike` / `K2`): Interactive Terminal Assessment — Evaluar si se requiere soporte de TTY interactivo o puede diferirse.
