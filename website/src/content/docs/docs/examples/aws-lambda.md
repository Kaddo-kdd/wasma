---
title: AWS Lambda (provided.al2023)
description: Ejecución de componentes WebAssembly de Wasma en AWS Lambda con Engine precargado en cold start, Store efímero por invocación y benchmark empírico frente a Rust nativo.
---

Este ejemplo demuestra cómo ejecutar componentes WebAssembly generados por Wasma dentro de **AWS Lambda** usando el runtime personalizado `provided.al2023`, sin incluir el compilador ni depender de ningún LLM en tiempo de ejecución.

- **Código del handler Lambda:** [`examples/aws-lambda/`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/aws-lambda)
- **Benchmark comparativo Rust nativo vs WASM:** [`examples/aws-lambda-benchmark/`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/aws-lambda-benchmark)

> **Nota de trazabilidad:** este ejemplo de referencia se certificó originalmente sobre la baseline `v0.0.4-m3` (cuando el crate aún llevaba el nombre histórico `agent-native-runtime`, ver [ADR-008](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-008-identidad-tecnica-migracion-wasma.md)). El patrón arquitectónico y las invariantes de seguridad son idénticos en Wasma actual.

---

## Arquitectura en AWS Lambda

El diseño separa estrictamente el tiempo de compilación del tiempo de ejecución:

```mermaid
flowchart LR
  subgraph Build["Build time (Local / CI)"]
    IR["Semantic IR v0.5 (.ir.json)"] --> COMP["Compilador Wasma"]
    COMP --> WASM["program-005.wasm\n(Component Model + WIT)"]
    WASM --> BIN["bootstrap + bootstrap.zip\n(~3.1 MB)"]
  end

  subgraph Run["Run time (AWS Lambda · provided.al2023)"]
    EV["Evento JSON"] --> LR["lambda_runtime"]
    LR --> STATE["AppState precargado\nEngine + Component\n(reutilizado en warm starts)"]
    STATE --> STORE["Store efímero por evento\nHostPolicy::deny_all()"]
    STORE --> RES["Respuesta JSON"]
  end

  BIN --> LR
```

### Garantías preservadas

1. **Sin compilador ni LLM en producción (ADR-002):** el binario `bootstrap` desplegado solo embebe el runtime y el componente `.wasm`.
2. **Aislamiento por invocación (ADR-005):** `Engine` y `Component` se inicializan una sola vez durante el cold start de Lambda (`AppState`), pero cada evento crea y descarta un `Store` nuevo, evitando fugas de memoria o estado entre invocaciones *warm*.
3. **Política *deny-by-default* (ADR-004):** el componente se carga con `HostPolicy::deny_all()`; cualquier import no autorizado falla antes de instanciarse.

---

## Operaciones expuestas

El ejemplo compila un componente WIT (`an:test/ops@0.1.0`) con dos operaciones invocables vía JSON:

| Operación | Evento JSON de entrada | Respuesta JSON |
| :--- | :--- | :--- |
| `double-value` | `{"operation": "double-value", "args": {"x": 21}}` | `{"result": 42}` |
| `make-point-sum` | `{"operation": "make-point-sum", "args": {"x": 3, "y": 4}}` | `{"result": {"sum": 7, "doubled": 14}}` |

---

## Pruebas locales y empaquetado

### 1. Ejecutar las 11 pruebas offline (sin cuenta AWS)

```sh
cd examples/aws-lambda
cargo test
```

Valida invocaciones exitosas, valores negativos, reutilización *warm* de `AppState`, operaciones inválidas, argumentos faltantes/erróneos y límites de `i32`.

### 2. Compilar `bootstrap.zip` para `provided.al2023` (`x86_64`)

Requiere Rust 1.85+, `cargo-lambda` y `zig`:

```sh
cargo lambda build --release --x86-64
```

Luego empaqueta `target/lambda/agent-native-aws-lambda/bootstrap` en `bootstrap.zip` (~3.2 MB) y despliégalo en AWS Lambda siguiendo los pasos IAM y `aws lambda create-function` en [`examples/aws-lambda/README.md`](https://github.com/Kaddo-kdd/wasma/blob/main/examples/aws-lambda/README.md).

---

## Benchmark empírico en AWS Lambda (`us-west-2`, 256 MB)

El repositorio incluye un arnés reproducible ([`examples/aws-lambda-benchmark/`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/aws-lambda-benchmark)) que compara una **Lambda en Rust nativo puro** contra la **Lambda con runtime WASM** bajo la misma configuración (`x86_64`, `provided.al2023`, 256 MB, sin VPC):

| Métrica | Rust nativo | Runtime WASM (Wasma) | Diferencia |
| :--- | :---: | :---: | :---: |
| **Paquete ZIP (`bootstrap.zip`)** | 0.85 MB | 3.12 MB | +2.26 MB |
| **Cold Start (`Init Duration` medio)** | 36.27 ms | 85.22 ms | +48.95 ms |
| **Warm Start (p50 mediana)** | 0.91 ms | 0.99 ms | **+0.08 ms (+80 µs)** |
| **Memoria pico (`Max Memory Used`)** | 20.0 MB | 25.0 MB | +5.0 MB |
| **Costo por 1M invocaciones** | $0.2054 USD | $0.2063 USD | **+$0.0009 USD (< 0.5 %)** |

> Estas cifras corresponden a la medición histórica publicada en [`BENCHMARK_REPORT.md`](https://github.com/Kaddo-kdd/wasma/blob/main/examples/aws-lambda-benchmark/BENCHMARK_REPORT.md) sobre esa carga específica; no constituyen un SLA ni garantizan resultados idénticos para cualquier componente.
