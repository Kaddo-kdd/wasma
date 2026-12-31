---
type: initiative
id: INI-019
title: Wasma Agent Skill
status: in-progress
knowledge_level: K2
domains:
  - AI Agent Enablement
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Wasma Agent Skill Specification
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Especificación completa de la Wasma Agent Skill independiente del
      proveedor de LLM (Pareto #4, P1).
    notes: >-
      Flujo de 12 pasos con límites configurables de corrección, prohibición de
      fabricar resultados o debilitar pruebas. Sin servidor MCP inicial.
  - id: WI-CANDIDATE-002
    title: Agent Skill Implementation
    type: feature
    suggested_knowledge_level: K3
    expected_value: >-
      Implementación versionada de la Wasma Agent Skill lista para agentes con
      acceso a terminal (P1).
    notes: >-
      Usa exclusivamente comandos reales de wasma CLI y el Agent Context Pack de
      INI-018.
  - id: WI-CANDIDATE-003
    title: Agent Skill Distribution
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Empaquetado y distribución versionada de la Wasma Agent Skill para
      instalación sencilla en distintos agentes (P1).
    notes: >-
      Compatible con Claude Code, Codex, OpenCode y Antigravity sin acoplamiento
      propietario.
  - id: WI-CANDIDATE-004
    title: Agent Skill Documentation
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Documentación de instalación, uso y guardrails de la Wasma Agent Skill en
      el portal y repositorio (P1).
    notes: >-
      Incluye ejemplos de invocación en distintos agentes y reglas contra
      modificación no autorizada de requisitos.
  - id: WI-CANDIDATE-005
    title: Skill Version Compatibility
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Matriz de compatibilidad entre versiones de la Wasma Agent Skill,
      versiones de wasma CLI y versiones de Semantic IR (P1).
    notes: >-
      Previene desalineación entre instrucciones de la skill y comandos/esquemas
      soportados en el CLI.
horizon: Q1 2027 · Week 4
priority: high
epic: EP-012
---

# Wasma Agent Skill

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
