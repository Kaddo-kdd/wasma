---
title: "Wasma v0.5.0 y Semantic IR v1.0 estable: de componentes aislados a aplicaciones CLI y HTTP verificables"
description: "Lanzamiento de Wasma v0.5.0 con Semantic IR v1.0 congelado y estable, manifiestos declarativos de aplicación, wasma init, wasma exec con filesystem acotado, wasma serve con defensa SSRF y composición multi-componente."
date: 2027-01-01
tags: [Wasma, Release, Semantic IR, WebAssembly, WASI, HTTP, CLI]
---

**Wasma v0.5.0** ya está disponible en [GitHub Releases](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.5.0), **Scoop**, **Homebrew** y `install.sh`. Esta versión marca dos hitos clave en la evolución del proyecto:

1. **Congelación de [`Semantic IR v1.0`](/docs/semantic-ir/) como especificación estable por defecto** ([ADR-019](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-019-promocion-semantic-ir-v1-0-estable.md)).
2. **Plataforma de aplicaciones verificables (`PLAN-003` M0–M6):** ya puedes inicializar, verificar, compilar, componer y ejecutar aplicaciones **CLI** y **HTTP** reutilizando los mismos componentes WebAssembly sin depender de un LLM en runtime.

> **Build with AI. Verify with contracts. Run without AI.**

---

## 1. `Semantic IR v1.0` estable y congelado

A partir de `v0.5.0`, todas las capacidades introducidas incrementalmente entre `v0.5` y `v0.9` quedan **estables por defecto** (sin necesitar `--experimental`) y respaldadas por su [JSON Schema oficial `v1.0`](https://github.com/Kaddo-kdd/wasma/blob/main/crates/ir/schemas/ir.schema.v1.0.json):

- **Tipos estables:** `i32`, `i64`, `bool`, `string` UTF-8, `Record`, `result<T, E>` plano, `option<T>` plano y listas homogéneas acotadas `list<T>` (`i32`, `i64`, `bool`).
- **Aritmética de negocio sin traps silenciosos (`ADR-011`):** `checked_add`, `checked_sub`, `checked_mul`, `checked_div` y punto fijo `mul_div_round` (`trunc` / `half_up`) retornando `result<i64, string>`.
- **Variables locales inmutables (`let`/`local`) y predicados deterministas de texto (`ADR-017`):** `string.is_empty`, `string.starts_with`, `string.contains`, `string.len`, `string.concat`.
- **Colecciones acotadas sin closures (`ADR-012`):** `list.new`, `list.len`, `list.get -> option<T>`, `list.sum` y `list.count_gte`, siempre gobernadas por `--fuel` y `--max-memory-bytes`.
- **Retrocompatibilidad total:** los componentes escritos en `v0.1`–`v0.9` siguen verificando y compilando sin cambios.

Consulta la referencia completa en **[Semantic IR (v1.0)](/docs/semantic-ir/)**.

---

## 2. Nuevos subcomandos: `init`, `exec` y `serve`

La CLI de Wasma pasa de 7 a **10 subcomandos** (`init`, `verify`, `build`, `inspect`, `profile`, `run`, `exec`, `serve`, `test`, `publish`):

```sh
# Inicializar un proyecto HTTP o CLI reproducible
wasma init pricing-api --template http
wasma verify pricing-api/wasma.app.yaml
wasma build pricing-api/wasma.app.yaml --output pricing-api/dist

# Servir el componente vía HTTP/1.1 con Store efímero por solicitud y límite de fuel
wasma serve pricing-api/dist/app.wasm \
  --bind 127.0.0.1:8080 \
  --route POST:/v1/discount=compute_discount \
  --fuel 100000
```

- **`wasma.app.yaml` (`ADR-014`):** manifiesto declarativo versionado (`manifest_version: "1.0"`) soportado por `verify`, `inspect` y `build` (emitiendo `<app>.integrity.json` con los SHA-256 de todos los componentes).
- **`wasma exec`:** ejecuta componentes WASI Command (`wasi:cli/run`) con inyección explícita de `--env` y `--dir HOST:GUEST[:ro|rw]` (filesystem denegado por defecto y protegido contra path traversal).
- **Seguridad HTTP y presupuestos externos (`ADR-015`):** `CapabilityBudget` independiente del fuel (timeout, cuotas de llamadas, tamaño de payloads, handles y concurrencia) y `OutgoingHttpPolicy` con bloqueo SSRF contra IPs privadas, loopback y metadatos cloud (`169.254.169.254`).
- **Composición multi-componente (`ADR-018`):** `ComposedApplication` permite encadenar componentes, validar reemplazos compatibles por firma WIT y atribuir `fuel_consumed` por componente.

---

## Cómo actualizar a `Wasma v0.5.0`

- **Windows (Scoop):**
  ```powershell
  scoop update
  scoop update wasma
  ```
- **macOS (Apple Silicon ARM64 — Homebrew):**
  ```sh
  brew upgrade --cask kaddo-kdd/tap/wasma
  ```
- **Linux (`x86_64` — script verificado SHA-256):**
  ```sh
  curl -fsSL https://wasma.org/install.sh | sh
  ```
- **Wasma Agent Skill (`0.2.0`):**
  ```sh
  npx skills add Kaddo-kdd/wasma
  ```

Revisa el detalle completo en [Referencia CLI](/docs/cli/), [Semantic IR (v1.0)](/docs/semantic-ir/) y [Roadmap](/roadmap/).
