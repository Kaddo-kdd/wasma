---
title: Conceptos principales
description: SystemSpec, Semantic IR v1.0, WIT, Manifiesto de aplicación, WebAssembly Component Model y adaptadores WASI en Wasma.
---

## SystemSpec

Representación estructurada de una especificación funcional. Organiza componentes,
contratos y requisitos para conservar contexto durante construcción y evolución.
La interpretación de una narrativa y la generación de IR son pasos distintos.

## Semantic IR (`v1.0` estable)

Representación intermedia declarativa de funciones, tipos, operaciones y requisitos
de negocio. El verificador comprueba la estructura, los tipos y los contratos antes
de compilar. No es Rust ni JavaScript generado: su repertorio de operaciones es
acotado y libre de efectos secundarios implícitos.

**`Semantic IR v1.0`** (`ADR-019`) es estable por defecto con retrocompatibilidad
`v0.1`–`v1.0` e incluye `i32`, `i64`, `bool`, `string` UTF-8, `Record`,
`result<T, E>`, `option<T>`, `list<T>` acotado (sin *closures*), aritmética
comprobada (`checked_*`), punto fijo (`mul_div_round`) y bindings inmutables
`let`/`local`. El IR **no acopla primitivas HTTP ni CLI**: esas fronteras viven
en la capa de adaptadores. Consulta la [referencia de Semantic IR](/docs/semantic-ir/).

## Manifiesto de aplicación (`wasma.app.yaml`) y adaptadores WASI

El manifiesto declarativo (`manifest_version: "1.0"`, `ADR-014`) conecta uno o más
componentes puros de negocio con su modalidad de ejecución (`cli`, `http` o
`component`), rutas HTTP (`body`, `path`, `query`, `header`), capacidades
solicitadas (`Requested ∩ Granted`) y límites de recursos (`fuel`, memoria,
concurrencia y timeouts bajo precedencia `strictest-wins`).

Durante `wasma build`, Wasma puede componer de forma **determinista y offline**
el mismo núcleo puro de negocio con adaptadores estándar **`wasi:http/incoming-handler@0.2.0`**
y **`wasi:cli/run@0.2.0`**, ejecutables sin LLM en `wasma serve`, `wasma exec` o
hosts externos compatibles como `wasmtime serve`. Consulta
[Manifiesto de aplicación](/docs/app-manifest/) y [Aplicaciones CLI y HTTP](/docs/applications/).

## WIT

WebAssembly Interface Types describe interfaces e intercambios de valores entre
componentes. Una signatura expresa un contrato, no concede automáticamente permisos.
Los imports deben estar soportados y autorizados por la política del runtime.

## WebAssembly y Component Model

WebAssembly es el formato de ejecución; Component Model añade composición e interfaces
tipadas. Wasma trabaja con un alcance específico de artefactos Core y Component Model.
No promete ejecutar cualquier módulo producido por cualquier lenguaje.

## Verificación, pruebas y ejecución

- La **verificación** revisa el IR o la especificación.
- La **compilación** genera el artefacto.
- Las **pruebas de aceptación** comprueban comportamientos definidos.
- El **runtime** invoca funciones aplicando límites y permisos.

Estas capas se complementan. La validez estructural no demuestra que el comportamiento
resuelva el problema del usuario, y una firma no demuestra seguridad del código.

## Generación y determinismo

`fixtures` carga casos predefinidos; `synthesizer` aplica reglas heurísticas; `real`
consulta un proveedor LLM. La salida generativa puede variar. El determinismo de la
compilación o del ejemplo offline no equivale a prometer narrativa libre → mismo
programa bajo cualquier proveedor o modelo.

[Ver el recorrido práctico](/docs/first-component/) · [Semantic IR v1.0](/docs/semantic-ir/) · [Manifiesto de aplicación](/docs/app-manifest/) · [Consultar el runtime](/docs/runtime/)
