# Homebrew Tap (`Kaddo-kdd/homebrew-tap`)

> **Estado:** Publicado en [github.com/Kaddo-kdd/homebrew-tap](https://github.com/Kaddo-kdd/homebrew-tap) con el instalador oficial de **`Wasma v0.3.0`** (`Wasma-v0.3.0-arm64.pkg`) y su SHA-256 verificado desde `INSTALLER_SHA256SUMS`.

## Instalación (macOS Apple Silicon ARM64)

```bash
brew install --cask kaddo-kdd/tap/wasma
wasma --version
```

## Actualización y desinstalación

```bash
brew upgrade --cask kaddo-kdd/tap/wasma
brew uninstall --cask kaddo-kdd/tap/wasma
```

- **Artefacto consumido:** `https://github.com/Kaddo-kdd/wasma/releases/download/v0.3.0/Wasma-v0.3.0-arm64.pkg`
- **SHA-256 (`v0.3.0`):** `730974887a05bc287e1c50316dc1e15b19b9d2c46904bd2bdb3ab93aeeb70b5a`
- **Limitación documentada:** el `.pkg` actual no cuenta con firma Apple Developer ID ni notarización; macOS Gatekeeper puede pedir autorización explícita la primera vez.
