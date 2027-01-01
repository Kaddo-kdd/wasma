# Changelog

Todos los cambios notables en este proyecto serán documentados en este archivo.

El formato está basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y este proyecto se adhiere a [Semantic Versioning](https://semver.org/lang/es/).

> [!NOTE]
> Las etiquetas y commits previos en el repositorio de Git corresponden a puntos de control y validaciones del desarrollo técnico interno (Iniciativas INI-001 a INI-008). No representan distribuciones públicas oficiales previas. Wasma v0.1.0 constituye la primera versión candidata oficial para distribución pública.

---

## [0.5.0] - 2027-01-01

**Wasma Verifiable Application Platform (`PLAN-003` M0–M6) y `Semantic IR v1.0` estable (`ADR-019`)**: manifiesto declarativo de aplicaciones, proveedores de capacidades con presupuestos externos, ejecución WASI CLI (`wasma exec`), plataforma HTTP con protección SSRF (`wasma serve`), composición multi-componente con atribución de fuel y scaffolding (`wasma init --template cli|http`).

### Añadido

- **`Semantic IR v1.0` estable congelado (`ADR-016`, `ADR-017`, `ADR-019`):**
  - Promoción a estable por defecto de `v0.7` (`i64`, `checked_*`, `mul_div_round`, `let`/`local`, `option<T>`), `v0.8` (`list<T>` acotado sin closures), `v0.9` (`string.is_empty`, `string.starts_with`, `string.contains`) y **`v1.0`** (`package kaddo:wasma@1.0.0;`).
  - JSON Schema oficial congelado en `crates/ir/schemas/ir.schema.v1.0.json` con retrocompatibilidad verificada `v0.1`–`v1.0` (`crates/runtime/tests/ir_v1_0_conformance.rs`).
- **Manifiesto de Aplicación y Build (`EP-016` / `ADR-014`):**
  - `ApplicationManifest` (`manifest_version: "1.0"`) en `crates/runtime/src/app_manifest.rs` con verificación de grafo acíclico, intersección `Requested ∩ Granted` y soporte en `wasma verify`, `wasma inspect` y `wasma build` (emitiendo `<app>.integrity.json`).
- **Proveedores de Capacidades, Presupuestos Externos y Mocks (`EP-017` / `ADR-015`):**
  - `CapabilityProvider`, `CapabilityRegistry`, `CapabilityBudget`/`CapabilityMeter` independientes del fuel y `MockCapabilityProvider` con `CapabilityExpectation` en `crates/runtime/src/capabilities.rs`.
- **Aplicaciones WASI CLI (`EP-018` / `wasma exec`):**
  - Subcomando público `wasma exec <component.wasm> [flags] [-- args...]` con inyección explícita de `args`/`env` (sin heredar entorno del host) y `WasiPreopenedDir` deny-by-default protegido contra path traversal (`--dir HOST:GUEST[:ro|rw]`).
- **Plataforma HTTP con Protección SSRF (`EP-019` / `wasma serve`):**
  - `HttpRouter`, `HttpAppHost` (Store efímero por solicitud), `OutgoingHttpPolicy` con bloqueo SSRF (IPs privadas, loopback, `169.254.169.254`), `MockHttpProvider`, `run_http_test_suite` y subcomando público `wasma serve`.
- **Composición Multi-Componente y Observabilidad (`EP-020` / `ADR-018`):**
  - `ComposedApplication` en `crates/runtime/src/composition.rs` con validación de reemplazo compatible, ejecución de pipelines y atribución de fuel por componente (`ApplicationExecutionReport`).
- **Developer Experience y Agent Skill `0.2.0` (`EP-021`, `EP-022`):**
  - Subcomando `wasma init <dir> --template cli|http` con plantillas verificables y compilables.
  - Aplicaciones de referencia `v1.0` (Comercio reutilizado entre CLI/pipeline y HTTP + Servicio de Decisiones) y `skills/wasma/COMPATIBILITY.md` actualizado a `0.2.0`.

---

## [0.4.0] - 2026-12-31

Evolución del lenguaje **Semantic IR** (`WI-021`) y estabilización de CI/documentación (`WI-020`): `v0.6` promovido a estable por defecto, `v0.7` experimental con `i64`/aritmética comprobada/punto fijo de negocio/`option<T>`, y `v0.8` experimental con colecciones acotadas `list<T>`.

### Añadido

- **Semantic IR `v0.6` promovido a estable por defecto (`ADR-010`, `WI-021 / IR-P1`):**
  - Soporte nativo sin `--experimental` para cadenas UTF-8 (`string`) y resultados tipados planos `result<T, E>` (payloads escalares/records).
  - Inventario canónico de capacidades en `knowledge/tech/semantic-ir-capability-inventory.md` y pruebas de frontera y regresión sobre `v0.5`.
- **Semantic IR `v0.7` (`--experimental`, `WI-021 / IR-P2` y `IR-P3`):**
  - Enteros de 64 bits (`i64`) y operaciones aritméticas comprobadas (`checked_add`, `checked_sub`, `checked_mul`, `checked_div`) que retornan `result<i64, string>` explícito (`"overflow"` / `"division_by_zero"`), sin traps silenciosos.
  - Aritmética de negocio de punto fijo sobre `i64` (`ADR-011`): operador `mul_div_round` con modos `"trunc"` y `"half_up"`.
  - Bindings locales inmutables (`let` / `local`) y tipos opcionales planos (`option<T>`).
- **Semantic IR `v0.8` (`--experimental`, `ADR-012`, `WI-021 / IR-P4`):**
  - Listas acotadas `list<T>` (`i32`, `i64`, `bool`) con combinadores declarativos sin closures: `list.new`, `list.len`, `list.get -> option<T>`, `list.sum`, `list.count_gte`, gobernados por `--fuel` y `--max-memory-bytes`.
  - Soporte de `Val::Option` y `Val::List` en la verificación de tipos de `wasma-runtime`.
- **Evaluación comparativa multi-dominio y Agent Skill actualizada (`WI-021 / IR-P5`):**
  - Suite `ir_evolution_benchmark.rs` cubriendo autorización (`v0.6`), impuestos comerciales (`v0.7`) y fidelización e-commerce (`v0.8`).
  - Referencia de **Wasma Agent Skill** (`skills/wasma/context/semantic-ir.md` y `COMPATIBILITY.md`) actualizada con `v0.6` estable y `v0.7`/`v0.8` experimentales.
- **Guardas de CI y Documentation as Tests (`WI-020`):**
  - Verificador automático de versiones internas `scripts/check_internal_versions.py` integrado en CI.
  - Cobertura ampliada de pruebas ejecutables de documentación (`website/scripts/test-docs.mjs`).

### Corregido

- Sincronización de dependencias internas y `Cargo.lock` en `examples/embedded-host` y `examples/aws-lambda` (`WI-020`).

---

## [0.3.0] - 2026-12-31

Consolidación de **M1–M5 de `PLAN-002`**: CLI preparada para agentes de IA, habilitación agnóstica al proveedor, integración Node.js/TypeScript y marcos de adopción comunitaria.

### Añadido

- **Inspección estática nativa (`wasma inspect` — `INI-014`):**
  - Nueva API pública `Component::inspect(&self) -> ComponentInspection` en `wasma-runtime` (sin instanciar ni ejecutar código guest).
  - Subcomando `wasma [--format json] inspect <component.wasm>` para Component Model y Core WASM con `schema_version: "1.0"`, `artifact_type`, `sha256`, `imports`, `exports` y `functions`.
- **Invocación tipada consciente de contratos WIT (`INI-015`):**
  - Resolución de firmas desde el contrato del componente (nombres completos y cortos no ambiguos) y conversión estricta según tipo WIT/Core sin coerciones silenciosas.
  - Soporte nativo de números negativos en argumentos posicionales (`allow_negative_numbers = true`) sin requerir `--`.
  - Nuevo flag `--args-json` (arreglo ordenado o objeto nombrado en `kebab-case`/`snake_case`).
- **Diagnósticos estructurados versionados (`INI-016`):**
  - Contrato `CliDiagnostic` (`schema_version: "1.0"`, `operation`, `error_code`, `category`, `artifact_path`, `function_name`) en `crates/cli/src/output.rs`, retrocompatible con `--format json`.
- **Perfilado empírico de fuel (`wasma profile` — `INI-017`):**
  - Nuevo subcomando `wasma profile --component <wasm> --suite <yaml> [--fuel-ceiling <N>] [--safety-margin <F>] [--max-budget <N>]` con `Store` aislado por caso, detección de `FuelExhausted` y nota explícita de estimación empírica.
- **Wasma Agent Context Pack y Wasma Agent Skill (`INI-018`, `INI-019`, `INI-020`):**
  - Skill v0.1.0 agnóstica al proveedor en `skills/wasma/` (sin servidor MCP) con flujo de 12 pasos, guardrails, tabla anti-alucinación de Semantic IR v0.5/v0.6 y matriz de compatibilidad.
  - Protocolo de evaluación cross-agent y suite independiente (`docs/agent-evaluation/`) con primera corrida verificada (`EVAL-001`, Antigravity, 10/10 casos).
- **Integración Node.js / TypeScript (`ADR-009`, `INI-021`..`INI-024`):**
  - Decisión arquitectónica `ADR-009` y POC reproducible en `examples/node-ts-integration/` (`WasmaClient`, `WasmaRuntimeError`, verificación `--verify`, smoke test integrado en CI y guía en `/docs/examples/node-ts/`).
- **Adopción y gobernanza (`INI-010`, `INI-011`, `INI-027`..`INI-029`):**
  - Política de gobernanza de releases (`knowledge/tech/release-governance.md`), conocimiento canónico reconciliado y guías del *Wasma Community Challenge*, marco de feedback y workshop.

### Corregido

- **Endurecimiento numérico anti-overflow `i32` (`INI-012` / `GAP-03`):**
  - Corregido el desbordamiento aritmético `i32` en `examples/specification-to-wasm/generated/specification.json` para `subtotal_cents > 107_374_182`, ampliando la suite a 16 casos (`i32::MIN` a `i32::MAX`) y `examples/business-rules/suite.yaml` a 26 casos.

---

## [0.1.0] - 2026-12-18

Esta versión candidata v0.1.0 consolida el desarrollo técnico completo del motor Wasma (anteriormente Agent Native), formalizando su identidad, compilador, runtime standalone y CLI unificada bajo el estándar WebAssembly Component Model.

### Añadido

#### Representación Intermedia Semántica (`wasma-ir`)
- Modelo de datos fuertemente tipado para agentes deterministas.
- Soporte normativo para la especificación Semantic IR v0.5 (tipos escalares, registros, listas, importaciones y exportaciones).
- Soporte experimental opt-in para la especificación Semantic IR v0.6 (tipos de cadena y resultado extendidos, y primitivas declarativas de estado, desacopladas del runtime).
- Validador formal de esquemas JSON y verificación de integridad estructural.

#### Compilador de Componentes WebAssembly (`wasma-compiler`)
- Transformación directa de Semantic IR a binarios estándar del WebAssembly Component Model.
- Síntesis y empaquetado de interfaces WIT canónicas (`wasi:cli@0.2.0`, `wasi:clocks@0.2.0`, `wasi:filesystem@0.2.0`, `wasi:io@0.2.0`, `wasi:random@0.2.0`).
- Generación de artefactos reproducibles y deterministas con cálculo de hashes SHA-256.

#### Runtime Standalone (`wasma-runtime`)
- Motor de ejecución independiente basado en Wasmtime 29 y WASI Preview 2.
- Aislamiento seguro por componente sin dependencias de WASI Preview 1 legado.
- Límites de recursos configurables (memoria, gas/instrucciones, tiempo de CPU y límites de invocación).
- Integración de host determinista para HTTP y llamadas seguras a proveedores de inferencia LLM.
- Soporte arquitectónico para workers host-side acotados con aislamiento de memoria (deshabilitados por defecto bajo el flag `experimental-workers`).

#### Interfaz de Línea de Comandos (`wasma-cli` / `wasma`)
- Binario unificado `wasma` con los cinco comandos centrales del ciclo de vida:
  - `build`: Compilación de especificaciones IR a componentes WASM.
  - `verify`: Verificación estática y validación de esquemas, hashes y firmas.
  - `test`: Ejecución de pruebas unitarias y de integración sobre componentes compilados.
  - `run`: Ejecución directa del componente en el runtime standalone con paso de argumentos y configuración.
  - `publish`: Empaquetado atómico de artefactos firmados con manifiesto y trazabilidad.
- Soporte de firma y verificación criptográfica de artefactos mediante Minisign.
- Variables de entorno oficiales `WASMA_LLM_*` con fallback transparente a variables heredadas.
- Alias de compatibilidad hacia atrás `agent-native` (opcional, deshabilitado por defecto mediante feature flag `legacy-alias`).

#### Infraestructura y Plataformas
- Suite de pruebas de regresión y benchmarks cross-OS con certificación en Linux x86_64, Windows x86_64 y macOS (ARM64/x86_64).
- Integración continua en GitHub Actions (`Kaddo-kdd/wasma`) y portal de documentación `wasma.org`.

### Cambiado
- Consolidación de la identidad técnica del proyecto de Agent Native a Wasma (ADR-008).
- Renombramiento unificado de los paquetes Cargo a `wasma-cli`, `wasma-ir`, `wasma-compiler` y `wasma-runtime`.
- Actualización de metadatos de repositorio canónico a `https://github.com/Kaddo-kdd/wasma`.

### Limitaciones Conocidas
- **Workers concurrentes:** La funcionalidad de workers en el host permanece en fase experimental (`experimental-workers`) y deshabilitada por defecto en compilaciones estándar.
- **WASI:** Soporte exclusivo para WASI Preview 2 (0.2.0). Componentes basados en `wasi_snapshot_preview1` no son compatibles.
- **Empaquetado crates.io:** Los manifests de los crates declaran `version = "0.1.0"` y rutas relativas; su empaquetado formal para crates.io requiere publicación secuencial en orden de dependencias.
