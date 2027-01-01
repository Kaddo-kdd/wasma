---
title: "Wasma v0.3.0: CLI lista para agentes, inspección WIT, fuel profiling e integración Node.js/TypeScript"
description: "Resumen técnico de todo lo que incorpora Wasma v0.3.0: wasma inspect, invocación tipada con --args-json, diagnósticos JSON, wasma profile, Wasma Agent Skill, POC Node.js/TS y distribución con Homebrew, Scoop e install.sh."
date: 2026-12-31
tags: [Wasma, Release, WebAssembly, Agentes IA, WIT, TypeScript]
---

**Wasma v0.3.0** ya está publicada en [GitHub Releases](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.3.0). Esta versión consolida el salto de un núcleo compilador/runtime funcional hacia una **toolchain lista para desarrolladores y agentes de IA autónomos**, manteniendo intacto nuestro principio central:

> **Build with AI. Verify with contracts. Run without AI.**

![Resumen visual de Wasma v0.3.0: wasma inspect, invocación tipada con --args-json, wasma profile, Wasma Agent Skill + Node.js/TS e instalación nativa](/images/wasma-v030-cli-overview.jpg)

Si quieres ver Wasma en acción de principio a fin, también está disponible la **[transmisión oficial de lanzamiento en YouTube](https://www.youtube.com/watch?v=YYzG_Jn9VZU)**.

---

## El nuevo flujo completo de 8 etapas

En `v0.3.0`, la fase determinista de la CLI incorpora descubrimiento estático (`wasma inspect`) y perfilado de presupuestos de fuel (`wasma profile`) antes de ejecutar el componente en producción:

![Diagrama de arquitectura de Wasma v0.3.0: Fase 1 de construcción con LLM y Fase 2 determinista sin LLM en Wasma CLI y Runtime](/images/wasma-flow-diagram.jpg)

---

## Qué incorpora Wasma v0.3.0

### 1. Inspección estática nativa (`wasma inspect`)
Ya no dependes de herramientas externas ni de recordar la especificación Markdown original para saber qué expone un archivo `.wasm`. `wasma inspect` analiza módulos Core WASM y componentes **WebAssembly Component Model** de forma completamente estática (**sin instanciar ni ejecutar código guest**):

```sh
wasma --format json inspect examples/specification-to-wasm/dist/discount-calculator.wasm
```

Devuelve tipo de artefacto, `size_bytes`, `sha256`, `imports`, `exports`, interfaces WIT, nombres completos de funciones, parámetros y tipos de retorno.

### 2. Invocación tipada consciente del contrato (`--args-json` y negativos)
`wasma run` resuelve los tipos declarados directamente desde el contrato WIT del componente, soporta números negativos sin colisiones de flags y permite pasar argumentos estructurados en JSON (como arreglo posicional o como objeto con nombres de parámetro):

```sh
wasma --format json run \
  --component examples/specification-to-wasm/dist/discount-calculator.wasm \
  --function "wasma:commerce/discounts@0.1.0#calculate-final-price-cents" \
  --args-json '{"subtotal-cents": 10000, "tier": 2, "coupon-pct": 5}' \
  --fuel 100000
```

### 3. Diagnósticos estructurados en JSON
La salida `--format json` ahora incluye categorías tipadas de error (`ErrorCategory`), código estable, ruta del artefacto y código de salida determinista, lo que permite que tanto scripts de CI como agentes de IA interpreten y corrijan fallos sin parsear texto libre.

### 4. Perfilado empírico de fuel (`wasma profile`)
Estimar un presupuesto de `--fuel` a mano ya no requiere prueba y error. `wasma profile` ejecuta una suite YAML representativa, registra `min_fuel`, `avg_fuel` y `max_fuel`, detecta agotamientos (`FuelExhausted`) y calcula un presupuesto recomendado con margen de seguridad configurable (`--safety-margin`):

```sh
wasma --format json profile \
  --component dist/shipping.wasm \
  --suite tests/acceptance.yaml \
  --safety-margin 3.0
```

*(Como siempre en Wasma, documentamos explícitamente que el perfilado empírico refleja los escenarios observados y no sustituye una cota formal de peor caso).*

### 5. Wasma Agent Skill & Context Pack (`skills.sh`)
Publicamos una **Skill oficial agnóstica al proveedor de LLM** (sin servidor MCP) junto con su Agent Context Pack en [`skills/wasma/`](https://github.com/Kaddo-kdd/wasma/tree/main/skills/wasma), instalable en un solo comando en **Claude Code, Codex, OpenCode, Cursor y Antigravity**:

```sh
npx skills add Kaddo-kdd/wasma
```

La skill ya fue evaluada de forma independiente sobre una especificación nueva (`shipping-fee-spec.md`) contra una suite de aceptación **no vista por el agente**, logrando **10/10** con **0 reparaciones** en **3 agentes distintos**: **Antigravity (`EVAL-001`)**, **Claude Code (`EVAL-002`)** y **OpenAI Codex (`EVAL-003`)** ([ver reporte de compatibilidad](https://github.com/Kaddo-kdd/wasma/blob/main/docs/agent-evaluation/compatibility-report.md)).

### 6. Integración con Node.js y TypeScript (`ADR-009`)
Documentamos la evaluación arquitectónica de integración en [`ADR-009`](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-009-arquitectura-integracion-aplicaciones.md) y publicamos una POC reproducible en [`examples/node-ts-integration/`](https://github.com/Kaddo-kdd/wasma/tree/main/examples/node-ts-integration) junto con la guía oficial en [`/docs/examples/node-ts/`](/docs/examples/node-ts/), permitiendo invocar componentes Wasma desde Node.js/TypeScript preservando el aislamiento por Store y los límites de fuel.

### 7. Nuevos canales de instalación multiplataforma
Además de los instaladores nativos en GitHub Releases (`.exe`, `.msi`, `.pkg`, `.deb`, `.rpm`) y su catálogo `INSTALLER_SHA256SUMS`, ahora puedes instalar `wasma` en segundos:

- **macOS (Apple Silicon ARM64 — Homebrew):**
  ```sh
  brew install --cask kaddo-kdd/tap/wasma
  ```
- **Windows (x64 — Scoop):**
  ```powershell
  scoop bucket add wasma https://github.com/Kaddo-kdd/scoop-bucket
  scoop install wasma
  ```
- **Linux (x86_64 GNU — script con verificación SHA-256 integrada):**
  ```sh
  curl -fsSL https://wasma.org/install.sh | sh
  ```

---

## Próximos pasos

- Prueba el recorrido interactivo en [De especificación a WASM](/docs/ai-workflow/).
- Instala `wasma v0.3.0` desde la [página de descargas](/download/).
- Mira la [transmisión de lanzamiento en YouTube](https://www.youtube.com/watch?v=YYzG_Jn9VZU) y comparte tu feedback en [GitHub Issues](https://github.com/Kaddo-kdd/wasma/issues).
