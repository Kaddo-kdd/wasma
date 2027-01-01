---
type: epic
id: EP-004
title: 'Specification Ingestion, Agent Pipeline & Atomic Publication'
status: completed
plan: PLAN-001
milestone: M4
outcome: >-
  Integrar el pipeline generativo extremo a extremo: parsing de narrativa
  Markdown a SystemSpec, adaptador LLM modular (fixtures, synthesizer, real),
  evolución incremental de reglas (esclusas v1→v2) y publicación atómica con
  rollback.
depends_on:
  - EP-002
success_criteria:
  - >-
    Intérprete de narrativa estructurada Markdown a modelo canónico SystemSpec
    operativo en la capa de orquestación (crates/cli/src/spec/).
  - >-
    Adaptador LLM modular con verificación offline demostrada (proveedores
    fixtures y synthesizer en CI) y presencia de HttpLlmProvider como stub
    determinista sin conectividad de red activa en M4 (Decisión D1 de M4).
  - >-
    Evolución incremental de especificaciones demostrada mediante reconciliador
    de SystemSpec y cálculo de SpecDiff (caso esclusas v1→v2).
  - >-
    Publicación atómica de componentes en almacenamiento versionado local con
    puntero activo (active.json) y rollback verificado ante fallos.
  - >-
    Trazabilidad determinista de procedencia incorporada en manifiestos
    (source_wi, source_spec_hash, source_git_commit).
outcome_verifications:
  - criterion: >-
      Intérprete de narrativa estructurada Markdown a modelo canónico SystemSpec
      operativo en la capa de orquestación (crates/cli/src/spec/).
    status: passed
    evidence: >-
      Markdown structured spec parser to canonical SystemSpec implemented and
      tested in crates/cli/src/spec/.
    reference: crates/cli/src/spec/
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
  - criterion: >-
      Adaptador LLM modular con verificación offline demostrada (proveedores
      fixtures y synthesizer en CI) y presencia de HttpLlmProvider como stub
      determinista sin conectividad de red activa en M4 (Decisión D1 de M4).
    status: passed
    evidence: >-
      Modular LLM adapter with offline fixtures/synthesizer providers verified
      in CI per M4 Decision D1.
    reference: crates/cli/src/
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
  - criterion: >-
      Evolución incremental de especificaciones demostrada mediante
      reconciliador de SystemSpec y cálculo de SpecDiff (caso esclusas v1→v2).
    status: passed
    evidence: >-
      SystemSpec reconciler and SpecDiff verified on v1->v2 incremental
      evolution test suite.
    reference: crates/cli/src/spec/
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
  - criterion: >-
      Publicación atómica de componentes en almacenamiento versionado local con
      puntero activo (active.json) y rollback verificado ante fallos.
    status: passed
    evidence: >-
      Atomic local versioned publication with active.json pointer and failure
      rollback verified in wasma publish tests.
    reference: crates/cli/src/commands/publish.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
  - criterion: >-
      Trazabilidad determinista de procedencia incorporada en manifiestos
      (source_wi, source_spec_hash, source_git_commit).
    status: passed
    evidence: >-
      Deterministic provenance metadata (source_wi, source_spec_hash,
      source_git_commit) emitted in manifests.
    reference: crates/cli/src/commands/publish.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
completed_at: '2027-01-01'
completion_decision:
  readiness: READY_TO_COMPLETE
  decided_at: '2027-01-01'
  reasons:
    - >-
      All success criteria are verified and committed work is complete. Human
      approval is still required to close.
  decided_by: user-approved
---

# EP-004: Specification Ingestion, Agent Pipeline & Atomic Publication

Implementación del pipeline de especificaciones de alto nivel y publicación versionada, abarcando la interpretación de historias y reglas de negocio, la síntesis reproducible mediante adaptadores LLM deterministas y la gestión de almacenamiento atómico con garantías de reversión y procedencia.
