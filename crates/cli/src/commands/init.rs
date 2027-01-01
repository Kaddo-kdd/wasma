//! `wasma init` subcommand implementation (`PLAN-003` / `EP-021` / `INI-047`).
//!
//! Scaffolds a reproducible Wasma application project (`cli` or `http` template)
//! containing `wasma.app.yaml`, `specification.md`, Semantic IR source, and YAML tests.

use std::path::Path;

use clap::ValueEnum;
use serde::Serialize;

use crate::output::{
    CliDiagnostic, CliExitCode, ErrorCategory, OutputFormat, emit_diagnostic, emit_result,
};

/// Project template kind supported by `wasma init --template`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InitTemplate {
    /// WASI CLI application template.
    Cli,
    /// WASI HTTP application template.
    Http,
}

impl InitTemplate {
    /// Canonical lowercase label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Http => "http",
        }
    }
}

/// Structured output payload for `wasma init`.
#[derive(Debug, Serialize)]
pub struct InitReport {
    pub success: bool,
    pub project_dir: String,
    pub app_name: String,
    pub template: InitTemplate,
    pub files_created: Vec<String>,
}

/// Executes `wasma init <dir> --template cli|http`.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn execute_init(
    project_dir: &Path,
    template: InitTemplate,
    app_name_override: Option<&str>,
    format: OutputFormat,
) -> CliExitCode {
    let raw_name = app_name_override.map_or_else(
        || {
            project_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("wasma-app")
                .to_ascii_lowercase()
                .replace(['_', ' '], "-")
        },
        ToOwned::to_owned,
    );
    let app_name = sanitize_kebab(&raw_name);

    let tests_dir = project_dir.join("tests");
    if let Err(err) = std::fs::create_dir_all(&tests_dir) {
        let diag = CliDiagnostic::new(
            "init",
            "E_INIT_MKDIR_FAILED",
            ErrorCategory::Io,
            format!(
                "Failed to create project directory '{}': {err}",
                project_dir.display()
            ),
            CliExitCode::UsageOrIoError,
        );
        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
    }

    let manifest_yaml = match template {
        InitTemplate::Cli => format!(
            r#"manifest_version: "1.0"
name: "{app_name}"
version: "0.1.0"
kind: cli
entrypoint:
  component: "app"
  function: "compute_discount"
components:
  - name: "app"
    source: "component.json"
capabilities:
  wit_interfaces:
    - "wasi:cli/stdout@0.2.0"
limits:
  fuel: 100000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_external_calls: 0
  max_output_bytes: 65536
  max_concurrency: 1
tests:
  - "tests/suite.yaml"
"#
        ),
        InitTemplate::Http => format!(
            r#"manifest_version: "1.0"
name: "{app_name}"
version: "0.1.0"
kind: http
entrypoint:
  component: "app"
  function: "compute_discount"
components:
  - name: "app"
    source: "component.json"
limits:
  fuel: 100000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_external_calls: 0
  max_input_bytes: 65536
  max_output_bytes: 65536
  max_concurrency: 4
tests:
  - "tests/suite.yaml"
"#
        ),
    };

    let spec_md = format!(
        "# {app_name} ({} Application)\n\n## Functional Rules\n\n- `REQ-01`: Given `subtotal_cents` and `discount_cents`, return `subtotal_cents - discount_cents` (clamped at 0).\n",
        template.as_str().to_uppercase()
    );

    let component_ir = r#"{
  "ir_version": "0.1",
  "spec_version": 1,
  "functions": [
    {
      "name": "compute_discount",
      "export": true,
      "params": [
        { "name": "subtotal_cents", "type": "i32" },
        { "name": "discount_cents", "type": "i32" }
      ],
      "returns": "i32",
      "requirements": ["REQ-01"],
      "body": {
        "op": "if",
        "condition": {
          "op": "lt_s",
          "left": { "op": "param", "name": "subtotal_cents" },
          "right": { "op": "param", "name": "discount_cents" }
        },
        "then": { "op": "const", "type": "i32", "value": 0 },
        "else": {
          "op": "sub",
          "left": { "op": "param", "name": "subtotal_cents" },
          "right": { "op": "param", "name": "discount_cents" }
        }
      }
    }
  ]
}
"#;

    let test_suite = format!(
        "suite: {app_name}-acceptance\nspec_version: 1\ncases:\n  - id: standard-discount\n    requirement: REQ-01\n    function: compute_discount\n    args: [1000, 150]\n    expected: 850\n  - id: clamped-at-zero\n    requirement: REQ-01\n    function: compute_discount\n    args: [100, 250]\n    expected: 0\n"
    );

    let files = [
        ("wasma.app.yaml", manifest_yaml),
        ("specification.md", spec_md),
        ("component.json", component_ir.to_string()),
        ("tests/suite.yaml", test_suite),
    ];

    let mut created = Vec::with_capacity(files.len());
    for (rel, body) in &files {
        let dest = project_dir.join(rel);
        if let Err(err) = std::fs::write(&dest, body) {
            let diag = CliDiagnostic::new(
                "init",
                "E_INIT_WRITE_FAILED",
                ErrorCategory::Io,
                format!("Failed to write '{}': {err}", dest.display()),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
        created.push((*rel).to_string());
    }

    let report = InitReport {
        success: true,
        project_dir: project_dir.display().to_string(),
        app_name,
        template,
        files_created: created,
    };

    emit_result(
        format,
        &report,
        |r| {
            format!(
                "Initialized Wasma {} project '{}' at {}\nFiles: {}\nNext steps:\n  wasma verify {}/wasma.app.yaml\n  wasma build {}/wasma.app.yaml --output {}/dist",
                r.template.as_str(),
                r.app_name,
                r.project_dir,
                r.files_created.join(", "),
                r.project_dir,
                r.project_dir,
                r.project_dir,
            )
        },
        CliExitCode::Success,
    )
}

fn sanitize_kebab(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_hyphen = false;
    for ch in raw.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            out.push(ch);
            prev_hyphen = false;
        } else if !prev_hyphen && !out.is_empty() {
            out.push('-');
            prev_hyphen = true;
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() || !trimmed.as_bytes()[0].is_ascii_lowercase() {
        format!("app-{trimmed}")
    } else {
        trimmed.to_string()
    }
}
