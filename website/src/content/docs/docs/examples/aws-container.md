---
title: API en contenedor AWS (App Runner / ECS)
description: Despliega una API HTTP de Wasma en AWS App Runner o ECS Fargate usando wasma serve con concurrencia acotada, /healthz, apagado elegante y logs JSON para CloudWatch.
---

Este ejemplo muestra cómo llevar una API HTTP construida con Wasma
(`wasma.app.yaml` + `wasma serve`) a **AWS App Runner**, **Amazon ECS Fargate**
o **AWS Lambda Web Adapter** dentro de un contenedor mínimo, **sin escribir
código Rust de servidor**.

El código completo reproducible está en
[`examples/aws-container-api/`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/aws-container-api).

## ¿Contenedor con `wasma serve` o AWS Lambda embebido?

| Criterio | `wasma serve` en contenedor (App Runner / ECS) | `wasma-runtime` embebido en [AWS Lambda](/docs/examples/aws-lambda/) |
| --- | --- | --- |
| **Código host requerido** | **Ninguno** — solo `wasma.app.yaml` + `component.json` + `Dockerfile`. | Crate Rust propio usando `lambda_runtime` + `wasma-runtime`. |
| **Modelo de tráfico** | Servicios HTTP continuos, latencia estable sin *cold starts* de Lambda, escalado horizontal por réplicas. | Tráfico esporádico o picos serverless con pago por invocación. |
| **Aislamiento y límites** | `Store` efímero por solicitud, `max_concurrency` (`503`), `fuel`, memoria, timeouts de socket y `/healthz`. | `Store` efímero por invocación Lambda, `fuel`, memoria y `HostPolicy`. |
| **TLS y autenticación** | Delegado a **AWS App Runner**, **ALB** o **API Gateway**. | Delegado a **API Gateway** o **Lambda Function URL**. |

---

## 1. Capacidades cloud de `wasma serve`

`wasma serve` incluye todo lo necesario para correr detrás de un balanceador de
carga de AWS:

- **Concurrencia acotada (`--max-concurrency` / `limits.max_concurrency`):**
  atiende solicitudes en paralelo con un `Store` efímero por petición y devuelve
  `503 Service Unavailable` (`E_CONCURRENCY_LIMIT_EXCEEDED`) si la cuota de
  concurrencia se satura.
- **Health check nativo (`GET /healthz` y `GET /readyz`):** responde `200 OK`
  JSON (`{"status":"ok","component":"...","in_flight":0,"max_concurrency":16}`)
  sin instanciar el `.wasm` ni consumir `fuel`.
- **Timeouts de socket (`--socket-timeout-ms`, por defecto `5000` ms):** protege
  contra conexiones lentas o colgadas (*slowloris*).
- **Variable `PORT` automática:** si no pasas `--bind` y existe `PORT` en el
  entorno (estándar en App Runner / ECS), escucha automáticamente en
  `0.0.0.0:$PORT`.
- **Apagado elegante (`SIGTERM` / `SIGINT`):** deja de aceptar conexiones nuevas
  y drena las solicitudes en curso antes de salir con código `0`.
- **Logs estructurados JSON en `stderr`:** cada solicitud emite `timestamp_ms`,
  `request_id` (correlacionado con `X-Request-Id`), `method`, `path`, `status`,
  `duration_ms` y `fuel_consumed`, listos para **Amazon CloudWatch Logs**.

---

## 2. Construir y probar localmente con Docker

El archivo [`examples/aws-container-api/Dockerfile`](https://github.com/Kaddo-kdd/wasma/blob/main/examples/aws-container-api/Dockerfile) multi-etapa ejecuta un flujo *fail-closed* durante el build:

```dockerfile
# Minimal multi-stage container for deploying a Wasma HTTP API on AWS App Runner / ECS Fargate.
# Uses the official signed Wasma Linux x86_64 release binary (no Rust toolchain required at runtime).

FROM debian:bookworm-slim AS builder

ARG WASMA_VERSION=v0.6.1

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

# Download official Wasma portable binary and verify SHA-256 checksum
RUN mkdir -p /tmp/wasma-dl && cd /tmp/wasma-dl \
    && curl -fsSLO "https://github.com/Kaddo-kdd/wasma/releases/download/${WASMA_VERSION}/wasma-${WASMA_VERSION}-x86_64-unknown-linux-gnu.tar.gz" \
    && curl -fsSLO "https://github.com/Kaddo-kdd/wasma/releases/download/${WASMA_VERSION}/SHA256SUMS" \
    && sha256sum --check --ignore-missing SHA256SUMS \
    && tar -xzf "wasma-${WASMA_VERSION}-x86_64-unknown-linux-gnu.tar.gz" \
    && install -m 0755 wasma /usr/local/bin/wasma \
    && rm -rf /tmp/wasma-dl

WORKDIR /src
COPY wasma.app.yaml component.json ./
COPY tests ./tests

# Verify, build, and run acceptance tests at container build time (fail-closed)
RUN wasma verify wasma.app.yaml \
    && wasma build wasma.app.yaml --output /app/dist \
    && wasma test --component /app/dist/app.wasm --suite tests/suite.yaml

FROM debian:bookworm-slim AS runtime

RUN useradd --system --create-home --uid 10001 wasma
COPY --from=builder /usr/local/bin/wasma /usr/local/bin/wasma
COPY --from=builder /src/wasma.app.yaml /app/wasma.app.yaml
COPY --from=builder /app/dist /app/dist

WORKDIR /app
USER wasma

ENV PORT=8080
EXPOSE 8080

HEALTHCHECK --interval=15s --timeout=3s --start-period=5s --retries=3 \
    CMD ["sh", "-c", "exec 3<>/dev/tcp/127.0.0.1/${PORT:-8080} && printf 'GET /healthz HTTP/1.1\\r\\nHost: localhost\\r\\nConnection: close\\r\\n\\r\\n' >&3 && head -n 1 <&3 | grep -q '200 OK'"]

# Reads PORT from environment (0.0.0.0:$PORT), applies manifest limits (fuel, memory, max_concurrency),
# exposes GET /healthz, emits structured JSON logs on stderr, and drains gracefully on SIGTERM.
ENTRYPOINT ["wasma", "serve", "wasma.app.yaml", "--route", "POST:/discount=compute_discount"]
```

Durante `docker build`:

1. Descarga el binario oficial de Wasma para Linux `x86_64` y **verifica su hash SHA-256** contra `SHA256SUMS`.
2. Ejecuta `wasma verify wasma.app.yaml`, `wasma build wasma.app.yaml --output /app/dist` y `wasma test`. Si alguna prueba falla, la imagen no se construye.
3. Copia únicamente el binario `wasma`, `wasma.app.yaml` y `/app/dist/` a una imagen final sin privilegios (`USER wasma`).

Desde `examples/aws-container-api/`:

```sh
docker build -t wasma-aws-discount-api .
docker run --rm -p 8080:8080 wasma-aws-discount-api
```

### Verificar health check y endpoint de negocio

```bash
# Readiness probe (como lo consulta AWS App Runner / ALB)
curl -s http://127.0.0.1:8080/healthz
# -> {"component":"aws-discount-api","in_flight":0,"max_concurrency":16,"status":"ok"}

# Invocación de regla de negocio
curl -s -X POST http://127.0.0.1:8080/discount \
  -H "Content-Type: application/json" \
  -H "X-Request-Id: demo-001" \
  -d "[2000, 5]"
# -> {"fuel_consumed":15,"result":1995}
```

---

## 3. Desplegar en AWS App Runner (vía Amazon ECR)

1. **Publica la imagen en Amazon ECR:**

```sh
aws ecr get-login-password --region us-east-1 \
  | docker login --username AWS --password-stdin <ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com

docker tag wasma-aws-discount-api:latest <ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com/wasma-discount-api:latest
docker push <ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com/wasma-discount-api:latest
```

2. **Crea el servicio en AWS App Runner:**
   - **Imagen:** `<ACCOUNT_ID>.dkr.ecr.us-east-1.amazonaws.com/wasma-discount-api:latest`
   - **Puerto:** `8080`
   - **Health Check:** protocolo `HTTP`, ruta `/healthz`
   - **Variable de entorno:** `PORT=8080`

App Runner provisiona automáticamente el certificado HTTPS, el balanceo de carga,
el autoescalado y el envío de los logs JSON de `stderr` a CloudWatch Logs.

## Referencias

- [Ejemplo: API HTTP local (`wasma serve`)](/docs/examples/http-api/)
- [Ejemplo: AWS Lambda con `wasma-runtime` embebido](/docs/examples/aws-lambda/)
- [Manifiesto de aplicación (`wasma.app.yaml`)](/docs/app-manifest/)
