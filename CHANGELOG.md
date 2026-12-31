# Changelog

Todos los cambios notables en este proyecto serán documentados en este archivo.

El formato está basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y este proyecto se adhiere a [Semantic Versioning](https://semver.org/lang/es/).

> [!NOTE]
> Las etiquetas y commits previos en el repositorio de Git corresponden a puntos de control y validaciones del desarrollo técnico interno (Iniciativas INI-001 a INI-008). No representan distribuciones públicas oficiales previas. Wasma v0.1.0 constituye la primera versión candidata oficial para distribución pública.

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
