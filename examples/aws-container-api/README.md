# Wasma HTTP API in AWS Containers (App Runner / ECS Fargate)

Reproducible container example showing how to deploy a verified Wasma HTTP API
using `wasma serve` without writing any host Rust code.

## Included features (`WI-030`)

- **Fail-closed container build:** `Dockerfile` verifies the official Wasma
  release archive against `SHA256SUMS`, runs `wasma verify`, compiles
  `wasma.app.yaml` into `/app/dist/app.wasm`, and runs `wasma test` before
  producing the minimal non-root runtime image.
- **Bounded concurrency & isolation:** serves concurrent HTTP requests up to
  `limits.max_concurrency` (returning `503 Service Unavailable` when saturated),
  with a fresh ephemeral Wasmtime `Store` per request.
- **AWS load-balancer readiness:** exposes `GET /healthz` (`200 OK` JSON, zero
  fuel, no guest instantiation) and honors `PORT` (`0.0.0.0:$PORT`).
- **Graceful shutdown & JSON logs:** drains in-flight requests on `SIGTERM` and
  writes structured JSON access logs to `stderr` for CloudWatch Logs.

## Run locally with Docker

```sh
docker build -t wasma-aws-discount-api .
docker run --rm -p 8080:8080 wasma-aws-discount-api
```

Test readiness and business endpoint:

```sh
curl -s http://127.0.0.1:8080/healthz
curl -s -X POST http://127.0.0.1:8080/discount \
  -H "Content-Type: application/json" \
  -d "[2000, 5]"
# -> {"result":1995,"fuel_consumed":15}
```

## Deploy to AWS App Runner (ECR)

1. Push the image to Amazon ECR (`<ACCOUNT_ID>.dkr.ecr.<REGION>.amazonaws.com/wasma-discount-api:latest`).
2. Create an App Runner service pointing to that ECR image with:
   - Port: `8080`
   - Health check protocol: `HTTP`
   - Health check path: `/healthz`
3. App Runner terminates TLS automatically and routes HTTPS traffic directly to `wasma serve`.
