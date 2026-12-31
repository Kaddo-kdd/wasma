---
title: Referencia CLI
description: Los siete subcomandos reales de wasma, sus opciones, inspección nativa, perfilado de fuel, invocación tipada y modos de generación.
---

La referencia se contrasta con
[`crates/cli/src/cli.rs`](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/src/cli.rs).
Usa `wasma --help` y `wasma <comando> --help` para tu checkout concreto.

## Comandos

| Comando              | Entrada y propósito                                    | Opciones principales                                                          |
| -------------------- | ------------------------------------------------------ | ----------------------------------------------------------------------------- |
| `verify <input>`     | Verifica `.md` o `.json`                               | `--experimental`                                                              |
| `build <input>`      | Compila narrativa o IR                                 | `--output`, `--component`, `--mode`, `--experimental`                         |
| `inspect <artifact>` | Inspecciona imports, exports y firmas sin ejecutar     | `--format json` (global)                                                      |
| `profile`            | Perfila fuel empírico por función contra una suite     | `--component`, `--suite`, `--fuel-ceiling`, `--safety-margin`, `--max-budget` |
| `run`                | Invoca una exportación con tipos del contrato y cuotas | `--component`, `--function`, `--args-json`, `--fuel`, argumentos posicionales |
| `test`               | Ejecuta aceptación YAML                                | `--suite`, `--component`                                                      |
| `publish`            | Publica en almacén local versionado                    | `--spec`, `--dist-dir`, `--source-wi`, `--git-commit`, `--mode`               |

`build` y `inspect` reciben el archivo como argumento posicional. La opción `--spec` pertenece a
`publish`, no a `build`. No hay comandos `wasma init` ni `wasma spec`.

## Modos de construcción

| Modo          | Qué hace                                              | Qué requiere                                                  |
| ------------- | ----------------------------------------------------- | ------------------------------------------------------------- |
| `synthesizer` | Transformaciones heurísticas deterministas, limitadas | Especificación compatible; no interpreta narrativa arbitraria |
| `fixtures`    | Artefactos predefinidos para casos soportados         | Fixture reconocido                                            |
| `real`        | Generación mediante proveedor LLM y validación del IR | Configuración del proveedor y `WASMA_LLM_KEY` (o alias legado `AGENT_NATIVE_LLM_KEY`) |

El adaptador real también utiliza `WASMA_LLM_ENDPOINT` y
`WASMA_LLM_MODEL` según configuración. De acuerdo con ADR-008, `WASMA_LLM_*` es la configuración canónica; si se detecta `AGENT_NATIVE_LLM_*` se emite un aviso formal sin exponer credenciales. No introduzcas claves en esta web,
capturas o archivos versionados. El runtime no requiere esas credenciales.

## Ejemplo ejecutable

El [tutorial](/docs/first-component/) proporciona los archivos de entrada completos:

```sh
wasma build identity.json --output identity.wasm
wasma run --component identity.wasm --function identity --fuel 100000 42
```

## Opciones de ejecución

`--fuel`, `--max-memory-bytes` y `--max-table-elements` configuran límites.
`--verify` habilita verificaciones previas con `--expected-sha256`, `--manifest`
o firma `--signature` y `--public-key`, según el contrato de verificación.
Para ejemplos de tipos soportados, errores de invocación y estimación de fuel,
consulta [Inspección, ejecución y control de fuel](/docs/execution-and-fuel/) y el
ejemplo [De especificación a WASM](/docs/ai-workflow/).

No confundas `verify <input>` con `run --verify`: el primero trata la entrada
semántica; el segundo comprueba integridad/procedencia del artefacto antes de invocarlo.

## Salida y errores

La opción global `--format human` es la predeterminada; `--format json` facilita
automatización. Código `0`: éxito. Código `1`: fallo de dominio. Código `2`: error
de argumentos o I/O. Comprueba el código de salida además del texto mostrado.

La publicación de CLI se realiza en un almacén local: no es un registro remoto ni
un despliegue del sitio web.
