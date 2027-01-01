# ADR-013: Arquitectura de Plataforma de Aplicaciones WASI-first

- **Estado:** Aceptado (Línea base de `PLAN-003` M0 — `WI-023` / `INI-031`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `EP-015`
- **Relacionado con:** `ADR-001`, `ADR-002`, `ADR-004`, `ADR-005`, `ADR-009`, `ADR-010`, `ADR-011`, `ADR-012`, `ADR-020`

---

## 1. Contexto

Hasta **Wasma `v0.4.0`**, el sistema compila especificaciones declarativas (Semantic IR `v0.5`–`v0.8`) a componentes WebAssembly Component Model con contratos WIT y los ejecuta de forma aislada en `wasma-runtime` (`Wasmtime 29.0.1`).

`PLAN-003` evoluciona Wasma para permitir que un desarrollador o agente IA construya, componga, verifique y ejecute **aplicaciones CLI y HTTP completas** manteniendo el determinismo, el aislamiento por invocación y la ejecución sin LLM. Antes de diseñar manifiestos (`M1`), aplicaciones CLI (`M2`) y aplicaciones HTTP (`M3`), es necesario fijar:

1. La separación arquitectónica entre lógica de negocio y adaptadores de aplicación.
2. La compatibilidad real con `Wasmtime 29.0.1` y los estándares `WASI 0.2.x`.
3. Las fronteras de confianza, políticas de capacidades y gobernanza de recursos externos.

---

## 2. Alternativas Evaluadas

### Alternativa A — Primitivas CLI/HTTP embebidas directamente en el Semantic IR
- **Descripción:** añadir operadores `http.request`, `fs.read`, `cli.arg` directamente en `wasma-ir`.
- **Descartada:** acopla el Semantic IR a infraestructura y protocolos concretos, rompe la pureza semántica, impide reutilizar el mismo componente de negocio en CLI y HTTP, y viola el principio de interoperabilidad WIT (`ADR-001`).

### Alternativa B — Arquitectura WASI-first de 3 capas con adaptadores estandarizados *(Elegida)*
- **Descripción:** separar estrictamente (1) **Núcleo de negocio puro** (Semantic IR → componente WIT sin efectos), (2) **Adaptadores de aplicación WASI** (`wasi:cli/command@0.2.x`, `wasi:http/incoming-handler@0.2.x`, composición WIT) y (3) **Host / Runtime con proveedores de capacidades controlados por políticas** (`Requested ∩ Granted` + cuotas externas independientes del fuel).
- **Ventajas:** reutilización 100% del mismo componente de negocio en CLI, HTTP y hosts embebidos; interoperabilidad con cualquier host WASI estándar; seguridad defendible capa por capa.

### Alternativa C — Framework propietario de aplicaciones sin WASI estándar
- **Descripción:** definir interfaces custom de Wasma para CLI/HTTP en lugar de `wasi:cli` y `wasi:http`.
- **Descartada:** impide ejecutar componentes Wasma en otros hosts compatibles con Component Model y duplica estándares abiertos ya maduros.

---

## 3. Decisión Arquitectónica

Se adopta la **Alternativa B (Arquitectura WASI-first de 3 capas)**:

```
┌─────────────────────────────────────────────────────────────────────────┐
│ Capa 1 — Manifiesto de Aplicación (M1 / INI-032)                        │
│ Identidad · Tipo (cli|http) · Componentes · Entrypoint · Capacidades    │
│ solicitadas (Requested) · Presupuestos (fuel, memoria, cuotas externas) │
└───────────────────────────────────┬─────────────────────────────────────┘
                                    │ Verificación estática + Build
┌───────────────────────────────────▼─────────────────────────────────────┐
│ Capa 2 — Composición y Adaptadores WASI (M2–M4)                         │
│ • Núcleo de negocio puro (Semantic IR → componente WIT, sin efectos)    │
│ • Adaptador CLI (wasi:cli/command@0.2.x) o HTTP (wasi:http/incoming)    │
│ • Composición por contratos WIT (rechazo estático de incompatibilidad)  │
└───────────────────────────────────┬─────────────────────────────────────┘
                                    │ Instanciación bajo HostPolicy
┌───────────────────────────────────▼─────────────────────────────────────┐
│ Capa 3 — Runtime Independiente y Proveedores de Capacidades (ADR-002/5) │
│ • Store efímero por invocación / por solicitud HTTP (ADR-005)           │
│ • Intersección estricta Requested ∩ Granted (ADR-004, deny-by-default)  │
│ • Enlace selectivo por interfaz (nunca add_to_linker_sync global)       │
│ • Presupuestos duales: internos (fuel, memoria) + externos (cuotas)     │
└─────────────────────────────────────────────────────────────────────────┘
```

### Invariantes vinculantes preservados

1. **Independencia del runtime (`ADR-002`):** `wasma-runtime` nunca depende de `wasma-compiler` ni de ningún proveedor de LLM.
2. **Fail-explicit y deny-by-default (`ADR-004`):** declarar una capacidad en el manifiesto de aplicación (`Requested`) **nunca** la concede automáticamente; toda capacidad requiere autorización explícita del operador/host (`Granted`). La autorización efectiva es estrictamente `Requested ∩ Granted`.
3. **Aislamiento por invocación (`ADR-005`):** cada ejecución CLI y cada solicitud HTTP entrante crea un `Store`, `WasiCtx` y `ResourceTable` nuevos que se descartan incondicionalmente al finalizar.

---

## 4. Inventario Verificado de Compatibilidad (`Wasmtime 29.0.1` y `WASI 0.2.x`)

Auditado directamente sobre `crates/runtime/Cargo.toml`, `crates/runtime/src/wasi.rs` y `crates/runtime/src/policy.rs` bajo **Rust `1.85.0`**:

| Capacidad / Crate | Estado actual en workspace (`v0.4.0`) | Estrategia en `PLAN-003` |
| :--- | :--- | :--- |
| `wasmtime = "29.0.1"` (`cranelift`, `runtime`, `component-model`, `std`) | **Integrado y validado en CI** (Linux/Windows/macOS) | Mantener como base en `M1`–`M2`; evaluar `async` únicamente para `M3` (HTTP). |
| `wasmtime-wasi = "=29.0.1"` (`default-features = false`) | **Integrado** con enlace selectivo por interfaz en `crates/runtime/src/wasi.rs` | Extender en `M2` (`INI-037`, `INI-038`) con `args`/`env` explícitos y `preopened_dir` acotado, manteniendo prohibido `add_to_linker_sync`. |
| Interfaces `wasi:cli/*@0.2.0`, `wasi:io/*@0.2.0`, `wasi:clocks/wall-clock@0.2.0`, `wasi:filesystem/*@0.2.0` | **Constantes definidas en `policy.rs`**; stdio/exit/clock/empty-fs en `wasi.rs` | Completar proveedores acotados en `M2` manteniendo filesystem denegado por defecto. |
| `wasmtime-wasi-http` (`wasi:http@0.2.0` / `0.2.2`) | **No presente todavía en `crates/runtime/Cargo.toml`** | Incorporar en `M3` (`INI-040`, spike primero) fijado exactamente (`=29.0.1`) y detrás de feature/módulo aislado; enlazar `incoming-handler` y `outgoing-handler` por separado sin exponer `wasi:sockets/*`. |

---

## 5. Fronteras de Seguridad, Confianza y Gobernanza de Recursos

### 5.1. Separación de presupuestos (Internos vs. Externos)

Como ya documenta `crates/runtime/src/wasi.rs`, **el fuel de Wasmtime contabiliza exclusivamente instrucciones guest** y no debita operaciones bloqueantes o buffers en el host. Por tanto, `PLAN-003` exige dos planos complementarios e independientes:

| Plano | Mecanismo | Qué controla |
| :--- | :--- | :--- |
| **Interno (Guest)** | `--fuel`, `StoreResourceLimiter` (`max_memory_bytes`, `max_table_elements`) | CPU determinista de instrucciones WASM y memoria lineal/tablas. |
| **Externo (Capacidades Host)** | `CapabilityBudget` (`INI-035`) | Timeout de pared por llamada y total, número máximo de llamadas externas, bytes máximos de entrada/salida (`stdout`/`stderr`/body HTTP/lectura de archivo), handles abiertos simultáneos y concurrencia máxima. |

### 5.2. Controles obligatorios por capacidad

- **Filesystem (`M2` / `INI-038`):** denegado por defecto; solo directorios preabiertos explícitos con modo read-only/read-write declarado, normalización canónica y rechazo de path traversal / symlinks fuera de raíz.
- **HTTP saliente (`M3` / `INI-042`):** bloqueado por defecto; requiere allowlist explícita de `scheme + host + port` y métodos/headers permitidos; bloqueo obligatorio de rangos de IP privadas (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `127.0.0.0/8`, `::1`, `fc00::/7`), link-local y metadatos cloud (`169.254.169.254`, `fe80::/10`), además de validación de redirecciones y DNS rebinding.
- **Pruebas deterministas (`M1` / `INI-036`):** ninguna suite `wasma test` depende de red real, reloj del sistema ni filesystem del host; toda capacidad externa debe poder sustituirse por un proveedor mock determinista.

---

## 6. Consecuencias

- **Positivas:** un mismo componente de negocio (p. ej. precios/descuentos en Semantic IR) se reutiliza sin cambios en CLI, HTTP y hosts embebidos; la seguridad sigue siendo verificable estáticamente y en pruebas negativas.
- **Trade-offs aceptados:** el servidor HTTP de `M3` (`wasma serve`) introducirá un runtime asíncrono acotado (`tokio`) en el proveedor HTTP/CLI, manteniendo el núcleo de ejecución síncrono de componentes puros libre de complejidad innecesaria.
- **Condición para `M1`:** las iniciativas `INI-032` (Manifiesto de aplicación) e `INI-034` (Proveedores de capacidades) deberán implementar directamente el modelo `Requested ∩ Granted` y `CapabilityBudget` definidos en esta ADR.
