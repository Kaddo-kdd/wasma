---
title: Videos y recursos
description: Videos oficiales, demostraciones en vivo, guías de inicio y recursos para aprender a construir y ejecutar componentes WebAssembly con Wasma.
---

Esta página reúne los **videos oficiales, demostraciones y guías prácticas** para ayudarte a dar tus primeros pasos con Wasma, desde la instalación hasta la integración con agentes de IA y aplicaciones reales.

---

## Videos y demostraciones

### Guía Rápida de Wasma en 11 Minutos: Qué Es, Cómo Instalarlo y Usarlo Paso a Paso

Recorrido práctico y directo para empezar desde cero: qué resuelve Wasma, cómo instalar la CLI y cómo construir, verificar y ejecutar tu primer componente WebAssembly en 11 minutos.

<div style="position: relative; padding-bottom: 56.25%; height: 0; overflow: hidden; border-radius: 12px; border: 1px solid rgba(148, 163, 184, 0.25); margin: 1.25rem 0;">
  <iframe
    src="https://www.youtube-nocookie.com/embed/ojyLhdBoQzk"
    title="Guía Rápida de Wasma en 11 Minutos: Qué Es, Cómo Instalarlo y Usarlo Paso a Paso"
    style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: 0;"
    loading="lazy"
    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
    allowfullscreen
  ></iframe>
</div>

- **Enlace directo:** [Ver en YouTube ↗](https://youtu.be/ojyLhdBoQzk)
- **Ideal para:** quienes prueban Wasma por primera vez y quieren ver la instalación y el uso paso a paso.

### Lanzamiento oficial de Wasma

Presentación en vivo del proyecto, su arquitectura (*Build with AI. Verify with contracts. Run without AI.*) y recorrido práctico desde una especificación funcional hasta un componente WebAssembly verificable.

<div style="position: relative; padding-bottom: 56.25%; height: 0; overflow: hidden; border-radius: 12px; border: 1px solid rgba(148, 163, 184, 0.25); margin: 1.25rem 0;">
  <iframe
    src="https://www.youtube-nocookie.com/embed/YYzG_Jn9VZU"
    title="Lanzamiento oficial de Wasma en YouTube"
    style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; border: 0;"
    loading="lazy"
    allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
    allowfullscreen
  ></iframe>
</div>

- **Enlace directo:** [Ver en YouTube ↗](https://www.youtube.com/watch?v=YYzG_Jn9VZU)
- **Temas cubiertos:** visión del proyecto, separación entre construcción asistida por IA y ejecución determinista sin LLM, contratos WIT y demostración en vivo.

---

## Recursos por perfil

### Primera vez con Wasma
- **Video rápido (11 min):** [Guía Rápida de Wasma en YouTube ↗](https://youtu.be/ojyLhdBoQzk)
- **Instalar la CLI:** [Descargas](/download/) · [Guía de instalación](/docs/installation/)
- **Tutorial de 5 minutos:** [Construye tu primer componente](/docs/first-component/)

### Desarrollador que utiliza agentes de IA
- **Flujo completo e interactivo:** [De especificación a WASM](/docs/ai-workflow/)
- **Skill oficial (1 comando):** `npx skills add Kaddo-kdd/wasma` ([`skills/wasma/` ↗](https://github.com/Kaddo-kdd/wasma/tree/main/skills/wasma))
- **Evidencia multi-agente (`3/3`):** [Reporte de compatibilidad (`INI-020`) ↗](https://github.com/Kaddo-kdd/wasma/blob/main/docs/agent-evaluation/compatibility-report.md)

### Desarrollador Backend
- **API HTTP y Native WASI HTTP:** [Ejemplo API HTTP (`wasma serve` + `wasmtime serve`)](/docs/examples/http-api/) · [Referencia `wasi-http-reference-app` ↗](https://github.com/Kaddo-kdd/wasma/tree/main/examples/wasi-http-reference-app)
- **Despliegue en contenedores:** [API Wasma en AWS App Runner / ECS Fargate](/docs/examples/aws-container/)
- **Inspección, invocación y fuel:** [Inspección, ejecución y control de fuel](/docs/execution-and-fuel/)
- **Motor de reglas de negocio:** [Ejemplo `business-rules`](/docs/examples/business-rules/)
- **Integración Node.js / TypeScript:** [Guía Node.js y TypeScript](/docs/examples/node-ts/)

### Arquitecto de software y plataformas / Hosts
- **Arquitectura y fronteras:** [Conceptos](/docs/concepts/) · [Runtime](/docs/runtime/) · [Seguridad](/docs/security/) · [Rendimiento](/docs/performance/)
- **Interoperabilidad multi-host:** [Matriz de garantías Wasma vs `wasmtime serve` ↗](https://github.com/Kaddo-kdd/wasma/blob/main/docs/architecture/wasi-http-interoperability-matrix.md)
- **Baseline de producción (`wasma serve`):** [Resultados de carga, soak y saturación ↗](https://github.com/Kaddo-kdd/wasma/blob/main/docs/benchmarks/serve-hardening-baseline.md)
- **Host Rust embebido:** [Integración `wasma-runtime`](/docs/examples/embedded-host/)
- **Serverless:** [Wasma en AWS Lambda (`provided.al2023`)](/docs/examples/aws-lambda/)

---

## Ruta recomendada para empezar

Si prefieres seguir paso a paso desde tu terminal:

| Paso | Recurso | Qué lograrás |
| :--- | :--- | :--- |
| **1** | [Descargas](/download/) · [Instalación](/docs/installation/) | Instalar `wasma` con Homebrew, Scoop, `install.sh` (Linux) o instaladores nativos. |
| **2** | [Primer componente](/docs/first-component/) | Verificar, compilar y ejecutar tu primer `.wasm` offline en 5 minutos. |
| **3** | [De especificación a WASM](/docs/ai-workflow/) | Recorrer el ejemplo interactivo completo e instalar la **Wasma Agent Skill** (`npx skills add Kaddo-kdd/wasma`). |
| **4** | [Inspección, ejecución y fuel](/docs/execution-and-fuel/) | Descubrir firmas con `wasma inspect`, perfilar con `wasma profile` y ejecutar con `--args-json` y `--fuel`. |
| **5** | [Node.js / TypeScript](/docs/examples/node-ts/) · [Host Rust embebido](/docs/examples/embedded-host/) · [AWS Lambda](/docs/examples/aws-lambda/) | Consumir componentes Wasma desde aplicaciones reales y entornos serverless. |

---

## Artículos y lecturas técnicas

- **[Wasma v0.6.1: Native WASI HTTP Preview 2, servidor hyper+tokio endurecido y composición determinista HTTP/CLI](/blog/wasma-v0-6-1-wasi-http-hyper-adaptadores-deterministas/)** — resumen completo de `v0.6.1` y cierre del roadmap técnico (`EP-019`).
- **[Wasma v0.5.1: aplicaciones CLI y HTTP desde wasma.app.yaml, firma oficial Minisign y releases 100% automatizados](/blog/wasma-v0-5-1-apps-cli-http-manifiesto-releases-automatizados/)** — manifiesto unificado y pipeline de release firmado.
- **[Wasma v0.3.0: CLI lista para agentes, inspección WIT, fuel profiling e integración Node.js/TypeScript](/blog/wasma-v0-3-0-cli-agentes-integracion/)** — resumen visual de las novedades de `v0.3.0`.
- **[Cómo construir componentes WebAssembly verificables con agentes de IA y Wasma](/blog/especificacion-a-webassembly-con-agentes-ia/)** — explicación paso a paso del ciclo de verificación y recuperación de errores.
- **[Reporte de compatibilidad multi-agente (`INI-020`)](https://github.com/Kaddo-kdd/wasma/blob/main/docs/agent-evaluation/compatibility-report.md)** — evidencia independiente en Antigravity, Claude Code y OpenAI Codex (`10/10`).

---

## Comunidad y feedback

¿Tienes dudas, sugerencias o construiste un componente con Wasma?

- **Reportar fricciones o proponer mejoras:** [GitHub Issues ↗](https://github.com/Kaddo-kdd/wasma/issues)
- **Guía de workshop reutilizable:** [`docs/community/workshop-spec-to-wasm.md` ↗](https://github.com/Kaddo-kdd/wasma/blob/main/docs/community/workshop-spec-to-wasm.md)
- **Hoja de ruta abierta:** [Ver Roadmap](/roadmap/)
