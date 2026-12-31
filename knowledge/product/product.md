---
type: product
project_state: active
generated_by: kaddo-bootstrap
reconciled_at: 2026-12-31
reconciled_by: INI-011
template_version: 1
---

> Idioma del proyecto: **español**. Escribe este conocimiento en español. Mantén en inglés el código, los nombres de archivo, los comandos y las claves de configuración.

# Product Context

## Product vision

**Wasma** es una toolchain open source para **transformar especificaciones funcionales en componentes WebAssembly ejecutables, verificables, versionados e interoperables**, utilizando inteligencia artificial durante la construcción y un runtime independiente durante la ejecución.

> *From spec to wasm.*
> **Build with AI. Verify with contracts. Run without AI.**

Su arquitectura combina cinco capas desacopladas (ADR-001, ADR-002):

1. **Specification & AI-Assisted Generation:** interpretación de especificaciones funcionales en Semantic IR (`v0.5` estable, `v0.6` experimental) mediante un agente de IA externo o el flujo del CLI (`--mode real`, `--mode fixtures`, `--mode synthesizer`).
2. **Verification (`wasma-ir`):** validación estática de tipos, operaciones, contratos e invariantes con diagnósticos explícitos antes de compilar.
3. **Compilation (`wasma-compiler`):** compilación determinista de Semantic IR verificada a WebAssembly Component Model con contratos WIT y hashes SHA-256 reproducibles.
4. **Runtime (`wasma-runtime`):** ejecución independiente sobre Wasmtime (`29.0.1`) sin LLM ni compilador, con políticas *deny-by-default*, límites de fuel/memoria/tablas, aislamiento de `Store` por invocación y baseline WASI Preview 2 (stdio en memoria).
5. **Acceptance Testing & Versioned Publication (`wasma-cli`):** suites declarativas YAML, publicación local versionada e inmutable con verificación de integridad.

**Estado actual del producto (post-`PLAN-001`, inicio de `PLAN-002`):**
- Repositorio canónico: [`Kaddo-kdd/wasma`](https://github.com/Kaddo-kdd/wasma) · Portal oficial: `wasma.org`.
- Los 8 bloques fundacionales de `PLAN-001` (`RM-01` a `RM-08`) han sido implementados y verificados en CI multiplataforma (Linux, Windows, macOS).
- CLI operativa (`wasma` v0.1.0 en `Cargo.toml`) con 5 subcomandos: `build`, `verify`, `test`, `run`, `publish`, además de instaladores nativos en GitHub Releases (`v0.1.0`).
- Portal web (`wasma-website` v0.2.0) con documentación técnica, guía interactiva *De especificación a WebAssembly*, casos de uso, prompts para agentes y roadmap en vivo de `PLAN-002`.
- Ejemplos reproducibles en el repositorio: `examples/specification-to-wasm/`, `examples/business-rules/`, `examples/embedded-host/` (Rust) y `examples/aws-lambda/`.

## User journeys

### Journey 1 — De especificación Markdown a componente WebAssembly verificado
Un desarrollador o agente de IA parte de una especificación funcional Markdown, genera Semantic IR (JSON), contrato WIT y pruebas YAML, y ejecuta `wasma verify`, `wasma build` y `wasma test`. Si existe un error, el CLI devuelve diagnósticos explícitos que permiten corregir y re-verificar sin debilitar las pruebas.

### Journey 2 — Ejecutar componentes bajo límites de recursos
Mediante `wasma run` (con `--fuel`, `--max-memory-bytes`, `--max-table-elements` y `--verify`) o embebiendo `wasma-runtime` en Rust, el consumidor invoca funciones exportadas sin depender de un LLM ni de Cargo, obteniendo resultados deterministas y reporte de fuel consumido.

### Journey 3 — Operación autónoma con agentes de IA (`PLAN-002` M2–M3)
Los agentes de desarrollo inspeccionarán componentes nativamente (`wasma inspect`), invocarán funciones con validación de tipos basada en WIT, consumirán diagnósticos estructurados y operarán con un *Agent Context Pack* y una *Wasma Agent Skill* versionados.

### Journey 4 — Integración en aplicaciones convencionales (`PLAN-002` M4)
Equipos de aplicación integrarán componentes Wasma desde aplicaciones Node.js / TypeScript además del host Rust embebido, con contratos de seguridad y límites documentados explícitamente.

## Scope & Roadmap Direction (`PLAN-002`)

### Capacidades implementadas y estables
- Semantic IR v0.5, verificador estático y compilador determinista a WebAssembly Component Model + WIT.
- Runtime independiente en Wasmtime 29.0.1 con `HostPolicy` *deny-by-default*, límites de fuel/memoria/tablas, `Resolver` content-addressed y aislamiento por invocación.
- Executor de pruebas declarativas YAML y publicación local versionada con verificación de integridad SHA-256.
- CLI unificada (`build`, `verify`, `test`, `run`, `publish`) e instaladores multiplataforma (`v0.1.0`).
- Integración HTTP real de proveedor LLM en `wasma-cli` (`--mode real`, sin fallback silencioso).

### Capacidades experimentales (requieren bandera o tienen alcance acotado)
- Semantic IR v0.6 (`--experimental`): soporte inicial de `string` y errores estructurados.
- Baseline WASI Preview 2 (`stdio` acotado en memoria; ampliación de binarios reales diferida en `AN-050`).
- Benchmarks cross-OS (línea base candidata, no SLA).

### Evolución planificada en `PLAN-002`
- **M1 (`EP-010`):** Gobernanza de releases, reconciliación de conocimiento, endurecimiento numérico de ejemplos (`GAP-03`) y cierre de distribución.
- **M2 (`EP-011`):** `wasma inspect`, invocación tipada consciente de contratos WIT, diagnósticos estructurados versionados y perfilado de fuel.
- **M3 (`EP-012`):** Agent Context Pack, Wasma Agent Skill y validación empírica con al menos 3 agentes sobre pruebas independientes (sin servidor MCP inicial).
- **M4 (`EP-013`):** ADR de integración, POC Node.js/TypeScript genérica, evaluación de Runtime SDK y guías.
- **M5 (`EP-014`):** Posicionamiento por casos de uso, piloto externo (`AN-075`), *Wasma Community Challenge*, ciclo de feedback basado en evidencia y educación.

### Fuera de alcance en `PLAN-002`
- Integraciones específicas con productos comerciales externos (incluyendo Dotear).
- Marketplace de componentes, registro remoto administrado, playground con ejecución remota en servidores o IDE propio.
- Implementación inmediata de servidor MCP (diferida hasta existir evidencia de demanda).
- Expansión especulativa de Semantic IR o certificación para sistemas de misión crítica.

## Diagrams

```mermaid
flowchart TD
    S[Especificación Markdown] --> G[Agente IA / Generador]
    G --> IR[Semantic IR + WIT + YAML]
    IR --> V[wasma verify]
    V --> C[wasma build]
    C --> W[Componente WASM + SHA-256]
    W --> T[wasma test]
    T --> P[wasma publish]
    P --> R[wasma run / wasma-runtime]
    H[HostPolicy + Fuel + Memoria] --> R
```
