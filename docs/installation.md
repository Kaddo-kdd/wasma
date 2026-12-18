# Guía de instalación de Wasma

> [!NOTE]
> **Estado actual (previo a AN-076):** Wasma `v0.1.0` aún no tiene una release pública oficial publicada en GitHub Releases. Los instaladores nativos y paquetes portables descritos en esta guía se generan y verifican de forma reproducible en GitHub Actions (`AN-070` y `AN-080`). Los enlaces de descarga definitivos, firmas Minisign oficiales y publicación en WinGet/Homebrew se activarán únicamente tras el cierre autorizado de `AN-076`.

---

## 1. Instalación rápida

Wasma distribuye ejecutables autónomos compilados con `--release --locked` que **no requieren Rust, Cargo ni acceso a un LLM en tiempo de ejecución**.

Por política estricta de seguridad en la cadena de suministro, **Wasma no distribuye scripts remotos desatendidos** (`curl | sh` ni `powershell iwr | iex`).

| Plataforma | Arquitectura | Instalador nativo recomendado | Alternativa portable |
| :--- | :--- | :--- | :--- |
| **Windows** | `x86_64` | `WasmaSetup-v0.1.0-x64.exe` / `Wasma-v0.1.0-x64.msi` | `wasma-v0.1.0-x86_64-pc-windows-msvc.zip` |
| **macOS** | `ARM64` (Apple Silicon) | `Wasma-v0.1.0-arm64.pkg` | `wasma-v0.1.0-aarch64-apple-darwin.tar.gz` |
| **Linux** *(recomendada, ADR-007)* | `x86_64 GNU` (`glibc 2.31+`) | `wasma_0.1.0_amd64.deb` / `wasma-0.1.0-1.x86_64.rpm` | `wasma-v0.1.0-x86_64-unknown-linux-gnu.tar.gz` |

---

## 2. Windows (x86_64)

- **Requisitos:** Windows 10/11 de 64 bits (`x86_64`).
- **Instalador gráfico (per-user, sin administrador):** ejecuta `WasmaSetup-v0.1.0-x64.exe`. Instala `wasma.exe` en `%LocalAppData%\Programs\Wasma\bin` y agrega el directorio al `PATH` del usuario.
- **Paquete MSI (despliegue silencioso / empresarial):**
  ```powershell
  msiexec /i Wasma-v0.1.0-x64.msi /qn /norestart
  ```
  `WasmaSetup-v0.1.0-x64.exe` envuelve ese mismo `.msi` (mismo `UpgradeCode` WiX), evitando conflictos de identidad entre ambos formatos.
- **WinGet (preparado en `packaging/winget/`, no publicado antes de `AN-076`):**
  ```powershell
  winget install Kaddo.Wasma
  ```
  *(Identificador provisional sujeto a reserva real en `winget-pkgs` tras `AN-076`.)*
- **Firma Authenticode:** los artefactos candidatos de CI no cuentan con firma Authenticode. Comprueba el hash SHA-256 contra `INSTALLER_SHA256SUMS` antes de ejecutar.

---

## 3. macOS (Apple Silicon ARM64)

- **Requisitos:** Mac con Apple Silicon (`ARM64`), macOS 12 (Monterey) o superior.
- **Instalador nativo `.pkg`:** abre `Wasma-v0.1.0-arm64.pkg` o instala desde terminal:
  ```bash
  sudo installer -pkg Wasma-v0.1.0-arm64.pkg -target /
  ```
  Instala `/usr/local/bin/wasma` y `/usr/local/share/doc/wasma/{LICENSE,README.md}` bajo el identificador `org.wasma.cli`.
- **Homebrew (preparado en `packaging/homebrew/`, no publicado antes de `AN-076`):**
  ```bash
  brew install kaddo-kdd/tap/wasma
  ```
- **Gatekeeper y notarización:** los paquetes candidatos de CI no están firmados con Apple Developer ID ni notarizados; macOS Gatekeeper los tratará como software no identificado. No desactives Gatekeeper ni retires atributos de cuarentena de forma automática.

---

## 4. Linux (x86_64 GNU)

- **Requisitos:** arquitectura `x86_64`, `glibc 2.31+` (Ubuntu 20.04+, Debian 11+, Fedora 34+, RHEL 9+).
- **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo dpkg -i wasma_0.1.0_amd64.deb
  ```
- **Fedora / RHEL / openSUSE (`.rpm`):**
  ```bash
  sudo rpm -Uvh wasma-0.1.0-1.x86_64.rpm
  ```
  Ambos paquetes instalan `/usr/bin/wasma` y `/usr/share/doc/wasma/{LICENSE,README.md}` sin scripts de mantenimiento (`postinst`/`postrm`) invasivos. No existen repositorios APT/DNF públicos en `v0.1.0`.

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
