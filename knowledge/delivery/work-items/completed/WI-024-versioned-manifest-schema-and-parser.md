---
type: feature
id: WI-024
title: Application Manifest Specification, Parser, Verifier & CLI Inspection (INI-032)
knowledge_level: K2
status: completed
phase: now
initiative: INI-032
domains:
  - application-model
  - cli
  - runtime
code:
  - crates/runtime/src/app_manifest.rs
  - crates/cli/src/commands/verify.rs
  - crates/cli/src/commands/inspect.rs
  - crates/cli/tests/app_manifest_cli.rs
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-002
source_initiative: INI-032
affected_modules:
  - crates/runtime
  - crates/cli
---

# WI-024 — Application Manifest Specification, Parser, Verifier & CLI Inspection (`INI-032`)

> Consolidates `INI-032` candidates `WI-CANDIDATE-001..004` (`PLAN-003` M1 / `EP-016`).

## Acceptance Criteria

- [x] **AC-01 (`ADR-014`):** Especificación versionada `ApplicationManifest` (`manifest_version: "1.0"`) formalizada en `knowledge/tech/decisions/ADR-014-manifiesto-declarativo-aplicaciones-wasma.md`.
- [x] **AC-02 (Parser estricto):** `ApplicationManifest::from_yaml_str` y `from_json_str` con `#[serde(deny_unknown_fields)]` en `crates/runtime/src/app_manifest.rs`.
- [x] **AC-03 (Verificación semántica):** Valida identidad kebab-case, SemVer, componentes, SHA-256 (64 hex), grafo acíclico de `depends_on`, coherencia de `entrypoint`/`kind`, contratos WIT, capacidades `Requested` sin wildcards/duplicados y límites positivos.
- [x] **AC-04 (`Requested ∩ Granted`):** `ApplicationManifest::effective_policy(&HostPolicy)` garantiza que las capacidades declaradas en el manifiesto nunca se auto-conceden.
- [x] **AC-05 (CLI `verify` & `inspect`):** `wasma verify <wasma.app.yaml>` y `wasma inspect <wasma.app.yaml>` (humano y `--format json`) verificados en `crates/cli/tests/app_manifest_cli.rs`.
- [x] **AC-06 (Calidad):** 4/4 tests unitarios (`app_manifest`), 1/1 test E2E CLI (`app_manifest_cli`) y `cargo clippy --workspace --all-targets -- -D warnings` en verde.

## Learning

- `serde_yaml2` requiere deserialización vía `String` para enums unitarios como `ApplicationKind` (`cli | http | component`) para aceptar escalares planos YAML.
- Reutilizar `ManifestCapabilities` y `ComponentManifest::effective_policy` mantiene una única fuente de verdad para `Requested ∩ Granted` entre componentes y aplicaciones.
