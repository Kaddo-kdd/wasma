//! Command-line interface definitions and dispatcher using `clap`.
//!
//! Per ADR-001, this module is strictly a boundary adapter: it parses CLI
//! arguments and flags, and forwards execution to the appropriate command handlers.
//! No domain or compiler logic lives here.

use clap::{Args, Parser, Subcommand};
use std::ffi::OsString;
use std::path::PathBuf;

use crate::commands::{
    DEFAULT_FUEL_CEILING, DEFAULT_SAFETY_MARGIN, ExecOptions, InitTemplate, ProfileOptions,
    RunExecutionLimits, RunVerificationOptions, ServeMode, ServeOptions,
    execute_build_with_options, execute_exec, execute_init, execute_inspect, execute_profile,
    execute_publish, execute_run_with_options, execute_serve, execute_test,
    execute_verify_with_options,
};
use crate::output::{CliExitCode, OutputFormat};

/// Wasma CLI primary interface.
#[derive(Debug, Parser)]
#[command(
    name = "wasma",
    about = "Wasma CLI — compile, verify, test, run and publish WebAssembly components",
    version
)]
pub struct Cli {
    /// Output format for stdout.
    #[arg(
        long,
        global = true,
        value_enum,
        default_value_t = OutputFormat::Human,
        help = "Output format: 'human' for plain text or 'json' for machine-readable output"
    )]
    pub format: OutputFormat,

    /// Primary subcommand to execute.
    #[command(subcommand)]
    pub command: Commands,
}

/// Available CLI subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Compiles a specification (.md) or Semantic IR (.json) to a WASM component.
    Build(BuildArgs),

    /// Initializes a new Wasma CLI or HTTP application project from a template.
    Init(InitArgs),

    /// Verifies static correctness of Semantic IR (.json) or a specification (.md).
    Verify(VerifyArgs),

    /// Executes acceptance test suites (.yaml) against a compiled WASM component.
    Test(TestArgs),

    /// Runs an exported function on a compiled WASM component.
    Run(RunArgs),

    /// Executes a WASI Command CLI application (`wasi:cli/run`) under deny-by-default policies.
    Exec(ExecArgs),

    /// Serves a Wasma HTTP application or component over HTTP/1.1 with per-request isolation.
    Serve(ServeArgs),

    /// Inspects imports, exports, interfaces and function signatures of a WASM artifact.
    Inspect(InspectArgs),

    /// Profiles empirical fuel consumption per function across a YAML suite.
    Profile(ProfileArgs),

    /// Packages and publishes components to an atomic versioned store with manifest.
    Publish(PublishArgs),
}

/// Arguments for `init` subcommand (`PLAN-003` / `INI-047`).
#[derive(Debug, Args)]
pub struct InitArgs {
    /// Target directory for the new Wasma application project.
    #[arg(help = "Target directory for the new Wasma application project")]
    pub dir: PathBuf,

    /// Application template (`cli` or `http`).
    #[arg(
        long,
        value_enum,
        default_value_t = InitTemplate::Cli,
        help = "Application template: 'cli' or 'http'"
    )]
    pub template: InitTemplate,

    /// Optional application name (defaults to directory name in kebab-case).
    #[arg(long, help = "Optional application name (kebab-case)")]
    pub name: Option<String>,
}

/// Arguments for `exec` subcommand (`PLAN-003` / `INI-037`, `INI-038`).
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Args)]
pub struct ExecArgs {
    /// Path to a compiled WASI Command .wasm component or `ApplicationManifest` (.yaml).
    #[arg(help = "Path to a compiled WASI Command .wasm component or ApplicationManifest (.yaml)")]
    pub component: PathBuf,

    /// Authorize stdin, stdout and stderr streams.
    #[arg(long, help = "Authorize stdin, stdout and stderr WASI streams")]
    pub allow_stdio: bool,

    /// Authorize stdin stream.
    #[arg(long, help = "Authorize stdin WASI stream")]
    pub allow_stdin: bool,

    /// Authorize stdout stream.
    #[arg(long, help = "Authorize stdout WASI stream")]
    pub allow_stdout: bool,

    /// Authorize stderr stream.
    #[arg(long, help = "Authorize stderr WASI stream")]
    pub allow_stderr: bool,

    /// Authorize reading explicitly injected args/env (host environment is never inherited).
    #[arg(long, help = "Authorize WASI CLI environment interface")]
    pub allow_env: bool,

    /// Explicitly inject an environment variable (`KEY=VALUE`). Repeatable.
    #[arg(
        long = "env",
        value_name = "KEY=VALUE",
        help = "Inject explicit environment variable"
    )]
    pub env_vars: Vec<String>,

    /// Explicitly preopen a host directory (`<host>:<guest>[:ro|rw]`). Denied by default.
    #[arg(
        long = "dir",
        value_name = "HOST:GUEST[:ro|rw]",
        help = "Preopen host directory into guest (default read-only)"
    )]
    pub dirs: Vec<String>,

    /// UTF-8 input string fed to guest stdin in memory.
    #[arg(long, help = "Input text passed to guest stdin")]
    pub stdin: Option<String>,

    /// Maximum guest instruction fuel budget.
    #[arg(long, help = "Maximum guest instruction fuel budget")]
    pub fuel: Option<u64>,

    /// Maximum guest linear memory in bytes.
    #[arg(long, help = "Maximum guest linear memory in bytes")]
    pub max_memory_bytes: Option<usize>,

    /// Maximum captured bytes per output stream (stdout/stderr).
    #[arg(
        long,
        default_value_t = wasma_runtime::DEFAULT_MAX_OUTPUT_BYTES,
        help = "Maximum captured bytes per output stream"
    )]
    pub max_output_bytes: usize,

    /// Positional arguments passed to the guest command after `--`.
    #[arg(last = true, help = "Arguments passed to the guest command")]
    pub args: Vec<String>,
}

/// Arguments for `serve` subcommand (`PLAN-003` / `INI-041` / `WI-030`).
#[derive(Debug, Args)]
pub struct ServeArgs {
    /// Path to a compiled .wasm component or `ApplicationManifest` (.yaml).
    #[arg(help = "Path to a compiled .wasm component or ApplicationManifest (.yaml)")]
    pub target: PathBuf,

    /// Address to bind the HTTP/1.1 listener (defaults to `0.0.0.0:$PORT` if `PORT` is set, else `127.0.0.1:8080`).
    #[arg(
        long,
        help = "Bind address for HTTP/1.1 server (default: 0.0.0.0:$PORT when PORT is set, else 127.0.0.1:8080)"
    )]
    pub bind: Option<String>,

    /// Explicit route mapping (`METHOD:/path=function`). Repeatable.
    #[arg(
        long = "route",
        value_name = "METHOD:/path=function",
        help = "Map HTTP route to exported component function"
    )]
    pub route: Vec<String>,

    /// Maximum guest instruction fuel budget per request.
    #[arg(long, help = "Maximum guest instruction fuel budget per request")]
    pub fuel: Option<u64>,

    /// Maximum guest linear memory in bytes per request.
    #[arg(long, help = "Maximum guest linear memory in bytes per request")]
    pub max_memory_bytes: Option<usize>,

    /// Maximum incoming HTTP request body size in bytes.
    #[arg(
        long,
        default_value_t = wasma_runtime::DEFAULT_MAX_HTTP_BODY_BYTES,
        help = "Maximum incoming HTTP request body size in bytes"
    )]
    pub max_request_bytes: usize,

    /// Maximum outgoing HTTP response body size in bytes (strictest-wins with manifest `max_output_bytes`).
    #[arg(
        long,
        help = "Maximum HTTP response body size in bytes (defaults to manifest limits.max_output_bytes or 1 MiB)"
    )]
    pub max_output_bytes: Option<usize>,

    /// Explicitly authorized outbound HTTP/HTTPS destination (`HOST` or `HOST:PORT`). Repeatable (`WI-038`).
    #[arg(
        long = "allow-http-host",
        value_name = "HOST[:PORT]",
        help = "Authorize outbound WASI HTTP destination (deny-by-default; repeatable)"
    )]
    pub allow_http_host: Vec<String>,

    /// Allowed outbound URL schemes (defaults to `https`; repeatable).
    #[arg(
        long = "allow-http-scheme",
        value_name = "SCHEME",
        help = "Allowed outbound HTTP scheme (default: https; repeatable)"
    )]
    pub allow_http_scheme: Vec<String>,

    /// Allowed outbound HTTP methods (defaults to `GET`, `POST`; repeatable).
    #[arg(
        long = "allow-http-method",
        value_name = "METHOD",
        help = "Allowed outbound HTTP method (default: GET, POST; repeatable)"
    )]
    pub allow_http_method: Vec<String>,

    /// Maximum outbound HTTP calls per invocation (`Requested ∩ Granted`, default `0`).
    #[arg(
        long,
        help = "Maximum outbound HTTP calls per invocation (strictest-wins with manifest limits.max_external_calls)"
    )]
    pub max_external_calls: Option<u32>,

    /// Opt-in flag allowing private/loopback outbound destinations (strictly for local test servers).
    #[arg(
        long,
        default_value_t = false,
        help = "Allow outbound requests to private/loopback networks (for local test servers only)"
    )]
    pub allow_private_outbound: bool,

    /// Optional DER-encoded CA certificate file trusted for outbound HTTPS (`WI-038`).
    #[arg(
        long,
        value_name = "PATH",
        help = "Additional DER-encoded CA certificate file for outbound HTTPS verification"
    )]
    pub tls_ca_cert: Option<PathBuf>,

    /// Maximum concurrent in-flight HTTP requests before returning 503 Service Unavailable.
    #[arg(
        long,
        help = "Maximum concurrent in-flight requests (defaults to manifest limits.max_concurrency or 4)"
    )]
    pub max_concurrency: Option<usize>,

    /// Socket read/write timeout in milliseconds per connection (mitigates slowloris).
    #[arg(
        long,
        default_value_t = 5_000,
        help = "Socket read/write timeout in milliseconds per connection"
    )]
    pub socket_timeout_ms: u64,

    /// HTTP serving modality: `auto` (detect), `function` (JSON-to-export), or `wasi-http` (native `wasi:http/incoming-handler`).
    #[arg(
        long,
        value_enum,
        default_value_t = ServeMode::Auto,
        help = "HTTP serving modality: 'auto', 'function', or 'wasi-http'"
    )]
    pub mode: ServeMode,

    /// Strict production profile: require valid integrity manifest / SHA-256 verification of all
    /// application artifacts and disallow insecure development overrides (`WI-041` / `ADR-024`).
    #[arg(
        long,
        default_value_t = false,
        help = "Strict production profile: require SHA-256 verification of all artifacts and reject unsafe flags"
    )]
    pub strict: bool,

    /// Optional explicit SHA-256 hex digest for the served artifact (`WI-041`).
    #[arg(
        long,
        value_name = "SHA256",
        help = "Expected SHA-256 hex digest for the served component"
    )]
    pub expected_sha256: Option<String>,

    /// Optional explicit path to an `.integrity.json` manifest (`WI-041`).
    #[arg(
        long,
        value_name = "PATH",
        help = "Explicit path to the application .integrity.json manifest"
    )]
    pub integrity_manifest: Option<PathBuf>,

    /// Optional Minisign signature file (`.minisig`) for cryptographic origin authenticity (`WI-041`).
    #[arg(
        long,
        value_name = "PATH",
        help = "Path to Minisign signature (.minisig) verifying artifact origin authenticity"
    )]
    pub signature: Option<PathBuf>,

    /// Minisign Ed25519 public key (base64 string or `.pub` file) used with `--signature` (`WI-041`).
    #[arg(
        long,
        value_name = "KEY_OR_PATH",
        help = "Minisign Ed25519 public key (base64 or .pub path) for --signature verification"
    )]
    pub public_key: Option<String>,

    /// Graceful shutdown drain deadline in milliseconds after SIGTERM/SIGINT (`WI-041`).
    #[arg(
        long,
        default_value_t = 10_000,
        help = "Graceful shutdown drain deadline in milliseconds after SIGTERM/SIGINT"
    )]
    pub shutdown_grace_ms: u64,

    /// Optional maximum number of requests to serve before exiting cleanly.
    #[arg(
        long,
        help = "Stop server cleanly after serving N requests (useful for testing)"
    )]
    pub max_requests: Option<u64>,
}

/// Arguments for `inspect` subcommand.
#[derive(Debug, Args)]
pub struct InspectArgs {
    /// Path to the compiled .wasm component or Core WASM module.
    #[arg(help = "Path to the compiled .wasm component or Core WASM module")]
    pub component: PathBuf,
}

/// Arguments for `profile` subcommand (INI-017).
#[derive(Debug, Args)]
pub struct ProfileArgs {
    /// Path to the compiled .wasm component artifact.
    #[arg(short, long, help = "Path to the compiled .wasm component artifact")]
    pub component: PathBuf,

    /// Path to the YAML suite defining representative scenarios.
    #[arg(
        short,
        long,
        help = "Path to the YAML suite defining representative scenarios"
    )]
    pub suite: PathBuf,

    /// Authorized upper fuel ceiling per case invocation (cannot be zero).
    #[arg(
        long,
        default_value_t = DEFAULT_FUEL_CEILING,
        help = "Authorized fuel ceiling per case invocation (must be > 0)"
    )]
    pub fuel_ceiling: u64,

    /// Safety margin multiplier applied to max observed fuel (>= 1.0).
    #[arg(
        long,
        default_value_t = DEFAULT_SAFETY_MARGIN,
        help = "Safety margin multiplier applied to max observed fuel (>= 1.0)"
    )]
    pub safety_margin: f64,

    /// Optional maximum allowed recommended budget; fails with exit code 1 if exceeded.
    #[arg(
        long,
        help = "Optional maximum allowed recommended fuel budget; fails if exceeded"
    )]
    pub max_budget: Option<u64>,
}

/// Arguments for `build` subcommand.
#[derive(Debug, Args)]
pub struct BuildArgs {
    /// Path to input specification (.md) or Semantic IR (.json).
    #[arg(help = "Path to input specification (.md) or Semantic IR (.json)")]
    pub input: PathBuf,

    /// Destination path for the compiled .wasm component.
    #[arg(short, long, help = "Output path for the compiled .wasm component")]
    pub output: Option<PathBuf>,

    /// Target component ID to compile (defaults to first component in specification).
    #[arg(short, long, help = "Target component ID to compile")]
    pub component: Option<String>,

    /// Generation mode ('synthesizer', 'fixtures', or 'real').
    #[arg(
        short,
        long,
        default_value = "synthesizer",
        help = "Generation mode: 'synthesizer', 'fixtures', or 'real'"
    )]
    pub mode: String,

    /// Enable experimental Semantic IR features (reserved for v0.7+; IR v0.6 is stable).
    #[arg(
        long,
        help = "Enable experimental Semantic IR features (reserved for v0.7+; IR v0.6 is stable)"
    )]
    pub experimental: bool,
}

/// Arguments for `verify` subcommand.
#[derive(Debug, Args)]
pub struct VerifyArgs {
    /// Path to Semantic IR (.json) or specification (.md) to verify.
    #[arg(help = "Path to Semantic IR (.json) or specification (.md) to verify")]
    pub input: PathBuf,

    /// Enable experimental Semantic IR features (reserved for v0.7+; IR v0.6 is stable).
    #[arg(
        long,
        help = "Enable experimental Semantic IR features (reserved for v0.7+; IR v0.6 is stable)"
    )]
    pub experimental: bool,
}

/// Arguments for `test` subcommand.
#[derive(Debug, Args)]
pub struct TestArgs {
    /// Path to the acceptance test suite (.yaml).
    #[arg(short, long, help = "Path to the acceptance test suite (.yaml)")]
    pub suite: PathBuf,

    /// Path to the compiled .wasm component artifact.
    #[arg(short, long, help = "Path to the compiled .wasm component artifact")]
    pub component: PathBuf,
}

/// Arguments for `run` subcommand.
#[derive(Debug, Args)]
pub struct RunArgs {
    /// Path to the compiled .wasm component artifact.
    #[arg(short, long, help = "Path to the compiled .wasm component artifact")]
    pub component: PathBuf,

    /// Exported function name to invoke.
    #[arg(short, long, help = "Exported function name to invoke")]
    pub function: String,

    /// Structured JSON arguments (ordered array `[...]` or named object `{...}`).
    #[arg(
        long,
        help = "Structured JSON arguments as an ordered array or parameter-name object"
    )]
    pub args_json: Option<String>,

    /// Arguments to pass to the function.
    #[arg(
        allow_negative_numbers = true,
        help = "Positional arguments to pass to the function (negative numbers supported)"
    )]
    pub args: Vec<String>,

    /// Verify component integrity and/or signature before execution.
    #[arg(
        long,
        help = "Verify component integrity and/or signature before execution"
    )]
    pub verify: bool,

    /// Expected SHA-256 hex digest for component integrity verification.
    #[arg(
        long,
        help = "Expected SHA-256 hex digest for component integrity verification"
    )]
    pub expected_sha256: Option<String>,

    /// Optional path to manifest (.json) declaring component hash.
    #[arg(
        short,
        long,
        help = "Optional path to manifest (.json) declaring component hash"
    )]
    pub manifest: Option<PathBuf>,

    /// Path to Minisign signature (.minisig) file.
    #[arg(long, help = "Path to Minisign signature (.minisig) file")]
    pub signature: Option<PathBuf>,

    /// Minisign Ed25519 public key (inline base64 string or path to .pub file).
    #[arg(
        long,
        help = "Minisign Ed25519 public key (inline base64 string or path to .pub file)"
    )]
    pub public_key: Option<String>,

    /// Computational fuel budget limit.
    #[arg(long, help = "Computational fuel budget limit")]
    pub fuel: Option<u64>,

    /// Maximum linear memory limit in bytes.
    #[arg(long, help = "Maximum linear memory limit in bytes")]
    pub max_memory_bytes: Option<usize>,

    /// Maximum table elements allowed.
    #[arg(long, help = "Maximum table elements allowed")]
    pub max_table_elements: Option<u32>,
}

/// Arguments for `publish` subcommand.
#[derive(Debug, Args)]
pub struct PublishArgs {
    /// Path to the input specification (.md).
    #[arg(short, long, help = "Path to the input specification (.md)")]
    pub spec: PathBuf,

    /// Root directory of the publication store.
    #[arg(short, long, help = "Root directory of the publication store")]
    pub dist_dir: PathBuf,

    /// Work Item IDs that originated this version (repeatable).
    #[arg(long, help = "Work Item ID that originated this version (repeatable)")]
    pub source_wi: Vec<String>,

    /// Git commit SHA of the source code.
    #[arg(long, help = "Git commit SHA of the source code")]
    pub git_commit: Option<String>,

    /// Generation mode ('synthesizer', 'fixtures', or 'real').
    #[arg(
        short,
        long,
        default_value = "synthesizer",
        help = "Generation mode: 'synthesizer', 'fixtures', or 'real'"
    )]
    pub mode: String,
}

/// Dispatches parsed CLI commands to their respective implementations.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn dispatch(cli: Cli) -> CliExitCode {
    match cli.command {
        Commands::Build(args) => execute_build_with_options(
            &args.input,
            args.output.as_deref(),
            args.component.as_deref(),
            &args.mode,
            args.experimental,
            cli.format,
        ),
        Commands::Verify(args) => {
            execute_verify_with_options(&args.input, args.experimental, cli.format)
        }
        Commands::Test(args) => execute_test(&args.suite, &args.component, cli.format),
        Commands::Run(args) => {
            let verify_opts = RunVerificationOptions {
                verify: args.verify,
                expected_sha256: args.expected_sha256.as_deref(),
                manifest_path: args.manifest.as_deref(),
                signature_path: args.signature.as_deref(),
                public_key: args.public_key.as_deref(),
            };
            let limits_opts = RunExecutionLimits {
                fuel: args.fuel,
                max_memory_bytes: args.max_memory_bytes,
                max_table_elements: args.max_table_elements,
            };
            execute_run_with_options(
                &args.component,
                &args.function,
                &args.args,
                args.args_json.as_deref(),
                &verify_opts,
                &limits_opts,
                cli.format,
            )
        }
        Commands::Init(args) => {
            execute_init(&args.dir, args.template, args.name.as_deref(), cli.format)
        }
        Commands::Exec(args) => execute_exec(
            &args.component,
            &ExecOptions {
                allow_stdio: args.allow_stdio,
                allow_stdin: args.allow_stdin,
                allow_stdout: args.allow_stdout,
                allow_stderr: args.allow_stderr,
                allow_env: args.allow_env,
                env_vars: args.env_vars,
                dirs: args.dirs,
                stdin: args.stdin,
                fuel: args.fuel,
                max_memory_bytes: args.max_memory_bytes,
                max_output_bytes: args.max_output_bytes,
                guest_args: args.args,
            },
            cli.format,
        ),
        Commands::Serve(args) => execute_serve(
            &args.target,
            &ServeOptions {
                bind: args.bind,
                mode: args.mode,
                route: args.route,
                fuel: args.fuel,
                max_memory_bytes: args.max_memory_bytes,
                max_request_bytes: args.max_request_bytes,
                max_output_bytes: args.max_output_bytes,
                max_concurrency: args.max_concurrency,
                socket_timeout_ms: args.socket_timeout_ms,
                max_requests: args.max_requests,
                allow_http_host: args.allow_http_host,
                allow_http_scheme: args.allow_http_scheme,
                allow_http_method: args.allow_http_method,
                max_external_calls: args.max_external_calls,
                allow_private_outbound: args.allow_private_outbound,
                tls_ca_cert: args.tls_ca_cert,
                strict: args.strict,
                expected_sha256: args.expected_sha256,
                integrity_manifest: args.integrity_manifest,
                signature: args.signature,
                public_key: args.public_key,
                shutdown_grace_ms: args.shutdown_grace_ms,
            },
            cli.format,
        ),
        Commands::Inspect(args) => execute_inspect(&args.component, cli.format),
        Commands::Profile(args) => execute_profile(
            &args.component,
            &args.suite,
            ProfileOptions {
                fuel_ceiling: args.fuel_ceiling,
                safety_margin: args.safety_margin,
                max_budget: args.max_budget,
            },
            cli.format,
        ),
        Commands::Publish(args) => execute_publish(
            &args.spec,
            &args.dist_dir,
            &args.source_wi,
            args.git_commit.as_deref(),
            &args.mode,
            cli.format,
        ),
    }
}

fn is_json_format_requested<I, T>(args: I) -> bool
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let mut prev_is_format = false;
    for arg in args {
        let s = arg.into().to_string_lossy().to_string();
        if prev_is_format && s.eq_ignore_ascii_case("json") {
            return true;
        }
        if s == "--format=json" || s.starts_with("--format=json") {
            return true;
        }
        prev_is_format = s == "--format" || s == "-f";
    }
    false
}

/// Parses CLI arguments from environment and executes the CLI.
#[must_use]
pub fn run() -> CliExitCode {
    let raw_args: Vec<OsString> = std::env::args_os().collect();
    run_with_args(raw_args)
}

/// Parses custom arguments and executes the CLI (useful for in-process integration testing).
#[must_use]
pub fn run_with_args<I, T>(args: I) -> CliExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let items: Vec<T> = args.into_iter().collect();
    let json_requested = is_json_format_requested(items.iter().cloned());

    match Cli::try_parse_from(items) {
        Ok(cli) => dispatch(cli),
        Err(err) => {
            if err.use_stderr() {
                if json_requested {
                    let err_str = err.to_string();
                    let clean_msg = err_str.lines().next().unwrap_or(&err_str).trim();
                    let val = serde_json::json!({
                        "success": false,
                        "error": clean_msg,
                        "exit_code": CliExitCode::UsageOrIoError as u8
                    });
                    if let Ok(json) = serde_json::to_string_pretty(&val) {
                        println!("{json}");
                    }
                } else {
                    let _ = err.print();
                }
                CliExitCode::UsageOrIoError
            } else {
                let _ = err.print();
                CliExitCode::Success
            }
        }
    }
}
