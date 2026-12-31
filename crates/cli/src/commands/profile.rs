//! `wasma profile` subcommand implementation (INI-017).
//!
//! Empirically profiles computational fuel consumption per exported function
//! across representative scenarios declared in a YAML acceptance suite, using
//! a fresh isolated Store per case (ADR-005) and an explicit fuel ceiling.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use serde::Serialize;
use wasma_runtime::testing::{ArgValue, parse_suite};
use wasma_runtime::{Engine, ExecutionLimits, RuntimeError, Val};

use crate::output::{
    CliDiagnostic, CliExitCode, ErrorCategory, OutputFormat, emit_diagnostic, emit_result,
};

/// Schema version for `wasma profile` structured output.
pub const PROFILE_SCHEMA_VERSION: &str = "1.0";

/// Default authorized fuel ceiling for profiling runs.
pub const DEFAULT_FUEL_CEILING: u64 = 1_000_000;

/// Default safety margin multiplier applied to max observed fuel.
pub const DEFAULT_SAFETY_MARGIN: f64 = 3.0;

const EMPIRICAL_DISCLAIMER: &str = "Empirical fuel measurements reflect observed suite cases only and do not constitute a formal worst-case upper bound. Fuel is not equivalent to wall-clock milliseconds, memory bytes, or monetary cost.";

/// Configuration options for `wasma profile`.
#[derive(Debug, Clone, Copy)]
pub struct ProfileOptions {
    pub fuel_ceiling: u64,
    pub safety_margin: f64,
    pub max_budget: Option<u64>,
}

impl Default for ProfileOptions {
    fn default() -> Self {
        Self {
            fuel_ceiling: DEFAULT_FUEL_CEILING,
            safety_margin: DEFAULT_SAFETY_MARGIN,
            max_budget: None,
        }
    }
}

/// Fuel profiling outcome for a single suite case.
#[derive(Debug, Serialize)]
pub struct CaseFuelProfile {
    pub case_id: String,
    pub function: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel_consumed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Aggregated fuel profile summary for a single exported function.
#[derive(Debug, Serialize)]
pub struct FunctionFuelSummary {
    pub function: String,
    pub cases_evaluated: usize,
    pub cases_succeeded: usize,
    pub fuel_exhausted_count: usize,
    pub min_fuel: u64,
    pub max_fuel: u64,
    pub avg_fuel: u64,
    pub recommended_budget: u64,
    pub exceeds_max_budget: bool,
}

/// Full report emitted by `wasma profile`.
#[derive(Debug, Serialize)]
pub struct ProfileReport {
    pub success: bool,
    pub schema_version: &'static str,
    pub component_path: String,
    pub suite_path: String,
    pub fuel_ceiling: u64,
    pub safety_margin: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_budget: Option<u64>,
    pub empirical_note: &'static str,
    pub functions: Vec<FunctionFuelSummary>,
    pub cases: Vec<CaseFuelProfile>,
}

/// Executes `wasma profile`.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn execute_profile(
    component_path: &Path,
    suite_path: &Path,
    opts: ProfileOptions,
    format: OutputFormat,
) -> CliExitCode {
    if opts.fuel_ceiling == 0 {
        let diag = CliDiagnostic::new(
            "profile",
            "E_INVALID_FUEL_CEILING",
            ErrorCategory::Validation,
            "Validation error: --fuel-ceiling must be greater than zero (unbounded profiling is not allowed)",
            CliExitCode::UsageOrIoError,
        );
        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
    }

    if !opts.safety_margin.is_finite() || opts.safety_margin < 1.0 {
        let diag = CliDiagnostic::new(
            "profile",
            "E_INVALID_SAFETY_MARGIN",
            ErrorCategory::Validation,
            "Validation error: --safety-margin must be a finite number >= 1.0",
            CliExitCode::UsageOrIoError,
        );
        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
    }

    if let Some(max_b) = opts.max_budget {
        if max_b == 0 {
            let diag = CliDiagnostic::new(
                "profile",
                "E_INVALID_MAX_BUDGET",
                ErrorCategory::Validation,
                "Validation error: --max-budget must be greater than zero",
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
    }

    if !component_path.exists() {
        let diag = CliDiagnostic::new(
            "profile",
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

    if !suite_path.exists() {
        let diag = CliDiagnostic::new(
            "profile",
            "E_SUITE_NOT_FOUND",
            ErrorCategory::Io,
            format!("Suite file does not exist: {}", suite_path.display()),
            CliExitCode::UsageOrIoError,
        )
        .with_artifact(suite_path.display().to_string());
        return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
    }

    let suite_str = match std::fs::read_to_string(suite_path) {
        Ok(s) => s,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "profile",
                "E_SUITE_READ_FAILED",
                ErrorCategory::Io,
                format!("Failed to read suite '{}': {err}", suite_path.display()),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
    };

    let suite = match parse_suite(&suite_str) {
        Ok(s) => s,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "profile",
                "E_SUITE_PARSE_FAILED",
                ErrorCategory::Validation,
                format!(
                    "Failed to parse YAML suite '{}': {err}",
                    suite_path.display()
                ),
                CliExitCode::UsageOrIoError,
            );
            return emit_diagnostic(format, &diag, CliExitCode::UsageOrIoError);
        }
    };

    let bytes = match std::fs::read(component_path) {
        Ok(b) => b,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "profile",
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

    let engine = match Engine::new() {
        Ok(e) => e,
        Err(err) => {
            let diag = CliDiagnostic::new(
                "profile",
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
                "profile",
                "E_COMPONENT_LOAD_FAILED",
                ErrorCategory::Runtime,
                format!(
                    "Failed to load component '{}': {err}",
                    component_path.display()
                ),
                CliExitCode::DomainFailure,
            )
            .with_artifact(component_path.display().to_string());
            return emit_diagnostic(format, &diag, CliExitCode::DomainFailure);
        }
    };

    let limits = ExecutionLimits::unmetered().with_fuel(opts.fuel_ceiling);

    let mut cases_out = Vec::with_capacity(suite.cases.len());
    let mut by_func: BTreeMap<String, Vec<Option<u64>>> = BTreeMap::new();
    let mut exhausted_by_func: BTreeMap<String, usize> = BTreeMap::new();
    let mut any_failure = false;

    for case in &suite.cases {
        let vals: Vec<Val> = case
            .args
            .iter()
            .map(|a| match a {
                ArgValue::Bool(b) => Val::Bool(*b),
                ArgValue::I32(i) => Val::S32(*i),
                ArgValue::String(s) => Val::String(s.clone()),
            })
            .collect();

        match component.invoke_with_limits(&case.function, &vals, &limits) {
            Ok(report) => {
                let consumed = report.fuel_consumed.unwrap_or(0);
                by_func
                    .entry(case.function.clone())
                    .or_default()
                    .push(Some(consumed));
                cases_out.push(CaseFuelProfile {
                    case_id: case.id.clone(),
                    function: case.function.clone(),
                    status: "ok".to_string(),
                    fuel_consumed: Some(consumed),
                    error: None,
                });
            }
            Err(RuntimeError::FuelExhausted { limit }) => {
                any_failure = true;
                by_func.entry(case.function.clone()).or_default().push(None);
                *exhausted_by_func.entry(case.function.clone()).or_insert(0) += 1;
                cases_out.push(CaseFuelProfile {
                    case_id: case.id.clone(),
                    function: case.function.clone(),
                    status: "fuel-exhausted".to_string(),
                    fuel_consumed: None,
                    error: Some(format!("Fuel exhausted at ceiling {limit} units")),
                });
            }
            Err(err) => {
                any_failure = true;
                by_func.entry(case.function.clone()).or_default().push(None);
                cases_out.push(CaseFuelProfile {
                    case_id: case.id.clone(),
                    function: case.function.clone(),
                    status: "error".to_string(),
                    fuel_consumed: None,
                    error: Some(err.to_string()),
                });
            }
        }
    }

    let mut functions_out = Vec::with_capacity(by_func.len());
    for (func_name, samples) in by_func {
        let cases_evaluated = samples.len();
        let ok_samples: Vec<u64> = samples.into_iter().flatten().collect();
        let cases_succeeded = ok_samples.len();
        let fuel_exhausted_count = exhausted_by_func.get(&func_name).copied().unwrap_or(0);

        let (min_fuel, max_fuel, avg_fuel) = if ok_samples.is_empty() {
            (0, 0, 0)
        } else {
            let min = ok_samples.iter().copied().min().unwrap_or(0);
            let max = ok_samples.iter().copied().max().unwrap_or(0);
            let sum: u128 = ok_samples.iter().map(|&v| u128::from(v)).sum();
            let avg = u64::try_from(sum / (ok_samples.len() as u128)).unwrap_or(u64::MAX);
            (min, max, avg)
        };

        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let recommended_budget = ((max_fuel as f64) * opts.safety_margin).ceil() as u64;
        let exceeds_max_budget = opts
            .max_budget
            .is_some_and(|limit| recommended_budget > limit);
        if exceeds_max_budget {
            any_failure = true;
        }

        functions_out.push(FunctionFuelSummary {
            function: func_name,
            cases_evaluated,
            cases_succeeded,
            fuel_exhausted_count,
            min_fuel,
            max_fuel,
            avg_fuel,
            recommended_budget,
            exceeds_max_budget,
        });
    }

    let report = ProfileReport {
        success: !any_failure,
        schema_version: PROFILE_SCHEMA_VERSION,
        component_path: component_path.display().to_string(),
        suite_path: suite_path.display().to_string(),
        fuel_ceiling: opts.fuel_ceiling,
        safety_margin: opts.safety_margin,
        max_budget: opts.max_budget,
        empirical_note: EMPIRICAL_DISCLAIMER,
        functions: functions_out,
        cases: cases_out,
    };

    let exit_code = if report.success {
        CliExitCode::Success
    } else {
        CliExitCode::DomainFailure
    };

    emit_result(format, &report, render_human, exit_code)
}

fn render_human(report: &ProfileReport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Fuel Profile Report");
    let _ = writeln!(out, "Component:     {}", report.component_path);
    let _ = writeln!(out, "Suite:         {}", report.suite_path);
    let _ = writeln!(out, "Fuel Ceiling:  {} units", report.fuel_ceiling);
    let _ = writeln!(out, "Safety Margin: {:.2}x", report.safety_margin);
    if let Some(max_b) = report.max_budget {
        let _ = writeln!(out, "Max Budget:    {max_b} units");
    }

    let _ = writeln!(out, "\nFunctions ({}):", report.functions.len());
    for f in &report.functions {
        let flag = if f.exceeds_max_budget {
            " [EXCEEDS MAX BUDGET]"
        } else if f.fuel_exhausted_count > 0 {
            " [FUEL EXHAUSTED]"
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "  - {} ({}/{} ok): min={} avg={} max={} -> recommended={} units{flag}",
            f.function,
            f.cases_succeeded,
            f.cases_evaluated,
            f.min_fuel,
            f.avg_fuel,
            f.max_fuel,
            f.recommended_budget
        );
    }

    let _ = writeln!(out, "\nNote: {}", report.empirical_note);
    out.trim_end().to_string()
}
