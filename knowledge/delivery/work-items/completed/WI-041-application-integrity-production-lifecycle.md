---
type: feature
id: WI-041
title: Application Integrity & Production Lifecycle Hardening
status: completed
work_type: feature
priority: P1
increment: Incremento 2 — Application Expressiveness & Production Readiness
knowledge_level: K3
initiative: INI-043
epic: EP-023
plan: PLAN-003
milestone: M7
depends_on:
  - WI-034
  - WI-039
related_adrs:
  - ADR-004
  - ADR-005
  - ADR-006
  - ADR-013
  - ADR-020
  - ADR-024
domains:
  - security
  - operations
  - cli
  - runtime
affected_modules:
  - crates/cli
  - crates/runtime
  - examples
  - website
created_at: '2027-01-02'
ready_at: '2027-01-02'
completed_at: '2027-01-02'
---

# WI-041 — Application Integrity & Production Lifecycle Hardening

## Objetivo

Consolidar un perfil estricto de ejecución orientado a producción (`--strict` / perfil productivo) con garantías explícitas de integridad de todos los artefactos, separación formal de probes de ciclo de vida, apagado controlado ante señales reales y observabilidad sanitizada.

## Alcance

### Integridad y procedencia (`ADR-024`)
- Definir un perfil estricto de ejecución para producción que verifique los hashes SHA-256 de **todos** los componentes necesarios antes de aceptar tráfico y rechace manifiestos de integridad ausentes, incompletos o inconsistentes.
- Evitar TOCTOU o ejecución accidental de artefactos distintos a los verificados (cargar en memoria desde el mismo buffer verificado).
- Evaluar integración con la verificación de firma Minisign existente en Wasma, diferenciando explícitamente **integridad** (SHA-256) frente a **autenticidad de origen** (firma).

### Ciclo de vida operativo
- Separar formalmente **liveness** (`/healthz`), **readiness** (`/readyz`) y **startup** (`/startupz` o contrato documentado).
- Bloquear nuevas solicitudes durante apagado, ejecutar graceful shutdown ante `SIGTERM` y `SIGINT` reales, drenar solicitudes en vuelo y cancelar las remanentes al superar el deadline de apagado.

### Observabilidad y despliegue en contenedores
- Logs JSON estructurados con `request_id`/`invocation_id`, métricas de latencia, solicitudes activas, solicitudes rechazadas, fuel consumido, errores/timeouts y eventos de políticas de seguridad, con exclusión o sanitización de información sensible (`Authorization`, tokens, credenciales).
- Dockerfiles reproducibles sin privilegios (`USER wasma`), health checks y smoke tests de arranque, ejecución y terminación compatibles con ECS, Fargate, App Runner y Kubernetes (documentados estrictamente dentro de las capacidades demostradas).

## Criterios de aceptación

- [x] **AC-01:** El perfil estricto (`--strict`) rechaza artefactos alterados (`crates/cli/tests/wi041_strict_integrity_lifecycle_test.rs`: `E_INTEGRITY_MISMATCH`).
- [x] **AC-02:** El perfil estricto rechaza manifiestos de integridad ausentes o inválidos (`E_STRICT_INTEGRITY_REQUIRED`, `E_INTEGRITY_MANIFEST_INVALID`).
- [x] **AC-03:** Las verificaciones cubren todos los artefactos ejecutados/listados por la aplicación (verifica `dist/app.wasm` hermano incluso al servir `.wasi-http.wasm`, sin TOCTOU).
- [x] **AC-04:** Señales `SIGTERM`/`SIGINT` activan el proceso de apagado controlado (`wait_for_shutdown_signal` en `crates/cli/src/commands/serve.rs`).
- [x] **AC-05:** Las solicitudes existentes se finalizan o cancelan dentro del deadline establecido (`--shutdown-grace-ms` + abort de tareas remanentes).
- [x] **AC-06:** Se verifica la separación formal de `/healthz`, `/startupz` y `/readyz` (`503 draining` y `E_SERVER_DRAINING` durante apagado).
- [x] **AC-07:** Los contenedores mantienen ejecución sin privilegios (`USER wasma`), `HEALTHCHECK` y smoke tests reproducibles (`examples/aws-container-api/Dockerfile`).
- [x] **AC-08:** Logs y `/metrics` permiten identificar causas de errores y saturación sin exponer datos sensibles (`token=[REDACTED]`, `request_id`, `invocation_id` verificados en `wi041_strict_integrity_lifecycle_test.rs`).
- [x] **AC-09:** Las configuraciones de producción están documentadas (`ADR-024`, `website/src/content/docs/docs/cli.md`, `website/src/content/docs/docs/security.md`).
- [x] **AC-10:** Se preservan las garantías de aislamiento y seguridad (`--strict` prohíbe `--allow-private-outbound` con `E_STRICT_POLICY_VIOLATION`).

## Estrategia de validación

- Pruebas negativas del perfil estricto (hash alterado, `.integrity.json` ausente/corrupto, componente secundario alterado), prueba real de `SIGTERM` en Unix/CI con solicitud in-flight y verificación de `/readyz -> 503`, verificación de sanitización de logs y smoke test real de contenedor Docker en CI.

## Restricción

Los despliegues reales en infraestructura cloud requieren autorización humana explícita; la documentación o existencia de un `Dockerfile` no se consideran evidencia de despliegue exitoso.
