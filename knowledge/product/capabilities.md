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

### Function-based HTTP Serving (`[implemented — v0.6.1 + WI-039 + WI-041]`)
- **Description:** Modalidad HTTP 1 (`ADR-020`, `ADR-024`): exposición de funciones puras WebAssembly vía `HttpAppHost` + `HttpRouter` + `wasma serve` sobre `hyper+tokio`, con concurrencia acotada desde `accept()`, `strictest-wins`, ejecución `spawn_blocking` con deadline (`504`), `max_output_bytes` (`502`), perfil `--strict` con verificación de todos los artefactos + Minisign opcional, `/healthz` + `/startupz` + `/readyz` + `/metrics`, logs JSON sanitizados y smoke test Docker real (`WI-028`, `WI-030`, `WI-034`, `WI-039`, `WI-041`).
- **Modules:** `crates/runtime/src/http.rs`, `crates/cli/src/commands/serve.rs`, `examples/aws-container-api/`
- **Evidence:** `http_platform`, `http_serve_cli`, `serve_cloud_readiness_test`, `serve_hardening_test`, `wi038_wi039_cli_e2e_test`, `wi041_strict_integrity_lifecycle_test` y Docker smoke en CI.

### Native WASI HTTP Runtime (`[implemented — v0.6.1 + WI-039 + WI-041]`)
- **Description:** Modalidad HTTP 2 (`ADR-020`, `ADR-022`, `ADR-024`): ejecución nativa de componentes `wasi:http/incoming-handler@0.2.x` sobre `wasmtime-wasi-http = "=29.0.1"` con `Store`/`ResourceTable` efímeros, cancelación efectiva (`AbortOnDrop` + `engine.increment_epoch()`), límites en streaming (`http_body_util::Limited`), `max_output_bytes`, enlace selectivo `Requested ∩ Granted` e interoperabilidad verificada con `wasmtime serve` (`WI-032`, `WI-037`, `WI-039`, `WI-041`).
- **Modules:** `crates/runtime/src/wasi_http.rs`, `crates/cli/src/commands/serve.rs`
- **Evidence:** `wasi_http_incoming_test`, `serve_wasi_http_test`, `wasi_http_conformance_test`, `wi039_cancellation_and_budgets_test`, `wi041_strict_integrity_lifecycle_test` y job CI `example-wasi-http-interop`.

### Authorized Outgoing HTTP & HTTPS Capability (`[implemented — WI-033 + WI-038]`)
- **Description:** Proveedor real `wasi:http/outgoing-handler` sobre `hyper` 1.x + `tokio-rustls` (`webpki-roots`, `ADR-021`) integrado con `wasma serve` y `wasma.app.yaml` bajo `Requested ∩ Granted`, validación estricta de certificados TLS y SNI/hostname, IP pinning post-DNS contra SSRF/DNS rebinding, stripping de credenciales cross-origin en redirecciones, framing HTTP/1.1 completo (`Content-Length`, `chunked`, `204`), `CapabilityBudget` acumulado y paridad offline con `MockHttpProvider` (`WI-033`, `WI-038`).
- **Modules:** `crates/runtime/src/http.rs`, `crates/runtime/src/wasi_http.rs`, `crates/cli/src/commands/serve.rs`
- **Initiatives / WIs:** `INI-042` (`WI-033` y `WI-038` completados).

### WASI Application Adapter Generation & Multi-Host Conformance (`[implemented — WI-035..WI-037 + WI-040 + WI-042 + WI-043]`)
- **Description:** Composición determinista offline byte a byte de adaptadores WASI HTTP multi-ruta (`body`/`path`/`query`/`header`, JSON estricto, `i32`/`i64`/`bool`, status/`Content-Type`) y WASI CLI multi-comando (posicionales, opciones tipadas, `--json`, `--help`) reutilizando el mismo núcleo Semantic IR `v1.0` desacoplado (`ADR-023`, `WI-040`), benchmarks comparativos reproducibles (`benchmarks/cross-runtime/`, `docs/benchmarks/cross-runtime-baseline.md`, `WI-042`) y 4 aplicaciones de referencia completas verificadas sin LLM (`examples/business-rules-api`, `examples/external-api-integration`, `examples/cli-data-processor`, `examples/portable-policy-engine`, `WI-043`).
- **Initiatives / WIs:** `INI-041` (`WI-040`, `WI-043` completados), `INI-043` (`WI-039`, `WI-041`, `WI-042` completados).
