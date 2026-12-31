---
type: capabilities
project_state: active
generated_by: kaddo-bootstrap
refined_by: capability-agent
reconciled_at: 2026-12-31
reconciled_by: INI-011
template_version: 1
---

> Idioma del proyecto: **español**. Escribe este conocimiento en español. Mantén en inglés el código, los nombres de archivo, los comandos y las claves de configuración.

# Capabilities

Mapa de capacidades reales de **Wasma** reconciliado tras el cierre funcional de `PLAN-001` (`RM-01`..`RM-08`) y alineado con `PLAN-002`. Cada capacidad indica explícitamente si está **implementada**, **experimental** o **planificada**.

## Summary

Wasma separa construcción asistida por IA de verificación, compilación y ejecución determinista sobre WebAssembly Component Model. Dos invariantes gobiernan todas las capacidades: la IA solo interviene en tiempo de construcción y los componentes publicados se ejecutan sin dependencia de LLM ni del compilador (ADR-001, ADR-002).

## Capability Map

### Semantic IR Verification (`[implemented]`)
- **Description:** Verificación estática de documentos Semantic IR v0.5 (tipos, aridad, operaciones, contratos WIT) con diagnósticos localizados; rechazo *fail-explicit* antes de compilar. IR v0.6 (`string` y errores) disponible bajo `--experimental`.
- **Modules:** `crates/ir/src/**/*.rs`
- **Evidence:** Pruebas unitarias e integración en `crates/ir` en verde en CI multi-OS.

### Deterministic Component Compilation (`[implemented]`)
- **Description:** Compilación determinista de Semantic IR verificada a WebAssembly Component Model con contratos WIT, validación de bytes, inspección WAT y cálculo SHA-256.
- **Modules:** `crates/compiler/src/**/*.rs`
- **Evidence:** Pruebas de compilación y regresión en `crates/compiler` en verde en CI multi-OS.

### Independent Runtime Execution (`[implemented]`)
- **Description:** Carga y ejecución de Core WASM y WebAssembly Component Model sobre Wasmtime `29.0.1` sin dependencia de compilador ni LLM, con `Resolver` content-addressed y `Store` aislado por invocación (ADR-005).
- **Modules:** `crates/runtime/src/**/*.rs`
- **Evidence:** Pruebas de runtime, ejemplos `examples/embedded-host/` y `examples/aws-lambda/` verificados en CI.

### Runtime Security, Resource Limits & Integrity (`[implemented]`)
- **Description:** Políticas de capacidades *deny-by-default* (`HostPolicy` pre-instanciación), presupuestos de fuel (`--fuel`), límites de memoria lineal (`--max-memory-bytes`), límites de tablas (`--max-table-elements`) y verificación de integridad SHA-256 (`--verify`).
- **Modules:** `crates/runtime/src/policy.rs`, `crates/runtime/src/limits.rs`, `crates/runtime/src/integrity.rs`
- **Evidence:** Suites negativas y de límites verificadas en Linux, Windows y macOS (`RM-06`).

### WASI Preview 2 Baseline (`[experimental / bounded]`)
- **Description:** Adaptador WASI Preview 2 con captura acotada de `stdio` en memoria (`RuntimeError::IoLimitExceeded`) y autorización granular independiente por interfaz (`stdout`, `stderr`, `stdin`).
- **Modules:** `crates/runtime/src/wasi.rs`
- **Evidence:** Suites de autorización y límites en `RM-07`; soporte ampliado de binarios `wasm32-wasip2` reales permanece diferido (`AN-050`).

### Acceptance Testing & Versioned Publication (`[implemented]`)
- **Description:** Ejecutor de suites declarativas YAML (casos exitosos, frontera, stubs y errores) y publicación local versionada e inmutable con manifiestos e integridad SHA-256.
- **Modules:** `crates/runtime/src/testing/**/*.rs`, `crates/cli/src/commands/publish.rs`
- **Evidence:** Pruebas de regresión y publicación atómica verificadas en CI.

### Unified Standalone CLI (`[implemented]`)
- **Description:** Binario `wasma` con subcomandos `build`, `verify`, `test`, `run`, `publish`, salida `--format json`, proveedor LLM HTTP real (`--mode real` sin fallback silencioso) e instaladores multiplataforma (`v0.1.0`).
- **Modules:** `crates/cli/src/**/*.rs`
- **Evidence:** Pruebas E2E del CLI, `documentation-smoke` en CI y artefactos publicados en GitHub Releases `v0.1.0`.

### Component Discovery & Typed Invocation (`[planned — PLAN-002 M2]`)
- **Description:** Inspección nativa de componentes (`wasma inspect` en texto y JSON sin ejecutar código guest), invocación consciente de contratos WIT, diagnósticos estructurados versionados y perfilado de presupuestos de fuel.
- **Initiatives:** `INI-014`, `INI-015`, `INI-016`, `INI-017` (`EP-011`).

### AI Agent Enablement (`[planned — PLAN-002 M3]`)
- **Description:** *Wasma Agent Context Pack* versionado, *Wasma Agent Skill* agnóstica al proveedor de LLM y validación empírica con al menos 3 agentes sobre pruebas independientes (sin servidor MCP inicial).
- **Initiatives:** `INI-018`, `INI-019`, `INI-020` (`EP-012`).

### Application Integration — JS/TS & SDK (`[planned — PLAN-002 M4]`)
- **Description:** Evaluación arquitectónica con ADR, POC reproducible en Node.js/TypeScript, evaluación de Runtime SDK con contrato de seguridad explícito y guías de integración.
- **Initiatives:** `INI-021`, `INI-022`, `INI-023`, `INI-024` (`EP-013`).

### Developer Adoption & Ecosystem Validation (`[in-progress — PLAN-002 M5]`)
- **Description:** Posicionamiento por casos de uso en `wasma.org`, piloto externo (`AN-075`), *Wasma Community Challenge*, ciclo de feedback basado en evidencia y recursos educativos.
- **Initiatives:** `INI-025`..`INI-029` (`EP-014`).
