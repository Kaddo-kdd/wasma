---
type: chore
id: WI-020
title: Wasma v0.3.x — Stabilization, Developer Experience and Adoption Readiness
knowledge_level: K3
status: completed
phase: now
domains:
  - Governance & Release
  - CLI
  - Documentation
  - Developer Adoption
code:
  - examples/embedded-host/Cargo.toml
  - examples/embedded-host/Cargo.lock
  - examples/aws-lambda/Cargo.toml
  - examples/aws-lambda/Cargo.lock
  - scripts/check_internal_versions.py
  - .github/workflows/ci.yml
  - .github/workflows/website.yml
  - website/scripts/test-docs.mjs
  - website/src/content/docs/docs/execution-and-fuel.md
  - website/src/content/docs/docs/ai-workflow.mdx
  - website/src/content/docs/docs/resources.md
  - website/src/content/docs/docs/examples/embedded-host.md
  - website/src/content/blog/wasma-v0-3-0-cli-agentes-integracion.md
  - README.md
created_at: '2026-12-31'
completed_at: '2026-12-31'
source: chat
affected_modules:
  - cli
  - runtime
  - examples
  - website
  - ci
---

# Wasma v0.3.x — Stabilization, Developer Experience and Adoption Readiness

## Summary & Stabilization Report

Completed full post-`v0.3.0` stabilization audit and fixes across CI dependencies, executable documentation, fuel/discovery guides, AI agent evaluation visibility, user-profile resources, and Kaddo governance.

### Inconsistencies Detected & Fixed
1. **Internal crate version drift (AC-01, AC-02, AC-04):** `examples/embedded-host/Cargo.toml` and `examples/aws-lambda/Cargo.toml` still declared `wasma-runtime` / `wasma-compiler` at `0.1.0` while workspace was `0.3.0` (breaking `cargo test --locked`). Updated both manifests and lockfiles to `0.3.0` and updated snippet in `website/src/content/docs/docs/examples/embedded-host.md`.
2. **Preventive CI version check (AC-05):** Added `scripts/check_internal_versions.py` and wired it into `.github/workflows/ci.yml` (`benchmark-publication` cross-OS matrix).
3. **Executable documentation drift (AC-06, AC-07, AC-08):** Caught incorrect function/param example in `wasma-v0-3-0-cli-agentes-integracion.md` (`wasma:pricing/calculator@0.1.0#calculate-quote` with `is-member: bool`). Extended `website/scripts/test-docs.mjs` (runs in `.github/workflows/website.yml`) to cover `--version`, `verify`, `build`, `test`, `inspect`, `profile`, `run --args-json` (array & named object), missing function, `FuelExhausted`, and `examples/node-ts-integration`.
4. **Fuel, discovery, AI agents & resources (AC-09..AC-19):** Consolidated fuel vs wall-clock/memory/permissions + host error handling & budget recalculation and 10-step unknown-component checklist in `execution-and-fuel.md`; added 3-agent comparative table + methodological limitations in `README.md` and `ai-workflow.mdx`; organized `resources.md` by user profile.
5. **Kaddo & release assessment (AC-20..AC-24):** All 17/19 active `PLAN-002` initiatives closed (`INI-027` cancelled with justification; `INI-013` and `INI-026` remain explicitly open for external WinGet moderation and real external pilot). **Corrective release assessment:** No `v0.3.1` binary release is needed because all fixes are in examples, CI scripts, and documentation (zero changes to `crates/ir`, `crates/compiler`, `crates/runtime`, or `crates/cli`).

## Verification Evidence
- `python scripts/check_internal_versions.py`: `Internal version consistency OK (all wasma-* path deps == 0.3.0).`
- `cargo test --manifest-path examples/embedded-host/Cargo.toml --locked`: PASS.
- `cargo test --manifest-path examples/aws-lambda/Cargo.toml`: 11/11 PASS.
- `node scripts/test-docs.mjs` (against `wasma 0.3.0`): PASS (tutorial, `specification-to-wasm`, `--version`, `verify`, `build`, 16/16 `test`, `inspect`, `profile`, `--args-json`, missing fn, `FuelExhausted`, `node-ts-integration` 3/3).
- `node --experimental-strip-types --test scripts/checks.test.mjs`: 14/14 PASS.
- `kaddo_validate_planning`: 0 errors.
