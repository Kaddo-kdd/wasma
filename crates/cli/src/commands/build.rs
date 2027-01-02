//! `build` subcommand implementation.
//!
//! Compiles a `SystemSpec` (narrative markdown) or Semantic IR (.json)
//! into a WebAssembly Component Model binary (.wasm) with deterministic SHA-256.

use serde::Serialize;
use std::path::Path;

use wasma_ir::{Diagnostic, VerifyOptions, verify_ir_with_options};
use wasma_runtime::{
    AppManifestError, ApplicationKind, ApplicationManifest, Engine, HttpProfileMode,
};

use crate::agent::{FixtureLlmProvider, HttpLlmProvider, LlmProvider, SynthesizerLlmProvider};
use crate::output::{CliExitCode, OutputFormat, emit_error, emit_result};
use crate::spec::{MarkdownRequirementsInterpreter, RequirementsInterpreter};

/// Build result report data model.
#[derive(Debug, Serialize)]
pub struct BuildReport {
    pub success: bool,
    pub component: String,
    pub mode: String,
    pub wasm_bytes_len: usize,
    pub sha256: String,
    pub output_path: Option<String>,
    pub diagnostics: Vec<Diagnostic>,
    pub summary: String,
}

/// Executes the `build` command (default stable IR v0.5 rules).
#[must_use]
pub fn execute_build(
    input: &Path,
    output: Option<&Path>,
    component: Option<&str>,
    mode: &str,
    format: OutputFormat,
) -> CliExitCode {
    execute_build_with_options(input, output, component, mode, false, format)
}

/// Executes the `build` command with explicit `--experimental` support for IR v0.6.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn execute_build_with_options(
    input: &Path,
    output: Option<&Path>,
    component: Option<&str>,
    mode: &str,
    experimental: bool,
    format: OutputFormat,
) -> CliExitCode {
    if !input.exists() {
        return emit_error(
            format,
            &format!("Input file does not exist: {}", input.display()),
            CliExitCode::UsageOrIoError,
        );
    }

    let content = match std::fs::read_to_string(input) {
        Ok(c) => c,
        Err(err) => {
            return emit_error(
                format,
                &format!("Failed to read input file {}: {err}", input.display()),
                CliExitCode::UsageOrIoError,
            );
        }
    };

    let is_yaml = input
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("yaml") || ext.eq_ignore_ascii_case("yml"));

    if is_yaml {
        return build_application_manifest(input, &content, output, experimental, format);
    }

    let is_json = input
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        || content.trim_start().starts_with('{');

    let (ir_value, comp_name, spec_opt) = if is_json {
        let val: serde_json::Value = match serde_json::from_str(&content) {
            Ok(v) => v,
            Err(err) => {
                return emit_error(
                    format,
                    &format!("Failed to parse Semantic IR JSON: {err}"),
                    CliExitCode::DomainFailure,
                );
            }
        };
        let c_name = component
            .map(String::from)
            .or_else(|| {
                val.get("component")
                    .and_then(|c| c.get("name"))
                    .and_then(|n| n.as_str())
                    .map(String::from)
            })
            .unwrap_or_else(|| "unnamed_component".to_string());
        (val, c_name, None)
    } else {
        // Parse narrative spec
        let interpreter = MarkdownRequirementsInterpreter;
        let file_name = input
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("spec.md");
        let spec = match interpreter.interpret_narrative(&content, file_name) {
            Ok(s) => s,
            Err(err) => {
                return emit_error(
                    format,
                    &format!("Failed to parse narrative specification: {err}"),
                    CliExitCode::DomainFailure,
                );
            }
        };

        if spec.components.is_empty() {
            return emit_error(
                format,
                "Specification defines zero components",
                CliExitCode::DomainFailure,
            );
        }

        let target_comp_id = if let Some(c) = component {
            c.to_string()
        } else {
            spec.components[0].id.clone()
        };

        let proposed_ir = match mode.to_ascii_lowercase().as_str() {
            "synthesizer" => {
                let provider = SynthesizerLlmProvider::new("synthesizer");
                provider.propose_ir(&target_comp_id, &spec, &[])
            }
            "fixtures" => {
                let provider = FixtureLlmProvider::new("fixtures");
                provider.propose_ir(&target_comp_id, &spec, &[])
            }
            "real" => {
                let provider = HttpLlmProvider::from_env();
                provider.propose_ir(&target_comp_id, &spec, &[])
            }
            other => {
                return emit_error(
                    format,
                    &format!(
                        "Unsupported generation mode: '{other}'. Expected 'synthesizer', 'fixtures', or 'real'"
                    ),
                    CliExitCode::UsageOrIoError,
                );
            }
        };

        let ir = match proposed_ir {
            Ok(ir) => ir,
            Err(err) => {
                return emit_error(
                    format,
                    &format!("IR generation failed in mode '{mode}': {err}"),
                    CliExitCode::DomainFailure,
                );
            }
        };

        (ir, target_comp_id, Some(spec))
    };

    // Verify IR
    let verify_opts = VerifyOptions {
        allow_experimental: experimental,
    };
    let diagnostics = verify_ir_with_options(&ir_value, &verify_opts);
    if !diagnostics.is_empty() {
        let err_len = diagnostics.len();
        let report = BuildReport {
            success: false,
            component: comp_name,
            mode: mode.to_string(),
            wasm_bytes_len: 0,
            sha256: String::new(),
            output_path: None,
            diagnostics,
            summary: format!("{err_len} verification error(s) prevented compilation"),
        };
        return emit_result(
            format,
            &report,
            |r| {
                format!(
                    "Build FAILED: Component '{}'\nDiagnostics:\n{}",
                    r.component, r.summary
                )
            },
            CliExitCode::DomainFailure,
        );
    }

    // Compile IR to WASM with targeted WIT fallback
    let base_ctx = wasma_compiler::CompileContext::default().with_experimental(experimental);
    let compile_res = wasma_compiler::compile_ir_to_wasm_with_context(&ir_value, &base_ctx)
        .or_else(|initial_diags| {
            // Activate fallback ONLY when compilation failure is specifically due to a missing WIT file
            let is_wit_missing = initial_diags.iter().any(|d| d.code == "E_WIT_NOT_FOUND");
            if is_wit_missing {
                if let Some(spec) = spec_opt.as_ref() {
                    let temp_dir = std::env::temp_dir().join(format!(
                        "wasma_cli_wit_{}_{}",
                        comp_name,
                        std::process::id()
                    ));
                    let staging_wit = temp_dir.join("wit");
                    if let Err(err) = std::fs::create_dir_all(&staging_wit) {
                        let mut combined = initial_diags;
                        combined.push(Diagnostic {
                            code: "E_WIT_STAGING_IO".to_string(),
                            function: None,
                            path: "$.wit_contract".to_string(),
                            message: format!(
                                "Failed to create temporary WIT staging directory: {err}"
                            ),
                            expected: None,
                            found: None,
                        });
                        return Err(combined);
                    }
                    let fallback_file = staging_wit.join(format!("{comp_name}.wit"));
                    let content = crate::spec::generate_wit_for_component(spec, &comp_name);
                    if let Err(err) = std::fs::write(&fallback_file, content) {
                        let _ = std::fs::remove_dir_all(&temp_dir);
                        let mut combined = initial_diags;
                        combined.push(Diagnostic {
                            code: "E_WIT_STAGING_IO".to_string(),
                            function: None,
                            path: "$.wit_contract".to_string(),
                            message: format!(
                                "Failed to write temporary synthesized WIT file: {err}"
                            ),
                            expected: None,
                            found: None,
                        });
                        return Err(combined);
                    }
                    let fallback_ctx = wasma_compiler::CompileContext::new(&temp_dir)
                        .with_experimental(experimental);
                    let fallback_res =
                        wasma_compiler::compile_ir_to_wasm_with_context(&ir_value, &fallback_ctx);
                    let _ = std::fs::remove_dir_all(&temp_dir);
                    match fallback_res {
                        Ok(bytes) => Ok(bytes),
                        Err(second_diags) => {
                            let mut combined = initial_diags;
                            combined.extend(second_diags);
                            Err(combined)
                        }
                    }
                } else {
                    Err(initial_diags)
                }
            } else {
                Err(initial_diags)
            }
        });

    let wasm_bytes = match compile_res {
        Ok(bytes) => bytes,
        Err(diags) => {
            let report = BuildReport {
                success: false,
                component: comp_name,
                mode: mode.to_string(),
                wasm_bytes_len: 0,
                sha256: String::new(),
                output_path: None,
                diagnostics: diags,
                summary: "Compiler backend reported diagnostics".to_string(),
            };
            return emit_result(
                format,
                &report,
                |r| {
                    let mut s = format!(
                        "Build FAILED: Compilation rejected component '{}'\n",
                        r.component
                    );
                    for d in &r.diagnostics {
                        s.push_str(&format!("  [{}] {} (at {})\n", d.code, d.message, d.path));
                    }
                    s
                },
                CliExitCode::DomainFailure,
            );
        }
    };

    let sha256 = wasma_compiler::sha256_hex(&wasm_bytes);
    let output_path_str = if let Some(out) = output {
        if let Some(parent) = out.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        if let Err(err) = std::fs::write(out, &wasm_bytes) {
            return emit_error(
                format,
                &format!("Failed to write WASM artifact to {}: {err}", out.display()),
                CliExitCode::UsageOrIoError,
            );
        }
        Some(out.display().to_string())
    } else {
        None
    };

    let report = BuildReport {
        success: true,
        component: comp_name,
        mode: mode.to_string(),
        wasm_bytes_len: wasm_bytes.len(),
        sha256,
        output_path: output_path_str,
        diagnostics: Vec::new(),
        summary: "Component compiled successfully".to_string(),
    };

    emit_result(
        format,
        &report,
        |r| {
            let mut s = format!(
                "Build SUCCESSFUL: Component '{}'\nMode:       {}\nWASM Size:  {} bytes\nSHA-256:    {}",
                r.component, r.mode, r.wasm_bytes_len, r.sha256
            );
            if let Some(ref p) = r.output_path {
                s.push_str(&format!("\nOutput:     {p}"));
            }
            s
        },
        CliExitCode::Success,
    )
}

/// Built artifact metadata recorded per component in an application build.
#[derive(Debug, Serialize)]
pub struct BuiltComponentArtifact {
    pub name: String,
    pub source: String,
    pub artifact_path: String,
    pub size_bytes: usize,
    pub sha256: String,
    pub exported_functions: Vec<String>,
}

/// Deterministic application integrity metadata (`<app>.integrity.json`, `INI-033`).
#[derive(Debug, Serialize)]
pub struct ApplicationIntegrityManifest {
    pub schema_version: String,
    pub app_name: String,
    pub app_version: String,
    pub kind: String,
    pub entrypoint_component: String,
    pub resolved_world: Option<String>,
    pub entrypoint_function: Option<String>,
    pub components: Vec<BuiltComponentArtifact>,
}

/// Structured output report for `wasma build <wasma.app.yaml>`.
#[derive(Debug, Serialize)]
pub struct ApplicationBuildReport {
    pub success: bool,
    pub app_name: String,
    pub app_version: String,
    pub kind: String,
    pub resolved_world: Option<String>,
    pub integrity_manifest_path: Option<String>,
    pub components: Vec<BuiltComponentArtifact>,
    pub diagnostics: Vec<Diagnostic>,
    pub summary: String,
}

#[allow(clippy::too_many_lines)]
fn build_application_manifest(
    input: &Path,
    content: &str,
    output: Option<&Path>,
    experimental: bool,
    format: OutputFormat,
) -> CliExitCode {
    let manifest = match ApplicationManifest::from_yaml_str(content) {
        Ok(m) => m,
        Err(AppManifestError::ParseError(msg)) => {
            return emit_error(
                format,
                &format!("Failed to parse application manifest: {msg}"),
                CliExitCode::DomainFailure,
            );
        }
        Err(AppManifestError::ValidationFailed(diags)) => {
            let mapped: Vec<Diagnostic> = diags
                .into_iter()
                .map(|d| Diagnostic {
                    code: d.code,
                    function: None,
                    path: d.path,
                    message: d.message,
                    expected: None,
                    found: None,
                })
                .collect();
            let report = ApplicationBuildReport {
                success: false,
                app_name: String::new(),
                app_version: String::new(),
                kind: String::new(),
                resolved_world: None,
                integrity_manifest_path: None,
                components: Vec::new(),
                diagnostics: mapped,
                summary: "Application manifest validation failed".to_string(),
            };
            return emit_result(
                format,
                &report,
                |r| {
                    let mut out = format!("Application build FAILED: {}", r.summary);
                    for d in &r.diagnostics {
                        out.push_str(&format!("\n  [{}] {} — {}", d.code, d.path, d.message));
                    }
                    out
                },
                CliExitCode::DomainFailure,
            );
        }
    };

    let base_dir = input
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let out_dir = output.unwrap_or(base_dir);
    if let Err(err) = std::fs::create_dir_all(out_dir) {
        return emit_error(
            format,
            &format!(
                "Failed to create application output directory '{}': {err}",
                out_dir.display()
            ),
            CliExitCode::UsageOrIoError,
        );
    }

    let engine = match Engine::new() {
        Ok(e) => e,
        Err(err) => {
            return emit_error(
                format,
                &format!("Failed to initialize WASM runtime engine: {err}"),
                CliExitCode::DomainFailure,
            );
        }
    };

    let mut built_components = Vec::new();
    let verify_opts = VerifyOptions {
        allow_experimental: experimental,
    };

    for comp in &manifest.components {
        let src_path = base_dir.join(&comp.source);
        if !src_path.exists() {
            return emit_error(
                format,
                &format!(
                    "Component '{}' source file does not exist: {}",
                    comp.name,
                    src_path.display()
                ),
                CliExitCode::UsageOrIoError,
            );
        }

        let is_ir_json = src_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"));

        let (wasm_bytes, artifact_path) = if is_ir_json {
            let ir_str = match std::fs::read_to_string(&src_path) {
                Ok(s) => s,
                Err(err) => {
                    return emit_error(
                        format,
                        &format!(
                            "Failed to read IR source '{}' for component '{}': {err}",
                            src_path.display(),
                            comp.name
                        ),
                        CliExitCode::UsageOrIoError,
                    );
                }
            };
            let ir_val: serde_json::Value = match serde_json::from_str(&ir_str) {
                Ok(v) => v,
                Err(err) => {
                    return emit_error(
                        format,
                        &format!(
                            "Malformed Semantic IR JSON for component '{}': {err}",
                            comp.name
                        ),
                        CliExitCode::DomainFailure,
                    );
                }
            };
            let diags = verify_ir_with_options(&ir_val, &verify_opts);
            if !diags.is_empty() {
                let report = ApplicationBuildReport {
                    success: false,
                    app_name: manifest.name.clone(),
                    app_version: manifest.version.clone(),
                    kind: manifest.kind.as_str().to_string(),
                    resolved_world: manifest.resolved_world().map(ToOwned::to_owned),
                    integrity_manifest_path: None,
                    components: built_components,
                    diagnostics: diags,
                    summary: format!(
                        "Semantic IR verification failed for component '{}'",
                        comp.name
                    ),
                };
                return emit_result(
                    format,
                    &report,
                    |r| format!("Application build FAILED: {}", r.summary),
                    CliExitCode::DomainFailure,
                );
            }
            let ctx = wasma_compiler::CompileContext::new(base_dir).with_experimental(experimental);
            let bytes = match wasma_compiler::compile_ir_to_wasm_with_context(&ir_val, &ctx) {
                Ok(b) => b,
                Err(diags) => {
                    let report = ApplicationBuildReport {
                        success: false,
                        app_name: manifest.name.clone(),
                        app_version: manifest.version.clone(),
                        kind: manifest.kind.as_str().to_string(),
                        resolved_world: manifest.resolved_world().map(ToOwned::to_owned),
                        integrity_manifest_path: None,
                        components: built_components,
                        diagnostics: diags,
                        summary: format!("Compilation failed for component '{}'", comp.name),
                    };
                    return emit_result(
                        format,
                        &report,
                        |r| format!("Application build FAILED: {}", r.summary),
                        CliExitCode::DomainFailure,
                    );
                }
            };
            let dest = out_dir.join(format!("{}.wasm", comp.name));
            if let Err(err) = std::fs::write(&dest, &bytes) {
                return emit_error(
                    format,
                    &format!(
                        "Failed to write compiled component '{}': {err}",
                        dest.display()
                    ),
                    CliExitCode::UsageOrIoError,
                );
            }
            (bytes, dest)
        } else {
            let bytes = match std::fs::read(&src_path) {
                Ok(b) => b,
                Err(err) => {
                    return emit_error(
                        format,
                        &format!(
                            "Failed to read WASM component '{}': {err}",
                            src_path.display()
                        ),
                        CliExitCode::UsageOrIoError,
                    );
                }
            };
            (bytes, src_path)
        };

        let sha256 = wasma_compiler::sha256_hex(&wasm_bytes);
        if let Some(expected_sha) = comp.sha256.as_deref() {
            if !expected_sha.eq_ignore_ascii_case(&sha256) {
                return emit_error(
                    format,
                    &format!(
                        "Integrity mismatch for component '{}': expected sha256 {expected_sha}, got {sha256}",
                        comp.name
                    ),
                    CliExitCode::DomainFailure,
                );
            }
        }

        let loaded = match engine.load_component(&wasm_bytes) {
            Ok(c) => c,
            Err(err) => {
                return emit_error(
                    format,
                    &format!(
                        "Component '{}' is not a valid WebAssembly artifact: {err}",
                        comp.name
                    ),
                    CliExitCode::DomainFailure,
                );
            }
        };
        let inspection = loaded.inspect();
        let exported_functions: Vec<String> = inspection
            .functions
            .iter()
            .map(|f| f.full_name.clone())
            .collect();

        if comp.name == manifest.entrypoint.component {
            if let Some(expected_fn) = manifest.entrypoint.function.as_deref() {
                let expected_kebab = expected_fn.replace('_', "-");
                let found = inspection.functions.iter().any(|f| {
                    f.full_name == expected_fn
                        || f.name == expected_fn
                        || f.full_name == expected_kebab
                        || f.name == expected_kebab
                });
                if !found {
                    let diag = Diagnostic {
                        code: "E_ENTRYPOINT_FUNCTION_NOT_FOUND".to_string(),
                        function: Some(expected_fn.to_string()),
                        path: "/entrypoint/function".to_string(),
                        message: format!(
                            "entrypoint function '{expected_fn}' was not exported by component '{}'",
                            comp.name
                        ),
                        expected: Some(expected_fn.to_string()),
                        found: Some(exported_functions.join(", ")),
                    };
                    let report = ApplicationBuildReport {
                        success: false,
                        app_name: manifest.name.clone(),
                        app_version: manifest.version.clone(),
                        kind: manifest.kind.as_str().to_string(),
                        resolved_world: manifest.resolved_world().map(ToOwned::to_owned),
                        integrity_manifest_path: None,
                        components: built_components,
                        diagnostics: vec![diag],
                        summary: format!(
                            "Entrypoint function '{expected_fn}' not found in '{}'",
                            comp.name
                        ),
                    };
                    return emit_result(
                        format,
                        &report,
                        |r| format!("Application build FAILED: {}", r.summary),
                        CliExitCode::DomainFailure,
                    );
                }
            }
        }

        built_components.push(BuiltComponentArtifact {
            name: comp.name.clone(),
            source: comp.source.clone(),
            artifact_path: artifact_path.display().to_string(),
            size_bytes: wasm_bytes.len(),
            sha256,
            exported_functions,
        });

        // Deterministic WASI adapter composition (WI-036 / WI-040 / ADR-023):
        // - For `kind: http` with `http.mode: wasi-http`, compose `dist/<app>.wasi-http.wasm`
        //   supporting multi-route dispatch, typed inputs (body/path/query/header), and strict JSON.
        // - For `kind: cli` with `cli.commands` or `entrypoint.function`, compose `dist/<app>.wasi-cli.wasm`
        //   supporting subcommands, positional args, typed options, and `--help`.
        if comp.name == manifest.entrypoint.component {
            let wants_wasi_http = manifest.kind == ApplicationKind::Http
                && manifest
                    .http
                    .as_ref()
                    .is_some_and(|h| h.mode == HttpProfileMode::WasiHttp);

            if wants_wasi_http {
                let http_routes = manifest
                    .http
                    .as_ref()
                    .map_or(&[][..], |h| h.routes.as_slice());

                let is_legacy_single_route = http_routes.is_empty()
                    || (http_routes.len() == 1
                        && http_routes[0].inputs.is_empty()
                        && http_routes[0].strict_body.is_none()
                        && http_routes[0].response.is_none());

                let composed = if is_legacy_single_route {
                    let Some(fn_name) = http_routes
                        .first()
                        .map(|r| r.function.as_str())
                        .or(manifest.entrypoint.function.as_deref())
                    else {
                        return emit_error(
                            format,
                            "http.mode 'wasi-http' requires either entrypoint.function or at least one route in http.routes",
                            CliExitCode::DomainFailure,
                        );
                    };
                    match wasma_compiler::compose_wasi_http_adapter(&wasm_bytes, fn_name) {
                        Ok(bytes) => bytes,
                        Err(err) => {
                            return emit_error(
                                format,
                                &format!(
                                    "Failed to compose WASI HTTP adapter for '{fn_name}': {err}"
                                ),
                                CliExitCode::DomainFailure,
                            );
                        }
                    }
                } else {
                    let mut adapter_routes = Vec::with_capacity(http_routes.len());
                    for r in http_routes {
                        let mut inputs = Vec::with_capacity(r.inputs.len());
                        for inp in &r.inputs {
                            let ty_str = inp.ty.as_deref().unwrap_or("i32");
                            let ty = match wasma_compiler::AdapterScalarType::parse(ty_str) {
                                Ok(t) => t,
                                Err(err) => {
                                    return emit_error(
                                        format,
                                        &format!(
                                            "Route '{} {}' input '{}': {err}",
                                            r.method, r.path, inp.name
                                        ),
                                        CliExitCode::DomainFailure,
                                    );
                                }
                            };
                            let src = match inp.source {
                                wasma_runtime::HttpInputSource::Body => "body",
                                wasma_runtime::HttpInputSource::Path => "path",
                                wasma_runtime::HttpInputSource::Query => "query",
                                wasma_runtime::HttpInputSource::Header => "header",
                            };
                            inputs.push(wasma_compiler::HttpAdapterInput {
                                source: src.to_string(),
                                name: inp.name.clone(),
                                ty,
                            });
                        }
                        let fn_kebab = r.function.replace('_', "-");
                        let return_type = inspection
                            .functions
                            .iter()
                            .find(|f| {
                                f.name == r.function
                                    || f.full_name == r.function
                                    || f.name == fn_kebab
                                    || f.full_name == fn_kebab
                            })
                            .and_then(|f| f.results.first().map(String::as_str))
                            .and_then(|res| match res.trim() {
                                "i32" | "s32" => Some(wasma_compiler::AdapterScalarType::I32),
                                "i64" | "s64" => Some(wasma_compiler::AdapterScalarType::I64),
                                "bool" => Some(wasma_compiler::AdapterScalarType::Bool),
                                _ => None,
                            });
                        let status = r
                            .response
                            .as_ref()
                            .and_then(|resp| resp.status)
                            .unwrap_or(200);
                        let content_type = r
                            .response
                            .as_ref()
                            .and_then(|resp| resp.content_type.clone())
                            .unwrap_or_else(|| "application/json".to_string());
                        adapter_routes.push(wasma_compiler::HttpAdapterRoute {
                            method: r.method.clone(),
                            path: r.path.clone(),
                            function: r.function.clone(),
                            inputs,
                            return_type,
                            status,
                            content_type,
                            strict_body: r.strict_body.unwrap_or(true),
                        });
                    }
                    match wasma_compiler::compose_wasi_http_routes_adapter(
                        &wasm_bytes,
                        &adapter_routes,
                    ) {
                        Ok(bytes) => bytes,
                        Err(err) => {
                            return emit_error(
                                format,
                                &format!("Failed to compose multi-route WASI HTTP adapter: {err}"),
                                CliExitCode::DomainFailure,
                            );
                        }
                    }
                };

                let adapter_name = format!("{}.wasi-http", manifest.name);
                let adapter_path = out_dir.join(format!("{adapter_name}.wasm"));
                if let Err(err) = std::fs::write(&adapter_path, &composed) {
                    return emit_error(
                        format,
                        &format!(
                            "Failed to write WASI HTTP adapter '{}': {err}",
                            adapter_path.display()
                        ),
                        CliExitCode::UsageOrIoError,
                    );
                }
                let adapter_sha = wasma_compiler::sha256_hex(&composed);
                built_components.push(BuiltComponentArtifact {
                    name: adapter_name,
                    source: format!(
                        "adapter:wasi-http({}:{} routes)",
                        comp.name,
                        http_routes.len().max(1)
                    ),
                    artifact_path: adapter_path.display().to_string(),
                    size_bytes: composed.len(),
                    sha256: adapter_sha,
                    exported_functions: vec!["wasi:http/incoming-handler@0.2.0#handle".to_string()],
                });
            } else if manifest.kind == ApplicationKind::Cli {
                let cli_cmds = manifest
                    .cli
                    .as_ref()
                    .map_or(&[][..], |c| c.commands.as_slice());

                let composed_opt = if !cli_cmds.is_empty() {
                    let mut adapter_cmds = Vec::with_capacity(cli_cmds.len());
                    for c in cli_cmds {
                        let mut args = Vec::with_capacity(c.args.len());
                        for a in &c.args {
                            let ty_str = a.ty.as_deref().unwrap_or("i32");
                            let ty = match wasma_compiler::AdapterScalarType::parse(ty_str) {
                                Ok(t) => t,
                                Err(err) => {
                                    return emit_error(
                                        format,
                                        &format!(
                                            "CLI command '{}' arg '{}': {err}",
                                            c.name, a.name
                                        ),
                                        CliExitCode::DomainFailure,
                                    );
                                }
                            };
                            let is_option = a.kind == wasma_runtime::CliArgKind::Option;
                            let required = a.required.unwrap_or(!is_option && a.default.is_none());
                            args.push(wasma_compiler::CliAdapterArg {
                                is_option,
                                name: a.name.clone(),
                                ty,
                                required,
                                default: a.default.clone(),
                            });
                        }
                        let fn_kebab = c.function.replace('_', "-");
                        let return_type = inspection
                            .functions
                            .iter()
                            .find(|f| {
                                f.name == c.function
                                    || f.full_name == c.function
                                    || f.name == fn_kebab
                                    || f.full_name == fn_kebab
                            })
                            .and_then(|f| f.results.first().map(String::as_str))
                            .and_then(|res| match res.trim() {
                                "i32" | "s32" => Some(wasma_compiler::AdapterScalarType::I32),
                                "i64" | "s64" => Some(wasma_compiler::AdapterScalarType::I64),
                                "bool" => Some(wasma_compiler::AdapterScalarType::Bool),
                                _ => None,
                            });
                        adapter_cmds.push(wasma_compiler::CliAdapterCommand {
                            name: c.name.clone(),
                            description: c.description.clone().unwrap_or_default(),
                            function: c.function.clone(),
                            args,
                            return_type,
                        });
                    }
                    match wasma_compiler::compose_wasi_cli_commands_adapter(
                        &wasm_bytes,
                        &adapter_cmds,
                    ) {
                        Ok(bytes) => Some((bytes, format!("{} commands", cli_cmds.len()))),
                        Err(err) => {
                            return emit_error(
                                format,
                                &format!("Failed to compose multi-command WASI CLI adapter: {err}"),
                                CliExitCode::DomainFailure,
                            );
                        }
                    }
                } else if let Some(fn_name) = manifest.entrypoint.function.as_deref() {
                    wasma_compiler::compose_wasi_cli_adapter(&wasm_bytes, fn_name)
                        .ok()
                        .map(|bytes| (bytes, fn_name.to_string()))
                } else {
                    None
                };

                if let Some((composed, label)) = composed_opt {
                    let adapter_name = format!("{}.wasi-cli", manifest.name);
                    let adapter_path = out_dir.join(format!("{adapter_name}.wasm"));
                    if let Err(err) = std::fs::write(&adapter_path, &composed) {
                        return emit_error(
                            format,
                            &format!(
                                "Failed to write WASI CLI adapter '{}': {err}",
                                adapter_path.display()
                            ),
                            CliExitCode::UsageOrIoError,
                        );
                    }
                    let adapter_sha = wasma_compiler::sha256_hex(&composed);
                    built_components.push(BuiltComponentArtifact {
                        name: adapter_name,
                        source: format!("adapter:wasi-cli({}:{label})", comp.name),
                        artifact_path: adapter_path.display().to_string(),
                        size_bytes: composed.len(),
                        sha256: adapter_sha,
                        exported_functions: vec!["wasi:cli/run@0.2.0#run".to_string()],
                    });
                }
            }
        }
    }

    let integrity_path = out_dir.join(format!("{}.integrity.json", manifest.name));
    let integrity = ApplicationIntegrityManifest {
        schema_version: "1.0".to_string(),
        app_name: manifest.name.clone(),
        app_version: manifest.version.clone(),
        kind: manifest.kind.as_str().to_string(),
        entrypoint_component: manifest.entrypoint.component.clone(),
        resolved_world: manifest.resolved_world().map(ToOwned::to_owned),
        entrypoint_function: manifest.entrypoint.function.clone(),
        components: built_components,
    };

    let integrity_json = match serde_json::to_string_pretty(&integrity) {
        Ok(s) => s,
        Err(err) => {
            return emit_error(
                format,
                &format!("Failed to serialize integrity manifest: {err}"),
                CliExitCode::DomainFailure,
            );
        }
    };
    if let Err(err) = std::fs::write(&integrity_path, integrity_json) {
        return emit_error(
            format,
            &format!(
                "Failed to write integrity manifest '{}': {err}",
                integrity_path.display()
            ),
            CliExitCode::UsageOrIoError,
        );
    }

    let report = ApplicationBuildReport {
        success: true,
        app_name: integrity.app_name,
        app_version: integrity.app_version,
        kind: integrity.kind,
        resolved_world: integrity.resolved_world,
        integrity_manifest_path: Some(integrity_path.display().to_string()),
        components: integrity.components,
        diagnostics: Vec::new(),
        summary: "Application built and verified successfully".to_string(),
    };

    emit_result(
        format,
        &report,
        |r| {
            let mut out = format!(
                "Application build SUCCESSFUL: {} v{} ({})\nComponents: {}\nIntegrity:  {}",
                r.app_name,
                r.app_version,
                r.kind,
                r.components.len(),
                r.integrity_manifest_path.as_deref().unwrap_or("")
            );
            for c in &r.components {
                out.push_str(&format!(
                    "\n  - {} ({} bytes, sha256: {})",
                    c.name, c.size_bytes, c.sha256
                ));
            }
            out
        },
        CliExitCode::Success,
    )
}
