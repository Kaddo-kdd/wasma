---
title: Aplicaciones CLI y HTTP
description: Modelo conceptual de aplicaciones verificables en Wasma — separación entre núcleo de negocio puro, contratos WIT, capacidades y aislamiento por invocación.
---

Wasma evoluciona desde componentes aislados hacia **aplicaciones verificables**
(`CLI`, `HTTP` y componentes componibles) manteniendo un principio central:
**la lógica de negocio permanece pura, determinista y desacoplada del transporte
o del sistema operativo**.

## Arquitectura conceptual

En lugar de acoplar reglas de negocio a un framework HTTP o a librerías de línea
de comandos, Wasma separa la aplicación en tres capas:

1. **Núcleo semántico (`.wasm`):** lógica verificada compilada desde Semantic IR
   `v1.0` o desde cualquier lenguaje compatible con WebAssembly Component Model.
2. **Manifiesto declarativo (`wasma.app.yaml`):** declara identidad, modalidad
   (`cli` o `http`), punto de entrada, dependencias entre componentes,
   capacidades solicitadas y cuotas de recursos. Consulta
   [Manifiesto de aplicación](/docs/app-manifest/).
3. **Adaptador de ejecución (Host / CLI):** `wasma exec`, `wasma serve` o un host
   embebido en Rust traducen argumentos CLI o solicitudes HTTP hacia el contrato
   del componente, aplicando aislamiento y límites estrictos.

```mermaid
flowchart LR
    M["wasma.app.yaml<br/>(Manifiesto + Límites)"] --> B["wasma build"]
    IR["component.json<br/>(Semantic IR v1.0)"] --> B
    B --> W["pricing.wasm<br/>(Núcleo puro)"]
    B --> WH["app.wasi-http.wasm<br/>(wasi:http/incoming-handler)"]
    B --> WC["app.wasi-cli.wasm<br/>(wasi:cli/run)"]
    WC --> CLI["wasma exec / wasmtime run<br/>(Modalidad CLI)"]
    WH --> HTTP["wasma serve / wasmtime serve<br/>(Modalidad WASI HTTP)"]
    W --> HOST["Host Rust embebido<br/>(wasma-runtime)"]
```

Gracias a esta separación, **el mismo componente de negocio puede reutilizarse
sin cambios** desde una aplicación CLI, un servicio HTTP o un servicio backend
embebido.

## Modalidades soportadas

| Modalidad | Manifiesto (`kind`) | Cómo se ejecuta | Aislamiento y frontera |
| --- | --- | --- | --- |
| **Native WASI HTTP (`v0.6.1+`)** | `http` (`http.mode: wasi-http`) | `wasma serve` (`hyper` 1.x + `tokio` + `WasiHttpHost`) o `wasmtime serve` | Compone deterministamente `dist/<app>.wasi-http.wasm` (`wasi:http/incoming-handler@0.2.0`) sobre el core puro; `Store` efímero por solicitud, verificación SHA-256 al arranque, `/healthz` vs `/readyz` y guards SSRF/DNS/redirecciones para llamadas salientes. |
| **Function-based HTTP** | `http` (`http.mode: function`, defecto) | `wasma serve` (`HttpAppHost` + `HttpRouter`) | Un `Store` efímero por solicitud HTTP; bindings declarativos `body`, `path` (`:param`/`{param}`), `query` y `header`; límites `strictest-wins` (`min(manifest, flag)`). |
| **CLI (contrato Semantic IR / WASI Command)** | `cli` | `wasma exec wasma.app.yaml -- <args>` o `wasma exec dist/<app>.wasi-cli.wasm --allow-stdio --allow-env -- <args>` | Compone `dist/<app>.wasi-cli.wasm` (`wasi:cli/run@0.2.0`) reutilizando el mismo core puro; política *deny-by-default* para `stdio`, `--env` y `--dir` (anti-*path traversal*). |

## Límites de recursos complementarios

En una aplicación real, el `fuel` controla las instrucciones ejecutadas dentro
del guest WebAssembly, pero **no controla por sí solo** el transporte HTTP, la
memoria ni las operaciones externas. Por eso Wasma separa:

- **Límites internos (guest):** `fuel`, `max_memory_bytes`, `max_table_elements`.
- **Límites de frontera (host y capacidades):** `timeout_ms`, `max_input_bytes`,
  `max_output_bytes`, `max_external_calls`, `max_concurrency`.
- **Protección de red saliente (`OutgoingHttpPolicy`):** bloqueo por defecto de
  destinos no autorizados, redirecciones, redes privadas, *loopback* y endpoints
  de metadatos cloud (`169.254.169.254`).

## Ver ejemplos ejecutables paso a paso

Para llevar estos conceptos a tu terminal de inmediato, sigue los dos ejemplos
completos y reproducibles:

- **[Ejemplo: API HTTP con `wasma serve`](/docs/examples/http-api/)** — crea un proyecto HTTP, compílalo, pruébalo con YAML y consúmelo con `curl`, PowerShell o Postman.
- **[Ejemplo: Aplicación CLI con `wasma exec`](/docs/examples/cli-app/)** — crea un proyecto CLI, compílalo, ejecútalo vía `wasma.app.yaml` y conoce el modo WASI Command (`wasm32-wasip2`).
- **[Manifiesto de aplicación (`wasma.app.yaml`)](/docs/app-manifest/)** — referencia completa del esquema y sus invariantes de seguridad.
