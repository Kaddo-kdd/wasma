//! `wasma inspect` subcommand implementation (INI-014).
//!
//! Statically inspects a compiled WebAssembly Component Model artifact or Core
//! WASM module without instantiating it or executing any guest code.

use std::fmt::Write as _;
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};
use wasma_runtime::{ArtifactType, Engine, ExportDescriptor, FunctionSignature, ImportDescriptor};

use crate::output::{
    CliDiagnostic, CliExitCode, ErrorCategory, OutputFormat, emit_diagnostic, emit_result,
};

/// Structured output payload for `wasma inspect`.
#[derive(Debug, Serialize)]
pub struct InspectResult {
    pub success: bool,
    pub schema_version: String,
    pub component_path: String,
    pub size_bytes: usize,
    pub sha256: String,
    pub artifact_type: ArtifactType,
    pub imports: Vec<ImportDescriptor>,
    pub exports: Vec<ExportDescriptor>,
    pub functions: Vec<FunctionSignature>,
}

/// Executes `wasma inspect <component.wasm>`.
#[must_use]
pub fn execute_inspect(component_path: &Path, format: OutputFormat) -> CliExitCode {
    if !component_path.exists() {
        let diag = CliDiagnostic::new(
            "inspect",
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
                "inspect",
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

    let sha256 = compute_sha256_hex(&bytes);
    let size_bytes = bytes.len();

    let engine = match Engine::new() {
        Ok(e) => e,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "inspect",
                "E_ENGINE_INIT_FAILED",
                ErrorCategory::Runtime,
                format!("Failed to initialize WASM runtime engine: {err}"),
                CliExitCode::DomainFailure,
            );
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    // Load without enforcing import policy so even components with host imports
    // can be inspected statically without instantiating or executing guest code.
    let component = match engine.load_component(&bytes) {
        Ok(c) => c,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "inspect",
                "E_INVALID_WASM_ARTIFACT",
                ErrorCategory::Validation,
                format!(
                    "Failed to inspect WebAssembly artifact '{}': {err}",
                    component_path.display()
                ),
                CliExitCode::DomainFailure,
            )
            .with_artifact(component_path.display().to_string());
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    let inspection = component.inspect();

    let result = InspectResult {
        success: true,
        schema_version: inspection.schema_version,
        component_path: component_path.display().to_string(),
        size_bytes,
        sha256,
        artifact_type: inspection.artifact_type,
        imports: inspection.imports,
        exports: inspection.exports,
        functions: inspection.functions,
    };

    emit_result(format, &result, render_human, CliExitCode::Success)
}

fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn render_human(res: &InspectResult) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Component:     {}", res.component_path);
    let _ = writeln!(out, "Artifact Type: {}", res.artifact_type);
    let _ = writeln!(out, "Size:          {} bytes", res.size_bytes);
    let _ = writeln!(out, "SHA-256:       {}", res.sha256);

    let _ = writeln!(out, "\nImports ({}):", res.imports.len());
    if res.imports.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for imp in &res.imports {
            let _ = writeln!(out, "  - {} [{}]", imp.name, imp.kind);
            for func in &imp.functions {
                let _ = writeln!(out, "      {}", format_signature(func));
            }
        }
    }

    let _ = writeln!(out, "\nExports ({}):", res.exports.len());
    if res.exports.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for exp in &res.exports {
            let _ = writeln!(out, "  - {} [{}]", exp.name, exp.kind);
        }
    }

    let _ = writeln!(out, "\nCallable Functions ({}):", res.functions.len());
    if res.functions.is_empty() {
        let _ = writeln!(out, "  (none)");
    } else {
        for func in &res.functions {
            let _ = writeln!(out, "  - {}", format_signature(func));
        }
    }

    out.trim_end().to_string()
}

fn format_signature(func: &FunctionSignature) -> String {
    let params: Vec<String> = func
        .params
        .iter()
        .map(|p| format!("{}: {}", p.name, p.type_name))
        .collect();
    let ret = match func.results.len() {
        0 => String::new(),
        1 => format!(" -> {}", func.results[0]),
        _ => format!(" -> ({})", func.results.join(", ")),
    };
    format!("{}({}){}", func.full_name, params.join(", "), ret)
}
