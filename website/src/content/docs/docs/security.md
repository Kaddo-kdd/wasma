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

## Fuel

`--fuel` limita trabajo abstracto ejecutado por la VM. No expresa segundos ni milisegundos.
El ejemplo usa `100000` como presupuesto; no se publica como consumo exacto.
Agotar el presupuesto produce un error, no una salida de éxito parcial.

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

- **HTTP saliente *deny-by-default* y guards SSRF (`wasi:http/outgoing-handler@0.2.0`):**
  toda solicitud saliente se rechaza salvo que el destino esté explícitamente
  autorizado en `OutgoingHttpPolicy`. Se bloquean por defecto redes privadas
  RFC1918, *loopback* (`127.0.0.0/8`, `::1`), *link-local*, endpoints de
  metadatos cloud (`169.254.169.254`), resolución DNS hacia IPs privadas
  (*DNS rebinding*) y redirecciones no autorizadas, junto con cuotas de
  `CapabilityBudget` (número de llamadas, tamaño y timeout).
- **Precedencia `strictest-wins` (`min(manifest, flag)`):** en `wasma serve`,
  los flags CLI (`--fuel`, `--max-memory-bytes`, `--max-request-bytes`,
  `--max-concurrency`, `--socket-timeout-ms`) pueden restringir aún más los
  límites declarados en `wasma.app.yaml`, pero **nunca debilitarlos**.
- **Verificación SHA-256 al arranque:** antes de abrir el puerto de escucha,
  `wasma serve` valida el digest SHA-256 del artefacto `.wasm` contra el
  manifiesto y `dist/<app>.integrity.json`, rechazando binarios alterados.
- **Conexiones acotadas desde `accept()`:** semáforos explícitos de conexiones
  y ejecuciones sobre `hyper` 1.x + `tokio` devuelven `503` bajo saturación sin
  creación ilimitada de hilos OS.

## Evidencia del proyecto

Las pruebas de [límites](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/tests/run_limits.rs),
[verificación](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/tests/run_verify.rs),
[endurecimiento HTTP (`WI-034`)](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/tests/serve_hardening_test.rs)
y [SSRF/DNS saliente (`WI-033`)](https://github.com/Kaddo-kdd/wasma/blob/main/crates/runtime/tests/wasi_http_outgoing_test.rs)
documentan los contratos verificados en CI.
