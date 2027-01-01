---
title: "Wasma v0.5.1: aplicaciones CLI y HTTP desde wasma.app.yaml, firma oficial Minisign y releases 100% automatizados"
description: "Todo lo nuevo en Wasma v0.5.1: ejecución directa desde wasma.app.yaml en wasma exec y wasma serve, guías paso a paso de API HTTP y App CLI, firma oficial Ed25519 Minisign en RAM tmpfs y sincronización automática de Scoop y Homebrew."
date: 2027-01-01
tags: [Wasma, Release, CLI, HTTP, Manifiesto, Seguridad, Minisign]
---

**Wasma v0.5.1** consolida la experiencia de desarrollo de aplicaciones
verificables sobre **Semantic IR v1.0** y estrena nuestro **pipeline de release
100% automatizado con firma criptográfica oficial Minisign Ed25519**.

> **Build with AI. Verify with contracts. Run without AI.**

![Diagrama de arquitectura de Wasma v0.5.1: Fase 1 de construcción con IA (Especificación Markdown, Agente IA + Wasma Skill, Semantic IR v1.0, wasma.app.yaml, WIT y pruebas YAML) y Fase 2 determinista sin IA (wasma verify, build, test, inspect, profile y ejecución en CLI, HTTP y Host embebido)](/images/wasma-flow-diagram.jpg)

---

## 1. Ejecución directa desde `wasma.app.yaml` en `wasma exec` y `wasma serve`

En `v0.5.0` introdujimos el manifiesto declarativo de aplicación
([`wasma.app.yaml`](/docs/app-manifest/), `ADR-014`). En **`v0.5.1`** el ciclo
completo funciona directamente desde el manifiesto, tanto para **CLI** como para
**HTTP**, sin tener que repetir rutas de binarios ni presupuestos de recursos:

### Aplicación CLI (`wasma init --template cli` → `wasma exec`)

```sh
wasma init mi-cli --template cli
wasma verify mi-cli/wasma.app.yaml
wasma build mi-cli/wasma.app.yaml --output mi-cli/dist
wasma test --component mi-cli/dist/app.wasm --suite mi-cli/tests/suite.yaml
wasma exec mi-cli/wasma.app.yaml -- 2000 5
```

- `wasma exec` resuelve automáticamente `mi-cli/dist/app.wasm`, aplica las
  cuotas de `fuel` y memoria declaradas en `wasma.app.yaml` y despacha los
  argumentos después de `--` hacia `entrypoint.function`.
- Si intentas ejecutar un `.wasm` puro con `wasma exec` (en lugar de un
  componente `wasi:cli/run@0.2.0`), el CLI ahora devuelve una pista accionable
  indicando el comando exacto de `wasma run` o el uso de `wasma.app.yaml`.

### API HTTP (`wasma init --template http` → `wasma serve`)

```sh
wasma init mi-api --template http
wasma verify mi-api/wasma.app.yaml
wasma build mi-api/wasma.app.yaml --output mi-api/dist
wasma serve mi-api/wasma.app.yaml \
  --bind 127.0.0.1:8080 \
  --route POST:/discount=compute_discount
```

Y para probarla desde cualquier cliente (`curl`, PowerShell o Postman) enviando
los argumentos en el body JSON:

```bash
curl -X POST http://127.0.0.1:8080/discount \
  -H "Content-Type: application/json" \
  -d "[2000, 5]"
# -> {"result":1995,"fuel_consumed":15}
```

---

## 2. Nueva documentación estructurada: arquitectura, manifiesto y ejemplos

Reorganizamos la documentación para separar claramente los conceptos de los
ejemplos ejecutables:

- **[Manifiesto de aplicación (`/docs/app-manifest/`)](/docs/app-manifest/):**
  referencia completa de `manifest_version: "1.0"`, todos los campos, límites
  internos/externos e invariante de seguridad `Requested ∩ Granted`.
- **[Aplicaciones CLI y HTTP (`/docs/applications/`)](/docs/applications/):**
  guía conceptual sobre cómo reutilizar el mismo componente de negocio en CLI,
  HTTP y hosts embebidos con `Store` efímero y defensa SSRF.
- **[Ejemplo: API HTTP con `wasma serve`](/docs/examples/http-api/):**
  recorrido paso a paso con `curl`, PowerShell (`Invoke-RestMethod`), Postman y
  manejo de errores `400`/`404`/`413`.
- **[Ejemplo: Aplicación CLI con `wasma exec`](/docs/examples/cli-app/):**
  recorrido completo desde plantilla Semantic IR y ejecución de componentes
  **WASI Command** (`wasm32-wasip2`) con `--allow-stdio`, `--env` y `--dir`.

---

## 3. Firma oficial Minisign Ed25519 y releases 100% automatizados

A partir de `v0.5.1`, publicar una nueva versión de Wasma ya no requiere pasos
manuales propensos a errores:

1. **Clave pública oficial Ed25519 provisionada** (`4B0A9432D581828D`) en
   `knowledge/tech/release-signing-key.pub` (`RWSNgoHVMpQKS+YrZkJxtV8AyX2twY/eUIXZRDZeS+2gO7LksmPhLCXo`).
2. **Firma en memoria aislada (`tmpfs`)** dentro del Environment protegido
   `release` en GitHub Actions, produciendo `SHA256SUMS.minisig` verificado
   antes de publicar.
3. **Publicación automática en GitHub Releases** tras superar todos los *smoke
   tests* multiplataforma (`.tar.gz`, `.zip`, `.msi`, `.exe`, `.pkg`, `.deb`,
   `.rpm`).
4. **Sincronización atómica con verificación HTTP 200** hacia
   `Kaddo-kdd/scoop-bucket` y `Kaddo-kdd/homebrew-tap`, eliminando cualquier
   carrera de descarga 404.

---

## Cómo actualizar a `Wasma v0.5.1`

- **Windows (Scoop):**
  ```powershell
  scoop update
  scoop update wasma
  wasma --version
  ```
- **macOS (Homebrew Cask):**
  ```bash
  brew upgrade --cask wasma
  ```
- **Linux / macOS (instalador rápido):**
  ```sh
  curl -fsSL https://raw.githubusercontent.com/Kaddo-kdd/wasma/main/scripts/install.sh | sh
  ```
- **Descarga directa e instaladores nativos:** [Página de descargas](/download/) o [GitHub Release `v0.5.1`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.5.1).
