---
title: Instalación
description: Instala, verifica, actualiza y desinstala Wasma en Windows, macOS o Linux mediante instaladores nativos, paquetes portables o compilación desde fuente.
---

> **Estado previo a `AN-076`:** Wasma `v0.1.0` aún no tiene una release pública oficial publicada en GitHub Releases. Los instaladores nativos y portables documentados aquí se generan y validan de forma reproducible en CI (`AN-070` / `AN-080`); los enlaces definitivos y firmas oficiales Minisign se activarán tras el cierre formal de `AN-076`. Consulta también la [página de descargas](/download/).

## Instalación rápida

Wasma distribuye binarios autónomos que **no requieren Rust, Cargo ni un LLM en tiempo de ejecución**. Por política de seguridad, **no utilizamos scripts remotos desatendidos** (`curl | sh` ni `iwr | iex`).

| Plataforma | Arquitectura | Instalador nativo recomendado | Alternativa portable |
| :--- | :--- | :--- | :--- |
| **Windows** | `x86_64` | `WasmaSetup-v0.1.0-x64.exe` / `Wasma-v0.1.0-x64.msi` | `wasma-v0.1.0-x86_64-pc-windows-msvc.zip` |
| **macOS** | `ARM64` (Apple Silicon) | `Wasma-v0.1.0-arm64.pkg` | `wasma-v0.1.0-aarch64-apple-darwin.tar.gz` |
| **Linux** *(recomendada, ADR-007)* | `x86_64 GNU` (`glibc 2.31+`) | `wasma_0.1.0_amd64.deb` / `wasma-0.1.0-1.x86_64.rpm` | `wasma-v0.1.0-x86_64-unknown-linux-gnu.tar.gz` |

---

## Windows

- **Instalador gráfico (por usuario, sin administrador):** ejecuta `WasmaSetup-v0.1.0-x64.exe`. Instala `wasma.exe` en `%LocalAppData%\Programs\Wasma\bin` y agrega esa ruta al `PATH` de usuario.
- **Paquete MSI (empresarial / instalación silenciosa):**
  ```powershell
  msiexec /i Wasma-v0.1.0-x64.msi /qn /norestart
  ```
- **WinGet (preparado, disponible tras publicación oficial `AN-076`):** `winget install Kaddo.Wasma` *(identificador provisional)*.
- **Firma Authenticode:** los paquetes candidatos de CI no están firmados con Authenticode; verifica el hash SHA-256 con `INSTALLER_SHA256SUMS` antes de ejecutar.

## macOS

- **Instalador `.pkg` (Apple Silicon ARM64, macOS 12+):** abre `Wasma-v0.1.0-arm64.pkg` o instala desde terminal:
  ```sh
  sudo installer -pkg Wasma-v0.1.0-arm64.pkg -target /
  ```
  Instala el binario en `/usr/local/bin/wasma` y la documentación en `/usr/local/share/doc/wasma/`.
- **Homebrew (preparado, disponible tras publicación oficial `AN-076`):** `brew install kaddo-kdd/tap/wasma`.
- **Gatekeeper y notarización:** los paquetes candidatos de CI no cuentan con firma Apple Developer ID ni notarización. No desactives Gatekeeper ni retires atributos de cuarentena automáticamente.

## Linux

- **Debian / Ubuntu (`.deb`):**
  ```sh
  sudo dpkg -i wasma_0.1.0_amd64.deb
  ```
- **Fedora / RHEL / openSUSE (`.rpm`):**
  ```sh
  sudo rpm -Uvh wasma-0.1.0-1.x86_64.rpm
  ```
  Ambos paquetes instalan `/usr/bin/wasma` sin scripts `postinst`/`postrm` invasivos. Los repositorios APT/DNF públicos se evaluarán después de `v0.1.0`.

---

## Verificación de la instalación

Abre una **nueva terminal** y ejecuta:

```sh
wasma --version
wasma --help
```

Luego valida el flujo completo ejecutando el [Primer componente (Quickstart)](/docs/first-component/) hasta obtener el resultado esperado (`42`).

## Actualización y desinstalación

- **Windows:** ejecuta el nuevo `.exe`/`.msi` para actualizar in-place (mismo `UpgradeCode`). Desinstala desde *Aplicaciones instaladas* o con `msiexec /x Wasma-v0.1.0-x64.msi /qn`.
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
(Get-FileHash Wasma-v0.1.0-x64.msi -Algorithm SHA256).Hash
```

Para la verificación criptográfica offline con Minisign (`SHA256SUMS.minisig` + `knowledge/tech/release-signing-key.pub`), consulta [`docs/release-verification.md`](https://github.com/Kaddo-kdd/wasma/blob/main/docs/release-verification.md).

## Troubleshooting

- **`wasma` no se reconoce tras instalar en Windows:** abre una terminal nueva para recargar el `PATH` de usuario (`%LocalAppData%\Programs\Wasma\bin`).
- **Aviso de Gatekeeper en macOS / SmartScreen en Windows:** esperado en artefactos candidatos sin firma Apple Developer ID / Authenticode; verifica siempre el hash `SHA-256` contra el catálogo del bundle.
- **Error de `glibc` en Linux:** Wasma requiere `glibc 2.31` o superior (Ubuntu 20.04+, Debian 11+, Fedora 34+, RHEL 9+).
