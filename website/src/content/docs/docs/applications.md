---
title: Aplicaciones CLI y HTTP
description: Ciclo completo paso a paso para inicializar, verificar, compilar, probar y ejecutar aplicaciones CLI y HTTP con Wasma v0.5.0.
---

Desde **Wasma v0.5.0**, el CLI incorpora un ciclo completo para crear y ejecutar
aplicaciones **HTTP** y **CLI** a partir de plantillas reproducibles (`wasma init`),
manifiestos declarativos (`wasma.app.yaml`) y aislamiento por invocación sin
dependencia de un LLM en tiempo de ejecución.

## 1. Aplicación HTTP de principio a fin

### Paso 1 — Inicializar el proyecto

```sh
wasma init mi-api --template http
```

Crea la siguiente estructura en `mi-api/`:

- `wasma.app.yaml` — manifiesto declarativo de la aplicación (`kind: http`, entrypoint, límites de fuel/memoria/payload).
- `specification.md` — especificación funcional legible por humanos y agentes IA.
- `component.json` — implementación declarativa en Semantic IR.
- `tests/suite.yaml` — suite de aceptación declarativa.

### Paso 2 — Verificar el manifiesto y compilar

Puedes compilar directamente el manifiesto (`wasma.app.yaml`) o el archivo `component.json`:

```sh
wasma verify mi-api/wasma.app.yaml
wasma build mi-api/component.json -o mi-api/app.wasm
```

*(Si prefieres compilar a través del manifiesto, ejecuta `wasma build mi-api/wasma.app.yaml --output mi-api/dist`, lo que genera `mi-api/dist/app.wasm` junto con su manifiesto de integridad `.integrity.json`.)*

### Paso 3 — Ejecutar las pruebas de aceptación

`wasma test` recibe `--component` y `--suite` de forma explícita:

```sh
wasma test --component mi-api/app.wasm --suite mi-api/tests/suite.yaml
```

### Paso 4 — Inspeccionar el artefacto compilado

Antes de exponer una ruta, inspecciona las funciones y parámetros que expone el `.wasm`:

```sh
wasma inspect mi-api/app.wasm
```

### Paso 5 — Levantar el servidor HTTP local (`wasma serve`)

```sh
wasma serve mi-api/app.wasm \
  --bind 127.0.0.1:8080 \
  --route POST:/discount=compute_discount \
  --fuel 100000
```

Cada solicitud HTTP se ejecuta dentro de un `Store` efímero independiente en Wasmtime,
con límites explícitos de `fuel`, memoria lineal y tamaño máximo de payload (`--max-request-bytes`).

### Paso 6 — Probar el endpoint (`curl`, PowerShell o Postman)

`wasma serve` lee los argumentos desde el **body JSON** de la petición (no desde *query params*):

- **Arreglo JSON posicional (recomendado — funciona siempre, tanto en Core WASM como en Component Model):**

```bash
# Bash / Linux / macOS
curl -X POST http://127.0.0.1:8080/discount \
  -H "Content-Type: application/json" \
  -d "[2000, 5]"
```

```powershell
# Windows PowerShell (curl.exe)
curl.exe -X POST http://127.0.0.1:8080/discount -H "Content-Type: application/json" -d "[2000, 5]"

# Windows PowerShell (nativo)
Invoke-RestMethod -Method Post -Uri http://127.0.0.1:8080/discount -ContentType "application/json" -Body '[2000, 5]'
```

- **Objeto JSON con nombres:**
  - En módulos **Core WASM** (como los compilados desde `ir_version: "0.1"`), el binario no almacena nombres de parámetros, por lo que `wasma inspect` los expone como `arg0`, `arg1`, etc.:
    ```json
    { "arg0": 2000, "arg1": 5 }
    ```
  - En componentes **WebAssembly Component Model** con contrato WIT, `wasma inspect` preserva los nombres reales del contrato (se aceptan tanto en `kebab-case` como en `snake_case`, por ejemplo `{"subtotal_cents": 2000, "discount_cents": 5}`).

- **Respuesta esperada (`200 OK`):**

```json
{
  "result": 1995,
  "fuel_consumed": 15
}
```

---

## 2. Aplicación CLI de principio a fin

Existen dos modalidades complementarias para aplicaciones CLI en Wasma:

### Modalidad A — Proyecto desde plantilla Semantic IR (`wasma init --template cli` + `wasma run`)

#### Paso 1 — Inicializar el proyecto

```sh
wasma init mi-cli --template cli
```

Genera `wasma.app.yaml` (`kind: cli`), `specification.md`, `component.json` y `tests/suite.yaml`.

#### Paso 2 — Verificar, compilar y probar

```sh
wasma verify mi-cli/wasma.app.yaml
wasma build mi-cli/wasma.app.yaml --output mi-cli/dist
wasma test --component mi-cli/dist/app.wasm --suite mi-cli/tests/suite.yaml
```

#### Paso 3 — Ejecutar con `wasma exec` (vía manifiesto) o `wasma run`

```sh
# Opción 1: ejecutar directamente usando el manifiesto wasma.app.yaml (aplica los límites del manifiesto)
wasma exec mi-cli/wasma.app.yaml -- 2000 5

# Opción 2: invocar la función exportada explícitamente sobre el .wasm
wasma inspect mi-cli/dist/app.wasm
wasma run --component mi-cli/dist/app.wasm --function compute_discount 2000 5
```

También puedes pasar los argumentos en formato JSON y fijar un presupuesto de fuel:

```sh
wasma run --component mi-cli/dist/app.wasm --function compute_discount --args-json "[2000, 5]" --fuel 100000
```

### Modalidad B — Componentes WASI Command (`wasma exec`)

Si dispones de un componente compilado al contrato estándar **WASI Command** (`wasi:cli/run@0.2.0`, por ejemplo compilado a `wasm32-wasip2`), puedes ejecutarlo bajo política estricta *deny-by-default* con `wasma exec`:

```sh
wasma exec app.wasm \
  --allow-stdio \
  --allow-env \
  --env MODE=prod \
  --dir ./data:/data:ro \
  --fuel 200000 \
  -- arg1 arg2
```

- Sin `--allow-stdio` (o `--allow-stdin` / `--allow-stdout` / `--allow-stderr`), el componente no tiene acceso a consola.
- Sin `--allow-env` y `--env KEY=VALUE`, el componente no recibe variables de entorno (nunca se hereda el entorno del host).
- Sin `--dir HOST:GUEST[:ro|rw]`, el acceso a filesystem permanece bloqueado y protegido contra *path traversal*.

## Siguientes pasos

- Consulta [Referencia CLI](/docs/cli/) para todas las opciones y códigos de salida.
- Revisa [Semantic IR (v1.0)](/docs/semantic-ir/) para los tipos y operadores disponibles al escribir `component.json`.
- Consulta [Inspección, ejecución y fuel](/docs/execution-and-fuel/) para perfilar presupuestos de `fuel` con `wasma profile`.
