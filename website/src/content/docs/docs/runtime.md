---
title: Runtime
description: Ejecución independiente, ciclo de vida de las instancias y límites del baseline WASI.
---

## Una frontera independiente

El crate de runtime ejecuta artefactos sin depender del compilador ni de un proveedor
LLM. La CLI conecta las capacidades del sistema, pero no convierte al runtime en un
servicio HTTP ni exige un proceso de generación en cada invocación.

## Ciclo de vida

La arquitectura utiliza un Store efímero por invocación y descarta su estado tras la
llamada. Esta regla evita asumir reutilización segura de memoria guest entre tenants.
La reutilización de componentes compilados no equivale a reutilizar instancias vivas.

La decisión se documenta en
[ADR-005](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-005-store-efimero-invariantes-aislamiento.md).

## Entradas, salidas y errores

La invocación selecciona una función exportada y argumentos compatibles. Imports no
autorizados y formas no soportadas fallan explícitamente. Las pruebas YAML pueden
comprobar resultados e I/O en memoria dentro del alcance soportado.

## WASI CLI y WASI HTTP Preview 2 (`v0.6.1+`)

El runtime (`wasma-runtime`, basado en `wasmtime = "=29.0.1"`) soporta tres
modalidades sobre el mismo principio de **Store efímero por invocación** y
autorización explícita **`Requested ∩ Granted`**:

1. **Componentes puros de negocio:** funciones exportadas desde Semantic IR
   `v1.0` o contratos WIT personalizados, ejecutadas vía `wasma run` o host Rust
   embebido.
2. **WASI CLI (`wasi:cli/run@0.2.x`):** ejecución de binarios reales
   `wasm32-wasip2` y adaptadores CLI compuestos por `wasma build`, con `stdio`,
   variables de entorno y directorios preabiertos (`--dir`, anti-*path
   traversal*) denegados por defecto.
3. **Native WASI HTTP (`WasiHttpHost` — `wasi:http/incoming-handler@0.2.0` y `outgoing-handler@0.2.0`):**
   servidor HTTP/1.1 endurecido sobre `hyper` 1.x + `tokio` con concurrencia
   acotada desde `accept()`, `/healthz` + `/readyz`, drenaje elegante en
   `SIGTERM`/`SIGINT` y protección SSRF/DNS para llamadas salientes.

## Interoperabilidad multi-host

Los componentes `dist/<app>.wasi-http.wasm` y `dist/<app>.wasi-cli.wasm`
compuestos por `wasma build` cumplen el estándar WebAssembly Component Model y
se ejecutan sin LLM tanto en **Wasma** (`wasma serve` / `wasma exec`) como en
hosts externos compatibles (como **`wasmtime serve`**). Consulta la
[matriz de garantías por runtime ↗](https://github.com/Kaddo-kdd/wasma/blob/main/docs/architecture/wasi-http-interoperability-matrix.md)
para distinguir qué garantiza Wasma frente a un host externo.

## Recursos

Configura [fuel, memoria y límites HTTP](/docs/security/) en `wasma.app.yaml`
antes de ejecutar componentes no confiables. Consulta el
[baseline de carga y saturación de `wasma serve` ↗](https://github.com/Kaddo-kdd/wasma/blob/main/docs/benchmarks/serve-hardening-baseline.md)
y el [roadmap](/roadmap/) para ver el estado verificado de cada capacidad.
