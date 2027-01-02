//! `wasma serve` subcommand implementation (`PLAN-003` / `INI-041` / `WI-030` / `WI-032` / `WI-034`).
//!
//! Serves a compiled Wasma component or `ApplicationManifest` over HTTP/1.1 (`hyper` + `tokio`) with:
//! - Bounded connection acceptance and execution semaphores (zero unbounded OS thread spawning)
//! - Strict HTTP/1.1 protocol validation (`400`/`408`/`413`/`431`/`503`) via `hyper` 1.x
//! - `strictest-wins` limit precedence (`min(manifest, cli_flag)`)
//! - Startup SHA-256 integrity verification against manifest and `.integrity.json`
//! - Independent liveness (`/healthz`) and readiness (`/readyz` -> `503` during drain) probes
//! - Dual-mode HTTP (`function` and native `wasi:http/incoming-handler@0.2.x`)
//! - Per-request ephemeral `Store` isolation (`ADR-005`)
//! - Graceful `SIGTERM`/`SIGINT` shutdown draining in-flight requests
//! - Structured JSON access logs on `stderr`

use std::collections::BTreeMap;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use clap::ValueEnum;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use wasma_runtime::{
    ApplicationManifest, CapabilityBudget, DEFAULT_MAX_HTTP_BODY_BYTES,
    DEFAULT_WASI_HTTP_TIMEOUT_MS, Engine, ExecutionLimits, HostPolicy, HttpAppHost, HttpMethod,
    HttpProfile, HttpProfileMode, HttpRequest, HttpResponse, HttpRouter, InstanceLimits,
    OutgoingHttpBackend, OutgoingHttpPolicy, OutgoingTlsConfig, WASI_HTTP_OUTGOING_HANDLER_0_2_0,
    WasiHttpHost, is_wasi_http_component,
};

use crate::commands::exec::resolve_manifest_wasm;
use crate::commands::run::{compute_sha256_hex, load_minisign_public_key, load_minisign_signature};
use crate::output::{CliDiagnostic, CliExitCode, ErrorCategory, OutputFormat, emit_diagnostic};

/// Default concurrent request limit when neither `--max-concurrency` nor manifest specifies one.
pub const DEFAULT_SERVE_MAX_CONCURRENCY: usize = 4;

/// Default per-connection socket read/write/header timeout in milliseconds.
pub const DEFAULT_SOCKET_TIMEOUT_MS: u64 = 5_000;

/// Maximum allowed HTTP/1.1 header buffer size in bytes (16 KiB).
pub const MAX_HTTP_HEADER_BYTES: usize = 16 * 1024;

/// Maximum allowed number of HTTP/1.1 headers per request.
pub const MAX_HTTP_HEADERS: usize = 64;

/// HTTP serving modality for `wasma serve` (`ADR-020` / `WI-032`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum ServeMode {
    /// Automatically detect `wasi:http/incoming-handler@0.2.x` vs Function-based HTTP.
    #[default]
    Auto,
    /// Modalidad 1: Function-based HTTP (JSON body mapped to exported Semantic IR function).
    Function,
    /// Modalidad 2: Native WASI HTTP (`wasi:http/incoming-handler@0.2.x`).
    #[value(name = "wasi-http")]
    WasiHttp,
}

enum ServeHost {
    Function {
        host: Arc<HttpAppHost>,
        max_output_bytes: usize,
        timeout: Duration,
    },
    WasiHttp(WasiHttpHost),
}

impl ServeHost {
    async fn handle(&self, req: &HttpRequest) -> HttpResponse {
        match self {
            Self::Function {
                host,
                max_output_bytes,
                timeout,
            } => {
                let host_ref = Arc::clone(host);
                let req_owned = req.clone();
                let limit = *max_output_bytes;
                let outcome = tokio::time::timeout(
                    *timeout,
                    tokio::task::spawn_blocking(move || host_ref.handle(&req_owned)),
                )
                .await;
                match outcome {
                    Ok(Ok(resp)) if resp.body.len() > limit => HttpResponse::json(
                        502,
                        &serde_json::json!({
                            "error": "E_RESPONSE_TOO_LARGE",
                            "limit_bytes": limit,
                            "actual_bytes": resp.body.len(),
                            "termination_reason": "output_limit"
                        }),
                        resp.fuel_consumed,
                    ),
                    Ok(Ok(resp)) => resp,
                    Ok(Err(join_err)) => HttpResponse::json(
                        500,
                        &serde_json::json!({
                            "error": "E_WORKER_EXECUTION_FAILED",
                            "message": join_err.to_string(),
                            "termination_reason": "worker_error"
                        }),
                        None,
                    ),
                    Err(_) => HttpResponse::json(
                        504,
                        &serde_json::json!({
                            "error": "E_EXECUTION_TIMEOUT",
                            "timeout_ms": timeout.as_millis(),
                            "termination_reason": "timeout"
                        }),
                        None,
                    ),
                }
            }
            Self::WasiHttp(host) => host.handle_async(req).await,
        }
    }

    const fn mode_label(&self) -> &'static str {
        match self {
            Self::Function { .. } => "function",
            Self::WasiHttp(_) => "wasi-http",
        }
    }
}

/// Options controlling `wasma serve`.
#[derive(Debug, Clone)]
pub struct ServeOptions {
    pub bind: Option<String>,
    pub mode: ServeMode,
    pub route: Vec<String>,
    pub fuel: Option<u64>,
    pub max_memory_bytes: Option<usize>,
    pub max_request_bytes: usize,
    pub max_output_bytes: Option<usize>,
    pub max_concurrency: Option<usize>,
    pub socket_timeout_ms: u64,
    pub max_requests: Option<u64>,
    pub allow_http_host: Vec<String>,
    pub allow_http_scheme: Vec<String>,
    pub allow_http_method: Vec<String>,
    pub max_external_calls: Option<u32>,
    pub allow_private_outbound: bool,
    pub tls_ca_cert: Option<std::path::PathBuf>,
    pub strict: bool,
    pub expected_sha256: Option<String>,
    pub integrity_manifest: Option<std::path::PathBuf>,
    pub signature: Option<std::path::PathBuf>,
    pub public_key: Option<String>,
    pub shutdown_grace_ms: u64,
}

/// `strictest-wins` limit resolution (`WI-034` / `ADR-020`):
/// CLI flags may tighten limits declared in `wasma.app.yaml`, never weaken them.
#[must_use]
pub fn strictest_opt<T: Ord>(manifest: Option<T>, flag: Option<T>) -> Option<T> {
    match (manifest, flag) {
        (Some(m), Some(f)) => Some(m.min(f)),
        (Some(m), None) => Some(m),
        (None, Some(f)) => Some(f),
        (None, None) => None,
    }
}

/// Resolves the HTTP bind address: explicit `--bind`, else `0.0.0.0:$PORT` when `PORT` is set,
/// else `127.0.0.1:8080`.
#[must_use]
pub fn resolve_bind_addr(explicit: Option<&str>) -> String {
    if let Some(addr) = explicit {
        return addr.to_string();
    }
    if let Ok(port) = std::env::var("PORT") {
        let trimmed = port.trim();
        if !trimmed.is_empty() {
            return format!("0.0.0.0:{trimmed}");
        }
    }
    "127.0.0.1:8080".to_string()
}

/// Minimal `hyper::rt::{Read, Write}` adapter over `tokio::net::TcpStream` (no extra crate).
struct TokioIo(TcpStream);

impl hyper::rt::Read for TokioIo {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        mut buf: hyper::rt::ReadBufCursor<'_>,
    ) -> Poll<std::io::Result<()>> {
        unsafe_free_read_poll(&mut self.0, cx, &mut buf)
    }
}

/// Safe `AsyncRead` bridge without `unsafe` (`workspace.lints.rust.unsafe_code = "deny"`).
fn unsafe_free_read_poll(
    stream: &mut TcpStream,
    cx: &mut Context<'_>,
    buf: &mut hyper::rt::ReadBufCursor<'_>,
) -> Poll<std::io::Result<()>> {
    let mut tmp = [0u8; 4096];
    let max_len = buf.remaining().min(tmp.len());
    let mut read_buf = ReadBuf::new(&mut tmp[..max_len]);
    match Pin::new(stream).poll_read(cx, &mut read_buf) {
        Poll::Ready(Ok(())) => {
            let filled = read_buf.filled();
            buf.put_slice(filled);
            Poll::Ready(Ok(()))
        }
        Poll::Ready(Err(e)) => Poll::Ready(Err(e)),
        Poll::Pending => Poll::Pending,
    }
}

impl hyper::rt::Write for TokioIo {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.0).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.0).poll_shutdown(cx)
    }
}

/// Verifies startup SHA-256 integrity (and optional Minisign origin authenticity) of the loaded
/// WASM artifact and — in `--strict` mode — ALL artifacts listed in `<app>.integrity.json`
/// (`WI-034` / `WI-041` / `ADR-024`).
///
/// The served component bytes are verified directly from the in-memory `bytes` buffer to prevent
/// TOCTOU drift between integrity verification and `Engine::load_component`.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn verify_startup_integrity(
    wasm_path: &Path,
    bytes: &[u8],
    expected_from_manifest: Option<&str>,
    explicit_expected_sha256: Option<&str>,
    explicit_integrity_manifest: Option<&Path>,
    app_name: &str,
    component_name: Option<&str>,
    strict: bool,
    signature_path: Option<&Path>,
    public_key: Option<&str>,
) -> Result<(String, bool), (&'static str, String)> {
    let actual = compute_sha256_hex(bytes);

    if let Some(expected) = expected_from_manifest {
        if !actual.eq_ignore_ascii_case(expected.trim()) {
            return Err((
                "E_INTEGRITY_MISMATCH",
                format!(
                    "Startup SHA-256 integrity mismatch for '{}': expected {}, computed {}",
                    wasm_path.display(),
                    expected.trim(),
                    actual
                ),
            ));
        }
    }

    if let Some(expected) = explicit_expected_sha256 {
        if !actual.eq_ignore_ascii_case(expected.trim()) {
            return Err((
                "E_INTEGRITY_MISMATCH",
                format!(
                    "Startup SHA-256 mismatch against --expected-sha256 for '{}': expected {}, computed {}",
                    wasm_path.display(),
                    expected.trim(),
                    actual
                ),
            ));
        }
    }

    // Resolve integrity manifest path: explicit `--integrity-manifest` or adjacent `<app>.integrity.json`.
    let integrity_path_opt = explicit_integrity_manifest
        .map(std::path::PathBuf::from)
        .or_else(|| {
            wasm_path
                .parent()
                .map(|p| p.join(format!("{app_name}.integrity.json")))
        });

    let mut verified_against_integrity_manifest = false;
    if let Some(integrity_path) = integrity_path_opt {
        if integrity_path.is_file() {
            let content = std::fs::read_to_string(&integrity_path).map_err(|e| {
                (
                    "E_INTEGRITY_MANIFEST_INVALID",
                    format!(
                        "Failed to read integrity manifest '{}': {e}",
                        integrity_path.display()
                    ),
                )
            })?;
            let parsed: serde_json::Value = serde_json::from_str(&content).map_err(|e| {
                (
                    "E_INTEGRITY_MANIFEST_INVALID",
                    format!(
                        "Malformed integrity manifest '{}': {e}",
                        integrity_path.display()
                    ),
                )
            })?;
            let Some(components) = parsed.get("components").and_then(|v| v.as_array()) else {
                return Err((
                    "E_INTEGRITY_MANIFEST_INVALID",
                    format!(
                        "Integrity manifest '{}' is missing a valid 'components' array",
                        integrity_path.display()
                    ),
                ));
            };
            if strict && components.is_empty() {
                return Err((
                    "E_INTEGRITY_MANIFEST_INVALID",
                    format!(
                        "Strict mode rejected empty 'components' array in '{}'",
                        integrity_path.display()
                    ),
                ));
            }

            let mut matched_served_component = false;
            for entry in components {
                let Some(entry_name) = entry.get("name").and_then(|n| n.as_str()) else {
                    if strict {
                        return Err((
                            "E_INTEGRITY_MANIFEST_INVALID",
                            format!(
                                "Integrity manifest '{}' contains a component entry without 'name'",
                                integrity_path.display()
                            ),
                        ));
                    }
                    continue;
                };
                let Some(expected_hash) = entry.get("sha256").and_then(|h| h.as_str()) else {
                    if strict {
                        return Err((
                            "E_INTEGRITY_MANIFEST_INVALID",
                            format!(
                                "Integrity manifest '{}' entry '{entry_name}' is missing 'sha256'",
                                integrity_path.display()
                            ),
                        ));
                    }
                    continue;
                };

                let is_served = component_name.is_some_and(|cn| cn == entry_name)
                    || wasm_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .is_some_and(|s| s == entry_name);

                if is_served {
                    matched_served_component = true;
                    if !actual.eq_ignore_ascii_case(expected_hash.trim()) {
                        return Err((
                            "E_INTEGRITY_MISMATCH",
                            format!(
                                "Startup integrity check failed against '{}': component '{entry_name}' expected sha256 {}, computed {}",
                                integrity_path.display(),
                                expected_hash.trim(),
                                actual
                            ),
                        ));
                    }
                } else if strict {
                    // WI-041 AC-03: In strict mode, verify EVERY artifact listed in the integrity
                    // manifest (including pure business core + sibling components), not only the entrypoint.
                    let Some(art_path_str) = entry.get("artifact_path").and_then(|p| p.as_str())
                    else {
                        return Err((
                            "E_INTEGRITY_MANIFEST_INVALID",
                            format!(
                                "Strict mode: integrity entry '{entry_name}' is missing 'artifact_path'"
                            ),
                        ));
                    };
                    let art_path = Path::new(art_path_str);
                    let sibling_bytes = std::fs::read(art_path).map_err(|e| {
                        (
                            "E_INTEGRITY_MISMATCH",
                            format!(
                                "Strict mode: failed to read artifact '{}' for component '{entry_name}': {e}",
                                art_path.display()
                            ),
                        )
                    })?;
                    let sibling_actual = compute_sha256_hex(&sibling_bytes);
                    if !sibling_actual.eq_ignore_ascii_case(expected_hash.trim()) {
                        return Err((
                            "E_INTEGRITY_MISMATCH",
                            format!(
                                "Strict mode: integrity mismatch for component '{entry_name}' ('{}'): expected {}, computed {}",
                                art_path.display(),
                                expected_hash.trim(),
                                sibling_actual
                            ),
                        ));
                    }
                }
            }

            if strict && !matched_served_component {
                return Err((
                    "E_INTEGRITY_MANIFEST_INVALID",
                    format!(
                        "Strict mode: served artifact '{}' is not listed in integrity manifest '{}'",
                        wasm_path.display(),
                        integrity_path.display()
                    ),
                ));
            }
            verified_against_integrity_manifest = matched_served_component;
        } else if strict && explicit_expected_sha256.is_none() && expected_from_manifest.is_none() {
            return Err((
                "E_STRICT_INTEGRITY_REQUIRED",
                format!(
                    "Strict mode requires an integrity manifest ('{}') or explicit --expected-sha256 digest",
                    integrity_path.display()
                ),
            ));
        }
    } else if strict && explicit_expected_sha256.is_none() && expected_from_manifest.is_none() {
        return Err((
            "E_STRICT_INTEGRITY_REQUIRED",
            "Strict mode requires an integrity manifest or explicit --expected-sha256 digest"
                .to_string(),
        ));
    }

    if strict
        && !verified_against_integrity_manifest
        && explicit_expected_sha256.is_none()
        && expected_from_manifest.is_none()
    {
        return Err((
            "E_STRICT_INTEGRITY_REQUIRED",
            "Strict mode requires verified SHA-256 integrity before accepting traffic".to_string(),
        ));
    }

    // Optional cryptographic origin authenticity check via Minisign (distinct from SHA-256 integrity).
    let signature_verified = match (signature_path, public_key) {
        (Some(sig_p), Some(pk_str)) => {
            let pk = load_minisign_public_key(pk_str).map_err(|e| ("E_SIGNATURE_INVALID", e))?;
            let sig = load_minisign_signature(sig_p).map_err(|e| ("E_SIGNATURE_INVALID", e))?;
            pk.verify(bytes, &sig, false).map_err(|e| {
                (
                    "E_SIGNATURE_INVALID",
                    format!(
                        "Minisign origin authenticity verification failed for '{}': {e}",
                        wasm_path.display()
                    ),
                )
            })?;
            true
        }
        (Some(_), None) | (None, Some(_)) => {
            return Err((
                "E_SIGNATURE_CONFIG_INCOMPLETE",
                "Both --signature and --public-key must be provided together for Minisign verification"
                    .to_string(),
            ));
        }
        (None, None) => false,
    };

    Ok((actual, signature_verified))
}

/// Sanitizes sensitive query parameters (tokens, keys, secrets, passwords) before logging (`WI-041`).
#[must_use]
pub fn sanitize_log_path(path: &str) -> String {
    let Some((base, qs)) = path.split_once('?') else {
        return path.to_string();
    };
    let sanitized_pairs: Vec<String> = qs
        .split('&')
        .map(|pair| {
            let Some((k, v)) = pair.split_once('=') else {
                return pair.to_string();
            };
            let lower = k.to_ascii_lowercase();
            let is_sensitive = matches!(
                lower.as_str(),
                "token"
                    | "access_token"
                    | "id_token"
                    | "api_key"
                    | "apikey"
                    | "key"
                    | "secret"
                    | "password"
                    | "passwd"
                    | "auth"
                    | "authorization"
                    | "session"
                    | "cookie"
            ) || lower.contains("secret")
                || lower.contains("token")
                || lower.contains("password");
            if is_sensitive {
                format!("{k}=[REDACTED]")
            } else {
                format!("{k}={v}")
            }
        })
        .collect();
    format!("{base}?{}", sanitized_pairs.join("&"))
}

struct ServerMetrics {
    started_at: Instant,
    requests_total: AtomicU64,
    requests_rejected: AtomicU64,
    requests_timeout: AtomicU64,
    requests_error: AtomicU64,
    fuel_consumed_total: AtomicU64,
    max_latency_ms: AtomicU64,
}

impl ServerMetrics {
    fn new() -> Self {
        Self {
            started_at: Instant::now(),
            requests_total: AtomicU64::new(0),
            requests_rejected: AtomicU64::new(0),
            requests_timeout: AtomicU64::new(0),
            requests_error: AtomicU64::new(0),
            fuel_consumed_total: AtomicU64::new(0),
            max_latency_ms: AtomicU64::new(0),
        }
    }

    fn record(&self, status: u16, duration_ms: u64, fuel: Option<u64>) {
        self.requests_total.fetch_add(1, Ordering::Relaxed);
        if status == 503 || status == 413 || status == 429 {
            self.requests_rejected.fetch_add(1, Ordering::Relaxed);
        }
        if status == 408 || status == 504 {
            self.requests_timeout.fetch_add(1, Ordering::Relaxed);
        }
        if status >= 500 {
            self.requests_error.fetch_add(1, Ordering::Relaxed);
        }
        if let Some(f) = fuel {
            self.fuel_consumed_total.fetch_add(f, Ordering::Relaxed);
        }
        self.max_latency_ms
            .fetch_max(duration_ms, Ordering::Relaxed);
    }
}

#[cfg(unix)]
async fn wait_for_shutdown_signal() {
    use std::future::poll_fn;
    use tokio::signal::unix::{SignalKind, signal};
    let ctrl_c = tokio::signal::ctrl_c();
    if let Ok(mut sigterm) = signal(SignalKind::terminate()) {
        let mut ctrl_c = std::pin::pin!(ctrl_c);
        poll_fn(|cx| {
            if ctrl_c.as_mut().poll(cx).is_ready() || sigterm.poll_recv(cx).is_ready() {
                Poll::Ready(())
            } else {
                Poll::Pending
            }
        })
        .await;
    } else {
        let _ = ctrl_c.await;
    }
}

#[cfg(not(unix))]
async fn wait_for_shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

struct SharedServerState {
    host: Arc<ServeHost>,
    exec_semaphore: Arc<Semaphore>,
    in_flight: Arc<AtomicUsize>,
    req_seq: Arc<AtomicU64>,
    startup_complete: Arc<AtomicBool>,
    shutting_down: Arc<AtomicBool>,
    metrics: Arc<ServerMetrics>,
    component_name: String,
    strict_mode: bool,
    max_concurrency: usize,
    max_request_bytes: usize,
    exec_timeout: Duration,
}

/// Executes `wasma serve <component.wasm | wasma.app.yaml> [flags]`.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn execute_serve(target_path: &Path, opts: &ServeOptions, format: OutputFormat) -> CliExitCode {
    if opts.strict && opts.allow_private_outbound {
        let diag = CliDiagnostic::new(
            "serve",
            "E_STRICT_POLICY_VIOLATION",
            ErrorCategory::Validation,
            "Strict production profile (--strict) forbids --allow-private-outbound",
            CliExitCode::DomainFailure,
        );
        return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
    }
    if !target_path.exists() {
        let diag = CliDiagnostic::new(
            "serve",
            "E_TARGET_NOT_FOUND",
            ErrorCategory::Io,
            format!("Target file does not exist: {}", target_path.display()),
            CliExitCode::UsageOrIoError,
        )
        .with_artifact(target_path.display().to_string());
        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
    }

    let is_yaml = target_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"));

    let (
        wasm_path,
        app_label,
        entry_comp_name,
        expected_sha256,
        default_fn,
        manifest_fuel,
        manifest_max_mem,
        manifest_max_req,
        manifest_max_output,
        manifest_max_conc,
        manifest_max_ext_calls,
        manifest_timeout_ms,
        manifest_requests_outgoing,
        manifest_http,
    ) = if is_yaml {
        let content = match std::fs::read_to_string(target_path) {
            Ok(c) => c,
            Err(err) => {
                let diag = CliDiagnostic::new(
                    "serve",
                    "E_MANIFEST_READ_FAILED",
                    ErrorCategory::Io,
                    format!("Failed to read manifest '{}': {err}", target_path.display()),
                    CliExitCode::UsageOrIoError,
                );
                return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
            }
        };
        let manifest = match ApplicationManifest::from_yaml_str(&content) {
            Ok(m) => m,
            Err(err) => {
                let diag = CliDiagnostic::new(
                    "serve",
                    "E_INVALID_APP_MANIFEST",
                    ErrorCategory::Validation,
                    err.to_string(),
                    CliExitCode::DomainFailure,
                );
                return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
            }
        };
        let base_dir = target_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let Some(entry_comp) = manifest
            .components
            .iter()
            .find(|c| c.name == manifest.entrypoint.component)
        else {
            let diag = CliDiagnostic::new(
                "serve",
                "E_ENTRYPOINT_NOT_FOUND",
                ErrorCategory::Validation,
                format!(
                    "Entrypoint component '{}' not found in manifest",
                    manifest.entrypoint.component
                ),
                CliExitCode::DomainFailure,
            );
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        };
        let prefer_wasi_http = manifest
            .http
            .as_ref()
            .is_some_and(|h| h.mode == HttpProfileMode::WasiHttp);
        let wasi_http_candidate = base_dir
            .join("dist")
            .join(format!("{}.wasi-http.wasm", manifest.name));
        let (resolved_wasm, resolved_comp_name) = if prefer_wasi_http
            && wasi_http_candidate.exists()
        {
            (wasi_http_candidate, format!("{}.wasi-http", manifest.name))
        } else {
            let Some(resolved) =
                resolve_manifest_wasm(base_dir, &entry_comp.name, &entry_comp.source)
            else {
                let diag = CliDiagnostic::new(
                    "serve",
                    "E_APP_NOT_BUILT",
                    ErrorCategory::Io,
                    format!(
                        "Compiled WASM artifact for component '{}' not found. Run 'wasma build {} --output {}/dist' first.",
                        entry_comp.name,
                        target_path.display(),
                        base_dir.display()
                    ),
                    CliExitCode::UsageOrIoError,
                )
                .with_artifact(target_path.display().to_string());
                return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
            };
            (resolved, entry_comp.name.clone())
        };
        (
            resolved_wasm,
            manifest.name,
            Some(resolved_comp_name),
            if prefer_wasi_http {
                None
            } else {
                entry_comp.sha256.clone()
            },
            manifest.entrypoint.function.clone(),
            manifest.limits.fuel,
            manifest.limits.max_memory_bytes,
            manifest.limits.max_input_bytes,
            manifest.limits.max_output_bytes,
            manifest.limits.max_concurrency.map(|c| c as usize),
            manifest.limits.max_external_calls,
            manifest.limits.timeout_ms,
            Some(
                manifest
                    .capabilities
                    .wit_interfaces
                    .iter()
                    .any(|c| c.starts_with("wasi:http/outgoing-handler")),
            ),
            manifest.http,
        )
    } else {
        let label = target_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("wasma-component")
            .to_string();
        (
            target_path.to_path_buf(),
            label,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
    };

    let bytes = match std::fs::read(&wasm_path) {
        Ok(b) => b,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "serve",
                "E_COMPONENT_READ_FAILED",
                ErrorCategory::Io,
                format!("Failed to read component '{}': {err}", wasm_path.display()),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
    };

    // Startup SHA-256 integrity & optional Minisign authenticity gate (WI-034 / WI-041 / ADR-024):
    // rejects tampered artifacts (and missing/invalid manifests in --strict mode) before opening the port.
    let (artifact_sha256, signature_verified) = match verify_startup_integrity(
        &wasm_path,
        &bytes,
        expected_sha256.as_deref(),
        opts.expected_sha256.as_deref(),
        opts.integrity_manifest.as_deref(),
        &app_label,
        entry_comp_name.as_deref(),
        opts.strict,
        opts.signature.as_deref(),
        opts.public_key.as_deref(),
    ) {
        Ok(res) => res,
        Err((code, msg)) => {
            let diag = CliDiagnostic::new(
                "serve",
                code,
                ErrorCategory::Validation,
                msg,
                CliExitCode::DomainFailure,
            )
            .with_artifact(wasm_path.display().to_string());
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    let engine = match Engine::new() {
        Ok(e) => e,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "serve",
                "E_ENGINE_INIT_FAILED",
                ErrorCategory::Runtime,
                format!("Failed to initialize WASM engine: {err}"),
                CliExitCode::DomainFailure,
            );
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    let component = match engine.load_component(&bytes) {
        Ok(c) => c,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "serve",
                "E_INVALID_WASM_ARTIFACT",
                ErrorCategory::Validation,
                format!("Failed to load component '{}': {err}", wasm_path.display()),
                CliExitCode::DomainFailure,
            );
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    // Strictest-wins precedence (AC-03): CLI flags may tighten manifest limits, never weaken them.
    let effective_fuel = strictest_opt(manifest_fuel, opts.fuel);
    let effective_max_mem = strictest_opt(manifest_max_mem, opts.max_memory_bytes);
    let max_concurrency = strictest_opt(manifest_max_conc, opts.max_concurrency)
        .unwrap_or(DEFAULT_SERVE_MAX_CONCURRENCY)
        .max(1);
    let effective_timeout_ms = strictest_opt(manifest_timeout_ms, Some(opts.socket_timeout_ms))
        .unwrap_or(DEFAULT_SOCKET_TIMEOUT_MS)
        .max(100);
    let socket_timeout = Duration::from_millis(effective_timeout_ms);
    let max_req_bytes = manifest_max_req
        .map_or(opts.max_request_bytes, |m| m.min(opts.max_request_bytes))
        .min(DEFAULT_MAX_HTTP_BODY_BYTES);
    let max_output_bytes = strictest_opt(manifest_max_output, opts.max_output_bytes)
        .unwrap_or(DEFAULT_MAX_HTTP_BODY_BYTES)
        .min(DEFAULT_MAX_HTTP_BODY_BYTES);
    let effective_max_ext_calls =
        strictest_opt(manifest_max_ext_calls, opts.max_external_calls).unwrap_or(0);

    let limits = ExecutionLimits {
        fuel_budget: effective_fuel,
        instance_limits: effective_max_mem.map(|max_mem| InstanceLimits {
            max_memory_bytes: max_mem,
            ..InstanceLimits::default()
        }),
        ..ExecutionLimits::default()
    };

    let inspection = component.inspect();
    let use_wasi_http = match opts.mode {
        ServeMode::WasiHttp => true,
        ServeMode::Function => false,
        ServeMode::Auto => {
            manifest_http
                .as_ref()
                .is_some_and(|h| h.mode == HttpProfileMode::WasiHttp)
                || is_wasi_http_component(&inspection)
        }
    };

    let host = if use_wasi_http {
        let component_imports_outgoing = inspection
            .imports
            .iter()
            .any(|i| i.name.starts_with("wasi:http/outgoing-handler"));
        let requested_outgoing = manifest_requests_outgoing.unwrap_or(component_imports_outgoing);
        let operator_granted_outgoing =
            !opts.allow_http_host.is_empty() && effective_max_ext_calls > 0;

        let mut wasi_policy = HostPolicy::deny_all();
        let outgoing_backend = if requested_outgoing && operator_granted_outgoing {
            wasi_policy.allow_wit_interface(WASI_HTTP_OUTGOING_HANDLER_0_2_0);
            let mut out_policy = OutgoingHttpPolicy {
                allowed_schemes: if opts.allow_http_scheme.is_empty() {
                    vec!["https".to_string()]
                } else {
                    opts.allow_http_scheme.clone()
                },
                allowed_methods: if opts.allow_http_method.is_empty() {
                    vec![HttpMethod::Get, HttpMethod::Post]
                } else {
                    let mut methods = Vec::new();
                    for raw_m in &opts.allow_http_method {
                        let Some(m) = HttpMethod::parse(raw_m) else {
                            let diag = CliDiagnostic::new(
                                "serve",
                                "E_INVALID_OUTBOUND_METHOD",
                                ErrorCategory::Usage,
                                format!("Unsupported --allow-http-method '{raw_m}'"),
                                CliExitCode::UsageOrIoError,
                            );
                            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
                        };
                        methods.push(m);
                    }
                    methods
                },
                timeout_ms: effective_timeout_ms,
                max_response_bytes: max_output_bytes,
                block_private_networks: !opts.allow_private_outbound,
                ..OutgoingHttpPolicy::default()
            };
            for raw_dest in &opts.allow_http_host {
                if let Some((h, p_str)) = raw_dest.rsplit_once(':') {
                    if let Ok(port) = p_str.parse::<u16>() {
                        out_policy.allow_destination(h, Some(port));
                        continue;
                    }
                }
                out_policy.allow_destination(raw_dest, None);
            }

            let mut tls_cfg = OutgoingTlsConfig::webpki_default();
            if let Some(ref ca_path) = opts.tls_ca_cert {
                let ca_bytes = match std::fs::read(ca_path) {
                    Ok(b) => b,
                    Err(err) => {
                        let diag = CliDiagnostic::new(
                            "serve",
                            "E_TLS_CA_READ_FAILED",
                            ErrorCategory::Io,
                            format!(
                                "Failed to read --tls-ca-cert '{}': {err}",
                                ca_path.display()
                            ),
                            CliExitCode::UsageOrIoError,
                        );
                        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
                    }
                };
                tls_cfg = tls_cfg.with_extra_ca_der(ca_bytes);
            }

            let budget = CapabilityBudget {
                timeout_ms: effective_timeout_ms,
                max_external_calls: effective_max_ext_calls,
                max_input_bytes: max_req_bytes,
                max_output_bytes,
                max_open_handles: 16,
                max_concurrency: u32::try_from(max_concurrency).unwrap_or(u32::MAX),
            };
            OutgoingHttpBackend::RealWithTls {
                policy: out_policy,
                budget,
                tls: tls_cfg,
            }
        } else {
            OutgoingHttpBackend::Denied
        };

        match WasiHttpHost::from_bytes_with_outgoing(
            &bytes,
            &wasi_policy,
            outgoing_backend,
            limits,
            max_req_bytes,
            max_output_bytes,
            effective_timeout_ms.min(DEFAULT_WASI_HTTP_TIMEOUT_MS),
        ) {
            Ok(wasi_host) => Arc::new(ServeHost::WasiHttp(wasi_host)),
            Err(err) => {
                let diag = CliDiagnostic::new(
                    "serve",
                    "E_WASI_HTTP_INIT_FAILED",
                    ErrorCategory::Validation,
                    err.to_string(),
                    CliExitCode::DomainFailure,
                )
                .with_artifact(wasm_path.display().to_string());
                return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
            }
        }
    } else {
        let mut router = HttpRouter::new();
        if opts.route.is_empty() {
            if let Some(ref http_prof) = manifest_http {
                for r in &http_prof.routes {
                    if let Some(method) = HttpMethod::parse(&r.method) {
                        let status = r.response.as_ref().and_then(|x| x.status).unwrap_or(200);
                        let ct = r.response.as_ref().and_then(|x| x.content_type.clone());
                        router.add_route_with_bindings(
                            method,
                            r.path.clone(),
                            r.function.clone(),
                            r.inputs.clone(),
                            status,
                            ct,
                        );
                    }
                }
            }
            if manifest_http
                .as_ref()
                .is_none_or(|h: &HttpProfile| h.routes.is_empty())
            {
                if let Some(ref ep_fn) = default_fn {
                    router.add_route(HttpMethod::Post, "/", ep_fn.clone());
                }
                for func in &inspection.functions {
                    router.add_route(
                        HttpMethod::Post,
                        format!("/{}", func.name),
                        func.full_name.clone(),
                    );
                }
            }
        } else {
            for spec in &opts.route {
                match parse_route_spec(spec) {
                    Ok((method, path, func)) => router.add_route(method, path, func),
                    Err(msg) => {
                        let diag = CliDiagnostic::new(
                            "serve",
                            "E_INVALID_ROUTE",
                            ErrorCategory::Usage,
                            msg,
                            CliExitCode::UsageOrIoError,
                        );
                        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
                    }
                }
            }
        }
        Arc::new(ServeHost::Function {
            host: Arc::new(HttpAppHost::new(component, router, limits, max_req_bytes)),
            max_output_bytes,
            timeout: socket_timeout,
        })
    };

    let bind_addr = resolve_bind_addr(opts.bind.as_deref());
    let worker_threads = max_concurrency.clamp(2, 8);
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(worker_threads)
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "serve",
                "E_RUNTIME_INIT_FAILED",
                ErrorCategory::Runtime,
                format!("Failed to start Tokio runtime: {err}"),
                CliExitCode::DomainFailure,
            );
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    let max_requests = opts.max_requests;
    let strict_mode = opts.strict;
    let shutdown_grace = Duration::from_millis(opts.shutdown_grace_ms.max(100));
    let host_for_rt = Arc::clone(&host);
    let res = rt.block_on(async move {
        let host = host_for_rt;
        let listener = TcpListener::bind(&bind_addr).await.map_err(|err| {
            format!("Failed to bind HTTP listener on '{bind_addr}': {err}")
        })?;

        let bound_addr = listener
            .local_addr()
            .map_or_else(|_| bind_addr.clone(), |a| a.to_string());

        let startup_complete = Arc::new(AtomicBool::new(true));
        let shutting_down = Arc::new(AtomicBool::new(false));
        let in_flight = Arc::new(AtomicUsize::new(0));
        let active_conns = Arc::new(AtomicUsize::new(0));
        let metrics = Arc::new(ServerMetrics::new());

        let startup_log = serde_json::json!({
            "event": "server_started",
            "component": app_label,
            "sha256": artifact_sha256,
            "signature_verified": signature_verified,
            "strict_mode": strict_mode,
            "mode": host.mode_label(),
            "bind": format!("http://{bound_addr}"),
            "fuel_budget": effective_fuel,
            "max_memory_bytes": effective_max_mem,
            "max_request_bytes": max_req_bytes,
            "max_output_bytes": max_output_bytes,
            "max_concurrency": max_concurrency,
            "socket_timeout_ms": effective_timeout_ms,
            "shutdown_grace_ms": shutdown_grace.as_millis(),
        });
        eprintln!("{startup_log}");

        // Bounded connection semaphore: prevents unbounded task/thread creation at accept().
        let conn_limit = max_concurrency.saturating_mul(2).max(2);
        let conn_semaphore = Arc::new(Semaphore::new(conn_limit));
        let exec_semaphore = Arc::new(Semaphore::new(max_concurrency));

        let shared = Arc::new(SharedServerState {
            host,
            exec_semaphore,
            in_flight: Arc::clone(&in_flight),
            req_seq: Arc::new(AtomicU64::new(0)),
            startup_complete: Arc::clone(&startup_complete),
            shutting_down: Arc::clone(&shutting_down),
            metrics: Arc::clone(&metrics),
            component_name: app_label.clone(),
            strict_mode,
            max_concurrency,
            max_request_bytes: max_req_bytes,
            exec_timeout: socket_timeout,
        });

        let sig_flag = Arc::clone(&shutting_down);
        tokio::spawn(async move {
            wait_for_shutdown_signal().await;
            sig_flag.store(true, Ordering::SeqCst);
        });

        let mut accepted: u64 = 0;
        let mut conn_handles: Vec<tokio::task::JoinHandle<()>> = Vec::new();
        let mut drain_deadline: Option<Instant> = None;

        loop {
            conn_handles.retain(|h| !h.is_finished());

            if shutting_down.load(Ordering::SeqCst) {
                let deadline = *drain_deadline.get_or_insert_with(|| Instant::now() + shutdown_grace);
                if in_flight.load(Ordering::SeqCst) == 0 && active_conns.load(Ordering::SeqCst) == 0 {
                    break;
                }
                if Instant::now() >= deadline {
                    break;
                }
            }

            let accept_res = tokio::time::timeout(Duration::from_millis(25), listener.accept()).await;
            let Ok(Ok((mut stream, _peer))) = accept_res else {
                continue;
            };

            accepted += 1;

            // Enforce bounded connections right at accept() before spawning any task.
            let Ok(conn_permit) = Arc::clone(&conn_semaphore).try_acquire_owned() else {
                metrics.record(503, 0, None);
                let body = serde_json::json!({
                    "error": "E_CONCURRENCY_LIMIT_EXCEEDED",
                    "max_concurrency": max_concurrency,
                    "message": "Server connection budget saturated; retry later."
                })
                .to_string();
                let resp_wire = format!(
                    "HTTP/1.1 503 Service Unavailable\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp_wire.as_bytes()).await;
                let _ = stream.shutdown().await;
                if max_requests.is_some_and(|max| accepted >= max) {
                    shutting_down.store(true, Ordering::SeqCst);
                }
                continue;
            };

            active_conns.fetch_add(1, Ordering::SeqCst);
            let active_ref = Arc::clone(&active_conns);
            let shared_ref = Arc::clone(&shared);

            let accepted_during_drain = shutting_down.load(Ordering::SeqCst);
            let handle = tokio::spawn(async move {
                let _permit = conn_permit;
                let io = TokioIo(stream);
                let svc = service_fn(move |req: http::Request<Incoming>| {
                    let st = Arc::clone(&shared_ref);
                    async move { handle_hyper_request(req, st, accepted_during_drain).await }
                });
                let mut builder = http1::Builder::new();
                builder
                    .keep_alive(false)
                    .max_buf_size(MAX_HTTP_HEADER_BYTES)
                    .max_headers(MAX_HTTP_HEADERS);
                let _ = tokio::time::timeout(
                    socket_timeout.saturating_mul(2),
                    builder.serve_connection(io, svc),
                )
                .await;
                active_ref.fetch_sub(1, Ordering::SeqCst);
            });
            conn_handles.push(handle);

            if max_requests.is_some_and(|max| accepted >= max) {
                break;
            }
        }

        // Mark readiness as draining and cancel any remaining tasks past drain deadline.
        shutting_down.store(true, Ordering::SeqCst);
        let final_deadline = drain_deadline.unwrap_or_else(|| Instant::now() + shutdown_grace);
        while active_conns.load(Ordering::SeqCst) > 0 && Instant::now() < final_deadline {
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
        for h in conn_handles {
            if !h.is_finished() {
                h.abort();
            }
        }

        let shutdown_log = serde_json::json!({
            "event": "server_stopped",
            "component": app_label,
            "remaining_in_flight": active_conns.load(Ordering::SeqCst),
            "requests_total": metrics.requests_total.load(Ordering::Relaxed),
            "requests_rejected": metrics.requests_rejected.load(Ordering::Relaxed),
            "requests_timeout": metrics.requests_timeout.load(Ordering::Relaxed),
            "fuel_consumed_total": metrics.fuel_consumed_total.load(Ordering::Relaxed),
        });
        eprintln!("{shutdown_log}");
        Ok::<(), String>(())
    });

    match res {
        Ok(()) => CliExitCode::Success,
        Err(msg) => {
            let diag = CliDiagnostic::new(
                "serve",
                "E_BIND_FAILED",
                ErrorCategory::Io,
                msg,
                CliExitCode::UsageOrIoError,
            );
            emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError)
        }
    }
}

#[allow(clippy::too_many_lines)]
async fn handle_hyper_request(
    req: http::Request<Incoming>,
    state: Arc<SharedServerState>,
    accepted_during_drain: bool,
) -> Result<http::Response<Full<Bytes>>, std::convert::Infallible> {
    let started = Instant::now();
    let method_str = req.method().as_str().to_string();
    let path_str = req
        .uri()
        .path_and_query()
        .map_or_else(|| "/".to_string(), |pq| pq.as_str().to_string());
    let clean_path = req.uri().path().to_string();

    let mut headers = BTreeMap::new();
    for (k, v) in req.headers() {
        if let Ok(val) = v.to_str() {
            headers.insert(k.as_str().to_ascii_lowercase(), val.to_string());
        }
    }

    let seq = state.req_seq.fetch_add(1, Ordering::Relaxed) + 1;
    let req_id = headers
        .get("x-request-id")
        .cloned()
        .unwrap_or_else(|| format!("req-{seq}"));
    let invocation_id = format!("inv-{seq}");

    let Some(method) = HttpMethod::parse(&method_str) else {
        let resp = HttpResponse::json(
            405,
            &serde_json::json!({
                "error": "E_METHOD_NOT_ALLOWED",
                "method": method_str
            }),
            None,
        );
        return Ok(finalize_http_response(
            resp,
            &req_id,
            &invocation_id,
            &method_str,
            &path_str,
            started,
            &state.metrics,
        ));
    };

    // Liveness probe (/healthz): always 200 OK while process is alive (zero fuel, no guest).
    if method == HttpMethod::Get && clean_path == "/healthz" {
        let resp = HttpResponse::json(
            200,
            &serde_json::json!({
                "status": "ok",
                "component": state.component_name,
                "in_flight": state.in_flight.load(Ordering::SeqCst),
                "max_concurrency": state.max_concurrency,
            }),
            None,
        );
        return Ok(finalize_http_response(
            resp,
            &req_id,
            &invocation_id,
            &method_str,
            &path_str,
            started,
            &state.metrics,
        ));
    }

    // Startup probe (/startupz): 503 until startup/integrity verification completes, then 200 OK.
    if method == HttpMethod::Get && clean_path == "/startupz" {
        let started_ok = state.startup_complete.load(Ordering::SeqCst);
        let (code, label) = if started_ok {
            (200, "started")
        } else {
            (503, "starting")
        };
        let resp = HttpResponse::json(
            code,
            &serde_json::json!({
                "status": label,
                "component": state.component_name,
                "strict_mode": state.strict_mode,
            }),
            None,
        );
        return Ok(finalize_http_response(
            resp,
            &req_id,
            &invocation_id,
            &method_str,
            &path_str,
            started,
            &state.metrics,
        ));
    }

    // Readiness probe (/readyz): 200 OK when started & ready, 503 Service Unavailable during shutdown/drain.
    if method == HttpMethod::Get && clean_path == "/readyz" {
        let ready = state.startup_complete.load(Ordering::SeqCst)
            && !state.shutting_down.load(Ordering::SeqCst);
        let (code, status_label) = if ready {
            (200, "ready")
        } else {
            (503, "draining")
        };
        let resp = HttpResponse::json(
            code,
            &serde_json::json!({
                "status": status_label,
                "component": state.component_name,
                "in_flight": state.in_flight.load(Ordering::SeqCst),
                "max_concurrency": state.max_concurrency,
            }),
            None,
        );
        return Ok(finalize_http_response(
            resp,
            &req_id,
            &invocation_id,
            &method_str,
            &path_str,
            started,
            &state.metrics,
        ));
    }

    // Observability metrics endpoint (/metrics): structured JSON counters without sensitive data.
    if method == HttpMethod::Get && clean_path == "/metrics" {
        let resp = HttpResponse::json(
            200,
            &serde_json::json!({
                "component": state.component_name,
                "strict_mode": state.strict_mode,
                "uptime_ms": state.metrics.started_at.elapsed().as_millis(),
                "requests_total": state.metrics.requests_total.load(Ordering::Relaxed),
                "requests_active": state.in_flight.load(Ordering::SeqCst),
                "requests_rejected": state.metrics.requests_rejected.load(Ordering::Relaxed),
                "requests_timeout": state.metrics.requests_timeout.load(Ordering::Relaxed),
                "requests_error": state.metrics.requests_error.load(Ordering::Relaxed),
                "fuel_consumed_total": state.metrics.fuel_consumed_total.load(Ordering::Relaxed),
                "latency_ms_max": state.metrics.max_latency_ms.load(Ordering::Relaxed),
            }),
            None,
        );
        return Ok(finalize_http_response(
            resp,
            &req_id,
            &invocation_id,
            &method_str,
            &path_str,
            started,
            &state.metrics,
        ));
    }

    // Reject new business requests accepted while draining during graceful shutdown (WI-041).
    if accepted_during_drain {
        let resp = HttpResponse::json(
            503,
            &serde_json::json!({
                "error": "E_SERVER_DRAINING",
                "message": "Server is shutting down and draining in-flight requests."
            }),
            None,
        );
        return Ok(finalize_http_response(
            resp,
            &req_id,
            &invocation_id,
            &method_str,
            &path_str,
            started,
            &state.metrics,
        ));
    }

    // Bounded body read using `http_body_util::Limited` -> 413 Payload Too Large.
    let limited_body = Limited::new(req.into_body(), state.max_request_bytes);
    let body_bytes = match tokio::time::timeout(state.exec_timeout, limited_body.collect()).await {
        Ok(Ok(collected)) => collected.to_bytes().to_vec(),
        Ok(Err(_)) => {
            let resp = HttpResponse::json(
                413,
                &serde_json::json!({
                    "error": "E_PAYLOAD_TOO_LARGE",
                    "limit_bytes": state.max_request_bytes
                }),
                None,
            );
            return Ok(finalize_http_response(
                resp,
                &req_id,
                &invocation_id,
                &method_str,
                &path_str,
                started,
                &state.metrics,
            ));
        }
        Err(_) => {
            let resp = HttpResponse::json(
                408,
                &serde_json::json!({
                    "error": "E_REQUEST_TIMEOUT",
                    "timeout_ms": state.exec_timeout.as_millis()
                }),
                None,
            );
            return Ok(finalize_http_response(
                resp,
                &req_id,
                &invocation_id,
                &method_str,
                &path_str,
                started,
                &state.metrics,
            ));
        }
    };

    // Bounded concurrent execution semaphore -> 503 Service Unavailable under saturation.
    let Ok(_exec_permit) = Arc::clone(&state.exec_semaphore).try_acquire_owned() else {
        let resp = HttpResponse::json(
            503,
            &serde_json::json!({
                "error": "E_CONCURRENCY_LIMIT_EXCEEDED",
                "max_concurrency": state.max_concurrency,
                "message": "Server concurrency budget saturated; retry later."
            }),
            None,
        );
        return Ok(finalize_http_response(
            resp,
            &req_id,
            &invocation_id,
            &method_str,
            &path_str,
            started,
            &state.metrics,
        ));
    };

    state.in_flight.fetch_add(1, Ordering::SeqCst);
    let http_req = HttpRequest {
        method,
        path: path_str.clone(),
        headers,
        body: body_bytes,
    };

    let resp = match tokio::time::timeout(state.exec_timeout, state.host.handle(&http_req)).await {
        Ok(r) => r,
        Err(_) => HttpResponse::json(
            504,
            &serde_json::json!({
                "error": "E_EXECUTION_TIMEOUT",
                "timeout_ms": state.exec_timeout.as_millis()
            }),
            None,
        ),
    };
    state.in_flight.fetch_sub(1, Ordering::SeqCst);

    Ok(finalize_http_response(
        resp,
        &req_id,
        &invocation_id,
        &method_str,
        &path_str,
        started,
        &state.metrics,
    ))
}

fn finalize_http_response(
    resp: HttpResponse,
    req_id: &str,
    invocation_id: &str,
    method: &str,
    path: &str,
    started: Instant,
    metrics: &ServerMetrics,
) -> http::Response<Full<Bytes>> {
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    metrics.record(resp.status, duration_ms, resp.fuel_consumed);
    let timestamp_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let safe_path = sanitize_log_path(path);
    let access_log = serde_json::json!({
        "timestamp_ms": timestamp_ms,
        "request_id": req_id,
        "invocation_id": invocation_id,
        "method": method,
        "path": safe_path,
        "status": resp.status,
        "duration_ms": duration_ms,
        "fuel_consumed": resp.fuel_consumed,
    });
    eprintln!("{access_log}");

    let mut builder = http::Response::builder()
        .status(resp.status)
        .header("x-request-id", req_id)
        .header("x-invocation-id", invocation_id);
    for (k, v) in &resp.headers {
        builder = builder.header(k.as_str(), v.as_str());
    }
    builder
        .body(Full::new(Bytes::from(resp.body)))
        .unwrap_or_else(|_| http::Response::new(Full::new(Bytes::new())))
}

/// Parses `METHOD:/path=function` (e.g. `POST:/v1/discount=apply_discount`).
fn parse_route_spec(spec: &str) -> Result<(HttpMethod, String, String), String> {
    let Some((lhs, func)) = spec.split_once('=') else {
        return Err(format!(
            "Invalid --route '{spec}': expected METHOD:/path=function"
        ));
    };
    let Some((method_str, path)) = lhs.split_once(':') else {
        return Err(format!(
            "Invalid --route '{spec}': expected METHOD:/path=function"
        ));
    };
    let method = HttpMethod::parse(method_str)
        .ok_or_else(|| format!("Unsupported HTTP method '{method_str}' in --route '{spec}'"))?;
    if !path.starts_with('/') || func.trim().is_empty() {
        return Err(format!(
            "Invalid --route '{spec}': path must start with '/' and function must be non-empty"
        ));
    }
    Ok((method, path.to_string(), func.trim().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strictest_opt_never_weakens_manifest_limit() {
        assert_eq!(
            strictest_opt(Some(100_000u64), Some(999_999)),
            Some(100_000)
        );
        assert_eq!(strictest_opt(Some(100_000u64), Some(50_000)), Some(50_000));
        assert_eq!(strictest_opt(Some(4usize), None), Some(4));
        assert_eq!(strictest_opt(None, Some(8usize)), Some(8));
        assert_eq!(strictest_opt::<u64>(None, None), None);
    }

    #[test]
    fn resolve_bind_addr_prefers_explicit_then_default() {
        assert_eq!(
            resolve_bind_addr(Some("0.0.0.0:9000")),
            "0.0.0.0:9000".to_string()
        );
    }
}
