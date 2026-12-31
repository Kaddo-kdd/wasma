---
type: initiative
id: INI-013
title: Distribution Completion
status: in-progress
knowledge_level: K2
domains:
  - Distribution
  - CLI
related_capabilities: []
created_at: '2026-12-28'
external_links: []
candidates:
  - id: WI-CANDIDATE-001
    title: WinGet Distribution Completion
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Completar publicación en WinGet (winget-pkgs) una vez aprobada y mantener
      descarga directa .exe/.msi.
    notes: P0/Bloqueador externo · PR en winget-pkgs pendiente de aprobación externa.
  - id: WI-CANDIDATE-002
    title: Homebrew Distribution Completion
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Completar fórmula Homebrew tap (kaddo-kdd/tap/wasma) cuando esté
      autorizada, manteniendo descarga directa .pkg.
    notes: P1 · Documentar limitaciones de firma Apple Developer ID y notarización.
  - id: WI-CANDIDATE-003
    title: Linux Distribution Experience
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Consolidar experiencia .deb/.rpm en Linux (ADR-007) y evaluar necesidad
      real de repositorios APT/DNF.
    notes: P1 · Sin scripts curl | sh.
  - id: WI-CANDIDATE-004
    title: Cross-Platform Installation Lifecycle Validation
    type: chore
    suggested_knowledge_level: K2
    expected_value: >-
      Validar ciclo completo instalar → actualizar → desinstalar en Windows,
      macOS ARM64 y Linux x86_64 GNU.
    notes: P0 · Registra evidencia reproducible por plataforma.
horizon: Q1 2027 · Week 1
priority: high
epic: EP-010
---

# Distribution Completion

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
