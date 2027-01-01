# Workshop: De Especificación a WebAssembly con Wasma (`INI-029`)

Este taller homologa el recorrido interactivo oficial del portal ([`/docs/ai-workflow/`](https://wasma.org/docs/ai-workflow/)) con la demostración en vivo del lanzamiento de Wasma en YouTube.

## Recursos oficiales

- **Transmisión de lanzamiento (YouTube):** [Lanzamiento de Wasma](https://www.youtube.com/watch?v=YYzG_Jn9VZU)
- **Guía interactiva paso a paso:** [De especificación a WASM (`wasma.org/docs/ai-workflow/`)](https://wasma.org/docs/ai-workflow/)
- **Ejemplo autocontenido en el repositorio:** [`examples/specification-to-wasm/`](../../examples/specification-to-wasm/)
- **Wasma Agent Skill:** `npx skills add Kaddo-kdd/wasma` ([`skills/wasma/SKILL.md`](../../skills/wasma/SKILL.md))
- **Artículo de novedades `v0.3.0`:** [Wasma v0.3.0 en el blog oficial](https://wasma.org/blog/wasma-v0-3-0-cli-agentes-integracion/)

## Recorrido práctico (30–45 minutos)

1. **Instalación (5 min):** instalar `wasma` mediante Homebrew (`brew install --cask kaddo-kdd/tap/wasma`), Scoop (`scoop bucket add wasma https://github.com/Kaddo-kdd/scoop-bucket && scoop install wasma`) o Linux (`curl -fsSL https://wasma.org/install.sh | sh`), y verificar con `wasma --version`.
2. **Especificación y generación asistida (10 min):** revisar [`examples/specification-to-wasm/specification.md`](../../examples/specification-to-wasm/specification.md) e instalar la **Wasma Agent Skill** (`npx skills add Kaddo-kdd/wasma`) para generar `specification.json`, `wit/` y `tests/`.
3. **Verificación, compilación y pruebas (10 min):** ejecutar `wasma verify`, `wasma build` y `wasma test` (incluyendo el escenario de error y recuperación real `recovery/broken-specification.json`).
4. **Inspección, fuel y ejecución sin LLM (10 min):** ejecutar `wasma inspect`, `wasma profile` y `wasma run --args-json ... --fuel ...`, verificando el consumo real y el rechazo tipado ante `FuelExhausted`.
5. **Integración en aplicación (opcional, 10 min):** revisar el ejemplo reproducible en Rust embebido o Node.js/TypeScript ([`examples/node-ts-integration/`](../../examples/node-ts-integration/)).
