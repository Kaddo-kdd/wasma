---
title: Manifiesto de aplicación (wasma.app.yaml)
description: Contrato declarativo y versionado para definir aplicaciones CLI, HTTP o componentes verificables en Wasma.
---

El manifiesto de aplicación (`wasma.app.yaml`, esquema `manifest_version: "1.0"`,
definido en `ADR-014`) describe de forma declarativa y versionada una aplicación
Wasma: su modalidad (`cli`, `http` o `component`), punto de entrada, componentes,
contratos WIT, capacidades solicitadas, presupuestos de recursos y suites de
pruebas.

## Principio de seguridad (`Requested ∩ Granted`)

Declarar una capacidad dentro de `capabilities` en `wasma.app.yaml` **nunca otorga
permiso automático** para usarla. El manifiesto se trata siempre como una
solicitud no confiable (`Requested`); el host o el CLI calculan la autorización
efectiva intersectando contra una política autoritativa (`HostPolicy`):

```text
Permisos efectivos = Requested (wasma.app.yaml) ∩ Granted (HostPolicy / flags del CLI)
```

Si el host no concede explícitamente la capacidad, la ejecución falla de forma
cerrada (*fail-closed*).

## Esquema completo (`manifest_version: "1.0"`)

| Campo | Requerido | Descripción |
| --- | --- | --- |
| `manifest_version` | Sí | Versión del esquema. Actualmente `"1.0"`. |
| `name` | Sí | Identificador de la aplicación en `kebab-case`. |
| `version` | Sí | Versión SemVer de la aplicación (ej. `"0.1.0"`). |
| `kind` | Sí | Modalidad: `cli`, `http` o `component`. |
| `entrypoint` | Sí | Componente principal (`component`), `world` WIT opcional y `function` exportada opcional. |
| `components` | Sí | Lista de componentes (`name`, `source`, `wit`, `sha256`, `depends_on`). |
| `contracts` | No | Lista de contratos WIT expuestos o requeridos por la aplicación. |
| `capabilities` | No | Capacidades solicitadas (`wit_interfaces`). Nunca auto-concedidas. |
| `limits` | No | Cuotas internas (guest) y externas (capacidades): `fuel`, `max_memory_bytes`, `max_table_elements`, `timeout_ms`, `max_external_calls`, `max_input_bytes`, `max_output_bytes`, `max_concurrency`. |
| `config` | No | Mapa clave-valor de configuración estática **no sensible** (nunca secretos). |
| `tests` | No | Rutas relativas a suites declarativas YAML de aceptación. |

El parser aplica `deny_unknown_fields`: cualquier campo desconocido o mal escrito
produce un diagnóstico accionable durante `wasma verify`.

## Ejemplo de manifiesto HTTP

```yaml
manifest_version: "1.0"
name: "pricing-api"
version: "0.1.0"
kind: http
entrypoint:
  component: "app"
  function: "compute_discount"
components:
  - name: "app"
    source: "component.json"
limits:
  fuel: 100000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_external_calls: 0
  max_input_bytes: 65536
  max_output_bytes: 65536
  max_concurrency: 4
tests:
  - "tests/suite.yaml"
```

## Ejemplo de manifiesto CLI

```yaml
manifest_version: "1.0"
name: "discount-cli"
version: "0.1.0"
kind: cli
entrypoint:
  component: "app"
  function: "compute_discount"
components:
  - name: "app"
    source: "component.json"
capabilities:
  wit_interfaces:
    - "wasi:cli/stdout@0.2.0"
limits:
  fuel: 100000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_external_calls: 0
  max_output_bytes: 65536
  max_concurrency: 1
tests:
  - "tests/suite.yaml"
```

## Cómo lo consume el CLI de Wasma

Un mismo `wasma.app.yaml` gobierna todo el ciclo de vida:

```sh
# 1. Validar esquema, entrypoint, grafo acíclico de dependencias y límites
wasma verify wasma.app.yaml

# 2. Compilar todos los componentes declarados y emitir manifiesto de integridad (.integrity.json)
wasma build wasma.app.yaml --output dist

# 3. Inspeccionar el manifiesto, capacidades solicitadas y cuotas sin ejecutar código guest
wasma inspect wasma.app.yaml

# 4. Ejecutar según la modalidad declarada
wasma exec wasma.app.yaml -- 2000 5          # para kind: cli
wasma serve wasma.app.yaml --bind 127.0.0.1:8080  # para kind: http
```

Tanto `wasma exec` como `wasma serve` resuelven automáticamente el artefacto
compilado en `dist/<component>.wasm` (o `<component>.wasm`) y aplican las cuotas
de `limits` declaradas en el manifiesto salvo que se sobrescriban explícitamente
por bandera (`--fuel`, `--max-memory-bytes`, etc.).

## Siguientes pasos

- Entiende el modelo arquitectónico en [Aplicaciones CLI y HTTP](/docs/applications/).
- Prueba el flujo real en [API HTTP (wasma serve)](/docs/examples/http-api/) y [Aplicación CLI (wasma exec)](/docs/examples/cli-app/).
