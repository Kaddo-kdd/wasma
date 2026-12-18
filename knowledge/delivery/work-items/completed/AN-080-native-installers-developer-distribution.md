---
id: AN-080
type: feature
status: completed
created_at: '2026-12-18'
ready_at: '2026-12-18'
completed_at: '2026-12-18'
title: Native Installers & Developer Distribution Experience
knowledge_level: K4
suggested_knowledge_level: K4
scope_confidence: medium
initiative: INI-009
priority: P1
depends_on:
  - AN-070
  - AN-073
domains:
  - Distribution & Release
  - 'Developer Experience, Documentation & Branding'
related_decisions:
  - ADR-006
  - ADR-007
  - ADR-008
code:
  - .github/workflows/**
  - packaging/**
  - scripts/**
  - docs/installation.md
  - website/src/content/docs/docs/installation.md
  - website/src/pages/**
  - website/astro.config.mjs
  - crates/cli/tests/**
expected_value: >-
  Simplificar la instalación, actualización y desinstalación de Wasma mediante
  instaladores nativos, mecanismos compatibles con gestores de paquetes y una
  experiencia de descarga por plataforma, preservando las garantías de
  seguridad, integridad y control de publicación existentes.
project_state: ai-assisted
generated_by: human-import
refined_by: work-item-agent
template_version: 1
---

# AN-080 — Native Installers & Developer Distribution Experience

> Idioma del proyecto: **español**. Mantener en inglés el código, los nombres de archivo, los comandos y las claves de configuración.

## 0. Resumen de refinamiento Kaddo

**Actor and outcome:**
Desarrolladores en Windows x86_64, macOS ARM64 (Apple Silicon) y Linux x86_64 GNU pueden instalar, actualizar y desinstalar `wasma` mediante instaladores y paquetes nativos verificables, descubrir el método recomendado en `https://wasma.org/download/` y ejecutar `wasma --version` + el Quickstart (`42`) sin instalar Rust ni configurar manualmente el `PATH`, preservando intactos los controles de integridad y publicación fail-closed de `AN-069`, `AN-070` y `AN-076`.

**Current behavior:**
Wasma genera únicamente 3 paquetes portables (`.tar.gz` Linux/macOS y `.zip` Windows) validados por `.github/workflows/release.yml` (`pre-flight → build → validate → smoke-test`, con `sign-official` y `publish` bloqueados bajo `if: false`). Instalar requiere descargar, comprobar `SHA256SUMS`, descomprimir y configurar el `PATH` manualmente. El portal (`website/`) no tiene página `/download/` y `/docs/installation/` centra el recorrido en el flujo manual portable.

**Target behavior:**
- Empaquetado nativo reproducible bajo `packaging/` consumiendo **exclusivamente** los binarios ya compilados y validados por `validate` (`release-bundle`):
  - Windows x86_64: `WasmaSetup-v0.1.0-x64.exe` y `Wasma-v0.1.0-x64.msi` con identidad de instalación unificada (ver Fase A).
  - macOS ARM64: `Wasma-v0.1.0-arm64.pkg` instalando `/usr/local/bin/wasma`.
  - Linux x86_64 GNU: `wasma_0.1.0_amd64.deb` y `wasma-0.1.0-1.x86_64.rpm` instalando `/usr/bin/wasma`.
- Manifests/fórmulas preparados y validados (sin publicación externa) bajo `packaging/winget/` y `packaging/homebrew/`.
- Extensión no invasiva de `.github/workflows/release.yml` con jobs separados `package-installers`, `validate-installers` y `installer-smoke-test` (inventario estricto independiente de los 3 portables originales), preservando intactos `pre-flight`, `validate`, `sign-official (if: false)` y `publish (if: false)`.
- Página `https://wasma.org/download/` en `website/src/pages/download.astro` (con estado de disponibilidad previa a `AN-076`, sin enlaces rotos ni falsos releases oficiales) y guía simplificada en `docs/installation.md` + `website/src/content/docs/docs/installation.md`.

**Entry points:**
- `packaging/` (nuevo: `windows/`, `macos/`, `linux/`, `winget/`, `homebrew/`).
- `.github/workflows/release.yml` (nuevos jobs segregados tras `validate`; cero cambios en `pre-flight`, `sign-official` ni `publish`).
- `crates/cli/tests/release_packaging_test.rs` (extensión de invariantes de seguridad e inventario dual).
- `website/src/pages/download.astro` y `website/astro.config.mjs`.
- `docs/installation.md` y `website/src/content/docs/docs/installation.md`.

**End-to-end flow:**
1. CI ejecuta `pre-flight → build → validate` produciendo y validando el `release-bundle` estricto de 3 portables (`SHA256SUMS` + firma efímera en `mode: validation`).
2. `package-installers` descarga el `release-bundle` ya validado, extrae el binario `wasma` / `wasma.exe` sin recompilarlo, y construye los instaladores nativos por plataforma.
3. `validate-installers` verifica el inventario estricto de instaladores, calcula `INSTALLER_SHA256SUMS`, valida procedencia (commit + versión) y ejecuta pruebas negativas de corrupción/inventario.
4. `installer-smoke-test` instala cada paquete real en runners limpios (Windows/macOS/Linux), abre sesión limpia, verifica `wasma --version`, `wasma --help`, Quickstart (`42`), actualización sobre versión previa sintética/compatible, desinstalación limpia y rechazo de paquete corrupto.
5. Un desarrollador visita `/download/` o `/docs/installation/`, identifica su OS/arquitectura, ve el estado honesto pre-`AN-076` y las instrucciones reales de instalación/verificación/Quickstart.

**Impact analysis:**
- Product / UI: **affected** — nueva página `/download/` con selector OS y guía simplificada.
- Frontend: **affected** — `website/src/pages/download.astro`, navegación en `website/astro.config.mjs`.
- Backend: **not-applicable** — sin cambios en compilador, IR ni runtime.
- Database: **not-applicable**.
- Configuration: **affected** — `packaging/**`, `.github/workflows/release.yml`.
- Feature flags: **not-applicable**.
- Content / copy: **affected** — `docs/installation.md`, `website/src/content/docs/docs/installation.md`.
- Authentication / authorization: **reviewed-not-affected** — no se provisionan ni usan secretos de producción; `sign-official` y `publish` permanecen bloqueados (`if: false`).
- Notifications: **not-applicable**.
- Analytics: **not-applicable** — prohibida telemetría en instaladores.
- Documentation: **affected** — rediseño de instalación + advertencias explícitas de Authenticode y Gatekeeper/notarización.
- Operations / release: **affected** — extensión segregada de `release.yml` en `mode: validation`.

**Module coverage:**
- `crates/ir`: **not-applicable**.
- `crates/compiler`: **not-applicable**.
- `crates/runtime`: **not-applicable**.
- `crates/cli`: **reviewed-not-affected** (código de producción intacto; solo se amplían tests de empaquetado/seguridad en `crates/cli/tests/release_packaging_test.rs`).
- `packaging/` (nuevo): **affected**.
- `.github/workflows/release.yml`: **affected** (extensión segregada; gates oficiales intactos).
- `website/` y `docs/`: **affected**.

**Scope unknowns:**
- Disponibilidad exacta de herramientas preinstaladas en runners hospedados de GitHub (`wix` v4 vs `iscc` en `windows-latest`, `fpm`/`dpkg-deb`/`rpmbuild` en `ubuntu-latest`, `pkgbuild`/`productbuild` en `macos-latest`).
- Decisión humana sobre formato Windows dual (`.msi` + `.exe` wrapper/bundle vs `.msi` primario + `.exe` Inno Setup; ver Fase A).
- Identificador definitivo en WinGet (`Kaddo.Wasma` provisional hasta reserva real en `AN-076`).

**Scope confidence:** medium
Razones:
- El pipeline base de `AN-069`/`AN-070` y sus 1,283 líneas de pruebas en `release_packaging_test.rs` están completamente claros y estables.
- La validación E2E real de `.msi`/`.exe`/`.pkg`/`.deb`/`.rpm` depende de runners multiplataforma de GitHub Actions (especialmente macOS ARM64 y Windows MSI/PATH refresh).

**Open questions (Fase A — para confirmación humana antes de Fase B/C):**
- **OQ-AN-080-01 (Windows `.exe` + `.msi` identidad compartida):** ¿Se aprueba usar **WiX Toolset v4** para generar `Wasma-v0.1.0-x64.msi` (per-user `InstallScope="perUser"`, `UpgradeCode` estable, PATH de usuario `HKCU\Environment`) y un **WiX Burn Bundle** `WasmaSetup-v0.1.0-x64.exe` que envuelve ese mismo `.msi` (cero conflictos de identidad/upgrade/ARP), en lugar de mantener dos motores separados (Inno Setup + WiX)?
- **OQ-AN-080-02 (`cargo-dist`):** Evaluación Fase A recomienda **no** adoptar `cargo-dist` en `AN-080` porque introduce su propio modelo de release/publicación y conflicto con el inventario estricto y las invariantes fail-closed de `AN-069`/`AN-070` (`release_packaging_test.rs`). ¿Confirmado mantener scripts explícitos bajo `packaging/`?
- **OQ-AN-080-03 (Linux `.deb`/`.rpm`):** Usar herramientas nativas (`dpkg-deb` + `rpmbuild` en `ubuntu-latest`) sin Ruby/`fpm` para minimizar dependencias de cadena de suministro en CI. ¿Confirmado?

---

## 1. Contexto y problema

Actualmente Wasma dispone de ejecutables precompilados para Linux, macOS y Windows, generados y verificados mediante el pipeline de distribución establecido en AN-070.

Sin embargo, instalar la herramienta requiere realizar manualmente varias operaciones:

1. Identificar el paquete correspondiente al sistema operativo.
2. Descargar el archivo comprimido.
3. Descargar y verificar el catálogo SHA-256.
4. Descomprimir el ejecutable.
5. Configurar el `PATH`.
6. Verificar que Wasma funciona correctamente.

Este procedimiento es adecuado para una distribución técnica controlada, pero introduce fricciones innecesarias para desarrolladores que desean probar Wasma por primera vez.

La iniciativa INI-009 busca facilitar la adopción de Wasma. La experiencia de instalación debe contribuir a ese objetivo y no convertirse en la primera barrera para utilizar el producto.

### Referencia de experiencia

Adoptar como referencia conceptual el modelo de distribución de Node.js:

- Instaladores nativos por sistema operativo.
- Binarios portables como alternativa.
- Distribución centralizada por versión.
- Integración con gestores de paquetes.
- Descargas identificables y verificables.
- Documentación sencilla que priorice la instalación rápida.

No se busca replicar la infraestructura de Node.js, sino adaptar sus principios a la escala y necesidades actuales de Wasma.

## 2. Objetivo

Permitir que un desarrollador pueda instalar Wasma, ejecutar `wasma --version` y comenzar el Quickstart sin tener que compilar código, instalar Rust o configurar manualmente su entorno.

La distribución debe permitir instalación, actualización y desinstalación mediante mecanismos nativos y reproducibles.

**Principio rector:** instalar Wasma debe ser sencillo, sin sacrificar las garantías de seguridad existentes.

## 3. Alcance funcional

### 3.1. Windows — Instalador nativo

Implementar una experiencia de instalación para Windows x86_64.

**Entregables:**

- Instalador gráfico `WasmaSetup-v0.1.0-x64.exe`.
- Paquete `.msi` compatible con despliegue empresarial y WinGet.
- Instalación por usuario cuando sea viable, sin requerir privilegios administrativos.
- Incorporación automática de Wasma al `PATH`.
- Registro correcto en aplicaciones instaladas de Windows.
- Desinstalación mediante los mecanismos del sistema operativo.
- Actualización sobre una versión previamente instalada.
- Instalación silenciosa con códigos de salida verificables.
- Conservación del ejecutable portable `.zip` como alternativa.

Evaluar Inno Setup, WiX Toolset u otra solución mantenida, priorizando compatibilidad, simplicidad y automatización.

Si generar `.exe` y `.msi` como instaladores independientes introduce conflictos de identidad, actualización o mantenimiento, documentar una propuesta técnica antes de implementar ambos formatos.

La firma Authenticode se tratará como un requisito de confianza para la distribución oficial, independiente de Minisign. No se deben generar, modificar ni provisionar certificados sin autorización humana.

### 3.2. macOS — Instalador nativo

Implementar distribución para macOS ARM64 (Apple Silicon).

**Entregables:**

- Paquete instalador `Wasma-v0.1.0-arm64.pkg`.
- Instalación de `wasma` en una ubicación estándar del sistema.
- Comprobación funcional desde una nueva terminal.
- Procedimiento de actualización.
- Procedimiento documentado de desinstalación.
- Conservación del `.tar.gz` portable.

Evaluar firma con Apple Developer ID y notarización para el lanzamiento oficial.

Durante este WI se permite generar y probar paquetes candidatos sin credenciales de producción. El comportamiento real de Gatekeeper debe permanecer explícitamente documentado.

No eliminar atributos de cuarentena ni desactivar controles de macOS como procedimiento automático.

### 3.3. Linux — Paquetes nativos

Implementar paquetes para Linux x86_64 GNU, manteniendo la compatibilidad declarada en ADR-007.

**Entregables:**

- Paquete Debian: `wasma_0.1.0_amd64.deb`.
- Paquete RPM: `wasma-0.1.0-1.x86_64.rpm`.
- Instalación en una ubicación estándar como `/usr/bin/wasma`.
- Metadatos de versión, arquitectura, licencia y dependencias.
- Instalación, actualización y desinstalación mediante herramientas nativas.
- Conservación del `.tar.gz` portable.

Evitar scripts de mantenimiento con modificaciones innecesarias del entorno.

No crear repositorios APT/DNF públicos en esta fase.

### 3.4. Preparación de gestores de paquetes

Preparar mecanismos de distribución para los principales gestores, **sin publicar todavía en sus repositorios comunitarios**.

**Windows — WinGet**

Preparar y validar los manifests para un futuro comando:

`winget install Kaddo.Wasma`

El identificador deberá verificarse y reservarse conforme a las reglas reales de WinGet. El comando anterior es provisional.

**macOS — Homebrew**

Preparar una fórmula o cask dentro de los archivos de empaquetado, orientada a un futuro tap:

`brew install kaddo-kdd/tap/wasma`

Preparar la estructura necesaria para el repositorio `Kaddo-kdd/homebrew-tap`, sin crearlo o publicarlo automáticamente.

La fórmula deberá consumir artefactos versionados e íntegros, sin compilaciones adicionales innecesarias.

**Linux**

Mantener inicialmente paquetes `.deb` y `.rpm`, sin asumir disponibilidad de un repositorio remoto para ejecutar `apt install wasma` o `dnf install wasma`.

Los repositorios APT/DNF y otros gestores como Chocolatey o Scoop se evaluarán posteriormente.

### 3.5. Automatización del empaquetado

Extender la distribución actual sin sustituir ni debilitar los controles de AN-069 y AN-070.

El flujo propuesto es:

1. Compilar los binarios nativos mediante CI.
2. Validar los paquetes portables originales.
3. Consumir los binarios ya validados para construir instaladores.
4. Generar instaladores para los sistemas operativos soportados.
5. Verificar estructura, archivos y metadatos.
6. Ejecutar pruebas de instalación y desinstalación.
7. Generar inventario y catálogo SHA-256 de los nuevos artefactos.
8. Ejecutar validación de procedencia, integridad y firmas disponibles en modo de prueba.
9. Producir un bundle candidato listo para revisión humana.

**Restricción arquitectónica:** el empaquetado no debe recompilar versiones divergentes de `wasma` sin una justificación explícita. Debe reutilizar los binarios aprobados por la etapa de validación.

El pipeline existente valida actualmente un inventario estricto de tres archivos comprimidos. Se debe preservar esa garantía y agregar los instaladores en una fase o directorio separado con su propio inventario estricto, sin debilitar la validación de los paquetes originales.

Evaluar `cargo-dist` como alternativa para reducir mantenimiento, pero no reemplazar automáticamente `.github/workflows/release.yml`, ni incorporar sus mecanismos de publicación sin revisión.

### 3.6. Nueva experiencia de descarga

Crear la página:

`https://wasma.org/download/`

Debe ofrecer una experiencia similar a la página de descarga de Node.js, adaptada a la identidad visual de Wasma.

**Capacidades:**

- Selección entre Windows, macOS y Linux.
- Detección orientativa del sistema operativo, con selección manual disponible.
- Versión y arquitectura claramente identificadas.
- Opción recomendada de instalación para cada plataforma.
- Alternativas para usuarios avanzados.
- Comandos de instalación cuando correspondan.
- Acceso a integridad, firmas y documentación técnica.
- Enlace al Quickstart después de instalar.
- Indicación de limitaciones de compatibilidad y requisitos del sistema.

El sitio no debe mostrar enlaces inexistentes ni presentar artefactos candidatos de CI como releases oficiales.

Antes de AN-076, utilizar una vista de preparación o disponibilidad pendiente. Los enlaces definitivos solo deben activarse tras la publicación oficial autorizada.

### 3.7. Simplificación de la documentación

Rediseñar la guía `/docs/installation/` priorizando la experiencia del usuario.

La organización recomendada es:

- Instalación rápida.
- Windows.
- macOS.
- Linux.
- Verificación de la instalación.
- Actualización y desinstalación.
- Instalación portable.
- Compilación desde fuente.
- Verificación avanzada de integridad y seguridad.
- Troubleshooting.

Los procedimientos avanzados deben seguir disponibles sin dominar el recorrido principal.

Los comandos mostrados deben corresponder a artefactos y mecanismos realmente implementados.

## 4. Seguridad y gobernanza

Este Work Item prepara nuevos formatos de distribución, pero **no autoriza la publicación oficial de Wasma v0.1.0**.

Se deben preservar las siguientes invariantes:

- No modificar ni deshabilitar los controles `sign-official` y `publish` protegidos con `if: false`.
- No ejecutar `mode: official`.
- No generar tags de release.
- No publicar artefactos oficiales en GitHub Releases.
- No provisionar secretos o claves de firma.
- No utilizar credenciales reales de Minisign, Apple Developer o Authenticode.
- No publicar manifests en WinGet ni fórmulas en repositorios públicos de Homebrew.
- No crear repositorios externos sin autorización humana.
- No ejecutar `curl | sh` ni PowerShell remoto desatendido.
- Mantener firmas, checksums, procedencia y validaciones fail-closed.
- No alterar `.kaddo/config.yml` ni decisiones arquitectónicas históricas sin aprobación.

La política actual de Wasma prohíbe explícitamente los instaladores de red desatendidos. Una eventual modificación deberá tratarse mediante una decisión arquitectónica separada.

## Acceptance criteria

### AC-01 — Windows Native Installer

Se generan instaladores Windows verificables para la arquitectura soportada, con experiencia gráfica, instalación y desinstalación funcionales.

Se comprueba la incorporación al `PATH`, los códigos de salida y el funcionamiento de `wasma --version`.

Se valida el comportamiento de actualización y la compatibilidad con instalación silenciosa.

### AC-02 — macOS Native Installer

Se genera un paquete `.pkg` para Apple Silicon ARM64.

Se comprueba instalación, ejecución, actualización y desinstalación en un entorno compatible.

Se documenta el estado de firma y notarización sin afirmar que un paquete no firmado ofrece la experiencia de distribución oficial.

### AC-03 — Linux Native Packages

Se generan paquetes `.deb` y `.rpm` para x86_64.

Se comprueba que pueden instalarse, actualizarse y desinstalarse mediante los gestores nativos correspondientes, sin Rust o Cargo.

Se valida que no contienen dependencias inesperadas ni scripts de instalación inseguros.

### AC-04 — Distribution Pipeline

El pipeline genera automáticamente los instaladores desde artefactos verificados.

Se conserva la validación estricta de los tres paquetes portables originales.

Los nuevos artefactos cuentan con manifiesto de inventario, hashes SHA-256, trazabilidad a commit y versión y pruebas negativas de corrupción o inventario incorrecto.

No se habilita publicación automática.

### AC-05 — Package Manager Readiness

Se preparan y validan los manifests o fórmulas de WinGet y Homebrew.

Se comprueban estructura, identificadores, referencias de versión, hashes y comandos previstos de instalación y desinstalación.

La publicación efectiva en los repositorios comunitarios queda fuera de este Work Item.

### AC-06 — Developer Download Experience

Existe una página `/download/` responsive, integrada con la identidad de Wasma.

El usuario puede identificar su sistema operativo, arquitectura y método de instalación sin tener que inspeccionar manualmente los assets de GitHub.

El portal no ofrece enlaces de publicación oficial antes de AN-076.

### AC-07 — Documentation Reconciliation

La documentación explica los mecanismos nuevos de instalación, actualización y desinstalación.

No contiene comandos que apunten a paquetes inexistentes o rutas incorrectas.

Se preserva la documentación de verificación criptográfica y compilación desde fuente.

### AC-08 — Clean Environment Validation

Se ejecutan pruebas automatizadas en entornos aislados para cada plataforma soportada, cubriendo:

- Instalación desde el paquete generado.
- Ejecución desde una terminal nueva.
- `wasma --version`.
- `wasma --help`.
- Ejecución del Quickstart con resultado `42`.
- Actualización cuando exista un paquete de versión anterior compatible.
- Desinstalación y verificación de limpieza.
- Prueba negativa de paquete corrupto o manipulado.

Las pruebas deben utilizar artefactos instalables reales, no únicamente archivos extraídos de un ZIP.

### AC-09 — Release Safety Preservation

Se demuestra que la nueva etapa de empaquetado no permite saltar los gates de AN-076.

Las pruebas de integración y de seguridad deben confirmar que:

- El modo de validación sigue funcionando.
- Los gates oficiales permanecen deshabilitados.
- Los artefactos candidatos no son publicados automáticamente.
- No existe acceso no autorizado a claves o secretos de producción.

## 6. Propuesta técnica — Fase A (Diseño técnico)

### A.1. Selección de herramientas y resolución de identidad Windows

| Plataforma | Artefacto(s) | Herramienta propuesta | Identidad / Ruta de instalación | Actualización / Desinstalación |
| :--- | :--- | :--- | :--- | :--- |
| **Windows x86_64** | `Wasma-v0.1.0-x64.msi` + `WasmaSetup-v0.1.0-x64.exe` | **WiX Toolset v4** (MSI nativo + Burn Bundle `.exe` envolviendo el mismo `.msi`) | `InstallScope="perUser"`, `%LocalAppData%\Programs\Wasma\bin\wasma.exe`, `UpgradeCode` GUID fijo, `PATH` en `HKCU\Environment` | **Cero conflicto de identidad:** `.exe` y `.msi` comparten el mismo `UpgradeCode` y base de datos MSI; `MajorUpgrade` maneja actualizaciones limpias; `msiexec /i ... /qn` y `WasmaSetup.exe /quiet` devuelven códigos de salida estándar. |
| **macOS ARM64** | `Wasma-v0.1.0-arm64.pkg` | **`pkgbuild` + `productbuild`** (nativos de macOS, sin deps externas) | Identifier `org.wasma.cli`, instala `/usr/local/bin/wasma` y `/usr/local/share/doc/wasma/{LICENSE,README.md}` | Actualización in-place vía `installer -pkg ... -target /`; desinstalación documentada vía `pkgutil --files org.wasma.cli` + remoción explícita y `pkgutil --forget org.wasma.cli`. Gatekeeper documentado sin retirar cuarentena automáticamente. |
| **Linux x86_64 GNU** | `wasma_0.1.0_amd64.deb` + `wasma-0.1.0-1.x86_64.rpm` | **`dpkg-deb` + `rpmbuild`** (nativos en `ubuntu-latest`, sin Ruby/`fpm`) | `/usr/bin/wasma`, `/usr/share/doc/wasma/{LICENSE,README.md}`; sin scripts `postinst`/`postrm` invasivos | `dpkg -i` / `apt install ./wasma_*.deb` / `dpkg -r wasma`; `rpm -Uvh` / `rpm -e wasma`. |
| **Gestores** | `packaging/winget/` + `packaging/homebrew/` | Manifests YAML WinGet v1.6 (`Kaddo.Wasma` provisional, apunta al `.msi`) + Formula Ruby `wasma.rb` (consume `.tar.gz` macOS ARM64) | Sin publicación externa ni creación de repositorios | Validados en CI con validadores de esquema/sintaxis offline (`ruby -c` + schema checks). |
| **Evaluación `cargo-dist`** | — | **No adoptado** en `AN-080` | — | Preserva el control explícito de `.github/workflows/release.yml`, el inventario estricto de `AN-070` y las pruebas de seguridad de `release_packaging_test.rs`. |

### A.2. Cambios exactos previstos en `.github/workflows/release.yml`

Sin tocar `pre-flight`, `build`, `validate`, `smoke-test`, `sign-official (if: false)` ni `publish (if: false)`, se añaden 3 jobs segregados que consumen el artefacto `release-bundle` ya validado:

1. **`package-installers`** (`needs: validate`, matrix `ubuntu-latest` / `macos-latest` / `windows-latest`, `permissions: { contents: read }`): descarga `release-bundle`, verifica `SHA256SUMS` del portable correspondiente, extrae `wasma`/`wasma.exe` (sin recompilar) y genera los instaladores nativos → sube `installer-<os>`.
2. **`validate-installers`** (`needs: package-installers`, `ubuntu-latest`, `permissions: { contents: read }`): descarga los 3 artefactos `installer-*`, valida el inventario estricto de 5 instaladores (`.exe`, `.msi`, `.pkg`, `.deb`, `.rpm`), genera `INSTALLER_SHA256SUMS`, manifiesto de procedencia (`commit`, `version`, `source_bundle_sha256`), prueba negativa de corrupción/inventario, firma efímera en `mode: validation` → sube `installer-bundle`.
3. **`installer-smoke-test`** (`needs: validate-installers`, matrix 3 OS, `permissions: { contents: read }`): instala el paquete real, abre sesión limpia, verifica `wasma --version`, `wasma --help`, Quickstart (`42`), actualización desde versión previa compatible (`0.0.9` de prueba), desinstalación limpia y prueba negativa de paquete manipulado.

### A.3. Experiencia web y documentación

- `website/src/pages/download.astro`: página `/download/` responsive alineada con la identidad Starlight/Astro de Wasma, detección orientativa cliente (JS progresivo con fallback sin JS) y selector manual Windows/macOS/Linux, banner explícito de estado pre-`AN-076` (sin URLs de release inexistentes), tarjetas de método recomendado + portables + integridad + enlace al Quickstart (`/docs/first-component/`).
- `website/astro.config.mjs`: enlace a `/download/` en el sidebar/navegación.
- `docs/installation.md` y `website/src/content/docs/docs/installation.md`: reorganizados según §3.7 (instalación rápida → Windows → macOS → Linux → verificación → actualización/desinstalación → portable → fuente → verificación avanzada → troubleshooting).

## Validation

1. `cargo test --test release_packaging_test` (incluyendo invariantes de `release.yml`, inventario estricto dual y pruebas negativas de corrupción).
2. Validación de scripts de empaquetado (`packaging/`) y manifests WinGet/Homebrew en CI multiplataforma (`workflow_dispatch` en `mode: validation`, nunca `mode: official`).
3. `npm run build` en `website/` + verificación visual en navegador de `/download/` y `/docs/installation/` (desktop/mobile, sin enlaces rotos).
4. `kaddo_verify_work_item AN-080` y `kaddo guard`.

## 8. Relación con AN-075 y AN-076

### AN-075 — Piloto de adopción

AN-075 permanece como fuente de evidencia sobre la experiencia actual. No se modifican los artefactos, instrumentos ni baseline de una ronda experimental en ejecución.

### AN-076 — Publicación oficial

AN-080 debe completarse y validarse antes de incluir sus instaladores en la release oficial v0.1.0. AN-076 conserva la responsabilidad exclusiva de autorizar y ejecutar la publicación oficial, las firmas y la activación de los canales externos.

## 9. Out of scope

- Publicación oficial de Wasma v0.1.0.
- Creación de GitHub Releases o tags oficiales.
- Publicación en repositorios comunitarios WinGet, Chocolatey o Homebrew.
- Creación de repositorios APT/DNF.
- Soporte para nuevas arquitecturas no contempladas en ADR-007.
- Gestor de versiones tipo nvm, actualizaciones automáticas en segundo plano o telemetría.
- Instalación remota mediante `curl | sh` o PowerShell `iex`.
- Cambios funcionales en el compilador, Semantic IR o runtime.
- Obtención o configuración de certificados de firma de producción.

## Definition of Done

- Los nueve criterios de aceptación (`AC-01` a `AC-09`) verificados con evidencia concreta.
- Instaladores generados reproduciblemente desde binarios validados mediante CI (`mode: validation`).
- Pruebas de instalación, actualización, desinstalación y negativas aprobadas en los 3 sistemas soportados.
- Página `/download/` y documentación reconciliadas sin enlaces rotos ni falsos releases oficiales.
- Controles `sign-official` y `publish` intactos bajo `if: false`.
- Limitaciones de Authenticode y Apple Developer ID/Gatekeeper explícitamente documentadas.
- `kaddo verify AN-080` satisfactorio y sección `## Learning` completada.

## Learning

### Decisiones confirmadas y resultados
- **Identidad unificada en Windows (WiX v4 MSI + Burn `.exe`):** usar un único `UpgradeCode` con `InstallScope="perUser"` (`%LocalAppData%\Programs\Wasma\bin`) y envolver `Wasma-v0.1.0-x64.msi` dentro de `WasmaSetup-v0.1.0-x64.exe` eliminó cualquier conflicto de identidad, ARP o actualización entre ambos instaladores.
- **Segregación de inventarios en `.github/workflows/release.yml`:** mantener intactos los jobs originales (`pre-flight → build → validate → smoke-test`, `sign-official` y `publish` bloqueados bajo `if: false`) y consumir `release-bundle` desde `package-installers → validate-installers → installer-smoke-test` garantizó cero recompilaciones divergentes y cero debilitamiento de los gates de `AN-069` / `AN-070` / `AN-076`.
- **Experiencia web pre-`AN-076`:** `/download/` quedó integrada en el layout global (`Site.astro`), en el hero de la landing (`index.astro`) y en el sidebar de Starlight (`astro.config.mjs`), mostrando el estado honesto previo a publicación oficial sin enlaces rotos ni falsos releases.

### Hallazgos operativos y correcciones aplicadas
- **Archivos `.wixpdb` en inventario estricto:** WiX v4 emite archivos de depuración `.wixpdb` junto a `.msi` y `.exe` por defecto, lo cual disparó correctamente la validación de inventario estricto en el primer run (`50390315003`). Agregar `-pdbtype none` en `packaging/windows/build-windows-installers.ps1` (commit `72b2028`) resolvió el problema y confirmó el valor del validador fail-closed (`scripts/validate_installers.py`).
- **Cola de runners `macos-latest` ARM64:** los runners hospedados de macOS pueden agotar el timeout de adquisición bajo carga; reejecutar los jobs fallidos (`gh run rerun --failed`) validó `.pkg` sin cambios de código.

### Evidencia de cierre
- Commits integrados en `main`: `6a81409` (implementación principal), `72b2028` (fix `-pdbtype none`), `eafbee5` (navegación global y CTA en landing).
- CI (`50390284279`): 7/7 jobs en verde (`cargo test`, `release_packaging_test`, `test_validate_installers.py`).
- Website (`50390284227`): 2/2 jobs en verde + verificación visual en navegador de `/download/` y `/docs/installation/`.
- Release Multi-Platform `mode: validation` (`50394388492`): 15/15 jobs activos en verde (`installer-bundle` + `release-bundle` generados y validados con smoke tests reales de instalación, actualización, desinstalación y rechazo de paquetes corruptos en Linux, macOS y Windows; `sign-official` y `publish` en `skipped`).
- Limitaciones documentadas para `AN-076`: firma Authenticode (Windows), Apple Developer ID + notarización (macOS), reserva real del identificador `Kaddo.Wasma` en WinGet y creación/publicación del tap `Kaddo-kdd/homebrew-tap`.
