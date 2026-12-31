---
title: Instalación
description: Instala, verifica, actualiza y desinstala Wasma en Windows, macOS o Linux mediante instaladores nativos, paquetes portables o compilación desde fuente.
---

> **Instaladores disponibles (`v0.3.0`):** Los instaladores nativos de Wasma `v0.3.0` están publicados en [GitHub Releases (`v0.3.0`)](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.3.0) junto con [`INSTALLER_SHA256SUMS`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/INSTALLER_SHA256SUMS) e [`INSTALLER_MANIFEST.json`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/INSTALLER_MANIFEST.json). Consulta también la [página de descargas](/download/).

## Instalación rápida

Wasma distribuye binarios autónomos que **no requieren Rust, Cargo ni un LLM en tiempo de ejecución**. Todos los canales verifican el hash SHA-256 contra [`INSTALLER_SHA256SUMS`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/INSTALLER_SHA256SUMS).

| Plataforma | Arquitectura | Gestor / Comando rápido | Descarga directa (GitHub Release `v0.3.0`) |
| :--- | :--- | :--- | :--- |
| **Windows** | `x86_64` | **Scoop:** `scoop bucket add wasma https://github.com/Kaddo-kdd/scoop-bucket && scoop install wasma` | [`WasmaSetup-v0.3.0-x64.exe`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/WasmaSetup-v0.3.0-x64.exe) · [`Wasma-v0.3.0-x64.msi`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/Wasma-v0.3.0-x64.msi) |
| **macOS** | `ARM64` (Apple Silicon) | **Homebrew:** `brew install --cask kaddo-kdd/tap/wasma` | [`Wasma-v0.3.0-arm64.pkg`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/Wasma-v0.3.0-arm64.pkg) |
| **Linux** *(recomendada, ADR-007)* | `x86_64 GNU` (`glibc 2.31+`) | **Script verificado:** `curl -fsSL https://wasma.org/install.sh \| sh` | [`wasma_0.3.0_amd64.deb`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/wasma_0.3.0_amd64.deb) · [`wasma-0.3.0-1.x86_64.rpm`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/wasma-0.3.0-1.x86_64.rpm) |

---

## Windows

- **Scoop (disponible ahora):**
  ```powershell
  scoop bucket add wasma https://github.com/Kaddo-kdd/scoop-bucket
  scoop install wasma
  ```
- **Instalador gráfico (por usuario, sin administrador):** descarga y ejecuta [`WasmaSetup-v0.3.0-x64.exe`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/WasmaSetup-v0.3.0-x64.exe). Instala `wasma.exe` en `%LocalAppData%\Programs\Wasma\bin` y agrega esa ruta al `PATH` de usuario.
- **Paquete MSI (empresarial / instalación silenciosa):** descarga [`Wasma-v0.3.0-x64.msi`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/Wasma-v0.3.0-x64.msi) y ejecuta:
  ```powershell
  msiexec /i Wasma-v0.3.0-x64.msi /qn /norestart
  ```
- **WinGet ([PR #511004](https://github.com/microsoft/winget-pkgs/pull/511004) con 10/10 validaciones en verde, esperando aprobación de moderadores):** `winget install Kaddo.Wasma`.
- **Firma Authenticode:** pendiente de certificado oficial; verifica el hash SHA-256 con [`INSTALLER_SHA256SUMS`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/INSTALLER_SHA256SUMS) antes de ejecutar.

## macOS

- **Homebrew Cask (disponible ahora, Apple Silicon ARM64):**
  ```sh
  brew install --cask kaddo-kdd/tap/wasma
  ```
  El tap oficial vive en [`Kaddo-kdd/homebrew-tap`](https://github.com/Kaddo-kdd/homebrew-tap) y consume el `.pkg` oficial con verificación SHA-256.
- **Instalador `.pkg` directo (macOS 12+):** descarga [`Wasma-v0.3.0-arm64.pkg`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/Wasma-v0.3.0-arm64.pkg) e instala desde el asistente o terminal:
  ```sh
  sudo installer -pkg Wasma-v0.3.0-arm64.pkg -target /
  ```
  Instala el binario en `/usr/local/bin/wasma` y la documentación en `/usr/local/share/doc/wasma/`.
- **Gatekeeper y notarización:** el paquete actual no cuenta con firma Apple Developer ID ni notarización. Verifica el hash con [`INSTALLER_SHA256SUMS`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/INSTALLER_SHA256SUMS).

## Linux

- **Script instalador con verificación SHA-256 integrada (`install.sh`):** detecta `dpkg` (`.deb`) o `rpm` (`.rpm`), consulta el último release en GitHub y **verifica el SHA-256 contra `INSTALLER_SHA256SUMS` antes de instalar**:
  ```sh
  curl -fsSL https://wasma.org/install.sh | sh
  ```
  Para inspeccionar el script antes de ejecutarlo o fijar una versión:
  ```sh
  curl -fsSLO https://wasma.org/install.sh
  less install.sh
  WASMA_VERSION=v0.3.0 sh install.sh
  ```
- **Debian / Ubuntu (`.deb` manual):** descarga [`wasma_0.3.0_amd64.deb`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/wasma_0.3.0_amd64.deb) y ejecuta:
  ```sh
  sudo dpkg -i wasma_0.3.0_amd64.deb
  ```
- **Fedora / RHEL / openSUSE (`.rpm` manual):** descarga [`wasma-0.3.0-1.x86_64.rpm`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/wasma-0.3.0-1.x86_64.rpm) y ejecuta:
  ```sh
  sudo rpm -Uvh wasma-0.3.0-1.x86_64.rpm
  ```
  Ambos paquetes instalan `/usr/bin/wasma` sin scripts `postinst`/`postrm` invasivos. Los repositorios APT/DNF públicos se evaluarán según demanda externa.

---

## Verificación de la instalación

Abre una **nueva terminal** y ejecuta:

```sh
wasma --version
wasma --help
```

Luego valida el flujo completo ejecutando el [Primer componente (Quickstart)](/docs/first-component/) hasta obtener el resultado esperado (`42`).

## Actualización y desinstalación

- **Windows:** ejecuta el nuevo `.exe`/`.msi` para actualizar in-place (mismo `UpgradeCode`). Desinstala desde *Aplicaciones instaladas* o con `msiexec /x Wasma-v0.3.0-x64.msi /qn`.
- **macOS:** ejecuta el nuevo `.pkg` sobre la instalación existente. Para desinstalar:
  ```sh
  sudo rm -f /usr/local/bin/wasma
  sudo rm -rf /usr/local/share/doc/wasma
  sudo pkgutil --forget org.wasma.cli
  ```
- **Linux:** instala el paquete nuevo (`dpkg -i` / `rpm -Uvh`) para actualizar. Para desinstalar:
  ```sh
  sudo dpkg -r wasma     # Debian / Ubuntu
  sudo rpm -e wasma      # Fedora / RHEL
  ```

## Instalación portable

Si prefieres no usar instaladores, descarga el `.zip` (Windows) o `.tar.gz` (Linux/macOS), verifica su hash contra `SHA256SUMS`, descomprime `wasma` y añádelo manualmente a tu `PATH`.

## Compilación desde fuente

Requiere Git, Rust y Cargo (el repositorio fija Rust **1.85.0** en `rust-toolchain.toml`):

```sh
git clone https://github.com/Kaddo-kdd/wasma.git
cd wasma
cargo build --locked --release -p wasma-cli --bin wasma
```

El binario queda en `target/release/wasma` (`wasma.exe` en Windows).

## Verificación avanzada de integridad y seguridad

```sh
# Linux / macOS
sha256sum --check --ignore-missing INSTALLER_SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```

```powershell
# Windows PowerShell
(Get-FileHash Wasma-v0.3.0-x64.msi -Algorithm SHA256).Hash
```

Para la verificación criptográfica offline con Minisign (`SHA256SUMS.minisig` + `knowledge/tech/release-signing-key.pub`), consulta [`docs/release-verification.md`](https://github.com/Kaddo-kdd/wasma/blob/main/docs/release-verification.md).

## Troubleshooting

- **`wasma` no se reconoce tras instalar en Windows:** abre una terminal nueva para recargar el `PATH` de usuario (`%LocalAppData%\Programs\Wasma\bin`).
- **Aviso de Gatekeeper en macOS / SmartScreen en Windows:** esperado en artefactos candidatos sin firma Apple Developer ID / Authenticode; verifica siempre el hash `SHA-256` contra el catálogo del bundle.
- **Error de `glibc` en Linux:** Wasma requiere `glibc 2.31` o superior (Ubuntu 20.04+, Debian 11+, Fedora 34+, RHEL 9+).
