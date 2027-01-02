---
title: "Wasma v0.6.1: Native WASI HTTP Preview 2, servidor hyper+tokio endurecido y composición determinista HTTP/CLI"
description: "Wasma v0.6.1 cierra el roadmap técnico de PLAN-003 (EP-019 / ADR-020): soporte nativo wasi:http/incoming-handler y outgoing-handler con guards SSRF/DNS, servidor hyper+tokio con strictest-wins e integridad SHA-256, composición determinista offline de adaptadores HTTP/CLI e interoperabilidad verificada con wasmtime serve."
date: 2027-01-02
tags: [Wasma, Release, WASI-HTTP, Seguridad, Hyper, Interoperabilidad]
---

**Wasma v0.6.1** marca un hito clave del proyecto: cierra por completo **`EP-019`
(*HTTP Application Platform* / `ADR-020`, `WI-031`–`WI-037`)** y completa el
**100% del roadmap técnico** de `PLAN-001`, `PLAN-002` y `PLAN-003`.

> **Build with AI. Verify with contracts. Run without AI.**

![Diagrama de arquitectura de Wasma v0.6.1: Fase 1 de construcción con IA y Fase 2 determinista sin IA ejecutando en CLI, HTTP y Host embebido](/images/wasma-flow-diagram.jpg)

---

## 1. Native WASI HTTP Preview 2 entrante y saliente (`WI-031`–`WI-033`)

Hasta `v0.5.3`, `wasma serve` operaba únicamente en modo **Function-based HTTP**
(puente del host hacia funciones puras). En **`v0.6.1`**, Wasma incorpora soporte
nativo para el estándar **WASI HTTP Preview 2** (`wasmtime-wasi-http = "=29.0.1"`):

- **`wasi:http/incoming-handler@0.2.0` (`WasiHttpHost`):** `wasma serve` opera
  en modo dual (`--mode auto | function | wasi-http`), detectando
  automáticamente componentes nativos WASI HTTP y preservando el 100% de
  compatibilidad con aplicaciones Function-based HTTP.
- **`wasi:http/outgoing-handler@0.2.0` con defensa SSRF real:** toda llamada
  HTTP saliente permanece **denegada por defecto**. Al habilitar destinos
  autorizados, el host valida:
  - Bloqueo de redes privadas RFC1918, *loopback*, *link-local* y metadatos
    cloud (`169.254.169.254`).
  - Validación post-resolución DNS para mitigar *DNS rebinding*.
  - Control explícito de redirecciones y presupuestos de llamadas, tamaño y
    tiempo (`CapabilityBudget`).

---

## 2. Servidor `wasma serve` endurecido sobre `hyper` 1.x + `tokio` (`WI-034`)

El servidor HTTP embebido de `wasma serve` fue refactorizado por completo sobre
**`hyper` 1.x + `tokio`** sin código `unsafe`:

- **Concurrencia acotada desde `accept()`:** semáforos dedicados de conexiones
  (`2 × max_concurrency`) y ejecución (`max_concurrency`) que devuelven
  `503 Service Unavailable` bajo saturación, eliminando la creación ilimitada de
  hilos OS.
- **Validación estricta HTTP/1.1:** rechazo determinista `400` (malformado),
  `413` (body sobre `max_input_bytes`), `431` (headers excesivos) y timeouts.
- **Precedencia `strictest-wins` (`min(manifest, flag)`):** los flags CLI pueden
  restringir, pero **nunca debilitar** los límites declarados en
  `wasma.app.yaml`.
- **Probes independientes y drenaje elegante:** `GET /healthz` (liveness)
  separado de `GET /readyz` (que cambia a `503` al recibir `SIGTERM`/`SIGINT`
  mientras se drenan solicitudes en vuelo).
- **Verificación de integridad SHA-256 al arranque:** `wasma serve` rechaza
  artefactos `.wasm` alterados respecto a `dist/<app>.integrity.json` antes de
  abrir el puerto.

En el [baseline reproducible de carga y saturación](https://github.com/Kaddo-kdd/wasma/blob/main/docs/benchmarks/serve-hardening-baseline.md):
`120/120` solicitudes concurrentes, `200/200` soak con **`0.00 MB` de crecimiento
RSS**, **hilos OS constantes (`8 → 8 → 8`)** y `323/323` líneas de log NDJSON
válidas.

---

## 3. Composición determinista offline de adaptadores HTTP y CLI (`WI-035`, `WI-036`)

Uno de los principios centrales de Wasma es que **la lógica de negocio permanece
pura en `Semantic IR v1.0`** — sin acoplar primitivas HTTP ni CLI al núcleo
semántico.

En **`v0.6.1`**, `wasma.app.yaml` añade un bloque opcional `http:` (`mode:
function | wasi-http`, `routes` con bindings `body`, `path`, `query` y `header`):

```yaml
manifest_version: "1.0"
name: "wasi-http-reference"
version: "0.1.0"
kind: http
entrypoint:
  component: "pricing"
  function: "compute_discount"
http:
  mode: wasi-http
  routes:
    - method: POST
      path: /discount
      function: compute_discount
components:
  - name: "pricing"
    source: "component.json"
limits:
  fuel: 2000000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_concurrency: 16
```

Al ejecutar `wasma build wasma.app.yaml --output dist`:

1. Compila el core de negocio puro `dist/pricing.wasm`.
2. Compone **100% offline, en milisegundos, sin `rustc` ni `cargo` y con
   SHA-256 bit-a-bit determinista**:
   - `dist/wasi-http-reference.wasi-http.wasm` (`wasi:http/incoming-handler@0.2.0`)
   - `dist/wasi-cli-reference.wasi-cli.wasm` (`wasi:cli/run@0.2.0`) usando el
     **mismo core puro byte-a-byte**.
3. Registra todos los hashes SHA-256 en `dist/<app>.integrity.json`.

Además, la **Wasma Agent Skill** se actualizó a **`v0.3.0`** (`npx skills add
Kaddo-kdd/wasma`) para que cualquier agente IA genere y verifique este flujo
completo.

---

## 4. Interoperabilidad multi-host verificada en CI (`WI-037`)

El ejemplo de referencia
[`examples/wasi-http-reference-app/`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/wasi-http-reference-app)
se ejecuta y valida automáticamente en GitHub Actions (`ubuntu-latest`) sobre
**dos hosts WASI HTTP independientes**:

```sh
# 1. En Wasma (con fuel, strictest-wins, SHA-256, /healthz y /readyz)
wasma serve examples/wasi-http-reference-app/wasma.app.yaml --bind 127.0.0.1:8080

# 2. El MISMO .wasi-http.wasm en un host externo (wasmtime serve v29.0.1)
wasmtime serve -S common --addr 127.0.0.1:8081 \
  examples/wasi-http-reference-app/dist/wasi-http-reference.wasi-http.wasm
```

Ambos hosts responden de forma idéntica (`200 OK` `{"result":1850}` y
`400 Bad Request` ante argumentos inválidos), con una
[matriz documentada de garantías por runtime](https://github.com/Kaddo-kdd/wasma/blob/main/docs/architecture/wasi-http-interoperability-matrix.md)
y smoke tests reales sobre contenedores Docker en CI.

---

## Cómo actualizar a `v0.6.1`

- **Windows (Scoop):** `scoop update; scoop update wasma`
- **macOS (Homebrew):** `brew upgrade --cask kaddo-kdd/tap/wasma`
- **Linux:** `curl -fsSL https://wasma.org/install.sh | sh`
- **Descargas directas y firmas Minisign:** [GitHub Releases `v0.6.1` ↗](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.6.1) · [Página de descargas](/download/)
