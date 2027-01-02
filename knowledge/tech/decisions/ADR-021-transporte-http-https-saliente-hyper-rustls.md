# ADR-021: Transporte HTTP/HTTPS Saliente Seguro (`Hyper Client + Rustls`) y Gobernanza en `wasma serve`

- **Estado:** Aceptado (`PLAN-003` M7 / `EP-023` — `WI-038` / `INI-042`)
- **Fecha:** 2027-01-02
- **Plan / Épica:** `PLAN-003` / `EP-023` (`INI-042`)
- **Relacionado con:** `ADR-002`, `ADR-004`, `ADR-005`, `ADR-013`, `ADR-015`, `ADR-020`

---

## 1. Contexto

En `v0.6.1` (`WI-033`), el proveedor saliente `execute_real_outgoing` de `crates/runtime/src/wasi_http.rs` implementa un cliente HTTP/1.1 manual sobre `tokio::net::TcpStream` (`send_http1_over_tcp`) que:
- Rechaza `https://` devolviendo `ErrorCode::TlsProtocolError` (sin soporte TLS).
- No implementa framing completo (`Transfer-Encoding: chunked`, respuestas sin cuerpo `204`/`304`/`HEAD`, validación estricta de protocolo).
- Reenvía todos los headers originales en redirecciones sin eliminar credenciales sensibles (`Authorization`, `Proxy-Authorization`, `Cookie`) al cambiar de origen.
- No está expuesto desde `wasma serve` ni integrado con autorizaciones explícitas del operador (`Requested ∩ Granted`).

---

## 2. Alternativas Evaluadas

### Alternativa A — `reqwest` (con `rustls-tls`)
- **Pros:** API de alto nivel.
- **Contras:** añade un árbol grande de dependencias duplicadas (`reqwest`, `hyper-util` client-legacy, `tower`, `serde_urlencoded`, `mime`), dificulta el **IP pinning directo sobre `SocketAddr` validado** tras resolución DNS y oculta el control granular de redirecciones y presupuesto por hop.

### Alternativa B — `hyper 1.x` (`client`, `http1`) + `tokio-rustls` + `rustls` + `webpki-roots` *(Elegida)*
- **Pros:**
  - **Cero duplicación de stack:** `wasmtime-wasi-http = "=29.0.1"` ya trae `hyper 1.x`, `http 1.x`, `http-body-util 0.1`, `tokio`, `rustls`, `tokio-rustls` y `webpki-roots` en el workspace.
  - **Control total de seguridad:** permite resolver DNS primero, validar todas las IPs contra `OutgoingHttpPolicy::validate_resolved_ips`, abrir el `TcpStream` directamente al `SocketAddr` validado (**DNS IP pinning**, inmune a DNS rebinding), envolver el stream con `tokio_rustls::TlsConnector` validando certificado y `ServerName` (SNI/hostname) para `https://`, y ejecutar el framing HTTP/1.1 completo (`Content-Length`, `Transfer-Encoding: chunked`, `204`/`304`/`HEAD`) vía `hyper::client::conn::http1`.
  - **Redirecciones seguras por hop:** el bucle de redirecciones revalida cada destino bajo `OutgoingHttpPolicy` + DNS y elimina automáticamente `authorization`, `proxy-authorization` y `cookie` ante cualquier cambio de origen (`scheme`, `host` o `port`).
  - **Paridad de pruebas:** admite inyección de `rustls::RootCertStore` personalizado exclusivamente en configuración de pruebas/operador para validar TLS real con CA de prueba sin deshabilitar verificación de certificados.

---

## 3. Decisión

1. Sustituir `send_http1_over_tcp` en `crates/runtime/src/wasi_http.rs` por un transporte basado en **`hyper::client::conn::http1`** + **`tokio_rustls::TlsConnector`** (`rustls` + `webpki-roots`, con `RootCertStore` configurable para CAs explícitas).
2. Preservar **DNS IP pinning** (dial directo a `SocketAddr` validado) y **stripping de credenciales cross-origin** en redirecciones.
3. Integrar la autorización explícita de HTTP/HTTPS saliente en `wasma serve` mediante flags de operador (`--allow-http-host`, `--allow-http-scheme`, `--allow-http-method`, `--max-external-calls`) intersectados con `wasma.app.yaml` (`Requested ∩ Granted`, deny-by-default).
4. Mantener `MockHttpProvider` / `OutgoingHttpBackend::Mock` sin cambios en la lógica del componente guest.
5. Preservar `ADR-002` (sin dependencias hacia `wasma-compiler` ni LLM) y `Semantic IR v1.0` libre de primitivas HTTP.
