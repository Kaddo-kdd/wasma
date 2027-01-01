---
type: feature
id: WI-030
title: Production-Ready `wasma serve` for Containerized Cloud & AWS Deployment
status: completed
completed_at: '2027-01-01'
work_type: feature
knowledge_level: K2
created_at: '2027-01-01'
source:
  type: chat
  imported_at: '2027-01-01'
  source_format: markdown
  source_hash: 4f5ce659703d5e95007eddaa649a60e2121c3c05f9812ae94dd559b8c5022ddf
  inferred: false
generated_by: kaddo-admin
affected_modules:
  - crates/cli
  - crates/runtime
  - examples/aws-container-api
  - website
summary: >-
  En Wasma `v0.5.1`, `wasma serve` permite servir componentes WebAssembly y
  manifiestos `wasma.app.yaml` sobre HTTP/1.1 con aislamiento por solicitud
  (`Store` efímero) y límites de `fuel`, memoria y tamaño de payload.
telemetry_work_item_id: 23891951-f691-4b5e-a52c-9fcd54183398
original_snapshot:
  title: Production-Ready `wasma serve` for Containerized Cloud & AWS Deployment
  description: >-
    En Wasma `v0.5.1`, `wasma serve` permite servir componentes WebAssembly y
    manifiestos `wasma.app.yaml` sobre HTTP/1.1 con aislamiento por solicitud
    (`Store` efímero) y límites de `fuel`, memoria y tamaño de payload.
ready_at: '2027-01-01'
---

# Production-Ready `wasma serve` for Containerized Cloud & AWS Deployment

## 1. Contexto

En Wasma `v0.5.1`, `wasma serve` permite servir componentes WebAssembly y manifiestos `wasma.app.yaml` sobre HTTP/1.1 con aislamiento por solicitud (`Store` efímero) y límites de `fuel`, memoria y tamaño de payload.

Sin embargo, la implementación actual en `crates/cli/src/commands/serve.rs` utiliza un bucle secuencial de `TcpListener` (una conexión a la vez por proceso), no expone un endpoint de salud/readiness (`/healthz`) para balanceadores de carga, no gestiona apagado elegante (`SIGTERM`/`SIGINT`), no emite logs estructurados por solicitud ni provee un ejemplo reproducible de despliegue en contenedor para **AWS App Runner / ECS Fargate / Lambda Web Adapter**.

## 2. Objetivo

Habilitar `wasma serve` para operar de forma confiable detrás de balanceadores de carga y plataformas de contenedores en AWS (App Runner, ECS Fargate, EKS o Lambda Web Adapter), manteniendo el aislamiento estricto de `Store` efímero por solicitud, las cuotas de recursos y la simplicidad sin código Rust adicional, acompañado de un ejemplo reproducible y su documentación en `wasma.org`.

## 3. Alcance técnico

### 3.1. Concurrencia acotada y timeouts HTTP en `wasma serve`
- Reemplazar el loop secuencial de `crates/cli/src/commands/serve.rs` por un pool acotado de workers (respetando `limits.max_concurrency` de `wasma.app.yaml` o `--max-concurrency`, reutilizando la política de backpressure de `wasma-runtime` / `ADR-005`).
- Mantener **un `Store` efímero fresco por solicitud** (cero reutilización cruzada de estado entre peticiones).
- Configurar timeouts de lectura/escritura de socket (`read_timeout` / `write_timeout`) para evitar ataques *slowloris* y conexiones colgadas.
- Responder `503 Service Unavailable` (`E_CONCURRENCY_LIMIT_EXCEEDED`) cuando la cola de concurrencia acotada esté saturada.

### 3.2. Readiness/Liveness Probes y Apagado Elegante (Graceful Shutdown)
- Exponer `GET /healthz` (y opcionalmente `GET /readyz`) en el host HTTP respondiendo `200 OK` JSON (`{"status":"ok","component":"<name>"}`) sin consumir `fuel` ni instanciar código guest, requerido por **AWS ALB**, **App Runner** y **ECS**.
- Manejar señales `SIGTERM` / `SIGINT` para dejar de aceptar nuevas conexiones, drenar las solicitudes en curso dentro de un plazo acotado y salir con código `0`.

### 3.3. Observabilidad estructurada y cabeceras estándar
- Emitir logs estructurados JSON por solicitud en `stderr` (`timestamp`, `method`, `path`, `status`, `duration_ms`, `fuel_consumed`, `request_id` correlacionado desde `X-Request-Id` si existe).
- Soportar lectura de `PORT` desde variable de entorno cuando no se especifique `--bind` (convención estándar de **AWS App Runner** y contenedores cloud), manteniendo `127.0.0.1:8080` por defecto en local y permitiendo `--bind 0.0.0.0:$PORT`.
- Permitir declarar rutas HTTP directamente en `wasma.app.yaml` (sección opcional `routes` bajo `http` o mantener compatibilidad con `--route`), sin romper `manifest_version: "1.0"`.

### 3.4. Ejemplo reproducible de despliegue en AWS y documentación
- Crear el ejemplo reproducible `examples/aws-container-api/` con:
  - `wasma.app.yaml`, `component.json`, `tests/suite.yaml`.
  - `Dockerfile` multi-etapa mínimo (usando el binario oficial de Wasma con verificación SHA-256).
  - Plantilla mínima de configuración para **AWS App Runner** (`apprunner.yaml` o guía CLI) y notas para **ECS Fargate** y **AWS Lambda Web Adapter**.
  - Script/test de humo local que levanta el contenedor o `wasma serve`, verifica `GET /healthz`, prueba concurrencia y valida respuestas `200`/`400`/`404`/`503`.
- Publicar la guía paso a paso en el portal de documentación (`website/src/content/docs/docs/examples/aws-container.md`) enlazada desde el menú lateral y desde `/docs/examples/http-api/`, explicando claramente cuándo elegir **`wasma serve` en contenedor (App Runner / Fargate)** frente a **`wasma-runtime` embebido en AWS Lambda** (`/docs/examples/aws-lambda/`).

## 4. Criterios de aceptación

| ID | Criterio |
| --- | --- |
| AC-01 | `wasma serve` atiende solicitudes concurrentes respetando `max_concurrency` con aislamiento de `Store` efímero por petición y devuelve `503` bajo saturación. |
| AC-02 | `GET /healthz` responde `200 OK` JSON sin instanciar el componente WASM ni consumir `fuel`. |
| AC-03 | `wasma serve` aplica timeouts de lectura/escritura en sockets HTTP para mitigar conexiones lentas o colgadas. |
| AC-04 | `SIGTERM`/`SIGINT` ejecuta apagado elegante drenando solicitudes en curso y finalizando limpiamente. |
| AC-05 | Cada solicitud emite un log estructurado JSON con `method`, `path`, `status`, `duration_ms`, `fuel_consumed` y `request_id`. |
| AC-06 | Existen pruebas unitarias y de integración (concurrencia, `/healthz`, timeouts, backpressure `503`, aislamiento entre solicitudes) pasando en `cargo test` y `cargo clippy --workspace --all-targets -- -D warnings`. |
| AC-07 | Existe el ejemplo reproducible `examples/aws-container-api/` con `Dockerfile` verificado y guía paso a paso publicada en `website/src/content/docs/docs/examples/aws-container.md`. |
| AC-08 | Se preserva 100% la compatibilidad con el comportamiento existente de `wasma serve` y `wasma.app.yaml` (`v1.0`). |

## 5. Fuera de alcance

- Terminación TLS/HTTPS nativa dentro de `wasma serve` (se delega a ALB / App Runner / API Gateway / reverse proxy).
- Autenticación JWT/OAuth integrada en el servidor HTTP.
- Despliegue automático hacia cuentas AWS reales desde CI.

## 6. Diseño de implementación refinado

- **`crates/cli/src/commands/serve.rs` y `crates/cli/src/cli.rs`:**
  - Añadir flags `--max-concurrency` (default desde `wasma.app.yaml` `limits.max_concurrency` o `4`), `--socket-timeout-ms` (default `5000`) y lectura de `PORT` cuando `--bind` no se especifica explícitamente.
  - Pool de concurrencia acotada usando `Arc<HttpAppHost>`, `AtomicUsize` (permisos en vuelo con rechazo inmediato `503 Service Unavailable` / `E_CONCURRENCY_LIMIT_EXCEEDED` al superar `max_concurrency`) y `std::thread::spawn` por conexión aceptada (sin `unsafe`, preservando `Store` efímero por solicitud).
  - `GET /healthz` y `GET /readyz` atendidos en el host antes del enrutador WASM (`200 OK` JSON con `status: "ok"`, `component`, `in_flight`, `max_concurrency`, `0` fuel consumido).
  - `TcpStream::set_read_timeout` y `set_write_timeout` configurados por conexión.
  - Apagado elegante (`SIGTERM` / `SIGINT` vía `tokio::signal` en un hilo dedicado de señal que activa `Arc<AtomicBool>` con bucle `accept` no bloqueante y drenado acotado de `in_flight` hasta `0`).
  - Logs JSON estructurados en `stderr` por cada solicitud (`timestamp_ms`, `request_id`, `method`, `path`, `status`, `duration_ms`, `fuel_consumed`).
- **`examples/aws-container-api/`:** proyecto completo con `wasma.app.yaml`, `component.json`, `tests/suite.yaml`, `Dockerfile`, `apprunner.yaml` y `README.md`.
- **`website/src/content/docs/docs/examples/aws-container.md` + `website/astro.config.mjs`:** guía paso a paso de despliegue en AWS App Runner / ECS Fargate / Lambda Web Adapter comparada con AWS Lambda embebido.

## 7. Evidencia de verificación (Cierre)

- `cargo test -p wasma-cli --test serve_cloud_readiness_test`: **1/1** (`GET /healthz`, 3 solicitudes concurrentes `POST /discount`, `PORT`, `X-Request-Id`, logs JSON estructurados y drenado elegante).
- `cargo test -p wasma-cli --lib serve`: **2/2** (`try_acquire_slot` backpressure + `resolve_bind_addr`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **0 warnings**.
- `website/scripts/checks.test.mjs`: **14/14** aprobados.

## 8. Reconciliación operativa (`ADR-020`, 2027-01-01)

`WI-030` se preserva en estado histórico `completed` por su entrega incremental sobre la modalidad **Function-based HTTP** (`max_concurrency` en vuelo, `socket_timeout_ms`, `/healthz`/`/readyz`, `PORT`, `X-Request-Id`, logs JSON, listener de señales y ejemplo `examples/aws-container-api/`).

La auditoría de endurecimiento operativo (`ADR-020`) identificó brechas pendientes para declarar operación productiva validada: creación no acotada de hilos en `accept()`, parser HTTP/1.1 manual sin límites de headers/request-line, precedencia de flags CLI que puede debilitar límites del manifiesto, `/readyz` no independiente de `/healthz`, ausencia de pruebas con señales OS reales, validación SHA-256 al arranque, pruebas de carga/soak y smoke test sobre imagen Docker real. Estas brechas se gestionan en `WI-034` (`INI-043`) y `WI-037` (`INI-043`).
