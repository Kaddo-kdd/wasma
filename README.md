<p align="center">
  <img src="website/src/assets/wasma-banner.png" alt="Wasma — WebAssembly Agents" width="100%">
</p>

# Wasma

> **Build with AI. Verify with contracts. Run without AI.**
>
> Sistema open source para convertir especificaciones funcionales y cambios incrementales en **componentes WebAssembly ejecutables, verificables y versionados** — con IA en tiempo de construcción y ejecución determinista sin LLM.
> *(Proyecto anteriormente conocido durante su fase inicial como Agent Native; consulte [ADR-008](knowledge/tech/decisions/ADR-008-identidad-tecnica-migracion-wasma.md)).*

[![CI](https://github.com/Kaddo-kdd/wasma/actions/workflows/ci.yml/badge.svg)](https://github.com/Kaddo-kdd/wasma/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Kaddo-kdd/wasma?color=blue)](https://github.com/Kaddo-kdd/wasma/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

## Estado del proyecto

🟢 **Release actual: [`Wasma v0.6.1`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.6.1)** (`PLAN-003` — Verifiable Application Platform, **Native WASI HTTP Preview 2** & **`Semantic IR v1.0` estable**). Hitos publicados:

- [`v0.6.1`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.6.1) — **Native WASI HTTP Platform (`EP-019` / `ADR-020`, `WI-031`–`WI-037`):** soporte nativo `wasi:http/incoming-handler@0.2.0` y `outgoing-handler@0.2.0` con guards SSRF/DNS/redirecciones, servidor `wasma serve` endurecido sobre `hyper` 1.x + `tokio` (conexiones acotadas desde `accept()`, `strictest-wins`, `/healthz` vs `/readyz`, verificación SHA-256 al arranque), composición determinista offline de adaptadores WASI HTTP/CLI reutilizando el mismo core puro (`http.mode: wasi-http` y bindings `body`/`path`/`query`/`header`), skill oficial `v0.3.0`, e interoperabilidad multi-host verificada en CI con `wasmtime serve v29.0.1` y contenedores Docker reales (`examples/wasi-http-reference-app/`).
- [`v0.5.3`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.5.3) — **Cloud-Ready `wasma serve` (`WI-030`) & Container Deployment:** concurrencia acotada (`--max-concurrency` + backpressure `503`), timeouts de socket (`--socket-timeout-ms`), `GET /healthz`/`/readyz` sin consumo de fuel, variable `PORT`, apagado elegante (`SIGTERM`/`SIGINT`), logs JSON estructurados en `stderr` con `X-Request-Id` y ejemplo reproducible `examples/aws-container-api/` (`Dockerfile` + AWS App Runner / ECS Fargate).
- [`v0.5.0`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.5.0) — **Verifiable Application Platform & `Semantic IR v1.0` Stable (`PLAN-003` M0–M6):** **`Semantic IR v1.0` estable** congelado (`ADR-019`, `ir.schema.v1.0.json`, retrocompatibilidad `v0.1`–`v1.0`), `ApplicationManifest v1.0` (`ADR-014`), `CapabilityRegistry`/`CapabilityBudget`/`MockCapabilityProvider` (`ADR-015`), **`wasma exec`** con filesystem acotado, **`wasma serve`** + política HTTP saliente con bloqueo SSRF, `ComposedApplication` con atribución de fuel (`ADR-018`) y **`wasma init --template cli|http`**.
- [`v0.4.0`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.4.0) — **Semantic IR Evolution (`WI-021`) & Stabilization (`WI-020`):** **Semantic IR `v0.6` estable** por defecto (`string` UTF-8 + `result<T, E>` plano, `ADR-010`), **`v0.7`** (`i64`, `checked_*`, `mul_div_round`, `let`/`local`, `option<T>`) y **`v0.8`** (`list<T>` acotado), Agent Skill actualizada y guardas de consistencia de versiones en CI.
- [`v0.3.0`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.3.0) — **Agent-Ready CLI, Skill & Application Integration:** `wasma inspect`, invocación tipada consciente de WIT (`--args-json` y números negativos), diagnósticos JSON estructurados, `wasma profile`, **Wasma Agent Skill** (`skills/wasma/`, verificada `10/10` en Antigravity, Claude Code y Codex), POC Node.js/TypeScript (`ADR-009`), Homebrew Tap, Scoop Bucket e instalador Linux `install.sh` con SHA-256.

- [`v0.0.7-m7`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.0.7-m7) — **M7 Console I/O & WASI** (RM-07 completo). Adaptador WASI Preview 2 determinista en memoria con streams acotados (`RuntimeError::IoLimitExceeded`, AN-044), autorización granular e independiente de interfaces `wasi:cli/*` e `io/*` bajo `Requested ∩ Granted` (AN-045), Semantic IR v0.6 experimental (`string` y `result<T, E>` bajo `--experimental`, AN-048), y stubs deterministas de consola (`stdin`, `expected_stdout`, `expected_stderr`) en el executor YAML sin TTY (AN-049).
- [`v0.0.6-m6`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.0.6-m6) — **M6 Runtime Security & Memory** (RM-06 completo). Límites de fuel deterministas y memoria (`ResourceLimiter`), contención en Windows MSVC (Wasmtime 29.0.1), aislamiento multi-tenant con Store efímero (ADR-005), verificación de procedencia (SHA-256) y firmas criptográficas Minisign Ed25519 100% offline, y suite de fixtures extremos.
- [`v0.0.4-m3`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.0.4-m3) — **M3 Runtime autónomo con cobertura regresiva + línea base** (RM-03 completo). Cierre de INI-003 bajo los 7 criterios reformulados por decisión humana (D1/D2/D3).
- [`v0.0.3-hardening`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.0.3-hardening) — **Hardening pass** post Technical Review (AN-014 end-to-end v0.5 Component Model + AN-015 políticas WIT granulares + AN-016 `CompileContext` sin dependencia del cwd).
- [`v0.0.2-m1`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.0.2-m1) — **M1 Baseline arquitectónico** (RM-01 completo).

Lo que ya funciona:

- **Workspace Rust robusto (4 crates)** + CI matrix en Linux/Windows/macOS (**162 tests** verdes).
- **Soporte inicial de plataformas:** Linux x86_64 GNU es el entorno recomendado para primeras integraciones; Windows x86_64 y macOS ARM64 se mantienen compatibles y validados por CI. Esta prioridad operativa no certifica rendimiento ni WASI ([ADR-007](knowledge/tech/decisions/ADR-007-plataforma-operativa-inicial-wasma.md)).
- **CLI Unificado `wasma` (RM-05 / AN-078):** Subcomandos funcionales `build`, `verify`, `test`, `run`, `publish`.
- **Integración LLM en tiempo de construcción (RM-04 / AN-046):** Generación asistida con modos `fixtures`, `synthesizer` y `real` (adaptador HTTP síncrono para Anthropic y OpenAI con validación estricta de Semantic IR v0.5 y sanitización de credenciales).
- **Control de Recursos y Límites en CLI (RM-06 / AN-047):** Invocación con `--fuel`, `--max-memory-bytes` y `--max-table-elements`, con reporte de `fuel_consumed` en JSON/texto y captura limpia de errores tipados.
- **Verificación Criptográfica y Procedencia (RM-06 / AN-041, AN-042):** Validación de integridad mediante hashes SHA-256 (`--manifest`, `--expected-sha256`) y verificación de firmas Minisign Ed25519 offline (`--signature`, `--public-key`).
- **Runtime Autónomo y Seguro (Wasmtime 29.0.1):** Aislamiento multi-tenant estricto con ciclo de vida de Store efímero (ADR-005), `HostPolicy` deny-by-default manifest-driven y contención probada frente a traps de CPU y desbordamiento de memoria.
- **Console I/O & WASI Preview 2 (RM-07 / AN-044, AN-045):** Adaptador determinista en memoria (`wasmtime-wasi = "=29.0.1"`) con autorización granular por interfaz (`allow_wasi_stdout`, `allow_wasi_stderr`, `allow_wasi_stdin`, `allow_wasi_stdio`) y límites de salida por stream (`RuntimeError::IoLimitExceeded`).
- **Semantic IR `v1.0` (estable congelado, `ADR-019`):** retrocompatibilidad `v0.1`–`v1.0`; `i32`, `i64`, `bool`, `string` UTF-8 (`len`, `concat`, `is_empty`, `starts_with`, `contains`), `Record`, `result<T, E>`, `option<T>`, `list<T>` acotado sin closures, aritmética comprobada (`checked_*`), punto fijo (`mul_div_round`) y bindings `let`/`local` — todo estable por defecto.
- **Compilador Determinista IR → WASM:** Generación reproducible de Component Model con hash SHA-256 idéntico bit a bit cross-platform.
- **Executor YAML declarativo (RM-03 / RM-07 / AN-049):** Batería de pruebas de aceptación con contratos de stubs (`StateReader`, `StateWriter`, `Noop`), redirección determinista de `stdin`/`expected_stdout`/`expected_stderr` sin TTY, y soporte de `string`/`result<T, E>`.

Bloques del roadmap:

- ✅ **RM-01 a RM-08 Completados:** Baseline arquitectónico, compilador determinista, runtime autónomo, pipeline generativo con LLMs, CLI unificada, seguridad de recursos, Console I/O WASI Preview 2 y caracterización experimental de rendimiento.
- 🟡 **INI-009 (Public Release & Technical Identity) — EN CURSO:** Consolidación de identidad Wasma, distribución verificable, documentación y preparación de release v0.1.0 en el [roadmap](knowledge/delivery/roadmap.md). La [publicación de benchmarks](docs/benchmarks/README.md) mantiene la evidencia experimental histórica.

> La POC histórica vive en [`Trycatch-tv/poc-agent-native`](https://github.com/Trycatch-tv/poc-agent-native) (commit `26b6a18`) y bajo `_reference/`. Es **sólo lectura** — ver [`knowledge/tech/reference-policy.md`](knowledge/tech/reference-policy.md).

## Qué resuelve Wasma

Un LLM puede escribir código, pero esa salida no es un **contrato ejecutable** por sí misma. Wasma (anteriormente Agent Native) cierra la distancia entre *intención funcional* y *software ejecutable* en tres pasos verificables:

1. **Especificación** — una narrativa Markdown + requisitos se interpretan como `SystemSpec`.
2. **Construcción (con IA)** — un agente LLM propone Semantic IR; el **verifier** la valida; el **compilador** la convierte a WASM Component Model con WIT y hash SHA-256.
3. **Ejecución (sin IA)** — un runtime autónomo carga el componente publicado y lo ejecuta de forma determinista, con cuotas de fuel, límites de memoria y permisos explícitos.

**Invariantes de diseño** (ADRs vinculantes):

- El runtime **no depende** del compilador ni del LLM ([ADR-002](knowledge/tech/decisions/ADR-002-runtime-independiente.md)).
- Los imports no autorizados fallan explícitamente — nunca con un valor por defecto ([ADR-004](knowledge/tech/decisions/ADR-004-seguridad-minima-transversal.md)).
- Toda invocación se ejecuta sobre un **Store efímero** descartado incondicionalmente tras cada llamada ([ADR-005](knowledge/tech/decisions/ADR-005-store-efimero-invariantes-aislamiento.md)).
- Toda compilación produce bytes determinísticos y un hash SHA-256 reproducible cross-OS.
- Interoperabilidad con componentes WIT-compatibles independientes del origen ([ADR-001](knowledge/tech/decisions/ADR-001-arquitectura-inicial.md)).

## Quick start

### 1. Inicio rápido en 5 minutos (Evaluación con binario precompilado)

No requiere Rust ni herramientas de compilación. Descargue el binario oficial `wasma` correspondiente a su sistema operativo ([Guía de instalación](docs/installation.md) / [Instalación en el portal](https://wasma.org/docs/installation/)) y compruebe su funcionamiento:

```bash
wasma --version
```

Cree un archivo `identity.json` con la especificación mínima en Semantic IR:

```json
{
  "ir_version": "0.1",
  "spec_version": 1,
  "functions": [
    {
      "name": "identity",
      "export": true,
      "params": [{ "name": "value", "type": "i32" }],
      "returns": "i32",
      "requirements": ["SMOKE-001"],
      "body": { "op": "param", "name": "value" }
    }
  ]
}
```

Verifique estáticamente el contrato y compílelo a WebAssembly Component Model:

```bash
wasma verify identity.json
wasma build identity.json --output identity.wasm
```

Ejecute la función en sandbox determinista con límite de fuel:

```bash
wasma run --component identity.wasm --function identity --fuel 100000 42
```

Salida esperada: el entero `42` y código de salida `0`.

Para ejecutar pruebas de aceptación automatizadas, cree `identity.yaml`:

```yaml
suite: identity-tutorial
spec_version: 1
cases:
  - id: identity-42
    requirement: SMOKE-001
    function: identity
    args: [42]
    expected: 42
```

```bash
wasma test --suite identity.yaml --component identity.wasm
```

### 2. Instalación rápida (`v0.6.1`)

- **Windows (Scoop — disponible ahora):**
  ```powershell
  scoop bucket add wasma https://github.com/Kaddo-kdd/scoop-bucket
  scoop install wasma
  ```
  También disponibles instaladores directos [`.exe`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.6.1/WasmaSetup-v0.6.1-x64.exe) / [`.msi`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.6.1/Wasma-v0.6.1-x64.msi) *(WinGet PR `#511004` con 10/10 checks verdes esperando moderación)*.
- **macOS Apple Silicon ARM64 (Homebrew — disponible ahora):**
  ```bash
  brew install --cask kaddo-kdd/tap/wasma
  ```
  También disponible instalador directo [`.pkg`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.6.1/Wasma-v0.6.1-arm64.pkg).
- **Linux x86_64 GNU (script verificado con SHA-256 — disponible ahora):**
  ```bash
  curl -fsSL https://wasma.org/install.sh | sh
  ```
  Detecta `.deb` o `.rpm` del último release y verifica el hash contra `INSTALLER_SHA256SUMS` antes de instalar. También disponibles descargas directas [`.deb`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.6.1/wasma_0.6.1_amd64.deb) y [`.rpm`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.6.1/wasma-0.6.1-1.x86_64.rpm).
- **Wasma Agent Skill (Claude Code, Codex, OpenCode, Cursor, Antigravity):**
  ```bash
  npx skills add Kaddo-kdd/wasma
  ```

Ver [Guía completa de instalación](docs/installation.md) y [`INSTALLER_SHA256SUMS`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.6.1/INSTALLER_SHA256SUMS).

### 2.1. Evaluaciones independientes con agentes de IA (`INI-020`)

Resultados reproducibles sobre `shipping-fee-spec.md` validados contra la suite independiente no vista `shipping-fee-independent.yaml` ([reporte completo](docs/agent-evaluation/compatibility-report.md)):

| Run | Agente y versión | Pruebas independientes | Reparaciones | Tamaño `.wasm` | Fuel máx / rec. (3×) | Wasma |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| `EVAL-001` | **Google Antigravity** | **10 / 10** | `0` | `640 B` | `21` / `63` | `c1a908f` |
| `EVAL-002` | **Claude Code (`2.1.104`)** | **10 / 10** | `0` | `640 B` | `16` / `48` | `v0.3.0` |
| `EVAL-003` | **OpenAI Codex (`v0.180.0`, `gpt-6.2-astra`)** | **10 / 10** | `0` | `625 B` | `18` / `54` | `v0.3.0` |

*Limitación metodológica: evalúa una especificación concreta en Semantic IR v0.5; no representa compatibilidad universal ni un ranking general de calidad entre agentes.*

### 3. Compilación desde fuente (Contribuidores y desarrolladores)

Requisitos: `cargo` 1.85+ (`rust-toolchain.toml` lo fija).

```bash
git clone https://github.com/Kaddo-kdd/wasma.git
cd wasma

cargo build --locked --release -p wasma-cli --bin wasma
cargo test --workspace     # 162 tests verdes (18 ir + 17 compiler + 73 runtime + 54 cli)
```

### 4. Subcomandos principales de la CLI `wasma`

- `wasma verify <FILE>`: Verifica estáticamente especificaciones Markdown o Semantic IR JSON.
- `wasma build <FILE> --output <OUT.wasm>`: Compila especificaciones a componentes WebAssembly.
- `wasma test --suite <SUITE.yaml> --component <FILE.wasm>`: Ejecuta suites de pruebas de aceptación declarativas.
- `wasma inspect <FILE.wasm>`: Inspecciona estáticamente imports, exports, interfaces, funciones y tipos WIT sin ejecutar código guest.
- `wasma profile --component <FILE.wasm> --suite <SUITE.yaml>`: Mide consumo empírico de fuel y sugiere presupuestos con margen de seguridad.
- `wasma run --component <FILE> --function <FUNC> [--fuel <N>] [--args-json <JSON> | <ARGS...>]`: Ejecuta funciones en sandbox determinista.
- `wasma publish --component <FILE.wasm> --manifest <MANIFEST.json>`: Publica en el almacén local versionado.

Conforme a [ADR-008](knowledge/tech/decisions/ADR-008-identidad-tecnica-migracion-wasma.md), el binario oficial es `wasma`. Para scripts legados que invocaban `agent-native`, el alias retrocompatible se habilita mediante `cargo build --release -p wasma-cli --bin agent-native --features legacy-alias` y emite una advertencia de deprecación en `stderr`.

## Estructura del repositorio

```text
wasma/
├── assets/           # Imágenes y recursos estáticos del proyecto
├── crates/
│   ├── ir/           # Semantic IR v0.5: modelo AST + verifier + schemas
│   ├── compiler/     # IR → WASM Component Model determinista + hash SHA-256
│   ├── runtime/      # Runtime Wasmtime 29, Tenant, HostPolicy deny-by-default, límites de recursos
│   └── cli/          # CLI unificada (spec, build, verify, test, run, publish) y agentes LLM
├── knowledge/        # Conocimiento del proyecto gestionado por Kaddo
│   ├── business/     # Problema, usuarios, objetivos de negocio
│   ├── product/      # Visión, journeys, capacidades
│   ├── tech/         # Arquitectura, decisiones (ADRs), línea base, guías CLI
│   └── delivery/     # Roadmap, iniciativas, Work Items (completed y draft)
├── .github/workflows/ # CI matrix (Linux/Windows/macOS) y release packaging
└── _reference/       # POC histórica (ignorada por .gitignore; solo lectura)
```

## Desarrollo

Comandos del día a día:

```bash
cargo fmt --all                                        # formato
cargo clippy --workspace --all-targets -- -D warnings  # lint
cargo test --workspace                                 # 162 tests
cargo build --workspace --release                      # binario optimizado
```

La CI corre estos cuatro comandos en Linux, Windows y macOS en cada push y PR. Un paso adicional del workflow verifica mecánicamente las invariantes de ADR-001/002 vía `cargo tree`.

### Convenciones

- **Idioma del conocimiento:** español. Código, nombres de archivo, comandos y claves de configuración en inglés.
- **Edition Rust:** 2024.
- **Clippy pedantic** activo a nivel workspace. Los módulos portados desde la POC (`verifier.rs`, `codegen.rs`) tienen un `allow` acotado y documentado; código nuevo sigue bajo pedantic estricto.
- **`unsafe_code = deny`** a nivel workspace.

## Metodología

El desarrollo sigue **Kaddo** (Knowledge-Driven Development) como fuente de verdad del conocimiento:

- Cada decisión arquitectónica es un **ADR** materializado en [`knowledge/tech/decisions/`](knowledge/tech/decisions/).
- Cada incremento se materializa como un **Work Item** en [`knowledge/delivery/work-items/`](knowledge/delivery/work-items/) con criterios de aceptación verificables.
- El [**roadmap**](knowledge/delivery/roadmap.md) organiza el trabajo en 8 bloques (RM-01..RM-08) y ~29 iniciativas trazables.

Kaddo no es dependencia del producto — gestiona el **desarrollo** de Wasma, no sus artefactos ejecutables.

### Enlaces de conocimiento

- [Visión del producto](knowledge/product/product.md)
- [Capacidades planeadas](knowledge/product/capabilities.md)
- [Estado técnico actual](knowledge/tech/current-state.md)
- [Guía y referencia de la CLI](knowledge/tech/cli-guide.md)
- [Mapa del codebase](knowledge/tech/codebase.md)
- [Matriz de extracción POC → productos](knowledge/tech/extraction-matrix.md)
- [Decisiones arquitectónicas (ADRs)](knowledge/tech/decisions/)
- [Roadmap completo](knowledge/delivery/roadmap.md)

## Fuera del alcance inicial

Explícitamente diferidos ([Not Now del roadmap](knowledge/delivery/roadmap.md#not-now)):

- Generación completa de frontend/desktop end-to-end.
- SDKs para TypeScript/Python/Go.
- Servicio HTTP persistente.
- Registro OCI remoto como medio primario de distribución.
- Primitivas asíncronas en Semantic IR.
- Dependencia obligatoria de Kaddo en runtime, compiler o CLI.
- Soporte arbitrario para cualquier módulo WASM Core.

Esto **no** significa "nunca": significa "no antes de alcanzar los hitos correspondientes con evidencia".

## Contribuir

Antes de abrir una PR revisa:

1. La [política de referencia](knowledge/tech/reference-policy.md) sobre uso de `_reference/`.
2. Los [ADRs activos](knowledge/tech/decisions/) que puedan afectar tu cambio.
3. El [roadmap](knowledge/delivery/roadmap.md) para entender el bloque/iniciativa correspondiente.

Las PRs no deben romper las invariantes auditadas por CI (`cargo tree` lint ADR-001/002, `clippy -D warnings`, tests).

## Licencia

[MIT](LICENSE).
