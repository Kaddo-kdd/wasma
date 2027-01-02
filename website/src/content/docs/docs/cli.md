---
title: Referencia CLI
description: Los diez subcomandos reales de wasma v0.6.1 — init, verify, build, inspect, profile, run, exec, serve, test y publish.
---

La referencia se contrasta con
[`crates/cli/src/cli.rs`](https://github.com/Kaddo-kdd/wasma/blob/main/crates/cli/src/cli.rs).
Usa `wasma --help` y `wasma <comando> --help` para tu instalación concreta.

## Comandos (`v0.6.1`)

| Comando              | Entrada y propósito                                                       | Opciones principales                                                          |
| -------------------- | ------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| `init <dir>`         | Inicializa un proyecto de aplicación reproducible (`cli` o `http`)        | `--template cli\|http`, `--name`                                              |
| `verify <input>`     | Verifica `.md`, Semantic IR `.json` (`v0.1`–`v1.0`) o `wasma.app.yaml`    | `--experimental`                                                              |
| `build <input>`      | Compila narrativa, Semantic IR o `wasma.app.yaml` (+ adaptadores `.wasi-http.wasm` / `.wasi-cli.wasm` e `.integrity.json`) | `--output`, `--component`, `--mode`, `--experimental` |
| `inspect <artifact>` | Inspecciona `.wasm` o `wasma.app.yaml` sin ejecutar código guest          | `--format json` (global)                                                      |
| `profile`            | Perfila fuel empírico por función contra una suite YAML                   | `--component`, `--suite`, `--fuel-ceiling`, `--safety-margin`, `--max-budget` |
| `run`                | Invoca una exportación con tipos del contrato y cuotas                    | `--component`, `--function`, `--args-json`, `--fuel`, argumentos posicionales |
| `exec <component>`   | Ejecuta una aplicación WASI Command (`wasi:cli/run`) deny-by-default      | `--allow-stdio`, `--env KEY=VAL`, `--dir HOST:GUEST[:ro\|rw]`, `--stdin`, `--fuel`, `-- <args>` |
| `serve <target>`     | Sirve un `.wasm` o `wasma.app.yaml` sobre `hyper+tokio` (dual-mode `function` / `wasi-http`), `/healthz`, `/startupz`, `/readyz`, `/metrics`, `strictest-wins`, HTTP/HTTPS saliente autorizado y perfil `--strict` | `--mode auto\|function\|wasi-http`, `--strict`, `--expected-sha256`, `--integrity-manifest`, `--signature`, `--public-key`, `--shutdown-grace-ms`, `--bind` (o `PORT`), `--route METHOD:/path=fn`, `--fuel`, `--max-concurrency`, `--socket-timeout-ms`, `--max-request-bytes`, `--max-output-bytes`, `--allow-http-host`, `--allow-http-scheme`, `--allow-http-method`, `--max-external-calls`, `--tls-ca-cert` |
| `test`               | Ejecuta suites de aceptación YAML                                         | `--suite`, `--component`                                                      |
| `publish`            | Publica en almacén local versionado                                       | `--spec`, `--dist-dir`, `--source-wi`, `--git-commit`, `--mode`               |

`build`, `verify`, `inspect`, `exec` y `serve` reciben el archivo objetivo como argumento posicional. La opción `--spec` pertenece a `publish`, no a `build`.

## Inicio rápido de aplicaciones (`init`, `exec`, `serve`)

Consulta el modelo conceptual en [Aplicaciones CLI y HTTP](/docs/applications/), el esquema en [Manifiesto de aplicación](/docs/app-manifest/) y los tutoriales completos en [API HTTP (`wasma serve`)](/docs/examples/http-api/) y [Aplicación CLI (`wasma exec`)](/docs/examples/cli-app/).

```sh
# 1. Crear proyecto HTTP verificable, compilarlo y probarlo
wasma init mi-api --template http
wasma verify mi-api/wasma.app.yaml
wasma build mi-api/component.json -o mi-api/app.wasm
wasma test --component mi-api/app.wasm --suite mi-api/tests/suite.yaml

# 2. Servir localmente con aislamiento por solicitud y límite de fuel
wasma serve mi-api/app.wasm \
  --bind 127.0.0.1:8080 \
  --route POST:/discount=compute_discount \
  --fuel 100000

# 3. Invocar el endpoint enviando argumentos en el body JSON
curl -X POST http://127.0.0.1:8080/discount \
  -H "Content-Type: application/json" \
  -d "[2000, 5]"

# 4. Crear y ejecutar una app CLI desde plantilla (vía manifiesto o run)
wasma init mi-cli --template cli
wasma build mi-cli/wasma.app.yaml --output mi-cli/dist
wasma exec mi-cli/wasma.app.yaml -- 2000 5

# 5. Ejecutar un componente WASI Command (wasi:cli/run) con permisos explícitos
wasma exec app.wasm --allow-stdio --env MODE=prod --dir ./data:/data:ro --fuel 200000 -- arg1
```

## Modos de construcción (`build --mode`)

| Modo          | Qué hace                                              | Qué requiere                                                  |
| ------------- | ----------------------------------------------------- | ------------------------------------------------------------- |
| `synthesizer` | Transformaciones heurísticas deterministas, limitadas | Especificación compatible; no interpreta narrativa arbitraria |
| `fixtures`    | Artefactos predefinidos para casos soportados         | Fixture reconocido                                            |
| `real`        | Generación mediante proveedor LLM y validación del IR | Configuración del proveedor y `WASMA_LLM_KEY` (o alias legado `AGENT_NATIVE_LLM_KEY`) |

El adaptador real también utiliza `WASMA_LLM_ENDPOINT` y
`WASMA_LLM_MODEL` según configuración. De acuerdo con ADR-008, `WASMA_LLM_*` es la configuración canónica; si se detecta `AGENT_NATIVE_LLM_*` se emite un aviso formal sin exponer credenciales. No introduzcas claves en esta web,
capturas o archivos versionados. El runtime no requiere esas credenciales.

## Opciones de ejecución (`run`)

`--fuel`, `--max-memory-bytes` y `--max-table-elements` configuran límites.
`--verify` habilita verificaciones previas con `--expected-sha256`, `--manifest`
o firma `--signature` y `--public-key`, según el contrato de verificación.
Para ejemplos de tipos soportados, errores de invocación y estimación de fuel,
consulta [Inspección, ejecución y control de fuel](/docs/execution-and-fuel/),
[Semantic IR (v1.0)](/docs/semantic-ir/) y [De especificación a WASM](/docs/ai-workflow/).

No confundas `verify <input>` con `run --verify`: el primero valida la entrada
declarativa (IR, Markdown o `wasma.app.yaml`); el segundo comprueba integridad y procedencia criptográfica del `.wasm` antes de invocarlo.

## Salida y errores

La opción global `--format human` es la predeterminada; `--format json` facilita
automatización y uso por agentes IA. Código `0`: éxito. Código `1`: fallo de dominio. Código `2`: error
de argumentos o I/O. Comprueba el código de salida además del texto mostrado.

La publicación de CLI (`publish`) se realiza en un almacén local: no es un registro remoto ni
un despliegue del sitio web.
