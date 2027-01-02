---
type: adr
id: ADR-024
title: Perfil Estricto de Integridad Productiva, Probes de Ciclo de Vida y Observabilidad Sanitizada
status: accepted
date: '2027-01-02'
work_items:
  - WI-041
initiatives:
  - INI-043
related_adrs:
  - ADR-004
  - ADR-006
  - ADR-020
  - ADR-022
---

# ADR-024 — Perfil Estricto de Integridad Productiva, Probes de Ciclo de Vida y Observabilidad Sanitizada

## Contexto

`WI-034` incorporó verificación SHA-256 al arranque en `wasma serve` cuando existía un archivo `.integrity.json` adyacente, además de `/healthz` y `/readyz`. Sin embargo, la revisión técnica (`WI-041`) identificó brechas operativas para producción:
1. Si faltaba `.integrity.json`, `wasma serve` arrancaba sin error (perfil permisivo por defecto).
2. Solo se verificaba el artefacto de entrypoint, no todos los componentes declarados en el manifiesto e `.integrity.json`.
3. Faltaba una separación formal de `/startupz`, un perfil `--strict` que rechazase banderas inseguras (como `--allow-private-outbound`) y soporte opcional de firma criptográfica Minisign diferenciando integridad (SHA-256) frente a autenticidad de origen (firma).
4. Al iniciar el apagado (`SIGTERM`/`SIGINT`), el bucle de aceptación dejaba de responder a `/readyz` en nuevas conexiones en lugar de devolver `503 draining` durante la ventana de drenaje.
5. Los logs JSON no sanitizaban parámetros sensibles en query strings ni exponían un endpoint de métricas estructuradas.

## Decisión

1. **Perfil estricto de producción (`wasma serve --strict`):**
   - Exige que exista y sea válido `<app>.integrity.json` (o `sha256` explícito en el manifiesto para un `.wasm` individual); rechaza manifiestos ausentes, corruptos o incompletos (`E_STRICT_INTEGRITY_REQUIRED`, `E_INTEGRITY_MANIFEST_INVALID`).
   - Verifica los hashes SHA-256 de **todos** los componentes y artefactos referenciados en el manifiesto e `.integrity.json` antes de habilitar `/startupz` y `/readyz`.
   - Evita ventanas TOCTOU cargando el componente en `Engine` / `WasiHttpHost` desde el mismo buffer `Vec<u8>` ya verificado en memoria.
   - Rechaza `--allow-private-outbound` cuando `--strict` está activo.
   - Soporta verificación opcional de autenticidad criptográfica mediante `--signature <path>` y `--public-key <key>` (Minisign, reutilizando `wasma_runtime::verify_minisign_signature`), diferenciando explícitamente **integridad** (SHA-256) de **autenticidad de origen** (firma).
2. **Separación formal de probes y drenaje ante señales reales:**
   - `/healthz` (liveness): `200 OK` mientras el proceso esté vivo.
   - `/startupz` (startup): `503` durante inicialización, `200 OK` tras verificar integridad y cargar el runtime.
   - `/readyz` (readiness): `200 OK` cuando `startup_complete && !shutting_down`, y `503 Service Unavailable` (`status: "draining"`) inmediatamente al recibir `SIGTERM`/`SIGINT` o iniciar drenaje.
   - Durante la ventana de drenaje (`--shutdown-grace-ms`, default `10_000`), el servidor rechaza nuevas solicitudes de negocio con `503 E_SERVER_DRAINING` mientras responde a `/healthz` y `/readyz`, espera a que drenen las solicitudes en vuelo y cancela las remanentes al vencer el deadline.
3. **Observabilidad estructurada y sanitizada:**
   - Cada log de acceso incluye `request_id`, `invocation_id`, `method`, `path` (con valores de query sensibles como `token`, `key`, `secret`, `password`, `api_key` redactados como `[REDACTED]`), `status`, `duration_ms` y `fuel_consumed`, sin registrar jamás cabeceras sensibles (`Authorization`, `Proxy-Authorization`, `Cookie`, `X-Api-Key`).
   - Se expone `/metrics` en formato JSON con contadores atómicos (`requests_total`, `requests_active`, `requests_rejected`, `requests_timeout`, `requests_error`, `fuel_consumed_total`, `latency_ms_max`, `uptime_ms`).

## Consecuencias

- **Positivas:** despliegue seguro en ECS/Fargate, App Runner y Kubernetes con probes independientes, garantía real contra artefactos alterados o incompletos y drenaje determinista ante `SIGTERM`.
- **Compatibilidad:** el modo por defecto sin `--strict` conserva compatibilidad total con flujos locales de desarrollo y pruebas existentes.
