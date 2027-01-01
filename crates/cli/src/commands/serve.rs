//! `wasma serve` subcommand implementation (`PLAN-003` / `INI-041`).
//!
//! Serves a compiled Wasma component or `ApplicationManifest` over HTTP/1.1 with
//! per-request ephemeral `Store` isolation (`ADR-005`) and explicit resource limits.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;

use wasma_runtime::{
    ApplicationManifest, DEFAULT_MAX_HTTP_BODY_BYTES, Engine, ExecutionLimits, HttpAppHost,
    HttpMethod, HttpRequest, HttpRouter, InstanceLimits,
};

use crate::commands::exec::resolve_manifest_wasm;
use crate::output::{CliDiagnostic, CliExitCode, ErrorCategory, OutputFormat, emit_diagnostic};

/// Options controlling `wasma serve`.
#[derive(Debug, Clone)]
pub struct ServeOptions {
    pub bind: String,
    pub route: Vec<String>,
    pub fuel: Option<u64>,
    pub max_memory_bytes: Option<usize>,
    pub max_request_bytes: usize,
    pub max_requests: Option<u64>,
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

    let (wasm_path, default_fn, manifest_fuel, manifest_max_mem, manifest_max_req) = if is_yaml {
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
            manifest.entrypoint.function.clone(),
            manifest.limits.fuel,
            manifest.limits.max_memory_bytes,
            manifest.limits.max_input_bytes,
        )
    } else {
        (target_path.to_path_buf(), None, None, None, None)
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

    let mut router = HttpRouter::new();
    if opts.route.is_empty() {
        // Default route: POST /<fn_name> for every exported function (plus POST / for entrypoint).
        let inspection = component.inspect();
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

    let host = HttpAppHost::new(component, router, limits, max_req_bytes);

    let listener = match TcpListener::bind(&opts.bind) {
        Ok(l) => l,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "serve",
                "E_BIND_FAILED",
                ErrorCategory::Io,
                format!("Failed to bind HTTP listener on '{}': {err}", opts.bind),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
    };

    let bound_addr = listener
        .local_addr()
        .map_or_else(|_| opts.bind.clone(), |a| a.to_string());
    eprintln!("Wasma HTTP host listening on http://{bound_addr}");

    let mut handled: u64 = 0;
    for stream_res in listener.incoming() {
        let Ok(mut stream) = stream_res else {
            continue;
        };
        if let Ok(req) = read_http_request(&mut stream, max_req_bytes) {
            let resp = host.handle(&req);
            let _ = write_http_response(&mut stream, &resp);
        }
        handled += 1;
        if opts.max_requests.is_some_and(|max| handled >= max) {
            break;
        }
    }

    CliExitCode::Success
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

fn read_http_request(
    stream: &mut std::net::TcpStream,
    max_body_bytes: usize,
) -> Result<HttpRequest, String> {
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

fn write_http_response(
    stream: &mut std::net::TcpStream,
    resp: &wasma_runtime::HttpResponse,
) -> std::io::Result<()> {
    let reason = match resp.status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        413 => "Payload Too Large",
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
