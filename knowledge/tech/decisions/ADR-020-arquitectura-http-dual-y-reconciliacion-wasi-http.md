# ADR-020: Arquitectura HTTP Dual y Reconciliación WASI HTTP (`EP-019`)

- **Estado:** Aceptado (Reconciliación arquitectónica de `PLAN-003` M3 / `EP-019`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `EP-019` (`INI-040`, `INI-041`, `INI-042`, `INI-043`)
- **Relacionado con:** `ADR-002`, `ADR-004`, `ADR-005`, `ADR-013`, `ADR-014`, `ADR-015`, `ADR-018`, `ADR-019`, `WI-028`, `WI-030`

---

## 1. Contexto y Auditoría de Desviaciones

La auditoría técnica del repositorio en `v0.5.3` frente a `ADR-013` y los criterios de salida de `PLAN-003` M3 (`EP-019`) identifica que las iniciativas `INI-040`, `INI-041`, `INI-042` e `INI-043` fueron cerradas prematuramente mediante `WI-028` (y parcialmente ampliadas en `WI-030`) sin demostrar los objetivos WASI-first completos:

| Área / Iniciativa | Evidencia verificada en `v0.5.3` (se preserva) | Brechas identificadas frente a `ADR-013` y `PLAN-003` M3 | Estado reconciliado |
| :--- | :--- | :--- | :--- |
| **`INI-040` — WASI HTTP Foundation** | `HttpMethod`, `HttpRequest`, `HttpResponse`, `HttpAppHost` con `Store` efímero por solicitud (`crates/runtime/src/http.rs`); constantes de nombres `wasi:http/*@0.2.0`. | `wasmtime-wasi-http` **no existe** en `crates/runtime/Cargo.toml`; no hay spike de compatibilidad con `Wasmtime 29.0.1`; no existen bindings WIT reales de recursos HTTP ni ejecución de `wasi:http/incoming-handler`; no existen pruebas con componentes WASI HTTP externos. | Reabierta a `in-progress` (`WI-031`, `WI-032`). |
| **`INI-041` — Incoming HTTP Applications** | `HttpRouter` (match exacto y `:param`), `HttpAppHost` (JSON → función exportada), `wasma serve` con `--route`, `--bind`/`PORT`, `--fuel`, `--max-memory-bytes`, `--max-request-bytes`. | Solo existe modalidad **Function-based HTTP** (`_path_params` se ignora al invocar); no hay perfil HTTP en `wasma.app.yaml` (`mode`, `routes`); no existe generación determinista ni composición de adaptadores `wasi:http/incoming-handler`; sin soporte de generación WASI HTTP en la skill oficial. | Reabierta a `in-progress` (`WI-035`, `WI-036`). |
| **`INI-042` — Outgoing HTTP Capability** | `OutgoingHttpPolicy` (allowlist sintáctica de host/puerto/esquema/método/header + lista estática SSRF) y `MockHttpProvider` offline con `CapabilityMeter` (`crates/runtime/tests/http_platform.rs`). | No existe proveedor HTTP saliente real conectado a `wasi:http/outgoing-handler`; no hay validación de IPs resueltas por DNS (DNS rebinding) ni validación de redirecciones bajo la misma política; no existen límites reales de conexiones/bytes/timeouts ni cancelación efectiva en transporte real. | Reabierta a `in-progress` (`WI-033`). |
| **`INI-043` — Verification & Hardening** | `HttpTestCase`/`run_http_test_suite` offline; `WI-030` añadió `max_concurrency` (`503`), `socket_timeout_ms`, `/healthz`/`/readyz`, `X-Request-Id`, logs JSON en `stderr`, listener de señales y `examples/aws-container-api/`. | `serve.rs` crea un hilo OS sin cota por cada `accept()` antes de adquirir permiso; parser HTTP/1.1 manual sin límites de headers/request-line ni validación estricta; precedencia de flags CLI puede debilitar límites del manifiesto; `/readyz` es idéntico a `/healthz`; sin test real de señales OS, sin verificación SHA-256 al arranque, sin benchmark de carga/estabilidad, sin smoke test sobre imagen Docker real ni interoperabilidad demostrada en un segundo host WASI HTTP. | Reabierta a `in-progress` (`WI-034`, `WI-037`). |

> **Reglas de evidencia aplicadas:** los mocks offline no constituyen evidencia de integración HTTP real; declarar constantes con nombres `wasi:http/*` no constituye evidencia de interoperabilidad; disponer de un `Dockerfile` no constituye evidencia de producción validada.

---

## 2. Decisión Arquitectónica: Arquitectura HTTP Dual

Se formalizan **dos modalidades de ejecución HTTP** coexistentes y no excluyentes bajo `wasma-runtime` y `wasma serve`, compartiendo la misma infraestructura de seguridad, presupuestos, aislamiento, observabilidad y despliegue:

### Modalidad 1 — Function-based HTTP (`mode: function`, preservada)
- **Responsabilidad:** exponer funciones puras exportadas por componentes Semantic IR (`wasma-ir` → WIT) a través de un adaptador HTTP administrado por el host (`HttpAppHost` + `HttpRouter`), decodificando JSON de entrada y serializando JSON de salida.
- **Casos de uso:** microservicios de reglas de negocio, calculadoras, validadores y endpoints JSON donde el componente no necesita controlar el protocolo HTTP ni implementar contratos `wasi:http`.
- **Compatibilidad:** se preserva 100% la compatibilidad con los componentes, manifiestos `wasma.app.yaml` (`v1.0`), flags de `wasma serve` y ejemplos existentes (`examples/aws-container-api/`).

### Modalidad 2 — Native WASI HTTP (`mode: wasi-http`, objetivo WASI-first)
- **Responsabilidad:** ejecutar componentes WebAssembly Component Model que exportan `wasi:http/incoming-handler@0.2.x` (y opcionalmente importan `wasi:http/outgoing-handler@0.2.x`), ya sean compilados externamente (Rust, Go, JS/ComponentizeJS, etc.) o ensamblados por la toolchain de Wasma mediante adaptadores deterministas sobre componentes de negocio puros.
- **Casos de uso:** aplicaciones HTTP portables e interoperables entre múltiples hosts WASI HTTP (Wasma, `wasmtime serve`, Spin, etc.) con control explícito de status, headers, bodies/streams y llamadas salientes autorizadas.

### Infraestructura compartida obligatoria

Ambas modalidades deben cumplir los mismos invariantes transversales:
1. **Aislamiento por solicitud (`ADR-005`):** `Store`, `WasiCtx`, `WasiHttpCtx` y `ResourceTable` independientes por invocación; liberación garantizada al finalizar o fallar.
2. **Enlace selectivo y deny-by-default (`ADR-004`, `ADR-013`):** autorización `Requested ∩ Granted` por interfaz exacta; el linker nunca amplía privilegios implícitamente (nunca `add_to_linker` global irrestricto ni `wasi:sockets/*` implícito).
3. **Presupuestos duales (`ADR-015`):** límites internos guest (`fuel`, `max_memory_bytes`, `max_table_elements`) y límites externos independientes (`CapabilityBudget`: llamadas salientes, conexiones, bytes de request/response, timeouts de transporte y ejecución).
4. **Precedencia de seguridad strictest-wins:** los flags CLI pueden **restringir** límites declarados en `wasma.app.yaml`, nunca debilitarlos silenciosamente.
5. **Observabilidad y operación:** concurrencia acotada desde la aceptación, backpressure verificable (`503`), liveness (`/healthz`) separado de readiness (`/readyz`), graceful shutdown drenando in-flight, verificación de integridad SHA-256 al arranque y logs JSON estructurados.
6. **Núcleo Semantic IR puro (`ADR-013`, `ADR-019`):** `Semantic IR v1.0` permanece estable e intacto; cualquier extensión futura estrictamente necesaria para adaptadores se versiona como experimental sin acoplar HTTP al núcleo semántico.

---

## 3. Plan Incremental Reconciliado (`WI-031`..`WI-037`)

Sin duplicar iniciativas ni perder el historial de `WI-028` y `WI-030`, el trabajo pendiente de `EP-019` se materializa en 7 Work Items incrementales:

| WI | Iniciativa | Tipo | Prioridad | Dependencias | Enfoque principal |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`WI-031`** | `INI-040` | `spike` | P0 | — | Spike de compatibilidad `Wasmtime 29.0.1` + `wasmtime-wasi-http` y estrategia sync/async. |
| **`WI-032`** | `INI-040` | `feature` | P0 | `WI-031` | Runtime nativo `wasi:http/incoming-handler`, ciclo de vida de recursos WIT e integración dual en `wasma serve`. |
| **`WI-033`** | `INI-042` | `feature` | P0 | `WI-031` | Proveedor real `wasi:http/outgoing-handler`, `Requested ∩ Granted`, guards DNS/redirecciones SSRF, presupuestos externos y paridad real/mock. |
| **`WI-034`** | `INI-043` | `feature` | P0 | `WI-030` | Endurecimiento productivo de `wasma serve` (aceptación/pool acotado, biblioteca HTTP madura, strictest-wins, readiness vs liveness, señales OS reales, integridad al arranque, carga/soak y smoke Docker real). |
| **`WI-035`** | `INI-041` | `spike` | P1 | `WI-032` | Diseño de generación determinista de adaptadores WASI HTTP/CLI, composición WASM y evaluación de extensiones mínimas del IR (preservando IR `v1.0`). |
| **`WI-036`** | `INI-041` | `feature` | P1 | `WI-035` | Generación determinista de adaptadores WASI HTTP, perfil HTTP de manifiesto, reutilización HTTP+CLI y actualización de la skill oficial de Wasma. |
| **`WI-037`** | `INI-043` | `chore` | P1 | `WI-032`, `WI-033`, `WI-034`, `WI-036` | Aplicación HTTP de referencia E2E, conformidad multi-host (Wasma + otro host WASI HTTP), matriz de garantías por runtime y despliegue cloud controlado sujeto a autorización explícita. |

---

## 4. Consecuencias

- **Trazabilidad honesta:** `EP-019` y `INI-040..043` pasan a `in-progress` hasta que existan evidencias técnicas y operativas reproducibles para cada criterio. `WI-028` y `WI-030` conservan su estado histórico `completed` con notas de reconciliación explícitas.
- **Priorización clara:** la interoperabilidad WASI real (`WI-031` → `WI-032`/`WI-033`) y el endurecimiento operativo (`WI-034`) se ejecutan primero en paralelo, antes de la generación de adaptadores (`WI-035`/`WI-036`) y la validación E2E multi-host (`WI-037`).
- **Cero regresiones:** la modalidad Function-based HTTP y `Semantic IR v1.0` se mantienen intactos y protegidos por pruebas de regresión.
