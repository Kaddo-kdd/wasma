---
type: delivery-plan
id: PLAN-002
title: 'Wasma Developer Experience, Agent Readiness & Adoption'
status: in-progress
horizon: Q1 2027 (8 semanas estimadas)
depends_on:
  - PLAN-001
objective: >-
  Consolidar Wasma como una toolchain open source para construir software
  verificable mediante inteligencia artificial, contratos explícitos y
  WebAssembly, evolucionando desde capacidades de motor hacia experiencia de
  desarrollo, preparación para agentes, integración con aplicaciones y adopción
  externa basada en evidencia.
success_criteria:
  - >-
    Gobernanza de releases reconciliada (versiones workspace/CLI/portal, GitHub
    Releases, AN-075 y AN-076) y conocimiento canónico actualizado sin
    referencias obsoletas a Agent Native.
  - >-
    Hallazgos funcionales críticos resueltos (incluyendo endurecimiento numérico
    de discount-calculator ante desbordamiento i32) con 100% de ejemplos en
    verde.
  - >-
    CLI preparada para agentes y humanos: inspección nativa de componentes
    (wasma inspect), invocación consciente de tipos WIT, diagnósticos
    estructurados y perfilado de fuel.
  - >-
    Agent Context Pack versionado y Wasma Agent Skill reutilizable validados con
    al menos 3 agentes distintos sobre pruebas independientes (>= 80% de flujos
    exitosos, 0 resultados fabricados, 0 debilitamiento de pruebas).
  - >-
    Arquitectura de integración documentada con ADR y POC reproducible en
    Node.js / TypeScript consumiendo un componente Wasma sin LLM en runtime.
  - >-
    Evidencia externa de adopción (piloto AN-075 reconciliado, reto comunitario
    de 5 días, hallazgos clasificados y entradas basadas en evidencia para
    ROADMAP-003).
milestones:
  - id: M1
    title: Technical & Release Baseline
    priority: P0
    estimated_duration: 1 week
    exit_criteria:
      - >-
        Versiones de workspace Rust, CLI, portal web y GitHub Releases
        reconciliadas; estado formal de AN-075 y AN-076 documentado.
      - >-
        Catálogos de integridad, artefactos publicados y gates de
        firma/publicación auditados sin publicación no autorizada.
      - >-
        Conocimiento canónico (business, product, capabilities, tech, lifecycle)
        actualizado preservando ADRs históricos.
      - >-
        Hallazgo de desbordamiento aritmético i32 en discount-calculator
        reproducido, resuelto y cubierto por pruebas de frontera.
      - Ejemplos oficiales validados y CI multiplataforma aprobado.
  - id: M2
    title: Agent-Ready CLI
    priority: P1
    estimated_duration: 2 weeks
    exit_criteria:
      - >-
        Inspección nativa de componentes disponible (wasma inspect y --format
        json) sin ejecutar código guest.
      - >-
        Invocación de funciones consciente de los tipos WIT declarados
        (incluyendo manejo limpio de negativos y validación de aridad/orden).
      - >-
        Contrato de diagnósticos estructurados versionado y consistente en la
        CLI.
      - >-
        Perfilado y estimación controlada de presupuestos de fuel por función y
        escenario con pruebas de regresión y documentación actualizada.
  - id: M3
    title: AI Agent Enablement
    priority: P1
    estimated_duration: 1 week
    exit_criteria:
      - >-
        Agent Context Pack estructurado y versionado (IR, WIT, YAML, CLI,
        diagnósticos, políticas, fuel y limitaciones).
      - >-
        Wasma Agent Skill reutilizable, agnóstica al proveedor de LLM,
        distribuible y documentada.
      - >-
        Flujo autónomo evaluado en al menos 3 agentes distintos sobre casos de
        aceptación independientes (sin servidor MCP inicial).
      - >-
        Evidencias reales de ejecución, tasas de éxito y limitaciones
        registradas.
  - id: M4
    title: Application Integration
    priority: P2
    estimated_duration: 3 weeks
    exit_criteria:
      - >-
        Alternativas de integración evaluadas y decisión arquitectónica
        formalizada mediante ADR.
      - >-
        POC funcional en Node.js / TypeScript consumiendo un componente
        WebAssembly de negocio genérico sin LLM en runtime.
      - >-
        Contrato de API/SDK y estrategia de distribución evaluados junto con sus
        límites de seguridad.
      - >-
        Documentación de integración, ejemplo reproducible end-to-end y smoke
        tests en CI aprobados.
  - id: M5
    title: Developer Adoption & Validation
    priority: P1
    estimated_duration: 7 weeks (en paralelo desde semana 2)
    exit_criteria:
      - >-
        Homepage y documentación comunican la propuesta de valor ("Build with
        AI. Verify with contracts. Run without AI.") y casos de uso concretos
        (WI-002 reconciliado y cerrado).
      - >-
        Piloto externo (AN-075) ejecutado o reconciliado con consentimiento
        informado y datos anonimizados.
      - >-
        Reto comunitario "Wasma Challenge — From Spec to WASM" ejecutado con
        evidencias y ejemplos de terceros.
      - >-
        Hallazgos de fricción clasificados, recursos educativos publicados y
        entradas basadas en evidencia para ROADMAP-003.
risks:
  - >-
    Desalineación entre versiones del workspace Rust (0.1.0), sitio web (0.2.0)
    y tags de GitHub Releases (v0.1.0 / v0.2.0) si no se cierra primero INI-010.
  - >-
    Bloqueo externo de aprobación en canales de terceros (PR de WinGet en
    winget-pkgs y tap de Homebrew); mitigado manteniendo descargas directas
    verificables en GitHub Releases.
  - >-
    Desbordamiento aritmético silencioso en aritmética intermedia i32 de
    ejemplos oficiales (GAP-03) antes de exponerlos a desarrolladores externos.
  - >-
    Asumir erróneamente que runtimes JS/WASM externos preservan automáticamente
    las garantías de fuel y HostPolicy de wasma-runtime (mitigado por ADR
    explícito en INI-021).
  - >-
    Auto-validación sesgada en evaluación multi-agente si el mismo agente
    redacta y ejecuta sus propias pruebas (mitigado por suites independientes en
    INI-020).
references:
  - >-
    knowledge/delivery/plans/PLAN-001-wasma-production-runtime-release-delivery.md
  - knowledge/tech/decisions/ADR-001-arquitectura-inicial.md
  - knowledge/tech/decisions/ADR-002-runtime-independiente.md
  - knowledge/tech/decisions/ADR-003-semantic-ir-v05-baseline.md
  - knowledge/tech/decisions/ADR-004-seguridad-minima-transversal.md
  - knowledge/tech/decisions/ADR-005-modelo-memoria-canonical-abi.md
  - knowledge/tech/decisions/ADR-006-empaquetado-firma-verificacion.md
  - knowledge/tech/decisions/ADR-007-plataforma-operativa-inicial-wasma.md
  - knowledge/tech/decisions/ADR-008-identidad-tecnica-migracion-wasma.md
---

# PLAN-002 — Wasma Developer Experience, Agent Readiness & Adoption

## 1. Propuesta de valor y posicionamiento

- **From spec to wasm.**
- **Build with AI. Verify with contracts. Run without AI.**

## 2. Brechas cubiertas (GAP-01..GAP-09)

- **GAP-01 (Release Governance):** reconciliación de versiones (`Cargo.toml` 0.1.0, `website/package.json` 0.2.0, releases `v0.1.0`/`v0.2.0`), firmas, catálogos de integridad, `AN-075` y `AN-076` (`INI-010`, `INI-013`).
- **GAP-02 (Knowledge Reconciliation):** actualización del conocimiento canónico eliminando referencias obsoletas a Agent Native y reconciliando estados Kaddo (`INI-011`).
- **GAP-03 (Functional Correctness):** endurecimiento numérico de `examples/specification-to-wasm` (`discount-calculator`, riesgo de overflow en `subtotal_cents * discount_pct` con `i32`) y regresión de ejemplos (`INI-012`).
- **GAP-04 (Component Discovery):** comando nativo `wasma inspect` humano y JSON sin ejecutar código guest (`INI-014`).
- **GAP-05 (Typed Invocation):** parseo de argumentos consciente del contrato WIT y evaluación de invocación estructurada JSON (`INI-015`).
- **GAP-06 (Agent Readiness):** diagnósticos estructurados versionados (`INI-016`), Agent Context Pack (`INI-018`), Wasma Agent Skill (`INI-019`) y validación multi-agente independiente (`INI-020`).
- **GAP-07 (Execution Profiling):** perfilado y estimación controlada de fuel por función (`INI-017`).
- **GAP-08 (Application Integration):** evaluación arquitectónica + ADR (`INI-021`), POC Node.js/TypeScript (`INI-022`), evaluación de SDK (`INI-023`) y documentación/CI (`INI-024`).
- **GAP-09 (Developer Adoption):** posicionamiento y casos de uso en web (`INI-025`, reutilizando `WI-002`), piloto externo (`INI-026`, reutilizando `AN-075`), reto comunitario (`INI-027`), ciclo de feedback (`INI-028`) y educación (`INI-029`).

## 3. Prioridades de Pareto (orden inicial recomendado)

1. Release Governance y Knowledge Reconciliation (`INI-010`, `INI-011`) + endurecimiento numérico (`INI-012`).
2. WebAssembly Component Inspection (`INI-014`).
3. WIT-Aware Typed Function Invocation (`INI-015`).
4. Wasma Agent Skill y Context Pack (`INI-018`, `INI-019`).
5. Adopción externa y Community Challenge (`INI-026` / `AN-075`, `INI-027`).

## 4. Mapa de releases propuesto (sujeto a reconciliación SemVer en INI-010)

- **`v0.2.x` — Reliability & Positioning:** reconciliación de releases, conocimiento, correcciones numéricas, distribución y casos de uso en el portal.
- **`v0.3.0` — Agent-Ready CLI:** `inspect`, invocación tipada WIT, diagnósticos estructurados y perfilado de fuel.
- **`v0.4.0` — Agent Enablement:** Agent Context Pack, Agent Skill y validación multi-agente.
- **`v0.5.0` — Application Integration:** ADR de integración, POC Node.js/TypeScript, evaluación de SDK y documentación.

## 5. Exclusiones explícitas (Out of Scope)

- Integración específica con Dotear o productos comerciales existentes.
- Marketplace o registro remoto administrado de componentes.
- Runtime administrado como servicio cloud o playground con ejecución remota.
- IDE propio o lenguaje de programación de propósito general.
- Implementación inmediata de servidor MCP (re-evaluar solo con evidencia de demanda).
- Expansión especulativa de Semantic IR o soporte universal de lenguajes/arquitecturas sin demanda demostrada.
- Certificación formal para sistemas de misión crítica.

## 6. Gobernanza

- Lifecycle canónico de Kaddo; no iniciar todos los Work Items simultáneamente.
- Reutilizar `AN-075`, `AN-076`, `WI-001` (`AN-081`) y `WI-002` sin duplicar alcance.
- Ninguna publicación oficial sin gates y autorización humana explícita; cero PII de participantes en Git.
