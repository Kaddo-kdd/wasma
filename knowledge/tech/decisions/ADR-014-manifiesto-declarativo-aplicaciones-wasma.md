# ADR-014: Manifiesto Declarativo Versionado de Aplicaciones Wasma (`v1.0`)

- **Estado:** Aceptado (`PLAN-003` M1 — `INI-032` / `WI-024`)
- **Fecha:** 2027-01-01
- **Plan / Épica:** `PLAN-003` / `EP-016`
- **Relacionado con:** `ADR-004`, `ADR-005`, `ADR-013`

---

## 1. Contexto

Hasta `v0.4.0`, Wasma dispone de `ComponentManifest` (`version: "0.1"` en `crates/runtime/src/manifest.rs`) únicamente para declarar las capacidades solicitadas de un componente individual.

Para construir aplicaciones CLI, HTTP y compuestas (`PLAN-003`), se requiere un **manifiesto de aplicación declarativo y versionado** (`ApplicationManifest`) que describa identidad, modalidad, componentes, contratos WIT, entrypoint, dependencias, capacidades solicitadas, presupuestos de recursos, configuración estática y referencias a suites de pruebas.

---

## 2. Decisión

Se adopta **`ApplicationManifest` (`manifest_version: "1.0"`)** en YAML o JSON estricto (`#[serde(deny_unknown_fields)]`), implementado en `crates/runtime/src/app_manifest.rs` y reutilizando `ManifestCapabilities` y `HostPolicy` de `wasma-runtime`:

- **Identidad y tipo:** `manifest_version: "1.0"`, `name` (kebab-case), `version` (SemVer `X.Y.Z`), `kind: cli | http | component`.
- **Entrypoint:** `entrypoint: { component, world?, function? }` con defaults explícitos por modalidad (`wasi:cli/command@0.2.0` para `cli`, `wasi:http/proxy@0.2.0` para `http`).
- **Componentes y dependencias:** lista no vacía `components` con `{ name, source, wit?, sha256?, depends_on[] }`; el verificador exige nombres únicos, hashes SHA-256 de 64 caracteres hexadecimales cuando se declaran y **grafo de dependencias estrictamente acíclico** (sin auto-dependencias, ciclos ni referencias huérfanas).
- **Contratos WIT:** lista opcional `contracts` de identificadores WIT válidos sin duplicados.
- **Capacidades solicitadas (`Requested`):** sección `capabilities` reutilizando `ManifestCapabilities` (`wit_interfaces`, `wit_operations`, `core_imports`), sujeta estrictamente a `Requested ∩ Granted` mediante `effective_policy(&HostPolicy)`. **Declarar una capacidad en el manifiesto nunca la concede automáticamente.**
- **Presupuestos (`limits`):** separación explícita entre límites internos (`fuel`, `max_memory_bytes`, `max_table_elements`) y externos (`timeout_ms`, `max_external_calls`, `max_input_bytes`, `max_output_bytes`, `max_concurrency`), rechazando valores `0` inválidos.
- **Configuración y pruebas:** `config` (mapa estático clave-valor no sensible) y `tests` (lista de rutas a suites YAML declarativas).

---

## 3. Consecuencias

- `ComponentManifest` (`v0.1`) permanece intacto y 100% retrocompatible.
- `wasma verify` y `wasma inspect` soportan manifiestos de aplicación `.yaml`/`.yml` con salida humana y `--format json` estructurado sin ejecutar código guest.
- Las iniciativas `INI-033` (build/entrypoint), `INI-034`/`035` (proveedores y presupuestos) y `INI-044` (composición) consumen directamente `ApplicationManifest` como fuente canónica.
