---
type: feature
id: WI-028
title: WASI HTTP Runtime, SSRF Outbound Policy, Declarative HTTP Testing & wasma serve (EP-019)
knowledge_level: K2
status: completed
phase: now
initiative: INI-040
domains:
  - http
  - wasi
  - runtime
  - security
  - cli
code:
  - crates/runtime/src/http.rs
  - crates/runtime/tests/http_platform.rs
  - crates/cli/src/commands/serve.rs
  - crates/cli/tests/http_serve_cli.rs
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-003
source_initiative: INI-040
affected_modules:
  - crates/runtime
  - crates/cli
---

# WI-028 — WASI HTTP Runtime, SSRF Outbound Policy, Declarative HTTP Testing & `wasma serve` (`EP-019`)

> Consolidates `INI-040`, `INI-041`, `INI-042`, `INI-043` (`PLAN-003` M3 / `EP-019`).

## Acceptance Criteria

- [x] **AC-01 (`INI-040`/`041`):** `HttpMethod`, `HttpRequest`, `HttpResponse`, `HttpRouter`, `HttpAppHost` (Store efímero por solicitud con límites de fuel/memoria/payload) y comando público `wasma serve <target> [--bind] [--route] [--fuel] [--max-requests]`.
- [x] **AC-02 (`INI-042` — SSRF & Outbound Policy):** `OutgoingHttpPolicy` deny-by-default con allowlist explícita de destinos/esquemas/métodos/headers y bloqueo incondicional por defecto de loopback, RFC1918, ULA/link-local IPv6 y metadatos cloud (`169.254.169.254`), integrado en `MockHttpProvider`.
- [x] **AC-03 (`INI-043` — Pruebas declarativas):** `HttpTestCase` y `run_http_test_suite` sin sockets reales, validando status `200`/`400`/`404`/`413` y contenido de respuesta.
- [x] **AC-04 (Pruebas y calidad):** `http_platform` (3/3), `http_serve_cli` (1/1 TCP E2E real) y `cargo clippy --workspace --all-targets -- -D warnings` en verde.

## Reconciliación arquitectónica (`ADR-020`, 2027-01-01)

`WI-028` se preserva en estado histórico `completed` como evidencia de la línea base **Function-based HTTP** (`HttpAppHost`, `HttpRouter`, `wasma serve`), `OutgoingHttpPolicy` sintáctica, `MockHttpProvider` offline y `run_http_test_suite`.

La auditoría contra `ADR-013` y `PLAN-003` M3 confirmó que `WI-028` **no** completó `wasmtime-wasi-http`, `wasi:http/incoming-handler`, `wasi:http/outgoing-handler` real con DNS/redirecciones, generación de adaptadores WASI HTTP ni interoperabilidad multi-host. En consecuencia, `EP-019` e `INI-040`..`INI-043` fueron reconciliadas a `in-progress` y las brechas pendientes se materializaron en `WI-031`..`WI-037` (ver `ADR-020`).
