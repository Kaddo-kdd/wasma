//! `run` subcommand implementation.
//!
//! Executes an exported function on a loaded WASM component using the standalone runtime,
//! with support for offline SHA-256 integrity and Minisign (Ed25519) cryptographic signature
//! verification before component instantiation (INIT-06-04, AN-041, AN-042),
//! as well as configurable computational fuel and memory execution limits (AN-047).

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

use wasma_runtime::{
    ComponentInspection, Engine, ExecutionLimits, FunctionSignature, ParamDescriptor, RuntimeError,
    Val,
};

use crate::output::{CliExitCode, OutputFormat, emit_error, emit_result};

/// Execution output data model.
#[derive(Debug, Serialize)]
pub struct RunCommandOutput {
    pub success: bool,
    pub component_path: String,
    pub function_name: String,
    pub results: Vec<serde_json::Value>,
    pub results_formatted: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel_consumed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<VerificationSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Verification details included in the run command output.
#[derive(Debug, Serialize, Clone)]
pub struct VerificationSummary {
    pub integrity_verified: bool,
    pub computed_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_sha256: Option<String>,
    pub signature_verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature_path: Option<String>,
}

/// Options configuring load-time verification for `run`.
#[derive(Debug, Default, Clone)]
pub struct RunVerificationOptions<'a> {
    pub verify: bool,
    pub expected_sha256: Option<&'a str>,
    pub manifest_path: Option<&'a Path>,
    pub signature_path: Option<&'a Path>,
    pub public_key: Option<&'a str>,
}

/// Options configuring execution resource quotas and limits for `run`.
#[derive(Debug, Default, Clone, Copy)]
pub struct RunExecutionLimits {
    pub fuel: Option<u64>,
    pub max_memory_bytes: Option<usize>,
    pub max_table_elements: Option<u32>,
}

/// Computes the canonical lowercase SHA-256 hex digest for arbitrary bytes.
#[must_use]
pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

/// Loads a Minisign Ed25519 public key from a file path or direct base64 string.
pub fn load_minisign_public_key(
    key_str_or_path: &str,
) -> Result<minisign_verify::PublicKey, String> {
    let trimmed = key_str_or_path.trim();
    let path = Path::new(trimmed);
    let key_data = if path.exists() {
        std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read public key file {}: {e}", path.display()))?
    } else {
        trimmed.to_string()
    };

    // If key format contains comments (standard Minisign format), parse base64 line
    let base64_str = key_data
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("untrusted comment:"))
        .last()
        .unwrap_or(trimmed);

    minisign_verify::PublicKey::from_base64(base64_str)
        .map_err(|e| format!("Failed to decode Minisign public key: {e}"))
}

/// Loads a Minisign signature from a `.minisig` file.
pub fn load_minisign_signature(sig_path: &Path) -> Result<minisign_verify::Signature, String> {
    if !sig_path.exists() {
        return Err(format!(
            "Signature file does not exist: {}",
            sig_path.display()
        ));
    }
    minisign_verify::Signature::from_file(sig_path).map_err(|e| {
        format!(
            "Failed to parse Minisign signature from {}: {e}",
            sig_path.display()
        )
    })
}

/// Resolves the expected SHA-256 digest from explicit args, manifest, or adjacent files.
pub fn resolve_expected_sha256(
    component_path: &Path,
    explicit_expected: Option<&str>,
    manifest_path: Option<&Path>,
    auto_discover: bool,
) -> Result<Option<String>, String> {
    if let Some(explicit) = explicit_expected {
        return Ok(Some(explicit.trim().to_lowercase()));
    }

    let manifest_file_to_check = if let Some(m_path) = manifest_path {
        if !m_path.exists() {
            return Err(format!(
                "Manifest file does not exist: {}",
                m_path.display()
            ));
        }
        Some(m_path.to_path_buf())
    } else if auto_discover {
        let parent = component_path.parent().unwrap_or_else(|| Path::new("."));
        let candidate_manifest = parent.join("manifest.json");
        let candidate_sha = parent.join(format!(
            "{}.sha256",
            component_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        ));
        if candidate_manifest.exists() {
            Some(candidate_manifest)
        } else if candidate_sha.exists() {
            let content = std::fs::read_to_string(&candidate_sha)
                .map_err(|e| format!("Failed to read {}: {e}", candidate_sha.display()))?;
            let hash = content
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim()
                .to_lowercase();
            if !hash.is_empty() {
                return Ok(Some(hash));
            }
            None
        } else {
            None
        }
    } else {
        None
    };

    if let Some(m_file) = manifest_file_to_check {
        let content = std::fs::read_to_string(&m_file)
            .map_err(|e| format!("Failed to read manifest {}: {e}", m_file.display()))?;

        // Attempt JSON parsing
        if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&content) {
            let comp_name = component_path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let comp_stem = component_path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy();

            if let Some(artifacts) = json_val.get("artifacts").and_then(|a| a.as_array()) {
                for art in artifacts {
                    let wasm_file = art.get("wasm_file").and_then(|v| v.as_str()).unwrap_or("");
                    let comp_id = art
                        .get("component_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if wasm_file == comp_name.as_ref()
                        || comp_id == comp_stem.as_ref()
                        || artifacts.len() == 1
                    {
                        if let Some(sha) = art.get("sha256").and_then(|v| v.as_str()) {
                            return Ok(Some(sha.trim().to_lowercase()));
                        }
                    }
                }
            }
            if let Some(sha) = json_val.get("sha256").and_then(|v| v.as_str()) {
                return Ok(Some(sha.trim().to_lowercase()));
            }
        }

        // Attempt SHA256SUMS line parsing: "<hash>  <filename>"
        let comp_name = component_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                let hash = parts[0];
                let file = parts[1].trim_start_matches('*');
                if file == comp_name.as_ref() || file.ends_with(comp_name.as_ref()) {
                    return Ok(Some(hash.trim().to_lowercase()));
                }
            }
        }
    }

    Ok(None)
}

/// Resolves the signature file path from explicit args or adjacent convention.
#[must_use]
pub fn resolve_signature_path(
    component_path: &Path,
    explicit_sig_path: Option<&Path>,
    auto_discover: bool,
) -> Option<PathBuf> {
    if let Some(explicit) = explicit_sig_path {
        return Some(explicit.to_path_buf());
    }

    if auto_discover {
        let adjacent_sig = PathBuf::from(format!("{}.minisig", component_path.display()));
        if adjacent_sig.exists() {
            return Some(adjacent_sig);
        }
    }

    None
}

/// Resolves a requested function name against the component's inspected contract.
fn resolve_function_signature<'a>(
    inspection: &'a ComponentInspection,
    requested: &str,
) -> Result<Option<&'a FunctionSignature>, String> {
    if let Some(exact) = inspection
        .functions
        .iter()
        .find(|f| f.full_name == requested)
    {
        return Ok(Some(exact));
    }

    let kebab = requested.replace('_', "-");
    let legacy_candidates = [
        format!("ops#{requested}"),
        format!("an:synthesized/ops@0.1.0#{requested}"),
        format!("ops#{kebab}"),
        format!("an:synthesized/ops@0.1.0#{kebab}"),
    ];
    for candidate in &legacy_candidates {
        if let Some(found) = inspection
            .functions
            .iter()
            .find(|f| f.full_name == *candidate)
        {
            return Ok(Some(found));
        }
    }

    let local_matches: Vec<&FunctionSignature> = inspection
        .functions
        .iter()
        .filter(|f| f.name == requested || f.name == kebab)
        .collect();

    match local_matches.len() {
        0 => Ok(None),
        1 => Ok(Some(local_matches[0])),
        _ => {
            let names: Vec<&str> = local_matches.iter().map(|f| f.full_name.as_str()).collect();
            Err(format!(
                "Ambiguous function name '{requested}'. Specify one of: {}",
                names.join(", ")
            ))
        }
    }
}

/// Parses a single positional CLI argument strictly according to the declared parameter type.
fn parse_positional_for_type(
    func_name: &str,
    index: usize,
    param: &ParamDescriptor,
    raw: &str,
) -> Result<Val, String> {
    let ty = param.type_name.as_str();
    let mismatch = |reason: &str| {
        format!(
            "Invalid argument #{index} ('{}') for function '{func_name}': expected type '{ty}', got '{raw}' ({reason})",
            param.name
        )
    };

    match ty {
        "bool" => raw
            .parse::<bool>()
            .map(Val::Bool)
            .map_err(|_| mismatch("expected 'true' or 'false'")),
        "s8" => raw
            .parse::<i8>()
            .map(Val::S8)
            .map_err(|e| mismatch(&e.to_string())),
        "u8" => raw
            .parse::<u8>()
            .map(Val::U8)
            .map_err(|e| mismatch(&e.to_string())),
        "s16" => raw
            .parse::<i16>()
            .map(Val::S16)
            .map_err(|e| mismatch(&e.to_string())),
        "u16" => raw
            .parse::<u16>()
            .map(Val::U16)
            .map_err(|e| mismatch(&e.to_string())),
        "s32" => raw
            .parse::<i32>()
            .map(Val::S32)
            .map_err(|e| mismatch(&e.to_string())),
        "i32" => {
            if let Ok(b) = raw.parse::<bool>() {
                Ok(Val::Bool(b))
            } else {
                raw.parse::<i32>()
                    .map(Val::S32)
                    .map_err(|e| mismatch(&e.to_string()))
            }
        }
        "u32" => raw
            .parse::<u32>()
            .map(Val::U32)
            .map_err(|e| mismatch(&e.to_string())),
        "s64" | "i64" => raw
            .parse::<i64>()
            .map(Val::S64)
            .map_err(|e| mismatch(&e.to_string())),
        "u64" => raw
            .parse::<u64>()
            .map(Val::U64)
            .map_err(|e| mismatch(&e.to_string())),
        "f32" => {
            let v = raw.parse::<f32>().map_err(|e| mismatch(&e.to_string()))?;
            if !v.is_finite() {
                return Err(mismatch("non-finite float"));
            }
            Ok(Val::Float32(v))
        }
        "f64" => {
            let v = raw.parse::<f64>().map_err(|e| mismatch(&e.to_string()))?;
            if !v.is_finite() {
                return Err(mismatch("non-finite float"));
            }
            Ok(Val::Float64(v))
        }
        "char" => {
            let mut chars = raw.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Ok(Val::Char(c)),
                _ => Err(mismatch("expected a single Unicode character")),
            }
        }
        "string" => Ok(Val::String(raw.to_string())),
        other => Err(format!(
            "Unsupported CLI argument type '{other}' for parameter #{} ('{}') of function '{func_name}'",
            index, param.name
        )),
    }
}

/// Parses a single JSON value strictly according to the declared parameter type.
fn parse_json_value_for_type(
    func_name: &str,
    index: usize,
    param: &ParamDescriptor,
    value: &serde_json::Value,
) -> Result<Val, String> {
    let ty = param.type_name.as_str();
    let mismatch = |reason: &str| {
        format!(
            "Invalid JSON argument #{index} ('{}') for function '{func_name}': expected type '{ty}', got {value} ({reason})",
            param.name
        )
    };

    match ty {
        "bool" => value
            .as_bool()
            .map(Val::Bool)
            .ok_or_else(|| mismatch("expected JSON boolean")),
        "s8" => value
            .as_i64()
            .and_then(|n| i8::try_from(n).ok())
            .map(Val::S8)
            .ok_or_else(|| mismatch("expected integer in i8 range")),
        "u8" => value
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .map(Val::U8)
            .ok_or_else(|| mismatch("expected integer in u8 range")),
        "s16" => value
            .as_i64()
            .and_then(|n| i16::try_from(n).ok())
            .map(Val::S16)
            .ok_or_else(|| mismatch("expected integer in i16 range")),
        "u16" => value
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .map(Val::U16)
            .ok_or_else(|| mismatch("expected integer in u16 range")),
        "s32" => value
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .map(Val::S32)
            .ok_or_else(|| mismatch("expected integer in i32 range")),
        "i32" => {
            if let Some(b) = value.as_bool() {
                Ok(Val::Bool(b))
            } else {
                value
                    .as_i64()
                    .and_then(|n| i32::try_from(n).ok())
                    .map(Val::S32)
                    .ok_or_else(|| mismatch("expected integer in i32 range or boolean"))
            }
        }
        "u32" => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .map(Val::U32)
            .ok_or_else(|| mismatch("expected integer in u32 range")),
        "s64" | "i64" => value
            .as_i64()
            .map(Val::S64)
            .ok_or_else(|| mismatch("expected integer in i64 range")),
        "u64" => value
            .as_u64()
            .map(Val::U64)
            .ok_or_else(|| mismatch("expected integer in u64 range")),
        "f32" => {
            let n = value
                .as_f64()
                .ok_or_else(|| mismatch("expected JSON number"))?;
            #[allow(clippy::cast_possible_truncation)]
            let f = n as f32;
            if !f.is_finite() {
                return Err(mismatch("non-finite f32"));
            }
            Ok(Val::Float32(f))
        }
        "f64" => {
            let f = value
                .as_f64()
                .ok_or_else(|| mismatch("expected JSON number"))?;
            if !f.is_finite() {
                return Err(mismatch("non-finite f64"));
            }
            Ok(Val::Float64(f))
        }
        "char" => {
            let s = value
                .as_str()
                .ok_or_else(|| mismatch("expected single-character JSON string"))?;
            let mut chars = s.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Ok(Val::Char(c)),
                _ => Err(mismatch("expected a single Unicode character")),
            }
        }
        "string" => value
            .as_str()
            .map(|s| Val::String(s.to_string()))
            .ok_or_else(|| mismatch("expected JSON string")),
        other => Err(format!(
            "Unsupported JSON argument type '{other}' for parameter #{index} ('{}') of function '{func_name}'",
            param.name
        )),
    }
}

/// Parses either positional CLI arguments or `--args-json` against the resolved function contract.
fn parse_args_for_signature(
    sig: &FunctionSignature,
    raw_args: &[String],
    args_json: Option<&str>,
) -> Result<Vec<Val>, String> {
    if let Some(json_str) = args_json {
        let parsed: serde_json::Value = serde_json::from_str(json_str)
            .map_err(|e| format!("Invalid --args-json payload: {e}"))?;

        match parsed {
            serde_json::Value::Array(items) => {
                if items.len() != sig.params.len() {
                    return Err(format!(
                        "Arity mismatch for function '{}': expected {} argument(s), got {}",
                        sig.full_name,
                        sig.params.len(),
                        items.len()
                    ));
                }
                sig.params
                    .iter()
                    .zip(items.iter())
                    .enumerate()
                    .map(|(idx, (param, val))| {
                        parse_json_value_for_type(&sig.full_name, idx, param, val)
                    })
                    .collect()
            }
            serde_json::Value::Object(map) => {
                // Reject unknown parameter keys explicitly.
                for key in map.keys() {
                    let key_kebab = key.replace('_', "-");
                    let known = sig
                        .params
                        .iter()
                        .any(|p| p.name == *key || p.name == key_kebab);
                    if !known {
                        let expected_names: Vec<&str> =
                            sig.params.iter().map(|p| p.name.as_str()).collect();
                        return Err(format!(
                            "Unknown parameter '{key}' in --args-json for function '{}'. Expected parameters: [{}]",
                            sig.full_name,
                            expected_names.join(", ")
                        ));
                    }
                }

                let mut values = Vec::with_capacity(sig.params.len());
                for (idx, param) in sig.params.iter().enumerate() {
                    let snake = param.name.replace('-', "_");
                    let val = map.get(&param.name).or_else(|| map.get(&snake)).ok_or_else(|| {
                        format!(
                            "Missing required parameter '{}' (type '{}') in --args-json for function '{}'",
                            param.name, param.type_name, sig.full_name
                        )
                    })?;
                    values.push(parse_json_value_for_type(&sig.full_name, idx, param, val)?);
                }
                Ok(values)
            }
            _ => Err(
                "Invalid --args-json payload: expected a JSON array [...] or parameter object {...}"
                    .to_string(),
            ),
        }
    } else {
        if raw_args.len() != sig.params.len() {
            return Err(format!(
                "Arity mismatch for function '{}': expected {} argument(s), got {}",
                sig.full_name,
                sig.params.len(),
                raw_args.len()
            ));
        }
        sig.params
            .iter()
            .zip(raw_args.iter())
            .enumerate()
            .map(|(idx, (param, raw))| parse_positional_for_type(&sig.full_name, idx, param, raw))
            .collect()
    }
}

/// Converts a [`Val`] to a JSON-compatible [`serde_json::Value`].
fn val_to_json(val: &Val) -> serde_json::Value {
    match val {
        Val::Bool(b) => serde_json::Value::Bool(*b),
        Val::S8(n) => serde_json::json!(*n),
        Val::U8(n) => serde_json::json!(*n),
        Val::S16(n) => serde_json::json!(*n),
        Val::U16(n) => serde_json::json!(*n),
        Val::S32(n) => serde_json::json!(*n),
        Val::U32(n) => serde_json::json!(*n),
        Val::S64(n) => serde_json::json!(*n),
        Val::U64(n) => serde_json::json!(*n),
        Val::Float32(f) => serde_json::json!(*f),
        Val::Float64(f) => serde_json::json!(*f),
        Val::Char(c) => serde_json::Value::String(c.to_string()),
        Val::String(s) => serde_json::Value::String(s.clone()),
        Val::List(list) => {
            let items: Vec<serde_json::Value> = list.iter().map(val_to_json).collect();
            serde_json::Value::Array(items)
        }
        Val::Record(fields) => {
            let mut map = serde_json::Map::new();
            for (name, v) in fields {
                map.insert(name.clone(), val_to_json(v));
            }
            serde_json::Value::Object(map)
        }
        Val::Option(opt) => match opt {
            Some(v) => val_to_json(v),
            None => serde_json::Value::Null,
        },
        Val::Result(Ok(opt)) => {
            let inner = opt.as_deref().map_or(serde_json::Value::Null, val_to_json);
            serde_json::json!({ "ok": inner })
        }
        Val::Result(Err(opt)) => {
            let inner = opt.as_deref().map_or(serde_json::Value::Null, val_to_json);
            serde_json::json!({ "err": inner })
        }
        _ => serde_json::Value::String(format!("{val:?}")),
    }
}

/// Executes the `run` command with optional verification and execution limits.
#[must_use]
pub fn execute_run(
    component_path: &Path,
    function_name: &str,
    args: &[String],
    verify_opts: &RunVerificationOptions<'_>,
    limits_opts: &RunExecutionLimits,
    format: OutputFormat,
) -> CliExitCode {
    execute_run_with_options(
        component_path,
        function_name,
        args,
        None,
        verify_opts,
        limits_opts,
        format,
    )
}

/// Executes the `run` command with optional structured JSON arguments, verification, and limits.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn execute_run_with_options(
    component_path: &Path,
    function_name: &str,
    args: &[String],
    args_json: Option<&str>,
    verify_opts: &RunVerificationOptions<'_>,
    limits_opts: &RunExecutionLimits,
    format: OutputFormat,
) -> CliExitCode {
    if args_json.is_some() && !args.is_empty() {
        return emit_error(
            format,
            "Validation error: cannot combine positional arguments with --args-json",
            CliExitCode::UsageOrIoError,
        );
    }

    if !component_path.exists() {
        return emit_error(
            format,
            &format!(
                "Component file does not exist: {}",
                component_path.display()
            ),
            CliExitCode::UsageOrIoError,
        );
    }

    // Pre-execution validation of limit options (AN-047)
    if let Some(fuel) = limits_opts.fuel {
        if fuel == 0 {
            return emit_error(
                format,
                "Validation error: --fuel must be greater than zero",
                CliExitCode::UsageOrIoError,
            );
        }
    }

    if let Some(mem) = limits_opts.max_memory_bytes {
        if mem == 0 {
            return emit_error(
                format,
                "Validation error: --max-memory-bytes must be greater than zero",
                CliExitCode::UsageOrIoError,
            );
        }
    }

    if let Some(tables) = limits_opts.max_table_elements {
        if tables == 0 {
            return emit_error(
                format,
                "Validation error: --max-table-elements must be greater than zero",
                CliExitCode::UsageOrIoError,
            );
        }
    }

    let component_bytes = match std::fs::read(component_path) {
        Ok(b) => b,
        Err(err) => {
            return emit_error(
                format,
                &format!(
                    "Failed to read component file {}: {err}",
                    component_path.display()
                ),
                CliExitCode::UsageOrIoError,
            );
        }
    };

    // Pre-execution verification (AN-041 & AN-042)
    let is_verifying = verify_opts.verify
        || verify_opts.expected_sha256.is_some()
        || verify_opts.manifest_path.is_some()
        || verify_opts.signature_path.is_some()
        || verify_opts.public_key.is_some();

    let mut verification_summary: Option<VerificationSummary> = None;

    if is_verifying {
        let computed_sha = compute_sha256_hex(&component_bytes);

        // Resolve expected SHA-256
        let expected_sha = match resolve_expected_sha256(
            component_path,
            verify_opts.expected_sha256,
            verify_opts.manifest_path,
            verify_opts.verify,
        ) {
            Ok(s) => s,
            Err(err) => {
                return emit_error(
                    format,
                    &format!("Integrity verification error: {err}"),
                    CliExitCode::DomainFailure,
                );
            }
        };

        let mut integrity_ok = false;
        if let Some(ref expected) = expected_sha {
            if computed_sha != *expected {
                return emit_error(
                    format,
                    &format!(
                        "Integrity verification FAILED for component {}: computed SHA-256 ({computed_sha}) does not match expected ({expected})",
                        component_path.display()
                    ),
                    CliExitCode::DomainFailure,
                );
            }
            integrity_ok = true;
        }

        // Cryptographic signature check (AN-042)
        let mut signature_ok = false;
        let mut resolved_sig_path = None;

        if let Some(key_str) = verify_opts.public_key {
            let public_key = match load_minisign_public_key(key_str) {
                Ok(pk) => pk,
                Err(err) => {
                    return emit_error(
                        format,
                        &format!("Public key error: {err}"),
                        CliExitCode::DomainFailure,
                    );
                }
            };

            let Some(sig_file_path) = resolve_signature_path(
                component_path,
                verify_opts.signature_path,
                verify_opts.verify,
            ) else {
                return emit_error(
                    format,
                    &format!(
                        "Signature file not found: expected Minisign signature for {}",
                        component_path.display()
                    ),
                    CliExitCode::DomainFailure,
                );
            };

            if !sig_file_path.exists() {
                return emit_error(
                    format,
                    &format!(
                        "Signature file not found: expected Minisign signature at {}",
                        sig_file_path.display()
                    ),
                    CliExitCode::DomainFailure,
                );
            }

            let signature = match load_minisign_signature(&sig_file_path) {
                Ok(s) => s,
                Err(err) => {
                    return emit_error(
                        format,
                        &format!("Signature read error: {err}"),
                        CliExitCode::DomainFailure,
                    );
                }
            };

            if let Err(err) = public_key.verify(&component_bytes, &signature, false) {
                return emit_error(
                    format,
                    &format!(
                        "Cryptographic signature verification FAILED for component {}: {err}",
                        component_path.display()
                    ),
                    CliExitCode::DomainFailure,
                );
            }

            signature_ok = true;
            resolved_sig_path = Some(sig_file_path.display().to_string());
        } else if expected_sha.is_none() && verify_opts.verify {
            return emit_error(
                format,
                &format!(
                    "Verification FAILED: --verify was requested, but no expected hash (--expected-sha256/--manifest), signature (--signature), or public key (--public-key) was provided, and no adjacent manifest or signature file could be found for {}",
                    component_path.display()
                ),
                CliExitCode::DomainFailure,
            );
        }

        verification_summary = Some(VerificationSummary {
            integrity_verified: integrity_ok,
            computed_sha256: computed_sha,
            expected_sha256: expected_sha,
            signature_verified: signature_ok,
            signature_path: resolved_sig_path,
        });
    }

    let engine = match Engine::new() {
        Ok(e) => e,
        Err(err) => {
            return emit_error(
                format,
                &format!("Failed to initialize runtime engine: {err}"),
                CliExitCode::DomainFailure,
            );
        }
    };

    let component = match engine.load_component(&component_bytes) {
        Ok(c) => c,
        Err(err) => {
            return emit_error(
                format,
                &format!("Failed to load component: {err}"),
                CliExitCode::DomainFailure,
            );
        }
    };

    // Construct execution limits (AN-047)
    let mut limits = ExecutionLimits::unmetered();
    if let Some(fuel) = limits_opts.fuel {
        limits = limits.with_fuel(fuel);
    }
    if let Some(mem) = limits_opts.max_memory_bytes {
        limits = limits.with_max_memory_bytes(mem);
    }
    if let Some(tables) = limits_opts.max_table_elements {
        let mut il = limits.instance_limits.unwrap_or_default();
        il.max_table_elements = tables;
        limits = limits.with_instance_limits(il);
    }

    let inspection = component.inspect();
    let resolved_sig = match resolve_function_signature(&inspection, function_name) {
        Ok(Some(sig)) => sig,
        Ok(None) => {
            let available: Vec<&str> = inspection
                .functions
                .iter()
                .map(|f| f.full_name.as_str())
                .collect();
            let hint = if available.is_empty() {
                String::new()
            } else {
                format!(" (available: {})", available.join(", "))
            };
            let err_msg = format!("Function not found: '{function_name}'{hint}");
            let out = RunCommandOutput {
                success: false,
                component_path: component_path.display().to_string(),
                function_name: function_name.to_string(),
                results: Vec::new(),
                results_formatted: Vec::new(),
                fuel_consumed: None,
                verification: verification_summary,
                error: Some(err_msg),
            };
            return emit_result(
                format,
                &out,
                |o| {
                    format!(
                        "Execution FAILED: Function '{}' error: {}",
                        o.function_name,
                        o.error.as_deref().unwrap_or("")
                    )
                },
                CliExitCode::DomainFailure,
            );
        }
        Err(err_msg) => {
            return emit_error(format, &err_msg, CliExitCode::UsageOrIoError);
        }
    };

    let parsed_args = match parse_args_for_signature(resolved_sig, args, args_json) {
        Ok(vals) => vals,
        Err(err_msg) => {
            return emit_error(format, &err_msg, CliExitCode::UsageOrIoError);
        }
    };

    let invoke_result =
        component.invoke_with_limits(&resolved_sig.full_name, &parsed_args, &limits);

    match invoke_result {
        Ok(report) => {
            let results_json: Vec<serde_json::Value> =
                report.values.iter().map(val_to_json).collect();
            let results_formatted: Vec<String> =
                report.values.iter().map(|v| format!("{v:?}")).collect();

            let out = RunCommandOutput {
                success: true,
                component_path: component_path.display().to_string(),
                function_name: function_name.to_string(),
                results: results_json,
                results_formatted,
                fuel_consumed: report.fuel_consumed,
                verification: verification_summary,
                error: None,
            };

            emit_result(
                format,
                &out,
                |o| {
                    let mut s = String::new();
                    if let Some(ref v) = o.verification {
                        if v.integrity_verified {
                            s.push_str(&format!(
                                "[VERIFIED] SHA-256 integrity check passed ({})\n",
                                v.computed_sha256
                            ));
                        }
                        if v.signature_verified {
                            s.push_str(&format!(
                                "[VERIFIED] Cryptographic signature check passed ({})\n",
                                v.signature_path.as_deref().unwrap_or("signature")
                            ));
                        }
                    }
                    if o.results_formatted.is_empty() {
                        s.push_str(&format!(
                            "Function '{}' executed successfully (no return value)",
                            o.function_name
                        ));
                    } else {
                        s.push_str(&format!(
                            "Function '{}' returned {} value(s):\n",
                            o.function_name,
                            o.results_formatted.len()
                        ));
                        for (i, res) in o.results_formatted.iter().enumerate() {
                            s.push_str(&format!("  [{i}]: {res}\n"));
                        }
                    }
                    if let Some(fuel) = o.fuel_consumed {
                        s.push_str(&format!("\nFuel consumed: {fuel} units"));
                    }
                    s.trim_end().to_string()
                },
                CliExitCode::Success,
            )
        }
        Err(err) => {
            let err_msg = match &err {
                RuntimeError::FuelExhausted { limit } => {
                    format!(
                        "Execution failed: Computational fuel exhausted (budget: {limit} units)"
                    )
                }
                RuntimeError::MemoryLimitExceeded {
                    requested_bytes,
                    max_bytes,
                } => {
                    format!(
                        "Execution failed: Memory limit exceeded (requested: {requested_bytes} bytes, limit: {max_bytes} bytes)"
                    )
                }
                _ => err.to_string(),
            };

            let out = RunCommandOutput {
                success: false,
                component_path: component_path.display().to_string(),
                function_name: function_name.to_string(),
                results: Vec::new(),
                results_formatted: Vec::new(),
                fuel_consumed: None,
                verification: verification_summary,
                error: Some(err_msg),
            };

            emit_result(
                format,
                &out,
                |o| {
                    format!(
                        "Execution FAILED: Function '{}' error: {}",
                        o.function_name,
                        o.error.as_deref().unwrap_or("")
                    )
                },
                CliExitCode::DomainFailure,
            )
        }
    }
}
