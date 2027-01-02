---
title: Seguridad
description: Permisos explícitos, fuel, memoria e integridad antes de ejecutar un componente.
---

## Permisos explícitos

El acceso host está sujeto a políticas. Una interfaz importada no obtiene autorización
solo por aparecer en el componente: el modelo combina lo solicitado y lo concedido.
Imports no autorizados deben fallar antes de ejecutar el guest.

La garantía es concreta al alcance implementado, no una certificación de seguridad de
cualquier artefacto externo. El ejemplo `identity` no necesita imports host.

## Fuel y presupuestos complementarios

`--fuel` limita exclusivamente instrucciones abstractas ejecutadas por el guest dentro de la VM. **No controla tiempo real (wall-clock), operaciones de red salientes, memoria host ni tamaño de payloads.** Agotar el presupuesto produce un error determinista, no una salida de éxito parcial.

Para proteger al host de forma completa, Wasma aplica presupuestos independientes y complementarios al `fuel` (`ADR-022`):

| Recurso | Mecanismo de control | Efecto al exceder |
| --- | --- | --- |
| Cómputo guest | `--fuel` / `limits.fuel` | Trap determinista `FuelExhausted` |
| Memoria lineal y tablas | `--max-memory-bytes`, `--max-table-elements` | Fallo de asignación en el `Store` |
| Tiempo total y operaciones bloqueadas | `--socket-timeout-ms` / `limits.timeout_ms` + `engine.increment_epoch()` + `AbortOnDrop` | Cancelación efectiva (`504`), sin tareas Tokio huérfanas |
| Payloads en streaming (entrada/salida) | `--max-request-bytes`, `--max-output-bytes` / `limits.max_output_bytes` (`http_body_util::Limited`) | Rechazo en streaming (`413` / `502`) sin buffering completo |
| Llamadas externas salientes | `--max-external-calls`, `CapabilityBudget` acumulado (llamadas, bytes entrada/salida, tiempo y concurrencia) | Rechazo antes de abrir nuevas conexiones |
| Concurrencia de servidor | `--max-concurrency` (semáforos RAII en `accept()` y ejecución) | Backpressure `503` y liberación garantizada al cancelar |

## Memoria

`--max-memory-bytes` limita memoria lineal guest y `--max-table-elements` limita tablas.
**No equivalen a un límite de RSS de todo el proceso host.** La compilación, el motor
y otros recursos host tienen costes separados.

Omitir cuotas es útil para desarrollo, pero no constituye una configuración recomendada
para código no confiable. La política de despliegue debe elegir presupuestos adecuados
y observar los errores de agotamiento.

## Integridad y procedencia

`run --verify` admite el hash esperado o un manifiesto, y verificación de firma Minisign
con clave pública según las opciones de la CLI. Obtén hash y clave por un canal confiable.
Un hash copiado del mismo artefacto no autentica su origen; una firma válida tampoco
demuestra que su comportamiento sea seguro.

`verify identity.json` verifica el IR. Es una operación distinta de verificar un
binario firmado antes de ejecutarlo.

## Aislamiento

El Store efímero por invocación evita conservar estado guest entre llamadas.
Consulta [runtime](/docs/runtime/) y no extrapoles esta regla a garantías de sistema
operativo, procesos host o servicios externos no cubiertos.

## Seguridad de red y endurecimiento HTTP (`v0.6.1+`)

En aplicaciones HTTP (`wasma serve` y `WasiHttpHost`), Wasma aplica controles
adicionales en la frontera del host:

- **HTTP y HTTPS saliente *deny-by-default* con TLS verificado y guards SSRF (`wasi:http/outgoing-handler@0.2.0`, `ADR-021`):**
  toda solicitud saliente se rechaza antes de abrir sockets salvo intersección explícita `Requested ∩ Granted` entre `wasma.app.yaml` y los flags del operador (`--allow-http-host`, `--allow-http-scheme`, `--allow-http-method`, `--max-external-calls`). El transporte utiliza `hyper` 1.x + `tokio-rustls` (`webpki-roots` y opcionalmente `--tls-ca-cert`) con validación estricta de certificados TLS y SNI/hostname, IP pinning post-DNS contra *DNS rebinding*, bloqueo de redes privadas RFC1918, *loopback*, *link-local* y metadatos cloud (`169.254.169.254`), framing HTTP/1.1 completo (`Content-Length`, `Transfer-Encoding: chunked`, `204` sin cuerpo) y stripping automático de `Authorization`, `Proxy-Authorization` y `Cookie` en redirecciones *cross-origin*.
- **Precedencia `strictest-wins` (`min(manifest, flag)`):** en `wasma serve`,
  los flags CLI (`--fuel`, `--max-memory-bytes`, `--max-request-bytes`,
  `--max-output-bytes`, `--max-concurrency`, `--socket-timeout-ms`,
  `--max-external-calls`) pueden restringir aún más los
  límites declarados en `wasma.app.yaml`, pero **nunca debilitarlos**.
- **Perfil estricto de producción (`--strict`, `ADR-024`):** antes de abrir el
  puerto de escucha, `wasma serve --strict` exige un `.integrity.json` válido (o
  `--expected-sha256`), verifica el SHA-256 de **todos** los artefactos de la
  aplicación (evitando TOCTOU al cargar desde el mismo buffer verificado),
  prohíbe flags inseguros como `--allow-private-outbound` y admite verificación
  opcional de autenticidad criptográfica Minisign (`--signature` + `--public-key`).
- **Probes de ciclo de vida, drenaje y logs sanitizados:** separa `/healthz`
  (liveness), `/startupz` (startup), `/readyz` (`503 draining` al recibir
  `SIGTERM`/`SIGINT`) y `/metrics` (contadores JSON). Los logs JSON incluyen
  `request_id` e `invocation_id` y redactan automáticamente parámetros sensibles
  (`token`, `key`, `secret`, `password`) como `[REDACTED]`.
- **Conexiones acotadas desde `accept()`:** semáforos explícitos de conexiones
  y ejecuciones sobre `hyper` 1.x + `tokio` devuelven `503` bajo saturación sin
  creación ilimitada de hilos OS.

## Evidencia del proyecto

Las pruebas de [límites](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/tests/run_limits.rs),
[verificación](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/tests/run_verify.rs),
[endurecimiento HTTP (`WI-034`)](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/tests/serve_hardening_test.rs)
y [SSRF/DNS saliente (`WI-033`)](https://github.com/Kaddo-kdd/wasma/blob/main/crates/runtime/tests/wasi_http_outgoing_test.rs)
documentan los contratos verificados en CI.
