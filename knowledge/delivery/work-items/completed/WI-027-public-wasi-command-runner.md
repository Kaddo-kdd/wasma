---
type: feature
id: WI-027
title: Public WASI Command Runner (wasma exec), Bounded Filesystem & IR v0.7/v0.8 Promotion (M2)
knowledge_level: K2
status: completed
phase: now
initiative: INI-037
domains:
  - cli
  - wasi
  - runtime
  - semantic-ir
code:
  - crates/runtime/src/wasi.rs
  - crates/cli/src/commands/exec.rs
  - crates/cli/src/cli.rs
  - crates/cli/tests/wasi_exec_cli.rs
  - crates/ir/src/verifier.rs
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-001
source_initiative: INI-037
affected_modules:
  - crates/runtime
  - crates/cli
  - crates/ir
---

# WI-027 — Public WASI Command Runner (`wasma exec`), Bounded Filesystem & IR `v0.7`/`v0.8` Promotion (`M2` / `EP-018`)

> Consolidates `INI-037`, `INI-038`, `INI-039` (`EP-018`) and Hito 1 of `Semantic IR v1.0` (`ADR-016`).

## Acceptance Criteria

- [x] **AC-01 (`INI-037`):** `Component::exec_wasi_command` y subcomando público `wasma exec <component.wasm> [flags] [-- args...]` con inyección explícita de `args`/`env` (sin heredar entorno del host), `stdin`/`stdout`/`stderr` acotados y códigos de salida estructurados.
- [x] **AC-02 (`INI-038`):** `WasiPreopenedDir` con política deny-by-default (`--dir <host>:<guest>[:ro|rw]`), validación anti-path-traversal (`..` y backslashes prohibidos) y permisos read-only por defecto.
- [x] **AC-03 (`ADR-016` — Hito 1 `IR v1.0`):** Semantic IR `v0.7` (`i64`, `checked_*`, `mul_div_round`, `let`, `option<T>`) y `v0.8` (`list<T>` acotado) promovidos a **estables por defecto** en `crates/ir/src/verifier.rs`.
- [x] **AC-04 (Pruebas y calidad):** `wasi_exec_cli`, `wasi_adapter`, `wasi_policy`, `ir_v07_runtime`, `ir_v08_runtime`, `ir_evolution_benchmark` y `cargo clippy --workspace --all-targets -- -D warnings` en verde.

## Learning

- Enlazar selectivamente `wasi:cli/environment` y `wasi:filesystem/preopens` en `wasi.rs` permite exponer `wasma exec` manteniendo intacto el aislamiento por invocación (`ADR-005`) y `deny-by-default` (`ADR-004`).
