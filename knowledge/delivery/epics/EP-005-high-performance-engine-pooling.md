---
type: epic
id: EP-005
title: Standalone CLI & Embedded Runtime SDK Distribution
status: completed
plan: PLAN-001
milestone: M5
outcome: >-
  Consolidar el producto en una herramienta autónoma distribuible: binario
  unificado CLI con soporte de comandos de ciclo de vida, API pública y estable
  del SDK de runtime para consumo embebido en Rust, y pipeline de release
  multiplataforma con firma Minisign.
depends_on:
  - EP-003
  - EP-004
success_criteria:
  - >-
    Binario CLI unificado (wasma) con soporte de subcomandos build, verify,
    test, run y publish bajo formatos human y json.
  - >-
    API pública del SDK de runtime estabilizada (Engine, Component, Val,
    HostPolicy) y demostrada mediante ejemplo canónico de embebido
    (crates/runtime/examples/embed_runtime.rs).
  - >-
    Estrategia de empaquetado, firma Minisign y verificación criptográfica
    formalizada en ADR-006 (en estado accepted).
  - >-
    Pipeline automatizado de release en GitHub Actions
    (.github/workflows/release.yml) operativo para Linux x86_64, Windows x86_64
    y macOS aarch64.
outcome_verifications:
  - criterion: >-
      Binario CLI unificado (wasma) con soporte de subcomandos build, verify,
      test, run y publish bajo formatos human y json.
    status: passed
    evidence: >-
      Unified wasma CLI binary supporting build, verify, test, run, publish
      (plus inspect, profile, exec, serve, init) in human and json formats.
    reference: crates/cli/src/main.rs
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli
  - criterion: >-
      API pública del SDK de runtime estabilizada (Engine, Component, Val,
      HostPolicy) y demostrada mediante ejemplo canónico de embebido
      (crates/runtime/examples/embed_runtime.rs).
    status: passed
    evidence: >-
      Public SDK API (Engine, Component, Val, HostPolicy) stabilized and
      exercised by embed_runtime example.
    reference: crates/runtime/examples/embed_runtime.rs
    verified_at: '2027-01-01'
    verified_by: cargo test --workspace --all-targets
  - criterion: >-
      Estrategia de empaquetado, firma Minisign y verificación criptográfica
      formalizada en ADR-006 (en estado accepted).
    status: passed
    evidence: >-
      ADR-006 accepted and verified with real Ed25519 Minisign public key
      provisioned in knowledge/tech/release-signing-key.pub.
    reference: knowledge/decisions/ADR-006.md
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli --test release_packaging_test
  - criterion: >-
      Pipeline automatizado de release en GitHub Actions
      (.github/workflows/release.yml) operativo para Linux x86_64, Windows
      x86_64 y macOS aarch64.
    status: passed
    evidence: >-
      Automated multi-platform release workflow operational across Linux x86_64,
      Windows x86_64, and macOS aarch64 (v0.1.0..v0.5.0).
    reference: .github/workflows/release.yml
    verified_at: '2027-01-01'
    verified_by: cargo test -p wasma-cli --test release_packaging_test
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

# EP-005: Standalone CLI & Embedded Runtime SDK Distribution

Empaquetado y distribución de Wasma como herramienta de línea de comandos integral y SDK embebible, formalizando el contrato de la interfaz de usuario, estabilizando la API de consumo directo en Rust y automatizando la generación de binarios firmados criptográficamente para múltiples arquitecturas.
