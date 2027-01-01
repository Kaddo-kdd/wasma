# Minimal multi-stage container for deploying a Wasma HTTP API on AWS App Runner / ECS Fargate.
# Uses the official signed Wasma Linux x86_64 release binary (no Rust toolchain required at runtime).

FROM debian:bookworm-slim AS builder

ARG WASMA_VERSION=v0.5.2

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
