---
type: feature
id: WI-025
title: Application Build Pipeline, Entrypoint Verification & Integrity Lock (INI-033)
knowledge_level: K2
status: completed
phase: now
initiative: INI-033
domains:
  - compiler
  - application-model
  - cli
code:
  - crates/cli/src/commands/build.rs
  - crates/cli/tests/app_build_cli.rs
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-003
source_initiative: INI-033
affected_modules:
  - crates/cli
  - crates/runtime
---

# WI-025 — Application Build Pipeline, Entrypoint Verification & Integrity Lock (`INI-033`)

> Consolidates `INI-033` candidates `WI-CANDIDATE-001..004` (`PLAN-003` M1 / `EP-016`).

## Acceptance Criteria

- [x] **AC-01 (Build de aplicación):** `wasma build <wasma.app.yaml> [--output <dir>]` valida el manifiesto, compila componentes `.json` (Semantic IR → `.wasm`) o valida `.wasm` existentes con comprobación de `sha256` declarado.
- [x] **AC-02 (Verificación de entrypoint):** Inspecciona el componente entrypoint vía `Engine::load_component` + `Component::inspect()` y rechaza con `E_ENTRYPOINT_FUNCTION_NOT_FOUND` si `entrypoint.function` no está exportada.
- [x] **AC-03 (Metadatos de integridad):** Emite `<app>.integrity.json` (`schema_version: "1.0"`) con hashes SHA-256, tamaños, rutas y funciones exportadas de todos los componentes.
- [x] **AC-04 (Pruebas y calidad):** `app_build_cli` (1/1) y `cargo clippy --workspace --all-targets -- -D warnings` en verde.

## Learning

- `wasma build` detecta automáticamente manifiestos `.yaml`/`.yml` y reutiliza `CompileContext`, `verify_ir_with_options` y `Engine::load_component` sin introducir comandos incompatibles.
