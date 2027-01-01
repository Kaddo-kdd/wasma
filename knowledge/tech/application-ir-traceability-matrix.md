# Application Requirements to Semantic IR Traceability Matrix & `IR v1.0` Exit Contract (`WI-022`)

> **Work Item:** `WI-022` (`INI-030` / `EP-015` / `PLAN-003` M0)
> **Baseline auditado:** **Wasma `v0.4.0`** (`Cargo.toml`, `crates/ir`, `crates/compiler`, `crates/runtime`, `crates/cli`)
> **Documentos base reconciliados:** `WI-021` (`completed`), `ADR-010`, `ADR-011`, `ADR-012`, `knowledge/tech/semantic-ir-capability-inventory.md`

---

## 1. Reconciliación del Baseline (`v0.4.0` / `WI-021`)

| Artefacto / Versión | Estado real verificado | Evidencia / ADR | Decisión de continuidad en `PLAN-003` |
| :--- | :--- | :--- | :--- |
| **Semantic IR `v0.5`** | **Estable** | `crates/ir`, `crates/compiler`, `cli_e2e` | Compatibilidad retroactiva obligatoria hasta `v1.0`. |
| **Semantic IR `v0.6`** | **Estable por defecto** | `ADR-010`, `ir_v06_experimental.rs` | Base estable para `string` UTF-8 y `result<T, E>` plano. |
| **Semantic IR `v0.7`** | **Experimental (`--experimental`)** | `ADR-011`, `ir_v07_runtime.rs` | Candidato a promoción estable en `M1`–`M2` tras validación CLI. |
| **Semantic IR `v0.8`** | **Experimental (`--experimental`)** | `ADR-012`, `ir_v08_runtime.rs` | Candidato a promoción estable en `M2` tras validación CLI/comercio. |
| **Evaluación multi-dominio (`IR-P5`)** | **Completado** | `ir_evolution_benchmark.rs`, `skills/wasma/` | Reutilizado como línea base para `INI-048` y `IR v1.0`. |
| **Distribución (`INI-013`)** | **En curso (externo)** | `v0.4.0` publicada; Homebrew/Scoop/`install.sh` activos; WinGet PR `#511004` actualizado | Se preserva en `PLAN-002` sin duplicación. |
| **Piloto externo (`INI-026` / `AN-075`)** | **Abierto (externo)** | Metodología y baseline preservados | Se extiende para aplicaciones en `INI-052` sin alterar baselines previos. |

---

## 2. Principio de Frontera: Núcleo Semántico vs. Adaptador WASI / Host

Conforme a `PLAN-003` y `ADR-013`, **no todo requisito de una aplicación pertenece al Semantic IR**:

- **Pertenece al Semantic IR (núcleo semántico puro):** tipos de dominio, reglas de negocio deterministas, validaciones, aritmética de negocio, colecciones acotadas, contratos de entrada/salida tipados e invocación declarativa de interfaces WIT importadas.
- **Pertenece a la capa de Adaptador / Host / Manifiesto (fuera del IR):** parsing de flags CLI, enrutamiento HTTP, sockets/TLS, allowlists de red/SSRF, directorios preabiertos de filesystem, timeouts de pared, concurrencia y políticas `Requested ∩ Granted`.

---

## 3. Matriz de Trazabilidad: Requisitos de Aplicaciones → Semantic IR

| Dominio | Requisito de aplicación | Capa responsable | Estado actual (`v0.4.0`) | Brecha / Candidato (`INI-030`) |
| :--- | :--- | :--- | :--- | :--- |
| **CLI (`M2`)** | Lógica de negocio entera/booleana/records | **Semantic IR** | **Cubierto (estable `v0.5`)** | Ninguna |
| **CLI (`M2`)** | Mensajes de texto UTF-8 y errores tipados `result<T, E>` | **Semantic IR** | **Cubierto (estable `v0.6`)** | Ninguna |
| **CLI (`M2`)** | Cálculos financieros `i64`, overflow checked, punto fijo (`mul_div_round`), `let`, `option<T>` | **Semantic IR** | **Cubierto (`--experimental` `v0.7`)** | Promover a estable en `M1`–`M2` |
| **CLI (`M2`)** | Agregaciones sobre listas numéricas/booleanas (`list<i32\|i64\|bool>`) | **Semantic IR** | **Cubierto (`--experimental` `v0.8`)** | Promover a estable en `M2` |
| **CLI (`M2`)** | Inyección de `args`, `env`, `stdin`/`stdout`/`stderr`, `exit code` | **Adaptador WASI / Runtime** | **Parcial (`wasi.rs`, `AN-050`)** | Exponer en `INI-037` (no en IR) |
| **CLI (`M2`)** | Acceso a filesystem preabierto y política de rutas | **Adaptador WASI / Runtime** | **Constantes en `policy.rs`** | Implementar en `INI-038` (no en IR) |
| **CLI (`M2`)** | Procesamiento de texto/JSON (búsqueda, split/trim, listas de `string`) | **Semantic IR (`v0.9`)** | **Brecha real** | `WI-CANDIDATE-005` / `WI-CANDIDATE-008` |
| **HTTP (`M3`)** | Transporte HTTP, listener, enrutamiento de rutas, headers y streaming de red | **Adaptador WASI HTTP / Host** | **No implementado** | `INI-040` / `INI-041` (no en IR) |
| **HTTP (`M3`)** | Allowlist de destinos salientes, mitigación SSRF, timeouts y límites de payload | **Runtime / Policy** | **No implementado** | `INI-042` / `INI-035` (no en IR) |
| **HTTP (`M3`)** | Decisiones tipadas con códigos de estado/motivo (`enum` / `variant`) | **Semantic IR (`v0.9`)** | **Brecha real** | `WI-CANDIDATE-008` |
| **HTTP (`M3`)** | Respuestas estructuradas con listas de `Record` o `string` y tipos compuestos anidados | **Semantic IR (`v0.9`)** | **Brecha real** | `WI-CANDIDATE-008` |
| **HTTP (`M3`)** | Invocación de capacidades externas desde negocio con manejo tipado de errores | **Semantic IR + WIT** | **Parcial (`import_call` en `v0.5`)** | `WI-CANDIDATE-007` / `WI-CANDIDATE-010` |
| **Composición (`M4`)** | Ensamblaje de componentes por contratos WIT (`wac` / `wasm-tools`) | **Toolchain / Compiler** | **No implementado** | `INI-044` (no en IR) |
| **Composición (`M4`)** | Recursos WIT (`resource`), handles y ownership/borrowing | **Semantic IR (`v0.9` / spike)** | **Brecha real (solo si requerido por spike)** | `WI-CANDIDATE-006` / `WI-CANDIDATE-009` |

---

## 4. Contrato de Salida hacia `Semantic IR v1.0` (Meta transversal de `PLAN-003`)

`Semantic IR v1.0` se considerará listo para promoción a **estable** cuando se cumplan todas las condiciones siguientes:

### 4.1. Alcance objetivo de `Semantic IR v1.0`

1. **Estabilidad garantizada de `v0.5` + `v0.6`:** retrocompatibilidad 100% preservada.
2. **Promoción a estable de `v0.7` (`M1`–`M2`):** `i64`, `checked_add/sub/mul/div`, `mul_div_round` (`trunc`/`half_up`), `let`/`local` inmutables, `option<T>`.
3. **Promoción a estable de `v0.8` (`M2`):** `list<T>` acotado sin closures (`list.new`, `list.len`, `list.get`, `list.sum`, `list.count_gte`) bajo límites de `--fuel` y `--max-memory-bytes`.
4. **Extensiones `v0.9` impulsadas por aplicaciones (`M3`–`M4`):**
   - `enum` y `variant` (necesarios para códigos de motivo, estados HTTP y decisiones estructuradas).
   - Operaciones básicas y deterministas sobre `string` y listas de `string`/`Record` acotadas.
   - Invocación declarativa de capacidades externas vía `import_call` con errores tipados (`result<T, E>`).
   - *(Condicional a spike `WI-CANDIDATE-006`)*: soporte mínimo de handles/recursos WIT solo si el adaptador de aplicación no puede encapsularlos limpiamente.

### 4.2. Explícitamente fuera de `Semantic IR v1.0`

- Bucles no acotados (`while`/`loop` arbitrarios), recursión general o closures de primera clase.
- Primitivas de red, sockets, HTTP, filesystem o proveedores cloud dentro del IR.
- Estado global mutable entre invocaciones (preservando `ADR-005`).

### 4.3. Criterios de promoción formal a `Semantic IR v1.0`

- [ ] JSON Schema oficial `semantic-ir-v1.0.schema.json` congelado y versionado junto con schemas históricos (`v0.5`–`v0.9`).
- [ ] Retrocompatibilidad verificada en CI: suites completas de `v0.5`, `v0.6`, `v0.7`, `v0.8` y `v0.9` pasan sin regresiones.
- [ ] Validado en las aplicaciones de referencia CLI y HTTP de `M6` (`INI-050`, `INI-051`) y en evaluaciones cross-agent con suites independientes (`INI-048`).
- [ ] `skills/wasma/` y documentación pública sincronizadas con `v1.0`.
- [ ] ADR formal de promoción a `Semantic IR v1.0` aprobada.
