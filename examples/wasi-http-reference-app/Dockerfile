# Minimal multi-stage container for the Wasma Native WASI HTTP Reference App (WI-037).
# Uses the official Wasma binary (or a pre-built local binary passed via build context)
# to verify, build, test, and serve the composed `wasi:http/incoming-handler@0.2.0` component.

FROM debian:bookworm-slim AS runtime

RUN useradd --system --create-home --uid 10001 wasma

COPY dist/ /app/dist/
COPY wasma.app.yaml /app/wasma.app.yaml
COPY wasma /usr/local/bin/wasma
RUN chmod 0755 /usr/local/bin/wasma

WORKDIR /app
USER wasma

ENV PORT=8080
EXPOSE 8080

HEALTHCHECK --interval=15s --timeout=3s --start-period=5s --retries=3 \
    CMD ["sh", "-c", "exec 3<>/dev/tcp/127.0.0.1/${PORT:-8080} && printf 'GET /healthz HTTP/1.1\\r\\nHost: localhost\\r\\nConnection: close\\r\\n\\r\\n' >&3 && head -n 1 <&3 | grep -q '200 OK'"]

ENTRYPOINT ["wasma", "serve", "wasma.app.yaml"]
