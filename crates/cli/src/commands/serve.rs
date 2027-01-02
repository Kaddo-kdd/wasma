//! `wasma serve` subcommand implementation (`PLAN-003` / `INI-041` / `WI-030`).
//!
//! Serves a compiled Wasma component or `ApplicationManifest` over HTTP/1.1 with:
//! - Bounded multi-threaded concurrency (`max_concurrency` + `503` backpressure)
//! - Per-request ephemeral `Store` isolation (`ADR-005`)
//! - Explicit resource limits (fuel, linear memory, payload size, socket timeouts)
//! - Host-level `/healthz` and `/readyz` readiness probes (zero fuel, no guest instantiation)
//! - Graceful `SIGTERM`/`SIGINT` shutdown draining in-flight requests
//! - Structured JSON access logs on `stderr`

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use clap::ValueEnum;
use wasma_runtime::{
    ApplicationManifest, DEFAULT_MAX_HTTP_BODY_BYTES, DEFAULT_WASI_HTTP_TIMEOUT_MS, Engine,
    ExecutionLimits, HostPolicy, HttpAppHost, HttpMethod, HttpRequest, HttpResponse, HttpRouter,
    InstanceLimits, WasiHttpHost, is_wasi_http_component,
};

use crate::commands::exec::resolve_manifest_wasm;
use crate::output::{CliDiagnostic, CliExitCode, ErrorCategory, OutputFormat, emit_diagnostic};

/// Default concurrent request limit when neither `--max-concurrency` nor manifest specifies one.
pub const DEFAULT_SERVE_MAX_CONCURRENCY: usize = 4;

/// Default per-connection socket read/write timeout in milliseconds.
pub const DEFAULT_SOCKET_TIMEOUT_MS: u64 = 5_000;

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
    Function(HttpAppHost),
    WasiHttp(WasiHttpHost),
}

impl ServeHost {
    fn handle(&self, req: &HttpRequest) -> HttpResponse {
        match self {
            Self::Function(host) => host.handle(req),
            Self::WasiHttp(host) => host.handle(req),
        }
    }

    const fn mode_label(&self) -> &'static str {
        match self {
            Self::Function(_) => "function",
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
    pub max_concurrency: Option<usize>,
    pub socket_timeout_ms: u64,
    pub max_requests: Option<u64>,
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

struct InFlightGuard {
    counter: Arc<AtomicUsize>,
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::SeqCst);
    }
}

fn try_acquire_slot(in_flight: &Arc<AtomicUsize>, max_concurrency: usize) -> Option<InFlightGuard> {
    loop {
        let current = in_flight.load(Ordering::SeqCst);
        if current >= max_concurrency {
            return None;
        }
        if in_flight
            .compare_exchange(current, current + 1, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return Some(InFlightGuard {
                counter: Arc::clone(in_flight),
            });
        }
    }
}

fn spawn_shutdown_signal_listener(shutdown: Arc<AtomicBool>) {
    let _ = std::thread::Builder::new()
        .name("wasma-serve-signal".to_string())
        .spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            rt.block_on(async move {
                wait_for_shutdown_signal().await;
                shutdown.store(true, Ordering::SeqCst);
            });
        });
}

#[cfg(unix)]
async fn wait_for_shutdown_signal() {
    use std::pin::pin;
    use std::task::Poll;
    use tokio::signal::unix::{SignalKind, signal};

    let mut ctrl_c = pin!(tokio::signal::ctrl_c());
    if let Ok(mut sigterm) = signal(SignalKind::terminate()) {
        let mut sigterm_recv = pin!(sigterm.recv());
        std::future::poll_fn(|cx| {
            if ctrl_c.as_mut().poll(cx).is_ready() || sigterm_recv.as_mut().poll(cx).is_ready() {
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

/// Executes `wasma serve <component.wasm | wasma.app.yaml> [flags]`.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn execute_serve(target_path: &Path, opts: &ServeOptions, format: OutputFormat) -> CliExitCode {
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
        default_fn,
        manifest_fuel,
        manifest_max_mem,
        manifest_max_req,
        manifest_max_conc,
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
        let Some(resolved_wasm) =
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
        (
            resolved_wasm,
            manifest.name,
            manifest.entrypoint.function.clone(),
            manifest.limits.fuel,
            manifest.limits.max_memory_bytes,
            manifest.limits.max_input_bytes,
            manifest.limits.max_concurrency.map(|c| c as usize),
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

    let max_concurrency = opts
        .max_concurrency
        .or(manifest_max_conc)
        .unwrap_or(DEFAULT_SERVE_MAX_CONCURRENCY)
        .max(1);
    let socket_timeout = Duration::from_millis(opts.socket_timeout_ms.max(100));

    let limits = ExecutionLimits {
        fuel_budget: opts.fuel.or(manifest_fuel),
        instance_limits: opts
            .max_memory_bytes
            .or(manifest_max_mem)
            .map(|max_mem| InstanceLimits {
                max_memory_bytes: max_mem,
                ..InstanceLimits::default()
            }),
        ..ExecutionLimits::default()
    };
    let max_req_bytes = manifest_max_req
        .map_or(opts.max_request_bytes, |m| m.min(opts.max_request_bytes))
        .min(DEFAULT_MAX_HTTP_BODY_BYTES);

    let inspection = component.inspect();
    let use_wasi_http = match opts.mode {
        ServeMode::WasiHttp => true,
        ServeMode::Function => false,
        ServeMode::Auto => is_wasi_http_component(&inspection),
    };

    let host = if use_wasi_http {
        match WasiHttpHost::from_bytes(
            &bytes,
            &HostPolicy::deny_all(),
            limits,
            max_req_bytes,
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_WASI_HTTP_TIMEOUT_MS,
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
        Arc::new(ServeHost::Function(HttpAppHost::new(
            component,
            router,
            limits,
            max_req_bytes,
        )))
    };

    let bind_addr = resolve_bind_addr(opts.bind.as_deref());

    let listener = match TcpListener::bind(&bind_addr) {
        Ok(l) => l,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "serve",
                "E_BIND_FAILED",
                ErrorCategory::Io,
                format!("Failed to bind HTTP listener on '{bind_addr}': {err}"),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
    };

    if let Err(err) = listener.set_nonblocking(true) {
        let diag = CliDiagnostic::new(
            "serve",
            "E_BIND_FAILED",
            ErrorCategory::Io,
            format!("Failed to configure non-blocking HTTP listener: {err}"),
            CliExitCode::UsageOrIoError,
        );
        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
    }

    let bound_addr = listener
        .local_addr()
        .map_or_else(|_| bind_addr.clone(), |a| a.to_string());
    let startup_log = serde_json::json!({
        "event": "server_started",
        "component": app_label,
        "mode": host.mode_label(),
        "bind": format!("http://{bound_addr}"),
        "max_concurrency": max_concurrency,
        "socket_timeout_ms": socket_timeout.as_millis(),
    });
    eprintln!("{startup_log}");

    let shutdown = Arc::new(AtomicBool::new(false));
    spawn_shutdown_signal_listener(Arc::clone(&shutdown));

    let in_flight = Arc::new(AtomicUsize::new(0));
    let active_connections = Arc::new(AtomicUsize::new(0));
    let req_seq = Arc::new(AtomicU64::new(0));
    let component_name = Arc::new(app_label);
    let mut accepted: u64 = 0;

    while !shutdown.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _peer)) => {
                accepted += 1;
                active_connections.fetch_add(1, Ordering::SeqCst);
                let conn_guard = InFlightGuard {
                    counter: Arc::clone(&active_connections),
                };
                let host_ref = Arc::clone(&host);
                let in_flight_ref = Arc::clone(&in_flight);
                let req_seq_ref = Arc::clone(&req_seq);
                let comp_name_ref = Arc::clone(&component_name);

                let _ = std::thread::spawn(move || {
                    let _conn = conn_guard;
                    handle_connection(
                        stream,
                        &host_ref,
                        &in_flight_ref,
                        &req_seq_ref,
                        &comp_name_ref,
                        max_concurrency,
                        max_req_bytes,
                        socket_timeout,
                    );
                });

                if opts.max_requests.is_some_and(|max| accepted >= max) {
                    break;
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(_) => {
                std::thread::sleep(Duration::from_millis(25));
            }
        }
    }

    // Graceful drain of all accepted connections up to min(socket_timeout, 10s).
    let drain_deadline = Instant::now() + socket_timeout.min(Duration::from_secs(10));
    while active_connections.load(Ordering::SeqCst) > 0 && Instant::now() < drain_deadline {
        std::thread::sleep(Duration::from_millis(15));
    }

    let shutdown_log = serde_json::json!({
        "event": "server_stopped",
        "component": component_name.as_str(),
        "remaining_in_flight": active_connections.load(Ordering::SeqCst),
    });
    eprintln!("{shutdown_log}");

    CliExitCode::Success
}

#[allow(clippy::too_many_arguments)]
fn handle_connection(
    mut stream: TcpStream,
    host: &Arc<ServeHost>,
    in_flight: &Arc<AtomicUsize>,
    req_seq: &Arc<AtomicU64>,
    component_name: &str,
    max_concurrency: usize,
    max_req_bytes: usize,
    socket_timeout: Duration,
) {
    let started = Instant::now();
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(socket_timeout));
    let _ = stream.set_write_timeout(Some(socket_timeout));

    let Ok(req) = read_http_request(&mut stream, max_req_bytes) else {
        return;
    };

    let req_id = req.headers.get("x-request-id").cloned().unwrap_or_else(|| {
        let id = req_seq.fetch_add(1, Ordering::Relaxed) + 1;
        format!("req-{id}")
    });

    let clean_path = req.path.split('?').next().unwrap_or(&req.path);
    let resp =
        if req.method == HttpMethod::Get && (clean_path == "/healthz" || clean_path == "/readyz") {
            HttpResponse::json(
                200,
                &serde_json::json!({
                    "status": "ok",
                    "component": component_name,
                    "in_flight": in_flight.load(Ordering::SeqCst),
                    "max_concurrency": max_concurrency,
                }),
                None,
            )
        } else if let Some(_guard) = try_acquire_slot(in_flight, max_concurrency) {
            host.handle(&req)
        } else {
            HttpResponse::json(
                503,
                &serde_json::json!({
                    "error": "E_CONCURRENCY_LIMIT_EXCEEDED",
                    "max_concurrency": max_concurrency,
                    "message": "Server concurrency budget saturated; retry later."
                }),
                None,
            )
        };

    let mut resp_with_id = resp;
    resp_with_id
        .headers
        .insert("x-request-id".to_string(), req_id.clone());
    let _ = write_http_response(&mut stream, &resp_with_id);

    let duration_ms = started.elapsed().as_millis();
    let timestamp_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let access_log = serde_json::json!({
        "timestamp_ms": timestamp_ms,
        "request_id": req_id,
        "method": req.method.as_str(),
        "path": req.path,
        "status": resp_with_id.status,
        "duration_ms": duration_ms,
        "fuel_consumed": resp_with_id.fuel_consumed,
    });
    eprintln!("{access_log}");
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

fn read_http_request(stream: &mut TcpStream, max_body_bytes: usize) -> Result<HttpRequest, String> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut request_line = String::new();
    reader
        .read_line(&mut request_line)
        .map_err(|e| e.to_string())?;
    let mut parts = request_line.split_whitespace();
    let method_str = parts.next().ok_or("missing HTTP method")?;
    let path = parts.next().ok_or("missing HTTP path")?.to_string();
    let method = HttpMethod::parse(method_str).ok_or("unsupported HTTP method")?;

    let mut headers = std::collections::BTreeMap::new();
    let mut content_length: usize = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).map_err(|e| e.to_string())?;
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            if key == "content-length" {
                content_length = val.parse().unwrap_or(0);
            }
            headers.insert(key, val);
        }
    }

    let read_len = content_length.min(max_body_bytes.saturating_add(1));
    let mut body = vec![0u8; read_len];
    if read_len > 0 {
        reader.read_exact(&mut body).map_err(|e| e.to_string())?;
    }

    Ok(HttpRequest {
        method,
        path,
        headers,
        body,
    })
}

fn write_http_response(stream: &mut TcpStream, resp: &HttpResponse) -> std::io::Result<()> {
    let reason = match resp.status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Internal Server Error",
    };
    write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Length: {}\r\nConnection: close\r\n",
        resp.status,
        reason,
        resp.body.len()
    )?;
    for (k, v) in &resp.headers {
        write!(stream, "{k}: {v}\r\n")?;
    }
    write!(stream, "\r\n")?;
    stream.write_all(&resp.body)?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_acquire_slot_enforces_max_concurrency_and_releases_on_drop() {
        let in_flight = Arc::new(AtomicUsize::new(0));
        let g1 = try_acquire_slot(&in_flight, 2).expect("slot 1");
        let g2 = try_acquire_slot(&in_flight, 2).expect("slot 2");
        assert!(
            try_acquire_slot(&in_flight, 2).is_none(),
            "3rd slot must be rejected when max_concurrency == 2"
        );
        drop(g1);
        let g3 = try_acquire_slot(&in_flight, 2).expect("slot 3 after drop");
        assert_eq!(in_flight.load(Ordering::SeqCst), 2);
        drop(g2);
        drop(g3);
        assert_eq!(in_flight.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn resolve_bind_addr_prefers_explicit_then_default() {
        assert_eq!(
            resolve_bind_addr(Some("0.0.0.0:9000")),
            "0.0.0.0:9000".to_string()
        );
    }
}
