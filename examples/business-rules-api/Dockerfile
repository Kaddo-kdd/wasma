FROM debian:bookworm-slim AS runtime
ARG WASMA_VERSION=v0.6.1
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 wasma
WORKDIR /app
COPY wasma.app.yaml component.json ./
COPY tests ./tests
COPY dist ./dist
USER wasma
ENV PORT=8080
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=3s --start-period=5s --retries=3 \
    CMD ["sh", "-c", "exec 3<>/dev/tcp/127.0.0.1/${PORT:-8080} && printf 'GET /healthz HTTP/1.1\\r\\nHost: localhost\\r\\nConnection: close\\r\\n\\r\\n' >&3 && head -n 1 <&3 | grep -q '200 OK'"]
ENTRYPOINT ["wasma", "serve", "wasma.app.yaml", "--strict"]
