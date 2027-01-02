---
type: capabilities
project_state: active
generated_by: kaddo-bootstrap
refined_by: capability-agent
reconciled_at: 2027-01-02
reconciled_by: EP-023-planning
template_version: 1
---

> Idioma del proyecto: **español**. Escribe este conocimiento en español. Mantén en inglés el código, los nombres de archivo, los comandos y las claves de configuración.

# Capabilities

Mapa de capacidades reales de **Wasma** reconciliado tras el cierre funcional de `PLAN-001` (`RM-01`..`RM-08`) y alineado con `PLAN-002`. Cada capacidad indica explícitamente si está **implementada**, **experimental** o **planificada**.

## Summary

Wasma separa construcción asistida por IA de verificación, compilación y ejecución determinista sobre WebAssembly Component Model. Dos invariantes gobiernan todas las capacidades: la IA solo interviene en tiempo de construcción y los componentes publicados se ejecutan sin dependencia de LLM ni del compilador (ADR-001, ADR-002).

## Capability Map

### Semantic IR Verification (`[implemented — v1.0 stable]`)
- **Description:** Verificación estática de documentos Semantic IR `v0.5`–`v1.0` (`ADR-019`, `v1.0` estable por defecto con retrocompatibilidad `v0.1`–`v0.9`, JSON Schema versionado `ir.schema.v1.0.json`, tipos `i32`/`i64`/`bool`/`string`/`Record`/`result`/`option`/`list<T>`) con diagnósticos localizados; rechazo *fail-explicit* antes de compilar.
- **Modules:** `crates/ir/src/**/*.rs`, `crates/ir/schemas/ir.schema.v1.0.json`
- **Evidence:** Suite de conformidad multi-versión (`crates/runtime/tests/ir_v1_0_conformance.rs`) y pruebas de `crates/ir` en verde en CI multi-OS.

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

### Function-based HTTP Serving (`[implemented — v0.6.1; consolidation planned in WI-039 / WI-041]`)
- **Description:** Modalidad HTTP 1 (`ADR-020`): exposición de funciones puras WebAssembly vía `HttpAppHost` + `HttpRouter` + `wasma serve` sobre `hyper+tokio`, con concurrencia acotada desde `accept()`, `strictest-wins`, `/healthz` vs `/readyz`, integridad SHA-256 al arranque, logs JSON estructurados y smoke test Docker real (`WI-028`, `WI-030`, `WI-034`).
- **Modules:** `crates/runtime/src/http.rs`, `crates/cli/src/commands/serve.rs`, `examples/aws-container-api/`
- **Evidence:** `http_platform`, `http_serve_cli`, `serve_cloud_readiness_test`, `serve_hardening_test` y Docker smoke en CI (`v0.6.1`). Consolidación de cancelación/streaming/perfil estricto planificada en `WI-039` y `WI-041`.

### Native WASI HTTP Runtime (`[implemented — v0.6.1, WI-031 / WI-032 / WI-037]`)
- **Description:** Modalidad HTTP 2 (`ADR-020`): ejecución nativa de componentes `wasi:http/incoming-handler@0.2.x` sobre `wasmtime-wasi-http = "=29.0.1"` con `Store`/`ResourceTable` efímeros, enlace selectivo `Requested ∩ Granted` e interoperabilidad verificada con `wasmtime serve` (`WI-032`, `WI-037`).
- **Modules:** `crates/runtime/src/wasi_http.rs`, `crates/cli/src/commands/serve.rs`
- **Evidence:** `wasi_http_incoming_test`, `serve_wasi_http_test`, `wasi_http_conformance_test` y job CI `example-wasi-http-interop` (`v0.6.1`).

### Authorized Outgoing HTTP Capability (`[implemented HTTP — v0.6.1 WI-033; HTTPS & mature client planned in WI-038]`)
- **Description:** Proveedor real `wasi:http/outgoing-handler` con `OutgoingHttpPolicy`, validación post-DNS SSRF, bloqueo de redirecciones, `CapabilityBudget` y paridad offline con `MockHttpProvider` (`WI-033`). Pendiente en `WI-038` (`EP-023`): cliente HTTP/HTTPS maduro con TLS verificado, integración en `wasma serve`/manifiestos, framing completo y stripping de credenciales en redirecciones.
- **Modules:** `crates/runtime/src/http.rs`, `crates/runtime/src/wasi_http.rs`
- **Initiatives / WIs:** `INI-042` (`WI-033` completado; `WI-038` en `ready`).

### WASI Application Adapter Generation & Multi-Host Conformance (`[implemented baseline — v0.6.1 WI-035..WI-037; typed multi-route & reference apps planned in WI-040 / WI-043]`)
- **Description:** Composición determinista offline de adaptadores WASI HTTP/CLI reutilizando el mismo núcleo Semantic IR `v1.0`, perfil HTTP en manifiesto, skill `v0.3.0` e interoperabilidad con `wasmtime serve` (`WI-035`..`WI-037`). Evolución hacia adaptadores multi-ruta/CLI tipados (`WI-040`), benchmarks comparativos (`WI-042`) y 4 aplicaciones de referencia reales (`WI-043`) planificada en `M7` (`EP-023`).
- **Initiatives / WIs:** `INI-041` (`WI-040`, `WI-043`), `INI-043` (`WI-039`, `WI-041`, `WI-042`).
