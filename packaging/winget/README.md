# WinGet Manifests (Provisional — AN-080)

> **Estado:** Preparados y validados estructuralmente bajo `AN-080`. **NO publicados** en `microsoft/winget-pkgs`.

- **Identificador provisional:** `Kaddo.Wasma` (sujeto a verificación y reserva real en `winget-pkgs` tras `AN-076`).
- **Comando futuro previsto:** `winget install Kaddo.Wasma`
- **Instalador objetivo:** `Wasma-v0.1.0-x64.msi` (`Scope: user`, arquitectura `x64`, `UpgradeCode: 7E9B4C2A-8D1F-4B6E-9A3C-5F2D1E8C4A90`).
- **Precondiciones antes de enviar PR a `winget-pkgs` (`AN-076`):**
  1. Publicación oficial del tag `v0.1.0` y del `.msi` en GitHub Releases.
  2. Reemplazo del `InstallerSha256` placeholder por el hash real de `INSTALLER_SHA256SUMS`.
  3. Firma Authenticode oficial (si se aprueba para distribución pública Windows).
  4. Validación con `winget validate --manifest packaging/winget/`.
