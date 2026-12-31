//! Structured output handling and exit codes for Agent-Native CLI.
//!
//! Follows ADR-001 (CLI as boundary adapter) and AN-028:
//! - Exit code 0: Success.
//! - Exit code 1: Domain failure (verification diagnostic errors, compilation failure,
//!   acceptance test failures, runtime execution errors, publishing validation failures).
//! - Exit code 2: Usage / argument errors, missing input files, or I/O errors.

use clap::ValueEnum;
use serde::Serialize;
use std::process::ExitCode;

/// Schema version for structured CLI diagnostic payloads (INI-016).
pub const DIAGNOSTIC_SCHEMA_VERSION: &str = "1.0";

/// Standardized CLI exit codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliExitCode {
    /// Total success (all criteria satisfied).
    Success = 0,
    /// Domain error (validation, compilation, test, runtime or publish failure).
    DomainFailure = 1,
    /// CLI argument syntax error, missing input file or I/O failure.
    UsageOrIoError = 2,
}

/// Machine-readable error category for structured CLI diagnostics (INI-016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorCategory {
    Usage,
    Io,
    Validation,
    Verification,
    Compilation,
    Runtime,
    LimitExceeded,
    Integrity,
    Internal,
}

/// Structured, versioned diagnostic envelope for `--format json` error responses (INI-016).
///
/// Preserves `success`, `error`, and `exit_code` for full backward compatibility.
#[derive(Debug, Clone, Serialize)]
pub struct CliDiagnostic {
    pub schema_version: &'static str,
    pub operation: String,
    pub success: bool,
    pub error_code: String,
    pub category: ErrorCategory,
    pub error: String,
    pub exit_code: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artifact_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub function_name: Option<String>,
}

impl CliDiagnostic {
    /// Builds a new structured diagnostic for a CLI operation.
    #[must_use]
    pub fn new(
        operation: impl Into<String>,
        error_code: impl Into<String>,
        category: ErrorCategory,
        error: impl Into<String>,
        exit_code: CliExitCode,
    ) -> Self {
        Self {
            schema_version: DIAGNOSTIC_SCHEMA_VERSION,
            operation: operation.into(),
            success: false,
            error_code: error_code.into(),
            category,
            error: error.into(),
            exit_code: exit_code as u8,
            artifact_path: None,
            function_name: None,
        }
    }

    #[must_use]
    pub fn with_artifact(mut self, path: impl Into<String>) -> Self {
        self.artifact_path = Some(path.into());
        self
    }

    #[must_use]
    pub fn with_function(mut self, function: impl Into<String>) -> Self {
        self.function_name = Some(function.into());
        self
    }
}

/// Emits a structured diagnostic in JSON mode or a clear prefixed message in human mode.
#[must_use]
pub fn emit_diagnostic(
    format: OutputFormat,
    diag: &CliDiagnostic,
    exit_code: CliExitCode,
) -> CliExitCode {
    match format {
        OutputFormat::Json => {
            if let Ok(json) = serde_json::to_string_pretty(diag) {
                println!("{json}");
            } else {
                eprintln!(r#"{{"error": "Failed to serialize JSON diagnostic"}}"#);
            }
        }
        OutputFormat::Human => {
            eprintln!("Error [{}]: {}", diag.error_code, diag.error);
        }
    }
    exit_code
}

impl From<CliExitCode> for ExitCode {
    fn from(code: CliExitCode) -> Self {
        ExitCode::from(code as u8)
    }
}

/// Output format for command results.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    /// Human-readable plain text.
    #[default]
    Human,
    /// Structured JSON machine-parseable output.
    Json,
}

/// Helper to render output according to selected format and return exit code.
#[must_use]
pub fn emit_result<T: Serialize>(
    format: OutputFormat,
    data: &T,
    human_renderer: impl FnOnce(&T) -> String,
    exit_code: CliExitCode,
) -> CliExitCode {
    match format {
        OutputFormat::Json => {
            if let Ok(json) = serde_json::to_string_pretty(data) {
                println!("{json}");
            } else {
                eprintln!(r#"{{"error": "Failed to serialize JSON output"}}"#);
            }
        }
        OutputFormat::Human => {
            println!("{}", human_renderer(data));
        }
    }
    exit_code
}

/// Helper to emit an error according to selected format.
#[must_use]
pub fn emit_error(
    format: OutputFormat,
    error_message: &str,
    exit_code: CliExitCode,
) -> CliExitCode {
    match format {
        OutputFormat::Json => {
            let val = serde_json::json!({
                "success": false,
                "error": error_message,
                "exit_code": exit_code as u8
            });
            if let Ok(json) = serde_json::to_string_pretty(&val) {
                println!("{json}");
            }
        }
        OutputFormat::Human => {
            eprintln!("Error: {error_message}");
        }
    }
    exit_code
}
