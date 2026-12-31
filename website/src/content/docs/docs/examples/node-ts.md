---
title: Integración Node.js y TypeScript
description: Cómo consumir componentes WebAssembly construidos con Wasma desde una aplicación Node.js / TypeScript sin LLM en runtime y preservando límites de fuel e integridad.
---

Este ejemplo demuestra cómo consumir un componente WebAssembly compilado por **Wasma**
(`examples/business-rules/discount_rules.wasm`) desde una aplicación **Node.js / TypeScript**,
siguiendo la arquitectura de dos niveles definida en
[`ADR-009`](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-009-integracion-aplicaciones-nodejs-typescript.md).

Código fuente completo en GitHub:
[`examples/node-ts-integration/`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/node-ts-integration).

## Garantías preservadas

- **Sin LLM en runtime (ADR-002):** la aplicación ejecuta el binario `.wasm` localmente sin claves ni llamadas a modelos.
- **Límites de ejecución obligatorios:** cada invocación exige presupuesto explícito de `fuel` (`--fuel`) y soporta `--max-memory-bytes` y `--max-table-elements`.
- **Integridad verificable:** permite exigir `--verify` con `expectedSha256` antes de instanciar.
- **Aislamiento por invocación (ADR-005):** el handle de componente puede reutilizarse mientras cada llamada corre en un `Store` nuevo.
- **Errores tipados (ADR-004):** `FuelExhausted`, errores de tipo y errores de integridad se propagan como `WasmaRuntimeError` sin fallbacks silenciosos.

## Uso programático (`WasmaClient`)

```ts
import { WasmaClient } from "./src/wasma-client.ts";

const client = new WasmaClient({ defaultFuel: 100_000 });
const component = client.loadComponent("../business-rules/discount_rules.wasm");

const quote = component.invoke(
  "wasma:examples/rules@0.1.0#evaluate-discount",
  {
    "order-amount-cents": 50_000,
    "customer-tier": 3,
    "loyalty-years": 6,
  },
  { fuel: 100_000 },
  { verify: true, expectedSha256: component.metadata.sha256 },
);

console.log(quote.results[0], "fuel:", quote.fuel_consumed);
```

## Reprodúcelo localmente

Requiere [`wasma` instalado](/docs/installation/) y Node.js `>=22`:

```sh
cd examples/node-ts-integration
npm run demo
npm test
```

## Limitaciones conocidas

El Nivel 1 de `ADR-009` invoca `wasma` como subproceso aislado (overhead de decenas de milisegundos por llamada), priorizando cero compilación nativa y preservación total de `HostPolicy` y `--fuel`. Para cargas de miles de invocaciones por segundo en Node.js, la hoja de ruta contempla bindings nativos (`napi-rs`) con la misma interfaz `WasmaClient`, o bien el [Host Rust embebido](/docs/examples/embedded-host/).
