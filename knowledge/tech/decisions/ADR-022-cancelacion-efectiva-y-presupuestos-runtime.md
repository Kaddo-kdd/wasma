# ADR-022: Modelo de Cancelación Efectiva y Presupuestos de Recursos en Runtime

- **Estado:** Aceptado (`PLAN-003` M7 / `EP-023` — `WI-039` / `INI-043`)
- **Fecha:** 2027-01-02
- **Plan / Épica:** `PLAN-003` / `EP-023` (`INI-043`)
- **Relacionado con:** `ADR-004`, `ADR-005`, `ADR-013`, `ADR-015`, `ADR-020`, `ADR-021`

---

## 1. Contexto

La auditoría técnica de `v0.6.1` identificó brechas concretas en la aplicación efectiva de timeouts y presupuestos de recursos:
1. **Tareas huérfanas en `WasiHttpHost::handle_async`:** `tokio::task::spawn` se desacopla al expirar `tokio::time::timeout` en lugar de cancelarse, y `store.set_epoch_deadline(1)` carece de un ticker/disparador de `engine.increment_epoch()`.
2. **Buffering previo al chequeo de límites:** tanto el cuerpo de respuesta guest (`resp.into_body().collect()`) como el cuerpo saliente (`request.into_body().collect()`) se leen completamente en memoria antes de comprobar `max_response_bytes` / `max_input_bytes`.
3. **`max_output_bytes` no aplicado en `wasma serve`:** el límite declarado en `wasma.app.yaml` no se propagaba a `HttpAppHost` ni a `WasiHttpHost`.
4. **Presupuestos externos acumulados incompletos:** `WasiHttpRequestState` solo contaba número de llamadas (`AtomicU32`), sin contabilizar bytes acumulados de entrada/salida ni duración acumulada entre múltiples llamadas salientes.
5. **Function-based HTTP sin deadline de ejecución:** `ServeHost::Function` ejecutaba `host.handle(req)` de forma síncrona sobre el worker Tokio sin `spawn_blocking` ni timeout.

---

## 2. Decisión Arquitectónica

1. **Cancelación efectiva sin tareas huérfanas (`AbortOnDrop` + `epoch_interruption`):**
   - Toda tarea guest spawned en `WasiHttpHost::handle_async` queda protegida por un guard **`AbortOnDrop`** que invoca `JoinHandle::abort()` automáticamente al cancelar o expirar el timeout, y dispara `engine.increment_epoch()` al vencer el deadline para interrumpir código WASM incluso si no cede por fuel.
   - Toda tarea saliente spawned en `WasiHttpView::send_request` se registra en un `CancellationToken` / lista de `AbortHandle` por solicitud vinculada al `Drop` de `WasiHttpRequestState`, garantizando cancelación inmediata de operaciones externas lentas y liberación de `OutgoingConnGuard` y `ResourceTable`.
2. **Límites en streaming (`http_body_util::Limited`):**
   - Tanto la lectura del cuerpo de respuesta guest como la lectura del cuerpo de solicitud y respuesta saliente utilizan `http_body_util::Limited::new(body, limit)` para rechazar excesos **durante el streaming**, antes de asignar memoria por encima del límite.
3. **Aplicación efectiva de `max_output_bytes` y deadlines en todas las modalidades:**
   - `wasma serve` aplica `strictest_opt(manifest.limits.max_output_bytes, cli)` en Function-based HTTP (`502 E_RESPONSE_TOO_LARGE` si la respuesta excede el límite) y en Native WASI HTTP.
   - `ServeHost::Function` ejecuta sobre `tokio::task::spawn_blocking` con timeout explícito (`504 E_EXECUTION_TIMEOUT`) y `epoch_interruption` habilitado en `Engine::new()` para poder interrumpir ejecuciones guest lentas.
4. **Jerarquía de presupuestos (por operación, por invocación y globales):**
   - **Guest (por invocación):** `fuel` (CPU determinista), `StoreLimits` (memoria lineal y tablas), `epoch_deadline` (wall-clock).
   - **Externos (acumulados por invocación):** `CapabilityMeter` compartido por solicitud contabilizando `calls_executed`, `total_input_bytes`, `total_output_bytes` y `elapsed_ms` acumulados — impidiendo eludir presupuestos fragmentando múltiples llamadas.
   - **Globales (host):** semáforo de conexiones aceptadas, semáforo de concurrencia en vuelo y contador atómico de conexiones salientes concurrentes con liberación RAII garantizada en éxito, error o cancelación.
5. **Métricas estructuradas de terminación:**
   - Cada respuesta/log reporta causa explícita de terminación (`completed`, `fuel_exhausted`, `memory_limit`, `timeout`, `payload_limit`, `output_limit`, `external_budget`, `policy_denied`, `cancelled`) y métricas de recursos consumidos.
