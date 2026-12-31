---
title: Qué es Wasma
description: De especificaciones funcionales a componentes WebAssembly verificables y ejecutables.
---

**Build with AI. Verify with contracts. Run without AI.**

Wasma conecta **especificación, verificación y ejecución**. Una narrativa puede convertirse
en `SystemSpec`, después en Semantic IR, y finalmente en un componente WebAssembly.
El runtime ejecuta componentes sin depender de un LLM ni del compilador.

El proyecto está en desarrollo activo hacia su versión **v0.1.0** (INI-009). **Wasma es la identidad técnica oficial del proyecto** (conocido durante su fase de desarrollo preliminar como *Agent Native*; consulte [ADR-008](https://github.com/Kaddo-kdd/wasma/blob/main/knowledge/tech/decisions/ADR-008-identidad-tecnica-migracion-wasma.md)). La CLI canónica se distribuye como `wasma`, los paquetes oficiales se publican bajo `wasma-*` y la configuración emplea el prefijo `WASMA_LLM_*`.

## Cómo funciona el flujo (LLM → Wasma CLI → Runtime)

Wasma separa claramente lo que ocurre **en tiempo de construcción con un LLM** de lo que
ocurre **de forma determinista en la CLI y el runtime** (sin LLM):

![Diagrama de arquitectura de Wasma v0.3.0: Fase 1 de construcción con LLM (Especificación Markdown, LLM o Agente con Wasma Agent Skill, artefactos JSON, WIT y YAML) y Fase 2 determinista sin LLM en Wasma CLI y Runtime (wasma verify, wasma build, wasma test, inspect y profile, y wasma run con --args-json y fuel), con ciclo de retroalimentación de diagnósticos estructurados hacia el LLM](/images/wasma-flow-diagram.jpg)

| Etapa | Dónde ocurre | Qué sucede |
| --- | --- | --- |
| **1. Especificación** | Humano | Defines las reglas de negocio, fronteras y criterios de aceptación en Markdown (`.md`). |
| **2. LLM / Agente** | Construcción (con IA) | Traduce la especificación a artefactos declarativos y corrige cualquier diagnóstico devuelto por la CLI. |
| **3. Artefactos** | Contrato intermedio | `JSON` (Semantic IR), `WIT` (contrato de interfaz) y `YAML` (suite de pruebas independiente). |
| **4. `wasma verify`** | Wasma CLI (sin LLM) | Valida esquema, tipos y operadores; si algo falla, devuelve un diagnóstico exacto para corregir el IR. |
| **5. `wasma build`** | Wasma CLI (sin LLM) | Compila determinísticamente el componente `.wasm` junto con su hash `SHA-256`. |
| **6. `wasma test`** | Wasma CLI (sin LLM) | Ejecuta los casos `YAML` contra el `.wasm` compilado para comprobar el comportamiento. |
| **7. `wasma run`** | Runtime (sin LLM) | Invoca el componente en un **Store efímero** con cuotas de `--fuel` y políticas de permisos explícitas. |

La verificación estructural no sustituye las pruebas de comportamiento ni garantiza
que una especificación refleje correctamente la intención humana.

## Tu primer recorrido

1. [Instala la CLI](/docs/installation/) desde el repositorio.
2. [Construye tu primer componente](/docs/first-component/) con un ejemplo mínimo offline (`identity.json`).
3. Recorre el ejemplo completo [De especificación a WASM](/docs/ai-workflow/) (reglas de negocio, contrato WIT y demo interactiva).
4. **Empieza a construir:** copia el [prompt para agentes](/docs/ai-workflow/#prompt-para-agentes) y úsalo con tu propia especificación Markdown.
5. Consulta [inspección, ejecución y control de fuel](/docs/execution-and-fuel/), los [conceptos](/docs/concepts/) y las [fronteras de seguridad](/docs/security/).

## Dos momentos diferentes

**Construcción:** el código de la herramienta interpreta especificaciones, genera o
lee IR, verifica contratos y compila. El modo LLM real requiere un proveedor externo.

**Ejecución:** el runtime carga el artefacto, aplica las opciones de verificación y
recursos seleccionadas, e invoca una exportación. No necesita llamar a un modelo.

## Alcance actual

- Cinco subcomandos: `build`, `verify`, `test`, `run` y `publish`.
- Políticas de permisos, aislamiento entre invocaciones y límites configurables.
- Semantic IR v0.6 experimental con `--experimental`.
- Baseline WASI con I/O controlada en memoria, sin prometer compatibilidad universal.

Consulta el [roadmap](/roadmap/) para distinguir hitos y ampliaciones pendientes.

## Fuentes y contribuciones

El código vive en [GitHub](https://github.com/Kaddo-kdd/wasma). Las issues,
releases y la [guía de contribución](https://github.com/Kaddo-kdd/wasma#contribuir)
son los canales del proyecto. No necesitas una cuenta en este sitio para leer o probar.
