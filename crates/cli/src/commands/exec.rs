//! `wasma exec` subcommand implementation (`PLAN-003` / `INI-037`, `INI-038`).
//!
//! Executes a WASI Command component (`wasi:cli/run@0.2.0#run`) under explicit,
//! deny-by-default capability policies, isolated per invocation (`ADR-004`, `ADR-005`).

use std::path::{Path, PathBuf};

use serde::Serialize;
use wasma_runtime::{
    ApplicationManifest, DEFAULT_MAX_OUTPUT_BYTES, Engine, ExecutionLimits, HostPolicy,
    InstanceLimits, WASI_CLI_ENVIRONMENT_0_2_0, WASI_CLI_EXIT_0_2_0, WASI_CLI_STDERR_0_2_0,
    WASI_CLI_STDIN_0_2_0, WASI_CLI_STDOUT_0_2_0, WASI_CLOCKS_WALL_CLOCK_0_2_0,
    WASI_FILESYSTEM_PREOPENS_0_2_0, WASI_FILESYSTEM_TYPES_0_2_0, WASI_IO_ERROR_0_2_0,
    WASI_IO_POLL_0_2_0, WASI_IO_STREAMS_0_2_0, WasiIoConfig, WasiPreopenedDir,
};

use crate::commands::run::{RunExecutionLimits, RunVerificationOptions, execute_run_with_options};
use crate::output::{
    CliDiagnostic, CliExitCode, ErrorCategory, OutputFormat, emit_diagnostic, emit_result,
};

/// Options controlling `wasma exec`.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone)]
pub struct ExecOptions {
    pub allow_stdio: bool,
    pub allow_stdin: bool,
    pub allow_stdout: bool,
    pub allow_stderr: bool,
    pub allow_env: bool,
    pub env_vars: Vec<String>,
    pub dirs: Vec<String>,
    pub stdin: Option<String>,
    pub fuel: Option<u64>,
    pub max_memory_bytes: Option<usize>,
    pub max_output_bytes: usize,
    pub guest_args: Vec<String>,
}

impl Default for ExecOptions {
    fn default() -> Self {
        Self {
            allow_stdio: false,
            allow_stdin: false,
            allow_stdout: false,
            allow_stderr: false,
            allow_env: false,
            env_vars: Vec::new(),
            dirs: Vec::new(),
            stdin: None,
            fuel: None,
            max_memory_bytes: None,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            guest_args: Vec::new(),
        }
    }
}

/// Structured output payload for `wasma --format json exec`.
#[derive(Debug, Serialize)]
pub struct ExecResult {
    pub success: bool,
    pub component_path: String,
    pub exit_code: i32,
    pub fuel_consumed: Option<u64>,
    pub stdout: String,
    pub stderr: String,
}

fn allow_wasi_0_2_patches(policy: &mut HostPolicy, iface_0_2_0: &str) {
    policy.allow_wit_interface(iface_0_2_0);
    if let Some(prefix) = iface_0_2_0.strip_suffix("@0.2.0") {
        policy.allow_wit_interface(format!("{prefix}@0.2.1"));
        policy.allow_wit_interface(format!("{prefix}@0.2.2"));
    }
}

/// Executes `wasma exec <component.wasm | wasma.app.yaml> [flags] [-- arg1 arg2 ...]`.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn execute_exec(
    component_path: &Path,
    opts: &ExecOptions,
    format: OutputFormat,
) -> CliExitCode {
    if !component_path.exists() {
        let diag = CliDiagnostic::new(
            "exec",
            "E_COMPONENT_NOT_FOUND",
            ErrorCategory::Io,
            format!(
                "Component file does not exist: {}",
                component_path.display()
            ),
            CliExitCode::UsageOrIoError,
        )
        .with_artifact(component_path.display().to_string());
        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
    }

    let is_yaml = component_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"));

    let (resolved_wasm_path, manifest_fuel, manifest_max_mem) = if is_yaml {
        let content = match std::fs::read_to_string(component_path) {
            Ok(c) => c,
            Err(err) => {
                let diag = CliDiagnostic::new(
                    "exec",
                    "E_MANIFEST_READ_FAILED",
                    ErrorCategory::Io,
                    format!(
                        "Failed to read manifest '{}': {err}",
                        component_path.display()
                    ),
                    CliExitCode::UsageOrIoError,
                )
                .with_artifact(component_path.display().to_string());
                return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
            }
        };
        let manifest = match ApplicationManifest::from_yaml_str(&content) {
            Ok(m) => m,
            Err(err) => {
                let diag = CliDiagnostic::new(
                    "exec",
                    "E_INVALID_APP_MANIFEST",
                    ErrorCategory::Validation,
                    err.to_string(),
                    CliExitCode::DomainFailure,
                )
                .with_artifact(component_path.display().to_string());
                return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
            }
        };
        let base_dir = component_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let Some(entry_comp) = manifest
            .components
            .iter()
            .find(|c| c.name == manifest.entrypoint.component)
        else {
            let diag = CliDiagnostic::new(
                "exec",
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
        let Some(wasm_path) = resolve_manifest_wasm(base_dir, &entry_comp.name, &entry_comp.source)
        else {
            let diag = CliDiagnostic::new(
                "exec",
                "E_APP_NOT_BUILT",
                ErrorCategory::Io,
                format!(
                    "Compiled WASM artifact for component '{}' not found. Run 'wasma build {} --output {}/dist' first.",
                    entry_comp.name,
                    component_path.display(),
                    base_dir.display()
                ),
                CliExitCode::UsageOrIoError,
            )
            .with_artifact(component_path.display().to_string());
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        };

        // If the manifest declares an explicit exported function entrypoint (Semantic IR CLI app),
        // dispatch directly to that exported function with the manifest's resource limits.
        if let Some(ref ep_fn) = manifest.entrypoint.function {
            let run_limits = RunExecutionLimits {
                fuel: opts.fuel.or(manifest.limits.fuel),
                max_memory_bytes: opts.max_memory_bytes.or(manifest.limits.max_memory_bytes),
                max_table_elements: None,
            };
            return execute_run_with_options(
                &wasm_path,
                ep_fn,
                &opts.guest_args,
                None,
                &RunVerificationOptions::default(),
                &run_limits,
                format,
            );
        }

        (
            wasm_path,
            manifest.limits.fuel,
            manifest.limits.max_memory_bytes,
        )
    } else {
        (component_path.to_path_buf(), None, None)
    };

    let bytes = match std::fs::read(&resolved_wasm_path) {
        Ok(b) => b,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "exec",
                "E_COMPONENT_READ_FAILED",
                ErrorCategory::Io,
                format!(
                    "Failed to read component '{}': {err}",
                    resolved_wasm_path.display()
                ),
                CliExitCode::UsageOrIoError,
            )
            .with_artifact(resolved_wasm_path.display().to_string());
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
    };

    // Parse explicit env injections (KEY=VALUE). Never inherits host environment.
    let mut parsed_env = Vec::with_capacity(opts.env_vars.len());
    for entry in &opts.env_vars {
        let Some((k, v)) = entry.split_once('=') else {
            let diag = CliDiagnostic::new(
                "exec",
                "E_INVALID_ENV_ARG",
                ErrorCategory::Usage,
                format!("Invalid --env value '{entry}': expected KEY=VALUE"),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        };
        if k.trim().is_empty() {
            let diag = CliDiagnostic::new(
                "exec",
                "E_INVALID_ENV_ARG",
                ErrorCategory::Usage,
                format!("Invalid --env value '{entry}': variable name cannot be empty"),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
        parsed_env.push((k.to_string(), v.to_string()));
    }

    // Parse explicit preopened directories (<host>:<guest>[:ro|rw]).
    let mut preopened = Vec::with_capacity(opts.dirs.len());
    for spec in &opts.dirs {
        match parse_dir_spec(spec) {
            Ok(dir) => {
                if let Err(err) = dir.validate() {
                    let diag = CliDiagnostic::new(
                        "exec",
                        "E_INVALID_PREOPEN_DIR",
                        ErrorCategory::Validation,
                        err.to_string(),
                        CliExitCode::UsageOrIoError,
                    );
                    return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
                }
                preopened.push(dir);
            }
            Err(msg) => {
                let diag = CliDiagnostic::new(
                    "exec",
                    "E_INVALID_PREOPEN_DIR",
                    ErrorCategory::Usage,
                    msg,
                    CliExitCode::UsageOrIoError,
                );
                return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
            }
        }
    }

    // Build explicit deny-by-default HostPolicy (allowing WASI 0.2.0..=0.2.2 patch versions
    // for each explicitly authorized interface).
    let mut policy = HostPolicy::deny_all();
    allow_wasi_0_2_patches(&mut policy, WASI_CLI_EXIT_0_2_0);
    allow_wasi_0_2_patches(&mut policy, WASI_CLOCKS_WALL_CLOCK_0_2_0);

    let grant_stdin = opts.allow_stdio || opts.allow_stdin || opts.stdin.is_some();
    let grant_stdout = opts.allow_stdio || opts.allow_stdout;
    let grant_stderr = opts.allow_stdio || opts.allow_stderr;
    if grant_stdin {
        allow_wasi_0_2_patches(&mut policy, WASI_CLI_STDIN_0_2_0);
    }
    if grant_stdout {
        allow_wasi_0_2_patches(&mut policy, WASI_CLI_STDOUT_0_2_0);
    }
    if grant_stderr {
        allow_wasi_0_2_patches(&mut policy, WASI_CLI_STDERR_0_2_0);
    }
    if grant_stdin || grant_stdout || grant_stderr || !preopened.is_empty() {
        allow_wasi_0_2_patches(&mut policy, WASI_IO_STREAMS_0_2_0);
        allow_wasi_0_2_patches(&mut policy, WASI_IO_ERROR_0_2_0);
        allow_wasi_0_2_patches(&mut policy, WASI_IO_POLL_0_2_0);
    }
    if opts.allow_env || !parsed_env.is_empty() || !opts.guest_args.is_empty() {
        allow_wasi_0_2_patches(&mut policy, WASI_CLI_ENVIRONMENT_0_2_0);
    }
    if !preopened.is_empty() {
        allow_wasi_0_2_patches(&mut policy, WASI_FILESYSTEM_PREOPENS_0_2_0);
        allow_wasi_0_2_patches(&mut policy, WASI_FILESYSTEM_TYPES_0_2_0);
    }

    let engine = match Engine::new() {
        Ok(e) => e,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "exec",
                "E_ENGINE_INIT_FAILED",
                ErrorCategory::Runtime,
                format!("Failed to initialize WASM runtime engine: {err}"),
                CliExitCode::DomainFailure,
            );
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    let component = match engine.load_component(&bytes) {
        Ok(c) => c,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "exec",
                "E_INVALID_WASM_ARTIFACT",
                ErrorCategory::Validation,
                format!(
                    "Failed to load WebAssembly component '{}': {err}",
                    component_path.display()
                ),
                CliExitCode::DomainFailure,
            )
            .with_artifact(component_path.display().to_string());
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    let mut io = WasiIoConfig::capturing()
        .with_max_output_bytes(opts.max_output_bytes, opts.max_output_bytes);
    if let Some(ref stdin_text) = opts.stdin {
        io = io.with_stdin(stdin_text.as_bytes().to_vec());
    }
    if !opts.guest_args.is_empty() {
        let mut argv = vec![
            component_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("wasma-app")
                .to_string(),
        ];
        argv.extend(opts.guest_args.iter().cloned());
        io = io.with_args(argv);
    }
    for (k, v) in parsed_env {
        io = io.with_env(k, v);
    }
    for dir in preopened {
        io = io.with_preopened_dir(dir);
    }

    let mut limits = ExecutionLimits::default();
    if let Some(fuel) = opts.fuel.or(manifest_fuel) {
        limits.fuel_budget = Some(fuel);
    }
    if let Some(max_mem) = opts.max_memory_bytes.or(manifest_max_mem) {
        limits.instance_limits = Some(InstanceLimits {
            max_memory_bytes: max_mem,
            ..InstanceLimits::default()
        });
    }

    match component.exec_wasi_command(&policy, &limits, io) {
        Ok(cmd_report) => {
            let stdout_str = String::from_utf8_lossy(&cmd_report.io.stdout).to_string();
            let stderr_str = String::from_utf8_lossy(&cmd_report.io.stderr).to_string();
            let ok = cmd_report.exit_code == 0;
            let result = ExecResult {
                success: ok,
                component_path: component_path.display().to_string(),
                exit_code: cmd_report.exit_code,
                fuel_consumed: cmd_report.fuel_consumed,
                stdout: stdout_str,
                stderr: stderr_str,
            };
            let exit = if ok {
                CliExitCode::Success
            } else {
                CliExitCode::DomainFailure
            };
            emit_result(
                format,
                &result,
                |r| {
                    let mut out = String::new();
                    if !r.stdout.is_empty() {
                        out.push_str(&r.stdout);
                    }
                    if !r.stderr.is_empty() {
                        if !out.is_empty() && !out.ends_with('\n') {
                            out.push('\n');
                        }
                        out.push_str(&r.stderr);
                    }
                    if out.is_empty() {
                        format!("Command exited with status {}", r.exit_code)
                    } else {
                        out.trim_end_matches('\n').to_string()
                    }
                },
                exit,
            )
        }
        Err(err) => {
            let mut msg = err.to_string();
            if msg.contains("wasi:cli/run@0.2.0#run") {
                let exported: Vec<String> = component
                    .inspect()
                    .functions
                    .into_iter()
                    .map(|f| f.name)
                    .collect();
                if !exported.is_empty() {
                    msg.push_str(&format!(
                        ". Hint: this artifact exports contract function(s) [{}] instead of 'wasi:cli/run@0.2.0#run'. Run it with 'wasma run --component {} --function {} ...' or pass its 'wasma.app.yaml' manifest to 'wasma exec'.",
                        exported.join(", "),
                        resolved_wasm_path.display(),
                        exported[0]
                    ));
                }
            }
            let diag = CliDiagnostic::new(
                "exec",
                "E_WASI_EXEC_FAILED",
                ErrorCategory::Runtime,
                msg,
                CliExitCode::DomainFailure,
            )
            .with_artifact(resolved_wasm_path.display().to_string());
            emit_diagnostic(format, &diag, CliExitCode::DomainFailure)
        }
    }
}

/// Resolves the compiled `.wasm` path for an `ApplicationManifest` entrypoint component.
///
/// Checks direct `.wasm` source paths first, then `<base_dir>/dist/<name>.wasm` (the default
/// output of `wasma build wasma.app.yaml --output <dir>/dist`), and finally `<base_dir>/<name>.wasm`.
pub(crate) fn resolve_manifest_wasm(
    base_dir: &Path,
    component_name: &str,
    source: &str,
) -> Option<PathBuf> {
    let source_path = base_dir.join(source);
    if source_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("wasm"))
        && source_path.exists()
    {
        return Some(source_path);
    }

    let dist_candidate = base_dir.join("dist").join(format!("{component_name}.wasm"));
    if dist_candidate.exists() {
        return Some(dist_candidate);
    }

    let local_candidate = base_dir.join(format!("{component_name}.wasm"));
    if local_candidate.exists() {
        return Some(local_candidate);
    }

    None
}

/// Parses `<host_path>:<guest_path>[:ro|rw]`, handling Windows drive letters (`C:\...`).
fn parse_dir_spec(spec: &str) -> Result<WasiPreopenedDir, String> {
    let (prefix, rest) = if spec.len() >= 3
        && spec.as_bytes()[0].is_ascii_alphabetic()
        && spec.as_bytes()[1] == b':'
        && (spec.as_bytes()[2] == b'\\' || spec.as_bytes()[2] == b'/')
    {
        (&spec[..2], &spec[2..])
    } else {
        ("", spec)
    };

    let parts: Vec<&str> = rest.split(':').collect();
    match parts.as_slice() {
        [host_tail, guest] => Ok(WasiPreopenedDir::read_only(
            PathBuf::from(format!("{prefix}{host_tail}")),
            *guest,
        )),
        [host_tail, guest, mode] => {
            let writable = match *mode {
                "ro" => false,
                "rw" => true,
                other => {
                    return Err(format!(
                        "Invalid --dir mode '{other}' in '{spec}': expected 'ro' or 'rw'"
                    ));
                }
            };
            let host = PathBuf::from(format!("{prefix}{host_tail}"));
            Ok(if writable {
                WasiPreopenedDir::read_write(host, *guest)
            } else {
                WasiPreopenedDir::read_only(host, *guest)
            })
        }
        _ => Err(format!(
            "Invalid --dir specification '{spec}': expected <host_path>:<guest_path>[:ro|rw]"
        )),
    }
}
