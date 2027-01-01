---
title: Aplicación CLI con wasma exec
description: Ejemplo reproducible paso a paso para crear, compilar, probar y ejecutar una aplicación CLI con wasma.app.yaml y componentes WASI Command.
---

Este ejemplo muestra cómo construir y ejecutar una **aplicación de línea de
comandos verificable** en Wasma reutilizando el mismo modelo declarativo
(`wasma.app.yaml` + `component.json` + `tests/suite.yaml`) y cómo ejecutar
componentes **WASI Command** (`wasm32-wasip2`) bajo política *deny-by-default*.

## Parte 1 — Aplicación CLI desde plantilla (`wasma init --template cli`)

### 1. Inicializar el proyecto

```sh
wasma init mi-cli --template cli
```

Genera `mi-cli/` con `wasma.app.yaml` (`kind: cli`), `specification.md`,
`component.json` y `tests/suite.yaml`.

### 2. Verificar el manifiesto y compilar

```sh
wasma verify mi-cli/wasma.app.yaml
wasma build mi-cli/wasma.app.yaml --output mi-cli/dist
```

Esto compila `mi-cli/dist/app.wasm` y emite su manifiesto de integridad SHA-256.

### 3. Ejecutar las pruebas declarativas

```sh
wasma test --component mi-cli/dist/app.wasm --suite mi-cli/tests/suite.yaml
```

### 4. Ejecutar la aplicación vía manifiesto (`wasma exec`)

Al pasar `mi-cli/wasma.app.yaml`, `wasma exec` resuelve automáticamente
`mi-cli/dist/app.wasm`, aplica las cuotas de `fuel` y memoria del manifiesto y
despacha los argumentos después de `--` a `entrypoint.function`:

```sh
wasma exec mi-cli/wasma.app.yaml -- 2000 5
```

Para automatización o integración con agentes IA, añade `--format json`:

```sh
wasma --format json exec mi-cli/wasma.app.yaml -- 2000 5
```

Salida JSON esperada:

```json
{
  "success": true,
  "component_path": "mi-cli/dist/app.wasm",
  "function_name": "compute_discount",
  "results": [1995],
  "results_formatted": ["1995"],
  "fuel_consumed": 15
}
```

### 5. Invocación directa por función (`wasma run`)

Si prefieres invocar directamente el binario `.wasm` especificando la función:

```sh
wasma inspect mi-cli/dist/app.wasm
wasma run --component mi-cli/dist/app.wasm --function compute_discount 2000 5
```

También admite argumentos estructurados con `--args-json`:

```sh
wasma run --component mi-cli/dist/app.wasm --function compute_discount --args-json "[2000, 5]" --fuel 100000
```

---

## Parte 2 — Componentes WASI Command (`wasm32-wasip2`)

Si dispones de un componente compilado al contrato estándar
`wasi:cli/run@0.2.0` (por ejemplo un programa Rust, Go o C compilado a
`wasm32-wasip2`), `wasma exec` lo ejecuta con permisos explícitos
*deny-by-default*:

```sh
wasma exec app-wasi.wasm \
  --allow-stdio \
  --allow-env \
  --env MODE=prod \
  --dir ./data:/data:ro \
  --fuel 200000 \
  -- arg1 arg2
```

### Garantías de aislamiento en `wasma exec`

- **Entorno aislado:** el componente nunca hereda las variables de entorno de tu
  máquina; solo recibe las declaradas con `--env KEY=VALUE`.
- **Filesystem bloqueado por defecto:** sin `--dir HOST:GUEST[:ro|rw]`, cualquier
  acceso a archivos es rechazado. Las rutas se validan contra *path traversal* (`..`).
- **Consola acotada:** `stdout` y `stderr` se capturan en memoria con tope
  configurable (`--max-output-bytes`).

## Referencias

- [Aplicaciones CLI y HTTP (arquitectura)](/docs/applications/)
- [Manifiesto de aplicación (`wasma.app.yaml`)](/docs/app-manifest/)
- [Ejemplo: API HTTP con `wasma serve`](/docs/examples/http-api/)
