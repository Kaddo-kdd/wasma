# Node.js / TypeScript Integration POC (`INI-022` · `ADR-009`)

Ejemplo reproducible que consume un componente WebAssembly compilado por **Wasma** (`examples/business-rules/discount_rules.wasm`) desde una aplicación **Node.js / TypeScript**, **sin LLM en tiempo de ejecución** y preservando las garantías de seguridad de `wasma-runtime` (`HostPolicy`, `--fuel`, `--max-memory-bytes`, `--verify` SHA-256 y aislamiento por invocación).

## Arquitectura

Implementa el **Nivel 1** definido en [`ADR-009`](../../knowledge/tech/decisions/ADR-009-integracion-aplicaciones-nodejs-typescript.md):

- `WasmaClient` ([`src/wasma-client.ts`](src/wasma-client.ts)): interfaz programática tipada (`inspect`, `loadComponent`, `invoke`) que delega en `wasma --format json` bajo presupuestos explícitos de fuel.
- Cero dependencias npm externas y cero compilación nativa en el proyecto consumidor.
- Errores tipados mediante `WasmaRuntimeError` (sin fallbacks silenciosos).

## Ejecución reproducible

Con `wasma` en tu `PATH` (o apuntando `WASMA_BIN` al binario compilado):

```bash
cd examples/node-ts-integration
WASMA_BIN=../../target/debug/wasma npm run demo
WASMA_BIN=../../target/debug/wasma npm test
```

En Windows PowerShell:

```powershell
cd examples/node-ts-integration
$env:WASMA_BIN = Resolve-Path "..\..\target\debug\wasma.exe"
npm run demo
npm test
```

## Límites conocidos

- Al invocar `wasma` como subproceso aislado, el overhead de arranque de proceso es del orden de decenas de milisegundos por invocación. Para escenarios de miles de invocaciones por segundo en Node.js, `ADR-009` prevé la evolución a bindings nativos `napi-rs` embebiendo `wasma-runtime` en proceso con la misma interfaz `WasmaClient`.
