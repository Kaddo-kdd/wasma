//! `wasma exec` subcommand implementation (`PLAN-003` / `INI-037`, `INI-038`).
//!
//! Executes a WASI Command component (`wasi:cli/run@0.2.0#run`) under explicit,
//! deny-by-default capability policies, isolated per invocation (`ADR-004`, `ADR-005`).

use std::path::{Path, PathBuf};

use serde::Serialize;
use wasma_runtime::{
    DEFAULT_MAX_OUTPUT_BYTES, Engine, ExecutionLimits, HostPolicy, InstanceLimits,
    WASI_CLI_ENVIRONMENT_0_2_0, WASI_CLI_EXIT_0_2_0, WASI_CLI_STDERR_0_2_0, WASI_CLI_STDIN_0_2_0,
    WASI_CLI_STDOUT_0_2_0, WASI_CLOCKS_WALL_CLOCK_0_2_0, WASI_FILESYSTEM_PREOPENS_0_2_0,
    WASI_FILESYSTEM_TYPES_0_2_0, WASI_IO_ERROR_0_2_0, WASI_IO_POLL_0_2_0, WASI_IO_STREAMS_0_2_0,
    WasiIoConfig, WasiPreopenedDir,
};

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

/// Executes `wasma exec <component.wasm> [flags] [-- arg1 arg2 ...]`.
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

    let bytes = match std::fs::read(component_path) {
        Ok(b) => b,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "exec",
                "E_COMPONENT_READ_FAILED",
                ErrorCategory::Io,
                format!(
                    "Failed to read component '{}': {err}",
                    component_path.display()
                ),
                CliExitCode::UsageOrIoError,
            )
            .with_artifact(component_path.display().to_string());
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

    // Build explicit deny-by-default HostPolicy.
    let mut policy = HostPolicy::deny_all();
    policy.allow_wit_interface(WASI_CLI_EXIT_0_2_0);
    policy.allow_wit_interface(WASI_CLOCKS_WALL_CLOCK_0_2_0);

    let grant_stdin = opts.allow_stdio || opts.allow_stdin || opts.stdin.is_some();
    let grant_stdout = opts.allow_stdio || opts.allow_stdout;
    let grant_stderr = opts.allow_stdio || opts.allow_stderr;
    if grant_stdin {
        policy.allow_wit_interface(WASI_CLI_STDIN_0_2_0);
    }
    if grant_stdout {
        policy.allow_wit_interface(WASI_CLI_STDOUT_0_2_0);
    }
    if grant_stderr {
        policy.allow_wit_interface(WASI_CLI_STDERR_0_2_0);
    }
    if grant_stdin || grant_stdout || grant_stderr || !preopened.is_empty() {
        policy.allow_wit_interface(WASI_IO_STREAMS_0_2_0);
        policy.allow_wit_interface(WASI_IO_ERROR_0_2_0);
        policy.allow_wit_interface(WASI_IO_POLL_0_2_0);
    }
    if opts.allow_env || !parsed_env.is_empty() || !opts.guest_args.is_empty() {
        policy.allow_wit_interface(WASI_CLI_ENVIRONMENT_0_2_0);
    }
    if !preopened.is_empty() {
        policy.allow_wit_interface(WASI_FILESYSTEM_PREOPENS_0_2_0);
        policy.allow_wit_interface(WASI_FILESYSTEM_TYPES_0_2_0);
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
    if let Some(fuel) = opts.fuel {
        limits.fuel_budget = Some(fuel);
    }
    if let Some(max_mem) = opts.max_memory_bytes {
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
            let diag = CliDiagnostic::new(
                "exec",
                "E_WASI_EXEC_FAILED",
                ErrorCategory::Runtime,
                err.to_string(),
                CliExitCode::DomainFailure,
            )
            .with_artifact(component_path.display().to_string());
            emit_diagnostic(format, &diag, CliExitCode::DomainFailure)
        }
    }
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
