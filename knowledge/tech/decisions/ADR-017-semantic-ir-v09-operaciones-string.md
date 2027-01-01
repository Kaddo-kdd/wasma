# ADR-017: Semantic IR `v0.9` (`--experimental`) — Predicados Deterministas sobre `string`

- **Estado:** Aceptado (`PLAN-003` M3 — Hito 2 hacia `Semantic IR v1.0`, `WI-029`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `INI-030`
- **Relacionado con:** `ADR-010`, `ADR-012`, `ADR-016`, `WI-022`

---

## 1. Contexto

Las aplicaciones CLI y HTTP (`M2`–`M3`) requieren frecuentemente validaciones declarativas de texto (rutas HTTP, prefijos de encabezados, validación básica de identificadores/correos, entradas vacías) sin introducir expresiones regulares no acotadas ni asignaciones dinámicas complejas.

## 2. Decisión

Se introduce **Semantic IR `v0.9`** detrás de `--experimental` con tres predicados deterministas sobre `string` (`-> bool`) implementados directamente sobre la memoria lineal guest sin asignaciones dinámicas:

- `string.is_empty(value)` — verifica `len == 0` en `O(1)`.
- `string.starts_with(value, prefix)` — comparación byte a byte UTF-8 acotada a `prefix.len`, gobernada por `--fuel`.
- `string.contains(value, needle)` — búsqueda de subcadena determinista gobernada por `--fuel` (demostrada contención con `FuelExhausted` bajo presupuestos ajustados).

## 3. Consecuencias

- Prepara el último escalón técnico hacia **`Semantic IR v1.0`** (`M5`–`M6`) sin romper `v0.5`–`v0.8`.
- Evita expresiones regulares (`regex`) en el núcleo semántico (protegiendo contra ReDoS y manteniendo coste predecible por fuel).
