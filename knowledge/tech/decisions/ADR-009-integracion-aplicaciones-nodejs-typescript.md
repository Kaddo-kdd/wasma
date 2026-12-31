---
id: ADR-009
title: Arquitectura de integración de componentes Wasma en aplicaciones Node.js y TypeScript
status: accepted
date: 2026-12-31
initiative: INI-021
epic: EP-013
related_adrs:
  - ADR-001
  - ADR-002
  - ADR-004
  - ADR-005
  - ADR-006
---

# ADR-009 — Arquitectura de integración en aplicaciones Node.js / TypeScript

## Contexto

Hasta `PLAN-001`, el consumo programático de componentes Wasma estaba orientado a hosts escritos en Rust (`examples/embedded-host/`) o a invocaciones manuales del CLI. En `PLAN-002` (`EP-013` / `INI-021`..`INI-024`) se requiere habilitar el consumo reproducible de componentes WebAssembly desde aplicaciones convencionales, priorizando **JavaScript y TypeScript (Node.js)**, sin comprometer las garantías de seguridad de `wasma-runtime`.

## Alternativas evaluadas

| Alternativa | Component Model / WIT | Preserva `--fuel` y `HostPolicy` | Aislamiento por invocación | Complejidad de distribución | Latencia por llamada |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A. Transpilación con `jco` (JS host)** | Sí (V8/Node) | **No** (V8 no provee fuel determinista ni `HostPolicy` de Wasma) | Parcial (mismo heap JS) | Baja (npm puro) | Muy baja (<1 ms) |
| **B. Subproceso controlado sobre `wasma` CLI (`--format json`)** | **Sí (100% nativo)** | **Sí (100% garantizado)** | **Sí (proceso + Store efímero)** | **Muy baja** (usa binario `wasma` existente) | Media (~15–60 ms por invocación) |
| **C. Bindings nativos `napi-rs` embebiendo `wasma-runtime`** | **Sí (100% nativo)** | **Sí (100% garantizado)** | **Sí (`Store` nuevo por llamada)** | Alta (compilación cruzada `.node` por OS/arch/ABI) | Muy baja (<1 ms warm) |
| **D. Host Rust embebido directo** | Sí | Sí | Sí | Solo ecosistema Rust | Muy baja (<1 ms warm) |

## Decisión

Se adopta una **arquitectura de integración en dos niveles**, priorizando garantías de seguridad verificables (*fail-explicit*, ADR-004) sobre optimización prematura:

1. **Nivel 1 (Inmediato — POC y contrato público en `INI-022`..`INI-024`):**
   Adaptador programático TypeScript (`WasmaClient`) sobre el binario `wasma` mediante subproceso controlado (`--format json inspect`, `--format json run --fuel --args-json`, `--format json profile`).
   - Preserva íntegramente las garantías de `wasma-runtime` (`HostPolicy` *deny-by-default*, presupuestos de fuel, límites de memoria/tablas, verificación SHA-256 `--verify`, y aislamiento por invocación).
   - Cero dependencias nativas de compilación en el proyecto consumidor Node.js.
   - Contrato público tipado y agnóstico al transporte (`inspect`, `invoke`, `profile`), diseñado para poder respaldarse en el futuro por bindings `napi-rs` sin cambiar la API del consumidor.

2. **Nivel 2 (Evolución futura condicionada a evidencia de adopción y latencia):**
   Bindings nativos (`napi-rs`) embebiendo `wasma-runtime` en proceso para cargas de alto throughput (<1 ms por invocación), manteniendo la misma interfaz pública `WasmaClient`.

3. **Descarte explícito de `jco` como runtime por defecto de Wasma:**
   Aunque los componentes `.wasm` generados por Wasma son estándar Component Model e interoperables con herramientas externas, `jco` en Node.js no reproduce los controles de fuel ni la política `HostPolicy` de Wasma; por tanto, no se declara equivalente en garantías de seguridad.

## Contrato de seguridad de la integración

- Toda invocación exige un presupuesto explícito de `fuel` (no se permite `fuel <= 0`).
- Ninguna invocación depende de un LLM ni de claves de API en runtime (ADR-002).
- Los errores tipados del runtime (`FuelExhausted`, `MemoryLimitExceeded`, errores de tipo/aridad o de integridad) se propagan como `WasmaRuntimeError` con `exitCode`, `errorCode` y `category` sin fallbacks silenciosos (ADR-004).
- Los componentes pueden reutilizarse por ruta/hash manteniendo aislamiento estricto de estado entre llamadas (ADR-005).

## Consecuencias

- **Positivas:** Entrega inmediata y 100% verificable en Linux, Windows y macOS; cero riesgo de debilitar el modelo de seguridad; API TypeScript lista para evolucionar a `napi-rs` si la adopción exige latencias sub-milisegundo.
- **Limitaciones conocidas:** El overhead de arranque de proceso (~15–60 ms según OS) hace que el Nivel 1 sea adecuado para reglas de negocio por solicitud o tareas de baja/media frecuencia, pero no para bucles de miles de invocaciones por segundo (documentado explícitamente en la guía de integración).
