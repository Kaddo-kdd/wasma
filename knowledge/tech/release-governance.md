# Gobernanza de Releases, Versionamiento e Inventario de Artefactos

Este documento consolida la auditoría y la política operativa de releases de **Wasma** (`INI-010` / `PLAN-002`), preservando las compuertas de seguridad de [ADR-006](decisions/ADR-006-empaquetado-firma-verificacion.md) y la identidad técnica definida en [ADR-008](decisions/ADR-008-identidad-tecnica-migracion-wasma.md).

---

## 1. Política de Versionamiento Independiente

A partir de `PLAN-002` se formaliza el versionamiento independiente entre componentes del repositorio:

| Componente | Fuente canónica de versión | Versión actual | Convención de tags | Notas |
| :--- | :--- | :--- | :--- | :--- |
| **Wasma CLI & Workspace Rust** | `Cargo.toml` (`[workspace.package].version`) | `0.1.0` | `v<MAJOR>.<MINOR>.<PATCH>` (p. ej. `v0.1.0`, `v0.2.0`) | Reservado exclusivamente para releases con artefactos binarios/instaladores y manifiestos de integridad. |
| **Portal Web (`wasma.org`)** | `website/package.json` (`version`) | `0.2.0` | `web-v<MAJOR>.<MINOR>.<PATCH>` | Evita que una release del sitio web desplace el tag `Latest` de GitHub Releases sin adjuntar binarios del CLI. |
| **Semantic IR** | Contrato de especificación (`ir_version`) | `0.5` estable (`0.6` experimental) | Declarado por esquema | Independiente de la versión del binario CLI. |

> [!IMPORTANT]
> **Hallazgo reconciliado (`GAP-01`):** El tag `v0.2.0` (`2026-12-28`, marcado como `Latest`) fue publicado para el portal web con `0` artefactos binarios, mientras los instaladores del CLI permanecen en `v0.1.0`. Las descargas directas del portal apuntan explícitamente a `v0.1.0`. Para futuros releases web se usará el prefijo `web-v*` (sin marcar como `Latest` de distribución CLI).

---

## 2. Inventario Auditado de GitHub Releases

Auditoría verificada contra `https://github.com/Kaddo-kdd/wasma/releases` (fecha: `2026-12-31`):

### `v0.1.0` — `Wasma v0.1.0` (publicado `2026-12-18T22:16:01Z`)

| Artefacto | Tamaño (bytes) | Plataforma / Propósito | Estado de verificación |
| :--- | ---: | :--- | :--- |
| `Wasma-v0.1.0-x64.msi` | 5,148,672 | Windows x64 (instalador MSI) | Hash listado en `INSTALLER_SHA256SUMS`; sin firma Authenticode |
| `WasmaSetup-v0.1.0-x64.exe` | 6,071,207 | Windows x64 (instalador EXE) | Hash listado en `INSTALLER_SHA256SUMS`; sin firma Authenticode |
| `Wasma-v0.1.0-arm64.pkg` | 5,689,979 | macOS Apple Silicon (PKG) | Hash listado en `INSTALLER_SHA256SUMS`; sin notarización Apple |
| `wasma_0.1.0_amd64.deb` | 4,838,116 | Debian / Ubuntu x86_64 | Hash listado en `INSTALLER_SHA256SUMS` |
| `wasma-0.1.0-1.x86_64.rpm` | 4,840,783 | Fedora / RHEL x86_64 | Hash listado en `INSTALLER_SHA256SUMS` |
| `INSTALLER_SHA256SUMS` | 447 | Catálogo SHA-256 de instaladores | Presente (sin firma `.minisig` oficial) |
| `INSTALLER_MANIFEST.json` | 1,112 | Metadatos de instaladores | Presente |

* **Brechas registradas:** No incluye aún paquetes portables (`.tar.gz`/`.zip` con `SHA256SUMS`) ni firma criptográfica oficial `SHA256SUMS.minisig`.

### `v0.2.0` — `Wasma v0.2.0` (publicado `2026-12-28T00:59:00Z`, `Latest`)

* **Activos adjuntos:** `0` (release exclusivamente documental/web).
* **Acción correctiva:** Documentado en el portal y en esta política; futuros releases del portal usarán `web-v*` y el próximo release binario del CLI (`v0.2.x` o `v0.3.0`) restablecerá `Latest` con inventario completo.

### Pre-releases y snapshots técnicos previos

* `v0.0.8-benchmarks` (Pre-release, `2026-10-20`): línea base candidata de benchmarks cross-OS.
* `v0.0.7-m7`, `v0.0.6-m6`, `v0.0.4-m3`: snapshots históricos de hitos de `PLAN-001`.

---

## 3. Estado de Firma Oficial y Custodia de Claves (Minisign)

Conforme a la decisión humana vigente y a [release-verification.md](release-verification.md):

1. [`knowledge/tech/release-signing-key.pub`](release-signing-key.pub) permanece como **`PLACEHOLDER`** de especificación.
2. Las salvaguardas de `.github/workflows/release.yml` (`sign-official` y `publish` protegidos por autorización explícita) permanecen **intactas y bloqueadas**.
3. No se habilita publicación ni firma oficial automatizada sin generación humana en frío del par de claves Ed25519 y provisión de los secretos en el GitHub Environment `release`.

---

## 4. Estado Formal de Work Items de Distribución y Adopción

| Work Item | Estado formal | Motivo de reconciliación |
| :--- | :--- | :--- |
| **`AN-076`** (*Publicación oficial v0.1.0 y cierre de INI-009*) | `draft` (bloqueado por gates humanos) | Requiere firma oficial Minisign (prerrequisitos 1–8) y cierre de `AN-075`. No se cierra prematuramente sin evidencia de firma oficial. |
| **`AN-075`** (*Piloto externo y reporte de fricción*) | `in-progress` (continuado en `INI-026`) | Requiere resultados reales de desarrolladores externos bajo consentimiento informado y cero PII en Git. |
| **WinGet (`microsoft/winget-pkgs`)** | Pendiente de aprobación externa | PR en revisión en repositorio de terceros; la descarga directa `.msi`/`.exe` en GitHub Releases es la ruta soportada. |
