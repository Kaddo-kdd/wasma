# Homebrew Tap Formula (Provisional — AN-080)

> **Estado:** Estructura preparada bajo `AN-080` para el futuro repositorio `Kaddo-kdd/homebrew-tap`. **NO creado ni publicado** antes de `AN-076`.

- **Comando futuro previsto:** `brew install kaddo-kdd/tap/wasma`
- **Artefacto consumido:** `wasma-v0.1.0-aarch64-apple-darwin.tar.gz` (binario precompilado Apple Silicon ARM64, sin compilación local de Rust).
- **Precondiciones antes de activar el tap (`AN-076`):**
  1. Creación autorizada por humano del repositorio `Kaddo-kdd/homebrew-tap`.
  2. Publicación oficial del tag `v0.1.0` en GitHub Releases.
  3. Reemplazo del `sha256` placeholder en `Formula/wasma.rb` por el hash real de `SHA256SUMS`.
  4. Validación con `brew audit --strict Formula/wasma.rb` y `brew test wasma`.
