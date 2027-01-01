# ADR-018: Composición Multi-Componente Verificada y Observabilidad por Componente

- **Estado:** Aceptado (`PLAN-003` M4 — `EP-020` / `INI-044`..`INI-046` / `WI-030`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `EP-020`
- **Relacionado con:** `ADR-001`, `ADR-004`, `ADR-005`, `ADR-013`, `ADR-014`

---

## 1. Contexto

Las aplicaciones verificables necesitan ensamblar múltiples componentes de negocio independientes (p. ej. `pricing` + `discounts` + `loyalty`), validar compatibilidad contractual antes de ejecutar, permitir sustituir un componente compatible de forma controlada y atribuir el consumo de fuel, capacidades y errores a cada componente participante.

## 2. Decisión

Se introduce `crates/runtime/src/composition.rs`:

1. **`ComposedApplication`:** gestiona múltiples componentes con su `SHA-256`, grafo de dependencias validado (`ApplicationManifest`), verificación contractual de reemplazo (`replace_component` exige que todas las funciones y firmas requeridas por el contrato previo sigan existiendo con tipos idénticos) y ejecución de pipelines encadenados (`invoke_pipeline`).
2. **Observabilidad por componente (`ApplicationExecutionReport` + `ComponentExecutionTrace`):** cada ejecución asigna un `correlation_id`, registra `fuel_consumed` por componente, suma el fuel total, adjunta el `CapabilityUsageReport` y atribuye explícitamente cualquier error al `component` y `function` origen.
3. **Interoperabilidad:** el ensamblaje estático de componentes WIT en disco puede complementarse con herramientas estándar (`wac` / `wasm-tools compose`), mientras `ComposedApplication` garantiza aislamiento por Store efímero (`ADR-005`) y atribución exacta de fuel por componente.
