---
id: POC-WI-031
work_item: WI-031
initiative: INI-040
epic: EP-019
plan: PLAN-003
related_adrs:
  - ADR-002
  - ADR-004
  - ADR-005
  - ADR-013
  - ADR-020
status: completed
date: '2027-01-01'
---

# WI-031 — Reporte Técnico de Spike: Compatibilidad `wasmtime-wasi-http = "=29.0.1"` y Estrategia Sync/Async

## 1. Resumen Ejecutivo y Decisión Vinculante

La evaluación empírica confirma que **`wasmtime-wasi-http = "=29.0.1"` es 100% compatible** con `wasmtime = "29.0.1"`, `wasmtime-wasi = "=29.0.1"` y Rust `1.85.0` bajo `cargo test --locked`, **sin romper el núcleo síncrono actual ni violar `ADR-002`**.

### Decisiones vinculantes para `WI-032` y `WI-033`

1. **Aislamiento por feature opt-in (`wasi-http`):** `wasmtime-wasi-http = "=29.0.1"` y `http = "1"` se mantienen aislados detrás de la feature opcional `wasi-http` en `crates/runtime/Cargo.toml`, preservando el núcleo mínimo de `wasma-runtime` para embedders que no requieren WASI HTTP.
2. **Estrategia Dual Sync/Async:**
   - `wasma_runtime::Engine::new()` permanece **estrictamente síncrono** (`async_support(false)`) para evitar cualquier regresión en `Component::invoke`, `wasma run`, `wasma test` y hosts embebidos existentes.
   - Para `WI-032` (`wasi:http/incoming-handler`) y `WI-033` (`wasi:http/outgoing-handler`), se introduce un motor dedicado con `async_support(true)`, `consume_fuel(true)`, `epoch_interruption(true)` y `fuel_async_yield_interval` (o ejecución síncrona vía `bindings::sync::ProxyPre` solo en utilidades sin servidor `hyper` async), evitando bloquear hilos OS durante I/O saliente y habilitando cancelación cooperativa real vía `tokio::time::timeout`.
3. **Enlace selectivo granular obligatorio (`ADR-004`, `ADR-013`):**
   - **Prohibido** invocar `wasmtime_wasi_http::add_to_linker_sync` / `add_to_linker_async` de forma global (registra relojes, `random`, `stdio` y `outgoing-handler` sin filtrar por `HostPolicy`).
   - En su lugar, enlazar individualmente:
     - `wasmtime_wasi_http::bindings::http::types::add_to_linker_get_host` (requerido por `incoming-handler`).
     - `wasmtime_wasi_http::bindings::http::outgoing_handler::add_to_linker_get_host` **exclusivamente** cuando `Requested ∩ Granted` autoriza `wasi:http/outgoing-handler@0.2.x`.
   - `wasi:sockets/*` y `wasi:filesystem/*` **nunca** se registran por defecto.

---

## 2. Matriz de Compatibilidad Empírica (`AC-01`)

Verificada mediante `cargo check -p wasma-runtime --features wasi-http` y `cargo test --locked -p wasma-runtime --features wasi-http --test wasi_http_spike`:

| Componente / Crate | Versión fijada / resuelta | MSRV / Rust | Notas verificadas |
| :--- | :--- | :--- | :--- |
| Rust toolchain | `1.85.0` (`rust-toolchain.toml`) | `1.85` | Compilación `--locked` limpia sin warnings |
| `wasmtime` | `29.0.1` (`default-features = false`) | `1.81+` | Features base: `cranelift`, `runtime`, `component-model`, `std` |
| `wasmtime-wasi` | `=29.0.1` (`default-features = false`) | `1.81+` | No expone feature `async`; el soporte async/sync convive en el mismo crate |
| `wasmtime-wasi-http` | `=29.0.1` (`default-features = false`, `optional = true`) | `1.81+` | Añade 16 crates transitivos (`http 1.6.0`, `hyper 1.13.1`, `h2 0.4.21`, `rustls 0.22.4`, `tokio-rustls 0.25.0`, `http-body 1.1.0`) |
| WIT `wasi:http` | **`wasi:http@0.2.3`** (compatible SemVer con `0.2.0`–`0.2.3`) | WASI P2 | `proxy.wit` declara `package wasi:http@0.2.3;`; Wasmtime 29 enlaza componentes `0.2.0`..`0.2.3` |
| `ADR-002` (Aislamiento) | Verificado | N/A | `wasma-runtime [dependencies]` mantiene 0 dependencias de `wasma-compiler` y 0 crates LLM |

### Hallazgo relevante sobre `wasmtime-wasi`
`wasmtime-wasi = "=29.0.1"` **no define** una feature `async` en su `Cargo.toml`; tanto `bindings::sync::*` como los bindings async están compilados por defecto. Por lo tanto, la feature `wasi-http` en `wasma-runtime` únicamente requiere `["dep:wasmtime-wasi-http", "dep:http"]` (y habilitar `wasmtime/async` cuando `WI-032` introduzca el motor async dedicado).

---

## 3. Análisis Sync vs Async y Riesgos de Cancelación (`AC-01`, `AC-03`)

| Dimensión | Modo `sync` (`bindings::sync::ProxyPre`) | Modo `async` (`bindings::ProxyPre` + `async_support(true)`) |
| :--- | :--- | :--- |
| Compatibilidad con `Engine::new()` actual | Directa (mismo `Engine`) | Requiere `Engine` dedicado (`WasiHttpEngine`) porque Wasmtime prohíbe mezclar llamadas `sync` y `async` en el mismo `Store` |
| Consumo interno de Tokio | `wasmtime-wasi-http` usa `tokio` + `hyper` internamente mediante `in_tokio` | Nativo sobre el runtime `tokio` del servidor HTTP (`WI-034`) |
| Bloqueo de hilos OS en I/O saliente | Bloquea el hilo OS durante `wasi:io/poll` y `send_request` | No bloqueante; miles de conexiones concurrentes acotadas con pocos hilos |
| Cancelación de CPU infinita | `fuel` + `epoch_interruption` | `fuel` + `fuel_async_yield_interval` + `epoch_interruption` + `tokio::time::timeout` |
| Cancelación de I/O saliente colgado | Solo mediante timeout interno en `WasiHttpView::send_request` | Cancelación cooperativa del `Future` completo al expirar `timeout_ms` |

### Riesgos explícitos en modo `async` y mitigaciones obligatorias (`WI-032` / `WI-033`)

1. **Starvation de `tokio` por bucle CPU en guest y `epoch_deadline` inicial:** sin `store.fuel_async_yield_interval(Some(N))` (ej. `10_000` unidades de fuel), un guest que consuma CPU sin hacer I/O puede monopolizar un worker de `tokio` hasta agotar su presupuesto completo. Además, al habilitar `config.epoch_interruption(true)`, Wasmtime inicializa el `epoch_deadline` del `Store` en `0` (trapeando de inmediato con `wasm trap: interrupt` si no se configura). **Mitigación:** configurar siempre `store.set_epoch_deadline(...)` + `fuel_async_yield_interval` + `set_fuel(budget)`.
2. **Cancelación de `Future` y fugas de recursos WIT (`ResourceTable`):** si `tokio::time::timeout` cancela un request en vuelo, el `Store<WasiHttpState>` se dropea completamente, invocando `Drop` sobre `ResourceTable`, `WasiHttpCtx` y `WasiCtx`, liberando *handles* de `incoming-body`, `outgoing-body` y conexiones `hyper`. **Mitigación:** nunca reutilizar un `Store` entre solicitudes (`ADR-005`) y acotar el número máximo de entradas en `ResourceTable`.
3. **Bypass de política SSRF en `WasiHttpView::send_request`:** la implementación por defecto de `wasmtime_wasi_http::WasiHttpView::send_request` abre conexiones TCP/TLS directas a cualquier host. **Mitigación (`WI-033`):** sobrescribir obligatoriamente `WasiHttpView::send_request` para interceptar cada solicitud saliente con `OutgoingHttpPolicy`, validación de IP resuelta por DNS (anti DNS-rebinding), validación de redirecciones y `CapabilityMeter`.

---

## 4. Diseño de Aislamiento por Solicitud (`AC-03`)

Cada solicitud HTTP entrante crea un estado efímero aislado e intransferible:

```rust
struct WasiHttpRequestState {
    wasi: WasiCtx,              // Sin env host, sin preopens por defecto, stdio acotado en memoria
    http: WasiHttpCtx,          // Estado WASI HTTP aislado por solicitud
    table: ResourceTable,       // Handles WIT liberados al dropear el Store
    limits: StoreLimits,        // Contención de memoria lineal y tablas (ResourceLimiter)
    meter: CapabilityMeter,     // Cuotas externas independientes del fuel (WI-033)
}
```

- **Pre-compilación segura:** `ProxyPre<WasiHttpRequestState>` (compartible vía `Arc`) se construye una vez por componente tras validar `Requested ∩ Granted` en el `Linker`.
- **Instanciación efímera:** por cada request se crea un `Store::new(&engine, WasiHttpRequestState::new(...))`, se fija `store.limiter(...)` y `store.set_fuel(...)`, se ejecuta `incoming_handler::handle` y se destruye el `Store` al finalizar o cancelar.

---

## 5. Evidencia Reproducible (`AC-02`)

Verificada en [`crates/runtime/tests/wasi_http_spike.rs`](../../../crates/runtime/tests/wasi_http_spike.rs):

- `spike_selective_http_linking_denies_outgoing_and_sockets_by_default`: demuestra que enlazar solo `wasi:http/types` rechaza componentes que importan `wasi:http/outgoing-handler@0.2.0`, y que `add_only_http_to_linker_sync` rechaza componentes que importan `wasi:sockets/tcp@0.2.0`.
- `spike_ephemeral_store_isolates_wasi_http_ctx_and_resource_table`: demuestra creación/destrucción de `Store` efímero con `WasiCtx`, `WasiHttpCtx`, `ResourceTable`, `StoreLimits` y contabilización de `fuel`.
- `spike_adr002_runtime_dependencies_exclude_compiler_and_llm`: verifica que `crates/runtime/Cargo.toml` no incorpora dependencias de compilador ni LLM.
