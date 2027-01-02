# Cross-Runtime Performance & Scalability Baseline (`WI-042`)

Informe técnico reproducible generado a partir de [`benchmarks/cross-runtime/run_benchmarks.mjs`](../../benchmarks/cross-runtime/run_benchmarks.mjs) y los datos brutos versionados en [`docs/benchmarks/cross-runtime-results.json`](cross-runtime-results.json).

## 1. Entorno y versiones fijadas

- **Sistema operativo:** `win32 10.0.26300 (x64)`
- **CPU:** `Intel(R) Core(TM) Ultra 7 255U` (`14` hilos lógicos)
- **RAM total:** `32,246 MB`
- **Wasma:** `wasma 0.6.1` (compilado en perfil `--release`, Rust `1.85.0`, Wasmtime `29.0.1`)
- **Node.js:** `v26.15.1`
- **Metodología:** verificación automatizada de equivalencia funcional antes de medir, separación explícita entre warm-up (`20` reqs) y medición (`3` repeticiones × `100` reqs, concurrencia `8`), prueba de estabilidad *soak* (`5 s`, concurrencia `4`) y validación de recuperación post-carga.

## 2. Resultados observados (Mediana de 3 repeticiones)

| Implementación | Estado | Tamaño artefacto | Cold start | Mediana RPS (c=8) | p50 (ms) | p95 (ms) | p99 (ms) | Soak 5s (c=4, 0 errores) | Modelo de aislamiento |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Wasma Function-based HTTP** | Medido | `647 B` | **70.90 ms** | `668.98` | `11.21` | `16.69` | `18.71` | `4,509` reqs (`901.54` RPS) | `Store` efímero por solicitud + fuel + memoria lineal + deny-by-default |
| **Wasma Native WASI HTTP (`--strict`)** | Medido | `58,063 B` | `437.52 ms` | `818.18` | `9.65` | `12.61` | `13.02` | `4,154` reqs (`830.49` RPS) | `Store` efímero + `ResourceTable` WASI P2 + SHA-256 `--strict` + fuel + cancelación por epoch |
| **Node.js (HTTP equivalente)** | Medido | `5,060 B` | `200.62 ms` | `4,351.88` | `1.55` | `3.60` | `3.82` | `24,935` reqs (`4,986.69` RPS) | Isolate V8 compartido (sin sandbox por solicitud, sin fuel ni políticas host) |
| **Wasmtime standalone** | Listo en harness (`skipped_not_installed` en este host) | `58,063 B` | — | — | — | — | — | — | Mismo `.wasi-http.wasm` ejecutable con `wasmtime serve` |
| **Rust + Axum** | Listo en harness (`skipped_not_built` en este host) | — | — | — | — | — | — | — | Proceso nativo Rust sin sandbox por solicitud |

## 3. Análisis técnico: observaciones vs. hipótesis

### Resultados observados
1. **Equivalencia y estabilidad:** todas las implementaciones medidas superaron la verificación funcional (`POST /discount`, `GET /tax/{amount}?rate=...`, `POST /vip`), completaron la prueba *soak* con **`0` errores** y superaron la comprobación de recuperación post-carga.
2. **Cold start y tamaño:** `wasma-function` arranca en `70.9 ms` con un artefacto puro de `647 bytes` (más rápido que el arranque de Node.js en este host: `200.6 ms`). `wasma-wasi-http` presenta mayor cold start (`437.5 ms`) debido a la compilación JIT inicial (Cranelift) del adaptador WASI HTTP de `58 KB` y la verificación `--strict` de todos los artefactos.
3. **Overhead de aislamiento por solicitud:** en ejecución *warm*, el aislamiento estricto por solicitud (`Store` efímero + `ResourceTable` + metering de fuel + `keep_alive(false)`) cuesta ~`8–9 ms` de latencia mediana adicional frente a un proceso Node.js con isolate V8 compartido (`~1.55 ms`, ~`5.3x` más throughput bruto).
4. **Comparativa interna dual-mode:** bajo concurrencia `8`, `wasma-wasi-http` (`818.18` RPS, `p95 = 12.61 ms`) superó a `wasma-function` (`668.98` RPS, `p95 = 16.69 ms`) al ejecutarse de forma nativa en Tokio asíncrono sin pasar por `spawn_blocking`.

### Oportunidades de optimización (hipótesis a validar en futuros WIs)
- **Precompilación AOT (`Engine::precompile_component`):** podría reducir el cold start de `wasma-wasi-http` de `~437 ms` a `< 50 ms` eliminando la compilación Cranelift al arranque.
- **`InstancePre` / pooling acotado con reset de memoria lineal (`ADR-005`):** podría reducir el coste de instanciación por solicitud preservando el aislamiento entre invocaciones.
- **Keep-alive acotado en `hyper`:** actualmente `keep_alive(false)` fuerza un handshake TCP nuevo por solicitud; habilitar keep-alive con timeout estricto reduciría la latencia en clientes persistentes.

## 4. Limitaciones y no-generalización

Estos resultados corresponden únicamente a un workload de reglas de negocio ligeras sobre loopback en Windows 11. No deben generalizarse como superioridad universal de ningún runtime; la elección entre Wasma y un runtime sin sandbox por solicitud depende del requisito explícito de aislamiento multi-tenant, determinismo verificable y control de fuel/capacidades.
