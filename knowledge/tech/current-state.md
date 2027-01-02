---
type: current-state
project_state: active
generated_by: kaddo-bootstrap
refined_by: architecture-agent
reconciled_at: 2027-01-02
reconciled_by: EP-023-planning
template_version: 1
---

> Idioma del proyecto: **español**. Escribe este conocimiento en español. Mantén en inglés el código, los nombres de archivo, los comandos y las claves de configuración.

# Current State

Estado técnico real del workspace **Wasma** (`https://github.com/Kaddo-kdd/wasma`), reconciliado tras completar los 8 bloques fundacionales de `PLAN-001` (`RM-01`..`RM-08`) y al iniciar `PLAN-002` (`EP-010`..`EP-014`).

## Hitos fundacionales completados (`PLAN-001`)

| Bloque | Iniciativa | Alcance verificado |
|---|---|---|
| `RM-01` | `INI-001` | Baseline arquitectónico, workspace Cargo y `ADR-001`..`ADR-005`. |
| `RM-02` | `INI-002` | Semantic IR v0.5, verificador estático y compilador determinista a WASM Component Model + WIT. |
| `RM-03` | `INI-003` | Runtime independiente en Wasmtime, `Resolver` content-addressed y ejecutor de suites YAML. |
| `RM-04` | `INI-004` | Ingestión de especificaciones, proveedor LLM HTTP real (`--mode real`), evolución y publicación local versionada. |
| `RM-05` | `INI-005` | CLI unificada `wasma` (`build`, `verify`, `test`, `run`, `publish`), API Rust del runtime y pipeline de empaquetado/firma dry-run (`ADR-006`). |
| `RM-06` | `INI-006` | `HostPolicy` *deny-by-default*, límites de fuel/memoria/tablas, aislamiento por `Store` y verificación de integridad SHA-256 (`--verify`). |
| `RM-07` | `INI-007` | Baseline WASI Preview 2 (`stdio` acotado con `IoLimitExceeded`) e IR v0.6 experimental (`--experimental`). Ampliación de binarios reales diferida en `AN-050`. |
| `RM-08` | `INI-008` | Harness de benchmarks Criterion cross-OS y línea base candidata publicada en `docs/benchmarks/`. |

## System Overview

Wasma es una toolchain escrita en Rust 2024 (toolchain pinneado `1.85.0`) que transforma especificaciones funcionales en componentes WebAssembly Component Model ejecutables sin LLM en runtime.

```text
Especificación Markdown ──▶ Agente IA / Proveedor LLM (build-time) ──▶ Semantic IR + WIT + YAML
                                                                                 │
                                                                                 ▼
                                                                     wasma-ir (verify_ir)
                                                                                 │
                                                                                 ▼
                                                                  wasma-compiler (WASM + SHA-256)
                                                                                 │
                                                                                 ▼
                                                            wasma-runtime (Wasmtime 29.0.1, sin LLM)
                                                                                 │
                                                                                 ▼
                                                                  CLI / Host Rust / Pruebas YAML
```

## Modules (Workspace Rust — 4 crates)

### `crates/ir` (`wasma-ir`)
- **Estado:** Implementado (`v0.5` estable, `v0.6` experimental).
- **Responsabilidad:** Modelo Semantic IR, parser JSON, inferencia de tipos, verificador estático (`verify_ir`) y diagnósticos estructurados.
- **Dependencias internas:** Ninguna (independiente de compilador, runtime y LLM).

### `crates/compiler` (`wasma-compiler`)
- **Estado:** Implementado.
- **Responsabilidad:** Compilación determinista de Semantic IR verificada a WebAssembly Component Model con contratos WIT, validación de bytes, inspección WAT y hash SHA-256.
- **Dependencias internas:** Únicamente `wasma-ir` (sin dependencia de runtime ni LLM; auditado en CI con `cargo tree`).

### `crates/runtime` (`wasma-runtime`)
- **Estado:** Implementado sobre **Wasmtime `29.0.1`**.
- **Responsabilidad:** Carga y ejecución de Core WASM y Component Model, `HostPolicy` *deny-by-default*, `ExecutionLimits` / `InstanceLimits` (fuel, memoria, tablas), `InvocationReport`, `Store` nuevo por invocación (ADR-005), `Resolver` content-addressed, verificación SHA-256, baseline WASI Preview 2 (`stdio` acotado) y ejecutor de suites YAML.
- **Dependencias internas:** Únicamente `wasma-ir` (sin dependencia de compilador ni LLM; auditado en CI).

### `crates/cli` (`wasma-cli` → binario `wasma`)
- **Estado:** Implementado (versión **`0.6.1`** publicada en `origin/main`).
- **Responsabilidad:** Subcomandos `init`, `build` (con composición determinista de adaptadores WASI HTTP/CLI), `verify`, `test`, `run`, `exec`, `serve`, `inspect`, `profile`, `publish`, salida `--format json` e integración HTTP real de LLM (`--mode real`, sin fallback silencioso).
- **Estado HTTP (`EP-019` y `EP-023` cerradas — `WI-038`..`WI-043` completados con CI multiplataforma `53323052135` y `Website` `53323052110` 100% en verde):** `wasma serve` implementa arquitectura HTTP dual (`function` + `wasi-http`) sobre `hyper+tokio`, `wasi:http/incoming-handler` y `wasi:http/outgoing-handler` (`WI-031`..`WI-037`), transporte saliente HTTP/HTTPS sobre `hyper` 1.x + `tokio-rustls` con TLS verificado, DNS IP pinning, stripping cross-origin de credenciales y flags de operador `Requested ∩ Granted` (`WI-038`, `ADR-021`), cancelación efectiva (`AbortOnDrop` + `engine.increment_epoch()`), límites en streaming (`http_body_util::Limited`), `max_output_bytes` y presupuestos externos acumulados (`WI-039`, `ADR-022`), adaptadores deterministas multi-ruta HTTP y multi-comando CLI tipados reutilizando `Semantic IR v1.0` desacoplado (`WI-040`, `ADR-023`), perfil estricto de producción `--strict` verificando todos los artefactos en `.integrity.json`, soporte opcional Minisign, probes `/healthz`/`/startupz`/`/readyz`, `/metrics`, drenaje ante señales y logs sanitizados (`WI-041`, `ADR-024`), línea base reproducible de benchmarks multi-runtime (`WI-042`, `docs/benchmarks/cross-runtime-baseline.md`) y 4 aplicaciones de referencia reales verificadas sin LLM (`WI-043`, `wi043_reference_apps_test`). `EP-023` permanece abierta en `in-progress` hasta completar el cierre formal de criterios en CI multiplataforma.

### `website/` (`wasma-website` → `wasma.org`)
- **Estado:** Implementado (versión `0.2.0` en `website/package.json`), desplegado en Astro + Starlight.
- **Contenido:** Landing con propuesta de valor y 3 casos de uso (`WI-002`), documentación técnica, flujo interactivo *De especificación a WebAssembly* (`WI-001`), guía de ejecución y fuel, blog y página `/roadmap/` alimentada en build-time desde `PLAN-002` y el histórico `RM-01`..`RM-08`.

### `examples/`
- `examples/specification-to-wasm/` — Ejemplo canónico `discount-calculator` (en endurecimiento numérico en `INI-012` / `GAP-03`).
- `examples/business-rules/` — Reglas de descuento con contrato WIT y suite YAML.
- `examples/embedded-host/` — Host Rust embebiendo `wasma-runtime` con límites explícitos.
- `examples/aws-lambda/` — Integración de referencia con AWS Lambda.

## Architectural Decisions (`ADR-001`..`ADR-008`)

Todas las decisiones arquitectónicas están materializadas en `knowledge/tech/decisions/` y permanecen vigentes:
- **ADR-001:** Arquitectura del workspace (4 crates y dependencias unidireccionales).
- **ADR-002:** Runtime independiente del compilador y del LLM.
- **ADR-003:** Semantic IR v0.5 como baseline normativa y evolución hacia v0.6.
- **ADR-004:** Seguridad mínima transversal (*fail-explicit*, *deny-by-default*, SHA-256).
- **ADR-005:** Modelo de memoria Canonical ABI y `Store` nuevo por invocación.
- **ADR-006:** Empaquetado, firma Minisign y verificación offline de releases.
- **ADR-007:** Plataforma operativa inicial de Wasma.
- **ADR-008:** Identidad técnica y migración de `agent-native` a `wasma`.
- **ADR-013..ADR-019:** Arquitectura WASI-first (`ADR-013`), manifiesto declarativo (`ADR-014`), proveedores de capacidades y presupuestos externos (`ADR-015`), estabilización IR `v0.7`–`v0.9` (`ADR-016`, `ADR-017`), composición multicomponente (`ADR-018`) y promoción de `Semantic IR v1.0` estable (`ADR-019`).
- **ADR-020:** Arquitectura HTTP dual (Function-based HTTP preservada + Native WASI HTTP) y reconciliación de `EP-019` (`INI-040`..`INI-043`, `WI-031`..`WI-037`).
- **ADR-021:** Transporte HTTP/HTTPS saliente productivo sobre `hyper` 1.x + `tokio-rustls` (`webpki-roots`), IP pinning post-DNS y stripping de credenciales cross-origin (`WI-038`).
- **ADR-022:** Cancelación efectiva de invocaciones (`AbortOnDrop` + `engine.increment_epoch()`), límites en streaming (`http_body_util::Limited`) y presupuestos externos acumulados (`WI-039`).
- **ADR-023:** Contrato de adaptadores WASI HTTP multi-ruta y CLI tipados sin acoplar `Semantic IR v1.0` (`WI-040`).
- **ADR-024:** Perfil estricto de integridad productiva (`--strict`), probes de ciclo de vida (`/healthz`/`/startupz`/`/readyz`), `/metrics` y observabilidad sanitizada (`WI-041`).

## Infrastructure & Release Governance

- **CI multiplataforma (`.github/workflows/ci.yml`):** Linux, Windows y macOS (`fmt`, `clippy -D warnings`, `test`, `build --release`, lint de aislamiento `cargo tree`).
- **Website CI (`.github/workflows/website.yml`):** `pnpm check`, `pnpm test`, `pnpm build`, `pnpm check:links`, `pnpm check:content` y `documentation-smoke` contra el binario `wasma` real.
- **Release Governance:** Documentada en [release-governance.md](release-governance.md) y [release-verification.md](release-verification.md). Los instaladores `v0.1.0` están publicados en GitHub Releases; la firma oficial Minisign permanece bloqueada hasta aprovisionamiento humano de claves.
