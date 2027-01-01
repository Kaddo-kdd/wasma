---
type: initiative
id: INI-048
title: Application Agent Enablement
status: completed
knowledge_level: K2
domains:
  - agent-enablement
  - skills
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M5 (2 weeks)
priority: P1
epic: EP-021
candidates:
  - id: WI-CANDIDATE-001
    title: "Application Specification Markdown Templates"
    type: docs
    suggested_knowledge_level: K2
    expected_value: "Plantillas Markdown claras para especificaciones de aplicaciones CLI y HTTP."
  - id: WI-CANDIDATE-002
    title: "Capability-Aware Agent Context Pack"
    type: docs
    suggested_knowledge_level: K2
    expected_value: "Extender skills/wasma/context/ con manifiestos, capacidades y políticas."
  - id: WI-CANDIDATE-003
    title: "Application Manifest Generation Instructions"
    type: docs
    suggested_knowledge_level: K2
    expected_value: "Instrucciones agnósticas al LLM para generar manifiestos y contratos WIT."
  - id: WI-CANDIDATE-004
    title: "Application Error Diagnosis and Repair Loop"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Flujo autónomo de reparación usando diagnósticos estructurados de aplicación."
  - id: WI-CANDIDATE-005
    title: "Independent CLI and HTTP Agent Evaluations"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Evaluaciones cross-agent con suites independientes para CLI y HTTP."
---

# Application Agent Enablement

## Goal

Extender la Wasma Agent Skill y el Agent Context Pack para que agentes IA construyan aplicaciones CLI y HTTP completas.

## Scope

Plantillas Markdown de especificación de aplicaciones, Context Pack consciente de capacidades, instrucciones de manifiesto, ciclo de diagnóstico/reparación y evaluaciones independientes CLI/HTTP.

## Dependencies

INI-047, WI-021 (IR-P5), INI-018, INI-019.

## Work Item Candidates

- **WI-CANDIDATE-001** (`docs` / `K2`): Application Specification Markdown Templates — Plantillas Markdown claras para especificaciones de aplicaciones CLI y HTTP.
- **WI-CANDIDATE-002** (`docs` / `K2`): Capability-Aware Agent Context Pack — Extender skills/wasma/context/ con manifiestos, capacidades y políticas.
- **WI-CANDIDATE-003** (`docs` / `K2`): Application Manifest Generation Instructions — Instrucciones agnósticas al LLM para generar manifiestos y contratos WIT.
- **WI-CANDIDATE-004** (`feature` / `K2`): Application Error Diagnosis and Repair Loop — Flujo autónomo de reparación usando diagnósticos estructurados de aplicación.
- **WI-CANDIDATE-005** (`chore` / `K2`): Independent CLI and HTTP Agent Evaluations — Evaluaciones cross-agent con suites independientes para CLI y HTTP.
