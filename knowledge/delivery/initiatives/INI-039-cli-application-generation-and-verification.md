---
type: initiative
id: INI-039
title: CLI Application Generation and Verification
status: completed
knowledge_level: K2
domains:
  - cli
  - agent-enablement
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M2 (2-3 weeks)
priority: P1
epic: EP-018
candidates:
  - id: WI-CANDIDATE-001
    title: "CLI Application Manifest Profile"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Definir perfil de manifiesto específico para aplicaciones CLI."
  - id: WI-CANDIDATE-002
    title: "CLI Argument Binding and Validation"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Enlazar y validar argumentos tipados de CLI hacia el componente de negocio."
  - id: WI-CANDIDATE-003
    title: "Declarative CLI Application Test Schema"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Esquema YAML para probar invocaciones CLI (args, stdin, stdout, stderr, exit code)."
  - id: WI-CANDIDATE-004
    title: "CLI Application End-to-End Build"
    type: feature
    suggested_knowledge_level: K2
    expected_value: "Flujo E2E desde especificación Markdown hasta aplicación CLI ejecutable verificada."
  - id: WI-CANDIDATE-005
    title: "CLI Agent Generation Evaluation"
    type: chore
    suggested_knowledge_level: K2
    expected_value: "Evaluar generación autónoma de aplicaciones CLI de referencia con agentes IA."
---

# CLI Application Generation and Verification

## Goal

Permitir que humanos y agentes IA generen, compilen y verifiquen aplicaciones CLI completas desde especificaciones Markdown.

## Scope

Perfil de manifiesto CLI, binding/validación de argumentos, esquema declarativo de pruebas CLI, build E2E y evaluación con aplicaciones de referencia (calculadora financiera, validador, procesador).

## Dependencies

INI-037, INI-038, INI-036.

## Work Item Candidates

- **WI-CANDIDATE-001** (`feature` / `K2`): CLI Application Manifest Profile — Definir perfil de manifiesto específico para aplicaciones CLI.
- **WI-CANDIDATE-002** (`feature` / `K2`): CLI Argument Binding and Validation — Enlazar y validar argumentos tipados de CLI hacia el componente de negocio.
- **WI-CANDIDATE-003** (`feature` / `K2`): Declarative CLI Application Test Schema — Esquema YAML para probar invocaciones CLI (args, stdin, stdout, stderr, exit code).
- **WI-CANDIDATE-004** (`feature` / `K2`): CLI Application End-to-End Build — Flujo E2E desde especificación Markdown hasta aplicación CLI ejecutable verificada.
- **WI-CANDIDATE-005** (`chore` / `K2`): CLI Agent Generation Evaluation — Evaluar generación autónoma de aplicaciones CLI de referencia con agentes IA.
