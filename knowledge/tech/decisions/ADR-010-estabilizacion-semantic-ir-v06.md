---
type: adr
id: ADR-010
status: accepted
date: 2026-12-31
related_work_items:
  - WI-021
  - AN-048
  - AN-049
code:
  - crates/ir/src/model.rs
  - crates/ir/src/verifier.rs
  - crates/compiler/src/codegen.rs
  - crates/compiler/tests/ir_v06_experimental.rs
  - crates/runtime/tests/ir_v06_runtime.rs
  - crates/cli/src/cli.rs
---

# ADR-010 — Promoción de Semantic IR v0.6 (`string` UTF-8 y `result<T, E>` plano) a estable

## Context

Semantic IR v0.6 (`AN-048` / `AN-049`) introdujo cadenas UTF-8 (`string`, `string.len`, `string.concat`, igualdad `==`/`!=`) y resultados tipados (`result<T, E>`, `result.ok`, `result.err`, `result.is_ok`, `result.unwrap_ok`, `result.unwrap_err`) detrás del flag `--experimental`.

Tras la auditoría de `WI-021` (`IR-P1`), v0.6 cuenta con cobertura completa en:
- `crates/ir` (modelo `IrType`, verificador estático, diagnósticos tipados y rechazo de `result` anidado).
- `crates/compiler` (codegen Component Model determinista con canonical ABI `retptr` y contratos WIT).
- `crates/runtime` (ejecución en `Store` efímero con `HostPolicy` y límites de fuel/memoria).
- `crates/cli` (invocación tipada `--args-json`, `wasma inspect`, `wasma profile` y runner YAML).

## Decision

1. **Promover `ir_version: "0.6"` a estable por defecto:** `verify_ir()` y `compile_ir_to_wasm()` aceptan documentos `ir_version: "0.6"` sin requerir `--experimental`.
2. **Alcance estricto de `result<T, E>` en v0.6 estable:** el payload permanece **plano** (`i32`, `bool`, `string` o `Record` declarado). Los tipos `result<result<...>>` anidados se rechazan explícitamente con `E_UNKNOWN_TYPE`; el anidamiento se difiere a v0.7+.
3. **Preservación total de `ir_version: "0.5"`:** los documentos v0.5 siguen siendo estables, deterministas y continúan rechazando tipos/operadores de v0.6 (`E_UNKNOWN_TYPE`).
4. **Retrocompatibilidad de `--experimental`:** el flag `--experimental` en `wasma verify` / `wasma build` (y `VerifyOptions::experimental()` / `CompileContext::with_experimental(true)`) se mantiene operativo sin ruptura y queda reservado para futuras versiones experimentales (`v0.7+`).
5. **Desacoplamiento de versiones:** la versión SemVer de `wasma` CLI (`v0.3.x`) permanece independiente de `ir_version` (`0.5`, `0.6`, `0.7+`).

## Consequences

- Los desarrolladores y agentes de IA pueden usar `string` UTF-8 y `result<T, E>` en reglas de negocio y validaciones sin flags experimentales.
- Las integraciones existentes que aún pasen `--experimental` con documentos v0.6 siguen funcionando con bytecode bit-idéntico.
- La evolución posterior (`i64`, aritmética comprobada, `option`, `enum`, `variant`, `list<T>`) entrará bajo `ir_version: "0.7"` / `"0.8"` detrás de `--experimental` hasta contar con sus propios ADRs y evidencias.
