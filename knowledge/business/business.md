---
type: business
project_state: active
generated_by: kaddo-bootstrap
reconciled_at: 2026-12-31
reconciled_by: INI-011
template_version: 1
---

> Idioma del proyecto: **español**. Escribe este conocimiento en español. Mantén en inglés el código, los nombres de archivo, los comandos y las claves de configuración.

# Business Context

## Problem

El desarrollo de software asistido por IA ha simplificado la producción de código, pero sigue siendo difícil transformar requisitos expresados en lenguaje natural en **componentes ejecutables, verificables, portables y seguros**, especialmente cuando las reglas cambian y deben conservarse las garantías funcionales de versiones anteriores.

Un LLM puede escribir una implementación, pero esa salida no constituye por sí misma un contrato ejecutable: el resultado puede depender del lenguaje, del framework y del entorno de despliegue; también puede desviarse de los requisitos, incorporar dependencias no deseadas o generar código cuya ejecución y permisos sean difíciles de controlar. Consultar un LLM en cada operación de negocio añade latencia, costo y variabilidad, aunque en muchos casos la decisión podría ejecutarse de forma determinista.

**Wasma** (originado históricamente como *Agent Native*, migrado según [ADR-008](../tech/decisions/ADR-008-identidad-tecnica-migracion-wasma.md)) resuelve la distancia entre *intención funcional* y *software ejecutable*: transformar especificaciones y cambios incrementales en componentes WebAssembly verificables, ejecutables sin IA en tiempo de operación, con interfaces explícitas y controles de ejecución. No pretende reemplazar todos los lenguajes de programación ni afirmar que WASM siempre supera al código nativo en rendimiento.

**Propuesta de valor:**
> *From spec to wasm.*
> **Build with AI. Verify with contracts. Run without AI.**

## Users

**Usuarios principales**

- **Desarrolladores y equipos de ingeniería:** necesitan encapsular reglas de negocio y lógica verificable en componentes WebAssembly versionados, probables e independientes de la aplicación que los consume.
- **Arquitectos de software y líderes técnicos:** necesitan definir contratos WIT, límites de responsabilidades, decisiones arquitectónicas, políticas de capacidades *deny-by-default* y cuotas de ejecución para software construido con apoyo de IA.
- **Usuarios de agentes de IA (Claude Code, Codex, OpenCode, Antigravity):** necesitan una toolchain con verificación estática, compilación determinista y diagnósticos estructurados para cerrar ciclos autónomos de construcción y corrección sin depender del LLM en runtime.
- **Equipos de plataforma y desarrolladores de productos:** necesitan ejecutar extensiones o componentes intercambiables bajo límites de fuel, memoria y aislamiento por invocación desde CLI, Rust embebido o aplicaciones convencionales (JS/TS en `PLAN-002`).

**Usuarios secundarios**

- **Analistas de negocio y product owners**, trabajando con equipos técnicos para validar reglas mediante especificaciones legibles y suites de aceptación declarativas en YAML.
- **Contribuidores open source e investigadores**, interesados en Semantic IR, WebAssembly Component Model e interoperabilidad basada en contratos.

## Business goals

1. **Reducir la fricción entre especificación y ejecución verificable.** Mantener un flujo trazable *Especificación → Semantic IR → Verificación → WASM Component → Pruebas → Ejecución sin IA*.
2. **Consolidar confiabilidad, distribución y experiencia de desarrollo (`PLAN-002`).** Reconciliar gobernanza de releases, conocimiento canónico, corrección numérica de ejemplos y distribución multiplataforma.
3. **Habilitar operación autónoma por agentes de IA.** Incorporar inspección nativa (`wasma inspect`), invocación tipada por contrato WIT, diagnósticos estructurados, Agent Context Pack y Wasma Agent Skill.
4. **Facilitar integración con aplicaciones convencionales.** Evaluar y demostrar consumo de componentes desde ecosistemas JS/TS además del runtime Rust embebido y el CLI.
5. **Validar adopción con desarrolladores externos.** Ejecutar el piloto externo (`AN-075`), el reto comunitario *Wasma Challenge* y priorizar el siguiente roadmap estrictamente con evidencia empírica.
6. **Mantener un proyecto open source independiente.** Desarrollado en [`Kaddo-kdd/wasma`](https://github.com/Kaddo-kdd/wasma) bajo licencia MIT y documentado en `wasma.org`, sin dependencias obligatorias de Kaddo en runtime ni compilador.

## Constraints

**Separación de productos y fuentes.** Wasma es un producto autónomo. Kaddo gestiona el conocimiento, las decisiones arquitectónicas y el delivery del desarrollo de Wasma, pero no es una dependencia de su compilador, runtime ni CLI.

**Seguridad y confianza.** Los componentes generados se tratan como código no confiable: políticas de capacidades *deny-by-default*, límites de fuel/memoria/tablas, aislamiento de `Store` por invocación (ADR-005) y verificación de integridad SHA-256 (ADR-004, ADR-006). Un WASM válido no sustituye la revisión humana de reglas de negocio críticas.

**Compatibilidad y alcance técnico.** Wasma opera dentro de versiones documentadas de Semantic IR (`v0.5` estable, `v0.6` experimental), WIT, WebAssembly Component Model y WASI Preview 2 (baseline stdio en memoria). No se declaran estables capacidades experimentales ni se incluyen integraciones específicas con productos comerciales cerrados.

**Portabilidad operativa.** La ejecución de un componente compilado no exige Cargo/Rust ni un LLM en el entorno destino.

**Gobierno de cambios.** Evolución incremental con trazabilidad en Kaddo, criterios de aceptación verificables, evidencia real de pruebas y autorización humana explícita para commits, push y publicaciones oficiales.

## Diagrams

```mermaid
flowchart LR
    U[Desarrollador o Agente IA] --> S[Especificación Markdown]
    S --> G[Generación asistida por IA]
    G --> V[Verificación y Compilación Wasma]
    V --> A[Componente WASM + WIT versionado]
    A --> R[Runtime independiente sin LLM]
    R --> O[CLI / Host Rust / Apps]
    T[Suites YAML y Políticas] --> V
    T --> R
    R --> E[Resultados, Fuel y Evidencia]
```
