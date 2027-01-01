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
    B --> W["app.wasm<br/>(Artefacto verificable)"]
    W --> CLI["wasma exec / run<br/>(Modalidad CLI)"]
    W --> HTTP["wasma serve<br/>(Modalidad HTTP/1.1)"]
    W --> HOST["Host Rust embebido<br/>(wasma-runtime)"]
```

Gracias a esta separación, **el mismo componente de negocio puede reutilizarse
sin cambios** desde una aplicación CLI, un servicio HTTP o un servicio backend
embebido.

## Modalidades soportadas

| Modalidad | Manifiesto (`kind`) | Cómo se ejecuta | Aislamiento y frontera |
| --- | --- | --- | --- |
| **HTTP** | `http` | `wasma serve` (`HttpAppHost` + `HttpRouter`) | Un `Store` efímero de Wasmtime por solicitud HTTP; límites de `fuel`, memoria y tamaño de body; política SSRF *deny-by-default* para llamadas salientes. |
| **CLI (contrato Semantic IR)** | `cli` | `wasma exec wasma.app.yaml -- <args>` o `wasma run` | Un `Store` efímero por invocación; argumentos tipados según contrato; sin acceso implícito a red, entorno ni disco. |
| **CLI (WASI Command)** | `cli` | `wasma exec app.wasm [flags] -- <args>` | Ejecuta `wasi:cli/run@0.2.0` bajo política *deny-by-default*: `stdio`, `--env` y `--dir` (con protección anti-*path traversal*) se conceden solo si se autorizan explícitamente. |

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
