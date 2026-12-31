---
type: initiative
id: INI-010
title: Release Governance & Versioning
status: in-progress
knowledge_level: K2
domains:
  - Governance & Release
  - Distribution
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: Release Governance & Versioning Reconciliation
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Reconciliar versiones Cargo/CLI/web/GitHub Releases y el estado formal de
      AN-075 y AN-076 sin publicación no autorizada.
    notes: >-
      P0 · Pareto #1 · Reconcilia AN-076 (draft) y desalineación Cargo 0.1.0 vs
      web 0.2.0 vs releases v0.1.0/v0.2.0.
  - id: WI-CANDIDATE-002
    title: Release Artifact Inventory Audit
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Inventario auditable de artefactos publicados, instaladores, portables y
      catálogos SHA256SUMS/INSTALLER_SHA256SUMS.
    notes: P0 · Verifica activos reales en GitHub Releases v0.1.0 y v0.2.0.
  - id: WI-CANDIDATE-003
    title: Release Signing Readiness
    type: chore
    suggested_knowledge_level: K3
    expected_value: >-
      Verificar custodia de claves Minisign, ADR-006 y gates de firma oficial
      sin habilitar publicación automática no autorizada.
    notes: >-
      P0 · Preserva gates de publicación; requiere autorización humana explícita
      para firma oficial.
  - id: WI-CANDIDATE-004
    title: Installation and Release Smoke Tests
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Evidencia reproducible de instalación y smoke tests sobre los artefactos
      realmente distribuidos.
    notes: P0 · Valida rutas de descarga directa y verificación de integridad.
horizon: Q1 2027 · Week 1
priority: high
epic: EP-010
---

# Release Governance & Versioning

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
