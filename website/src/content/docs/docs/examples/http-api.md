---
title: API HTTP con wasma serve
description: Ejemplo reproducible paso a paso para crear, verificar, compilar, probar y servir una API HTTP con Wasma y consultarla con curl, PowerShell o Postman.
---

Este ejemplo construye una **API HTTP de cálculo de descuentos** desde cero en
menos de dos minutos, verificada con pruebas declarativas YAML y servida
localmente con aislamiento de `Store` por solicitud y presupuesto de `fuel`.

## 1. Inicializar el proyecto HTTP

```sh
wasma init mi-api --template http
```

Esto crea `mi-api/` con cuatro archivos reproducibles:

- `mi-api/wasma.app.yaml` — manifiesto de aplicación (`kind: http`, límites de fuel/memoria/payload).
- `mi-api/specification.md` — especificación funcional (`REQ-01`).
- `mi-api/component.json` — regla de negocio en Semantic IR (`compute_discount(subtotal_cents, discount_cents)` con tope mínimo en `0`).
- `mi-api/tests/suite.yaml` — casos de aceptación independientes.

## 2. Verificar el manifiesto y compilar

```sh
wasma verify mi-api/wasma.app.yaml
wasma build mi-api/wasma.app.yaml --output mi-api/dist
```

`wasma build` genera el componente compilado `mi-api/dist/app.wasm` junto con su
manifiesto de integridad `.integrity.json` (hash SHA-256).

## 3. Ejecutar las pruebas declarativas e inspeccionar

```sh
wasma test --component mi-api/dist/app.wasm --suite mi-api/tests/suite.yaml
wasma inspect mi-api/dist/app.wasm
```

Todos los casos definidos en `tests/suite.yaml` deben aprobar (`1000 - 150 = 850`
y `100 - 250 = 0`) antes de exponer el componente por HTTP.

## 4. Levantar el servidor HTTP (`wasma serve`)

Puedes servir directamente el manifiesto `wasma.app.yaml` (aplicando sus límites
de `fuel`, memoria y payload automáticamente):

```sh
wasma serve mi-api/wasma.app.yaml \
  --bind 127.0.0.1:8080 \
  --route POST:/discount=compute_discount
```

*(También puedes pasar el binario compilado directamente: `wasma serve mi-api/dist/app.wasm --bind 127.0.0.1:8080 --route POST:/discount=compute_discount --fuel 100000`.)*

Si omites `--route`, `wasma serve` expone automáticamente `POST /` para la
función `entrypoint.function` y `POST /<funcion>` para cada exportación del
componente.

## 5. Probar el endpoint

`wasma serve` recibe los argumentos en el **body JSON** de la petición (no en
*query params*):

### Bash / Linux / macOS (`curl`)

```bash
curl -X POST http://127.0.0.1:8080/discount \
  -H "Content-Type: application/json" \
  -d "[2000, 5]"
```

### Windows PowerShell (`curl.exe` o `Invoke-RestMethod`)

```powershell
# Con curl.exe
curl.exe -X POST http://127.0.0.1:8080/discount -H "Content-Type: application/json" -d "[2000, 5]"

# Nativo de PowerShell
Invoke-RestMethod -Method Post -Uri http://127.0.0.1:8080/discount -ContentType "application/json" -Body '[2000, 5]'
```

### Postman

- **Método y URL:** `POST http://127.0.0.1:8080/discount`
- **Body → raw → JSON:** `[2000, 5]`

### Respuesta esperada (`200 OK`)

```json
{
  "result": 1995,
  "fuel_consumed": 15
}
```

### Nota sobre arreglos vs objetos JSON

- **Arreglo posicional `[2000, 5]`:** funciona siempre, tanto para módulos Core
  WASM como para componentes Component Model.
- **Objeto JSON:**
  - En módulos Core WASM (que no almacenan nombres de parámetros en el binario),
    `wasma inspect` los nombra `arg0`, `arg1`, por lo que el objeto aceptado es
    `{"arg0": 2000, "arg1": 5}`.
  - En componentes Component Model con contrato WIT, se aceptan los nombres
    reales del contrato tanto en `kebab-case` como en `snake_case` (por ejemplo
    `{"subtotal_cents": 2000, "discount_cents": 5}`).

## 6. Comportamiento ante errores y límites

- **Body inválido o parámetros faltantes:** responde `400 Bad Request` con `E_INVALID_REQUEST_BODY`.
- **Ruta no registrada:** responde `404 Not Found` con `E_ROUTE_NOT_FOUND`.
- **Payload mayor que `max_input_bytes` / `--max-request-bytes`:** responde `413 Payload Too Large` antes de instanciar el componente.
- **Agotamiento de `fuel` o memoria:** la invocación se detiene limpiamente y el servidor sigue atendiendo nuevas solicitudes en un `Store` fresco.

## Referencias

- [Desplegar esta API en AWS App Runner / ECS Fargate](/docs/examples/aws-container/)
- [Aplicaciones CLI y HTTP (arquitectura)](/docs/applications/)
- [Manifiesto de aplicación (`wasma.app.yaml`)](/docs/app-manifest/)
- [Ejemplo: Aplicación CLI con `wasma exec`](/docs/examples/cli-app/)
