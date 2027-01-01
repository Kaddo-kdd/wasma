# Guía de instalación de Wasma

> [!NOTE]
> **Release actual (`v0.5.0`):** Wasma [`v0.5.0`](https://github.com/Kaddo-kdd/wasma/releases/tag/v0.5.0) está publicada en GitHub Releases con instaladores nativos, catálogo [`INSTALLER_SHA256SUMS`](https://github.com/Kaddo-kdd/wasma/releases/download/v0.5.0/INSTALLER_SHA256SUMS), **Homebrew Tap** (`Kaddo-kdd/homebrew-tap`), **Scoop Bucket** (`Kaddo-kdd/scoop-bucket`) e instalador Linux verificado (`https://wasma.org/install.sh`).

---

## 1. Instalación rápida

Wasma distribuye ejecutables autónomos compilados con `--release --locked` que **no requieren Rust, Cargo ni acceso a un LLM en tiempo de ejecución**. Todos los canales verifican el hash SHA-256 contra `INSTALLER_SHA256SUMS`.

| Plataforma | Arquitectura | Gestor / Comando rápido | Descarga directa (`v0.5.0`) |
| :--- | :--- | :--- | :--- |
| **Windows** | `x86_64` | **Scoop:** `scoop bucket add wasma https://github.com/Kaddo-kdd/scoop-bucket && scoop install wasma` | `WasmaSetup-v0.5.0-x64.exe` / `Wasma-v0.5.0-x64.msi` |
| **macOS** | `ARM64` (Apple Silicon) | **Homebrew:** `brew install --cask kaddo-kdd/tap/wasma` | `Wasma-v0.5.0-arm64.pkg` |
| **Linux** *(recomendada, ADR-007)* | `x86_64 GNU` (`glibc 2.31+`) | **Script verificado:** `curl -fsSL https://wasma.org/install.sh \| sh` | `wasma_0.5.0_amd64.deb` / `wasma-0.5.0-1.x86_64.rpm` |

---

## 2. Windows (x86_64)

- **Requisitos:** Windows 10/11 de 64 bits (`x86_64`).
- **Scoop (disponible ahora vía [`Kaddo-kdd/scoop-bucket`](https://github.com/Kaddo-kdd/scoop-bucket)):**
  ```powershell
  scoop bucket add wasma https://github.com/Kaddo-kdd/scoop-bucket
  scoop install wasma
  ```
- **Instalador gráfico (per-user, sin administrador):** ejecuta `WasmaSetup-v0.5.0-x64.exe`. Instala `wasma.exe` en `%LocalAppData%\Programs\Wasma\bin` y agrega el directorio al `PATH` del usuario.
- **Paquete MSI (despliegue silencioso / empresarial):**
  ```powershell
  msiexec /i Wasma-v0.5.0-x64.msi /qn /norestart
  ```
  `WasmaSetup-v0.5.0-x64.exe` envuelve ese mismo `.msi` (mismo `UpgradeCode` WiX), evitando conflictos de identidad entre ambos formatos.
- **WinGet ([PR #511004](https://github.com/microsoft/winget-pkgs/pull/511004) con 10/10 validaciones en verde, esperando aprobación de moderadores):**
  ```powershell
  winget install Kaddo.Wasma
  ```
- **Firma Authenticode:** los artefactos actuales no cuentan con firma Authenticode. Comprueba el hash SHA-256 contra `INSTALLER_SHA256SUMS` antes de ejecutar.

---

## 3. macOS (Apple Silicon ARM64)

- **Requisitos:** Mac con Apple Silicon (`ARM64`), macOS 12 (Monterey) o superior.
- **Homebrew Cask (disponible ahora vía [`Kaddo-kdd/homebrew-tap`](https://github.com/Kaddo-kdd/homebrew-tap)):**
  ```bash
  brew install --cask kaddo-kdd/tap/wasma
  ```
- **Instalador nativo `.pkg`:** abre `Wasma-v0.5.0-arm64.pkg` o instala desde terminal:
  ```bash
  sudo installer -pkg Wasma-v0.5.0-arm64.pkg -target /
  ```
  Instala `/usr/local/bin/wasma` y `/usr/local/share/doc/wasma/{LICENSE,README.md}` bajo el identificador `org.wasma.cli`.
- **Gatekeeper y notarización:** el `.pkg` actual no está firmado con Apple Developer ID ni notarizado; macOS Gatekeeper puede pedir confirmación la primera vez.

---

## 4. Linux (x86_64 GNU)

- **Requisitos:** arquitectura `x86_64`, `glibc 2.31+` (Ubuntu 20.04+, Debian 11+, Fedora 34+, RHEL 9+).
- **Script instalador con verificación SHA-256 (`install.sh`):** detecta `dpkg` (`.deb`) o `rpm` (`.rpm`), consulta el último release de GitHub y **valida el SHA-256 contra `INSTALLER_SHA256SUMS` antes de instalar**:
  ```bash
  curl -fsSL https://wasma.org/install.sh | sh
  ```
  Para inspeccionar el script antes de ejecutarlo o fijar versión:
  ```bash
  curl -fsSLO https://wasma.org/install.sh
  less install.sh
  WASMA_VERSION=v0.5.0 sh install.sh
  ```
- **Debian / Ubuntu (`.deb` manual):**
  ```bash
  sudo dpkg -i wasma_0.5.0_amd64.deb
  ```
- **Fedora / RHEL / openSUSE (`.rpm` manual):**
  ```bash
  sudo rpm -Uvh wasma-0.5.0-1.x86_64.rpm
  ```
  Ambos paquetes instalan `/usr/bin/wasma` y `/usr/share/doc/wasma/{LICENSE,README.md}` sin scripts de mantenimiento (`postinst`/`postrm`) invasivos.

---

## 5. Verificación de la instalación

Abre una **nueva terminal** y comprueba:

```bash
wasma --version
wasma --help
```

Luego valida el flujo de ejecución con el ejemplo de Quickstart (`examples/business-rules/` o la guía `/docs/first-component/`).

---

## 6. Actualización y desinstalación

- **Windows:**
  - *Actualizar:* ejecutar la nueva versión de `WasmaSetup-v*-x64.exe` o `Wasma-v*-x64.msi` (`MajorUpgrade` actualiza in-place).
  - *Desinstalar:* desde *Configuración → Aplicaciones instaladas* o `msiexec /x Wasma-v0.1.0-x64.msi /qn /norestart`.
- **macOS:**
  - *Actualizar:* instalar el nuevo `Wasma-v*-arm64.pkg` sobre el existente.
  - *Desinstalar:*
    ```bash
    sudo rm -f /usr/local/bin/wasma
    sudo rm -rf /usr/local/share/doc/wasma
    sudo pkgutil --forget org.wasma.cli
    ```
- **Linux:**
  - *Actualizar:* `sudo dpkg -i wasma_<VER>_amd64.deb` o `sudo rpm -Uvh wasma-<VER>-1.x86_64.rpm`.
  - *Desinstalar:* `sudo dpkg -r wasma` (Debian/Ubuntu) o `sudo rpm -e wasma` (RPM).

---

## 7. Instalación portable

Como alternativa a los instaladores nativos, puedes descargar el archivo comprimido portable (`.zip` en Windows, `.tar.gz` en Linux/macOS), verificar su hash contra `SHA256SUMS`, descomprimir el binario `wasma` y añadirlo manualmente a tu `PATH`.

```bash
# Ejemplo Linux / macOS
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf wasma-v0.1.0-x86_64-unknown-linux-gnu.tar.gz -C wasma-dist
```

---

## 8. Compilación desde fuente

Requiere Git y Rust **1.85.0** (fijado en `rust-toolchain.toml`):

```bash
git clone https://github.com/Kaddo-kdd/wasma.git
cd wasma
cargo build --locked --release -p wasma-cli --bin wasma
```

---

## 9. Verificación avanzada de integridad y seguridad

- **Instaladores nativos:** verificar contra `INSTALLER_SHA256SUMS` y consultar `INSTALLER_MANIFEST.json` (versión, commit de origen y digest de `SHA256SUMS` del bundle portable fuente).
- **Paquetes portables y firma Minisign:** consultar [`docs/release-verification.md`](release-verification.md) y la clave pública [`knowledge/tech/release-signing-key.pub`](../knowledge/tech/release-signing-key.pub).

---

## 10. Troubleshooting

- **`wasma` no encontrado en Windows tras instalar:** cierra y abre una nueva ventana de PowerShell/Terminal para recargar `HKCU\Environment\Path`.
- **Advertencias de SmartScreen / Gatekeeper:** esperadas en artefactos candidatos sin firma comercial Authenticode / Apple Developer ID; valida siempre `INSTALLER_SHA256SUMS`.
- **Error de `glibc` en Linux:** verifica `ldd --version` (`>= 2.31`).
