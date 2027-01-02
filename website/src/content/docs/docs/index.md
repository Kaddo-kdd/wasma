---
title: Qué es Wasma
description: De especificaciones funcionales a componentes WebAssembly verificables y ejecutables.
---

**Build with AI. Verify with contracts. Run without AI.**

Wasma conecta **especificación, verificación y ejecución**. Una narrativa puede convertirse
en `SystemSpec`, después en Semantic IR, y finalmente en un componente WebAssembly.
El runtime ejecuta componentes sin depender de un LLM ni del compilador.

La versión actual es **[v0.6.1](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.6.1)**, con **Semantic IR `v1.0` estable** (`ADR-019`) y la plataforma de aplicaciones CLI/HTTP (`PLAN-003`). **Wasma es la identidad técnica oficial del proyecto** (conocido durante su fase preliminar como *Agent Native*; consulte [ADR-008](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-008-identidad-tecnica-migracion-wasma.md)). La CLI canónica se distribuye como `wasma`, los paquetes oficiales se publican bajo `wasma-*` y la configuración emplea el prefijo `WASMA_LLM_*`.

## Cómo funciona el flujo (LLM → Wasma CLI → Runtime)

Wasma separa claramente lo que ocurre **en tiempo de construcción con un LLM** de lo que
ocurre **de forma determinista en la CLI y el runtime** (sin LLM):

![Diagrama de arquitectura de Wasma v0.6.1: Fase 1 de construcción con IA (Especificación Markdown, Agente IA + Wasma Skill, Semantic IR v1.0, Manifiesto wasma.app.yaml, Contratos WIT y Pruebas YAML) y Fase 2 determinista sin IA (wasma verify, wasma build, wasma test / inspect / profile, Diagnósticos JSON y ejecución sin LLM en CLI wasma exec/run, HTTP wasma serve y Host embebido Rust SDK)](/images/wasma-flow-diagram.jpg)

| Etapa | Dónde ocurre | Qué sucede |
| --- | --- | --- |
| **1. Especificación** | Humano | Defines las reglas de negocio, fronteras y criterios de aceptación en Markdown (`.md`). |
| **2. LLM / Agente** | Construcción (con IA) | Usa la **Wasma Agent Skill** (`skills/wasma/`) para generar artefactos declarativos y corregir cualquier diagnóstico estructurado devuelto por la CLI. |
| **3. Artefactos** | Contrato intermedio | `JSON` (Semantic IR), `WIT` (contrato de interfaz) y `YAML` (suite de pruebas independiente). |
| **4. `wasma verify`** | Wasma CLI (sin LLM) | Valida esquema, tipos y operadores; si algo falla, devuelve diagnósticos estructurados (`--format json`) para corregir el IR. |
| **5. `wasma build`** | Wasma CLI (sin LLM) | Compila determinísticamente el componente `.wasm` junto con su hash `SHA-256`. |
| **6. `wasma test`** | Wasma CLI (sin LLM) | Ejecuta los casos `YAML` contra el `.wasm` compilado para comprobar el comportamiento. |
| **7. `inspect` & `profile`** | Wasma CLI (sin LLM) | `wasma inspect` descubre firmas WIT e imports/exports sin ejecutar código guest; `wasma profile` mide el consumo de fuel y sugiere presupuestos. |
| **8. `wasma run`** | Runtime (sin LLM) | Invoca el componente en un **Store efímero** con argumentos tipados (`--args-json`), cuotas de `--fuel` y políticas de permisos explícitas. |

La verificación estructural no sustituye las pruebas de comportamiento ni garantiza
que una especificación refleje correctamente la intención humana.

## Tu primer recorrido

1. [Instala la CLI](/docs/installation/) desde el repositorio.
2. [Construye tu primer componente](/docs/first-component/) con un ejemplo mínimo offline (`identity.json`).
3. Recorre el ejemplo completo [De especificación a WASM](/docs/ai-workflow/) (reglas de negocio, contrato WIT y demo interactiva).
4. **Empieza a construir:** copia el [prompt para agentes](/docs/ai-workflow/#prompt-para-agentes) y úsalo con tu propia especificación Markdown.
5. Consulta [Semantic IR (v1.0)](/docs/semantic-ir/), [inspección, ejecución y control de fuel](/docs/execution-and-fuel/), los [conceptos](/docs/concepts/), las [fronteras de seguridad](/docs/security/) y los [videos y recursos](/docs/resources/).

## Dos momentos diferentes

**Construcción:** el código de la herramienta interpreta especificaciones, genera o
lee IR, verifica contratos y compila. El modo LLM real requiere un proveedor externo.

**Ejecución:** el runtime carga el artefacto, aplica las opciones de verificación y
recursos seleccionadas, e invoca una exportación. No necesita llamar a un modelo.

## Alcance actual

- Diez subcomandos: `init`, `verify`, `build`, `test`, `inspect`, `profile`, `run`, `exec`, `serve` y `publish`.
- Invocación tipada consciente del contrato WIT (incluyendo `--args-json` y valores negativos), manifiestos de aplicación (`wasma.app.yaml`, `ADR-014`) y diagnósticos estructurados en JSON.
- **Wasma Agent Skill `0.2.0`** (`skills/wasma/`) y Agent Context Pack versionados e independientes del proveedor de LLM.
- Políticas de permisos *deny-by-default* (`Requested ∩ Granted`), presupuestos externos (`CapabilityBudget`, `ADR-015`), protección SSRF en HTTP saliente, aislamiento por invocación y límites configurables de fuel y memoria.
- **Semantic IR `v1.0` estable congelado** (`ADR-019`, retrocompatible `v0.5`–`v1.0`): `i64`, aritmética comprobada, punto fijo `mul_div_round`, `let`/`local`, `string` UTF-8 (`is_empty`, `starts_with`, `contains`), `result<T, E>`, `option<T>` y `list<T>` acotado sin closures; composición multi-componente (`ADR-018`) y guía de integración [Node.js / TypeScript](/docs/examples/node-ts/) (POC).

Consulta el [roadmap](/roadmap/) para distinguir hitos y ampliaciones pendientes.

## Fuentes y contribuciones

El código vive en [GitHub](https://github.com/Kaddo-kdd/wasma). Las issues,
releases y la [guía de contribución](https://github.com/Kaddo-kdd/wasma#contribuir)
son los canales del proyecto. No necesitas una cuenta en este sitio para leer o probar.
