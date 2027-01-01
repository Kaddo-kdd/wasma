# ADR-015: Proveedores de Capacidades, Presupuestos Externos y Mocks Deterministas

- **Estado:** Aceptado (`PLAN-003` M1 — `EP-017` / `INI-034`..`INI-036` / `WI-026`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `EP-017`
- **Relacionado con:** `ADR-004`, `ADR-005`, `ADR-013`, `ADR-014`

---

## 1. Contexto

El fuel de Wasmtime contabiliza exclusivamente instrucciones WebAssembly ejecutadas por el guest. Las operaciones externas (filesystem, HTTP saliente, relojes, servicios externos) consumen tiempo de pared, ancho de banda, buffers de memoria del host y handles del sistema operativo que el fuel no controla directamente (`ADR-013`).

## 2. Decisión

Se implementa en `crates/runtime/src/capabilities.rs` una capa extensible de capacidades del host con tres pilares:

1. **Registro de proveedores (`CapabilityProvider` + `CapabilityRegistry`):**
   - Cada proveedor implementa una interfaz WIT concreta (ej. `wasi:filesystem/types@0.2.0` o `wasi:http/outgoing-handler@0.2.0`).
   - Toda invocación pasa obligatoriamente por la política efectiva `Requested ∩ Granted` (`ApplicationManifest::effective_policy(&HostPolicy)`). Si la interfaz u operación no está autorizada, falla explícitamente con `CapabilityError::Denied` antes de tocar al proveedor.
2. **Gobernanza de recursos externos (`CapabilityBudget` + `CapabilityMeter`):**
   - Presupuesto independiente del fuel derivable de `ApplicationLimits`: `timeout_ms`, `max_external_calls`, `max_input_bytes`, `max_output_bytes`, `max_open_handles` y `max_concurrency`.
   - Toda cuota agotada detiene la operación con un error tipado (`CallQuotaExceeded`, `InputSizeExceeded`, `OutputSizeExceeded`, `TimeoutExceeded`, `HandleLimitExceeded`, `ConcurrencyLimitExceeded`).
   - Los handles adquiridos mediante `CapabilityMeter::acquire_handle` se liberan al concluir la invocación (respetando `ADR-005`).
3. **Pruebas deterministas (`MockCapabilityProvider` + `CapabilityExpectation`):**
   - Permite inyectar respuestas stub o fallos externos controlados (timeouts, errores de red/I/O) sin acceder a red ni disco real, y verificar declarativamente orden, interfaz, operación y conteo de llamadas externas.

## 3. Consecuencias

- Las iniciativas `M2` (WASI CLI / filesystem) y `M3` (WASI HTTP saliente) se conectan directamente sobre `CapabilityRegistry` y `CapabilityMeter` sin duplicar controles de seguridad ni cuotas.
- Ninguna suite de pruebas requiere conectividad real ni estado compartido entre casos.
