---
type: initiative
id: INI-031
title: Application Platform Architecture
status: completed
knowledge_level: K2
domains:
  - architecture
  - wasi
related_capabilities: []
created_at: '2027-01-01'
external_links: []
horizon: M0 (1 week)
priority: P0
epic: EP-015
candidates:
  - id: WI-CANDIDATE-001
    title: WASI-first Application Architecture Assessment
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Evaluar separación entre núcleo semántico puro y adaptadores WASI
      CLI/HTTP.
  - id: WI-CANDIDATE-002
    title: Application Platform Architecture ADR
    type: docs
    suggested_knowledge_level: K3
    expected_value: >-
      Formalizar ADR vinculante de arquitectura de plataforma de aplicaciones
      Wasma.
    materialized_as: WI-023
  - id: WI-CANDIDATE-003
    title: Wasmtime and WASI Compatibility Assessment
    type: spike
    suggested_knowledge_level: K2
    expected_value: >-
      Inventariar compatibilidad de Wasmtime 29.x+ con wasi:cli y wasi:http
      0.2.x.
  - id: WI-CANDIDATE-004
    title: Application Security and Trust Boundary Assessment
    type: spike
    suggested_knowledge_level: K3
    expected_value: >-
      Definir fronteras de confianza, aislamiento de instancias y mitigación de
      escalada de capacidades.
---

# Application Platform Architecture

## Goal

Formalizar la evolución arquitectónica de Wasma desde componentes aislados hacia una plataforma WASI-first de aplicaciones CLI y HTTP.

## Scope

Evaluación arquitectónica WASI-first, ADR formal de plataforma de aplicaciones, compatibilidad Wasmtime/WASI y análisis de fronteras de seguridad y confianza.

## Dependencies

INI-030, ADR-002, ADR-004, ADR-005, AN-044, AN-045.

## Work Item Candidates

- **WI-CANDIDATE-001** (`spike` / `K3`): WASI-first Application Architecture Assessment — Evaluar separación entre núcleo semántico puro y adaptadores WASI CLI/HTTP.
- **WI-CANDIDATE-002** (`docs` / `K3`): Application Platform Architecture ADR — Formalizar ADR vinculante de arquitectura de plataforma de aplicaciones Wasma.
- **WI-CANDIDATE-003** (`spike` / `K2`): Wasmtime and WASI Compatibility Assessment — Inventariar compatibilidad de Wasmtime 29.x+ con wasi:cli y wasi:http 0.2.x.
- **WI-CANDIDATE-004** (`spike` / `K3`): Application Security and Trust Boundary Assessment — Definir fronteras de confianza, aislamiento de instancias y mitigación de escalada de capacidades.
