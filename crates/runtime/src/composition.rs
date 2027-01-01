//! Multi-component application composition, contract compatibility verification,
//! controlled component replacement, and per-component observability
//! (`PLAN-003` / `EP-020` / `INI-044`, `INI-045`, `INI-046` / `ADR-018`).

use std::collections::BTreeMap;

use serde::Serialize;
use sha2::{Digest, Sha256};
use wasmtime::component::Val;

use crate::capabilities::CapabilityUsageReport;
use crate::engine::{Component, Engine};
use crate::inspect::FunctionSignature;
use crate::limits::ExecutionLimits;

/// Error taxonomy for component composition and contract verification.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CompositionError {
    /// Target component name is not registered in the composed application.
    #[error("component '{0}' not found in composed application")]
    ComponentNotFound(String),
    /// A replacement or dependency component violates the required WIT function contract.
    #[error("contract incompatibility on component '{component}': {reason}")]
    IncompatibleContract { component: String, reason: String },
    /// Component failed to load as a valid WebAssembly artifact.
    #[error("failed to load component '{component}': {message}")]
    LoadFailed { component: String, message: String },
    /// Execution failed at a specific pipeline step with component/function attribution.
    #[error("execution failed in component '{component}' function '{function}': {message}")]
    ExecutionFailed {
        component: String,
        function: String,
        message: String,
    },
}

/// Per-component execution trace with fuel attribution (`INI-046`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentExecutionTrace {
    pub component: String,
    pub function: String,
    pub sha256: String,
    pub fuel_consumed: Option<u64>,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Structured end-to-end execution report for a composed application (`INI-046`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApplicationExecutionReport {
    pub correlation_id: String,
    pub app_name: String,
    pub success: bool,
    pub total_fuel_consumed: u64,
    pub steps: Vec<ComponentExecutionTrace>,
    pub capability_usage: CapabilityUsageReport,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_component: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

struct RegisteredComponent {
    component: Component,
    sha256: String,
    signatures: Vec<FunctionSignature>,
}

/// Single step in a multi-component execution pipeline.
#[derive(Debug, Clone)]
pub struct PipelineStep {
    pub component: String,
    pub function: String,
    /// Explicit arguments; when empty, uses the output values of the previous step.
    pub args: Option<Vec<Val>>,
}

/// Composed multi-component application with contract verification and per-component observability.
pub struct ComposedApplication {
    app_name: String,
    engine: Engine,
    components: BTreeMap<String, RegisteredComponent>,
}

impl ComposedApplication {
    /// Creates a new composed application backed by a shared [`Engine`].
    ///
    /// # Errors
    ///
    /// Returns [`CompositionError::LoadFailed`] if the Wasmtime engine fails to initialize.
    pub fn new(app_name: impl Into<String>) -> Result<Self, CompositionError> {
        let app_name = app_name.into();
        let engine = Engine::new().map_err(|e| CompositionError::LoadFailed {
            component: app_name.clone(),
            message: e.to_string(),
        })?;
        Ok(Self {
            app_name,
            engine,
            components: BTreeMap::new(),
        })
    }

    /// Registers a compiled `.wasm` component under `name`, capturing its SHA-256 and signatures.
    ///
    /// # Errors
    ///
    /// Returns [`CompositionError::LoadFailed`] if `wasm_bytes` is not a valid artifact.
    pub fn register_component(
        &mut self,
        name: impl Into<String>,
        wasm_bytes: &[u8],
    ) -> Result<String, CompositionError> {
        let name = name.into();
        let component =
            self.engine
                .load_component(wasm_bytes)
                .map_err(|e| CompositionError::LoadFailed {
                    component: name.clone(),
                    message: e.to_string(),
                })?;
        let sha256 = sha256_hex(wasm_bytes);
        let signatures = component.inspect().functions;
        self.components.insert(
            name,
            RegisteredComponent {
                component,
                sha256: sha256.clone(),
                signatures,
            },
        );
        Ok(sha256)
    }

    /// Replaces an existing component **only if** the replacement preserves every exported
    /// function signature of the previous component (exact parameter and result types).
    ///
    /// # Errors
    ///
    /// Returns [`CompositionError::ComponentNotFound`] or [`CompositionError::IncompatibleContract`].
    pub fn replace_component(
        &mut self,
        name: &str,
        new_wasm_bytes: &[u8],
    ) -> Result<String, CompositionError> {
        let existing = self
            .components
            .get(name)
            .ok_or_else(|| CompositionError::ComponentNotFound(name.to_string()))?;

        let candidate = self.engine.load_component(new_wasm_bytes).map_err(|e| {
            CompositionError::LoadFailed {
                component: name.to_string(),
                message: e.to_string(),
            }
        })?;
        let candidate_sigs = candidate.inspect().functions;

        for req_sig in &existing.signatures {
            let matched = candidate_sigs.iter().find(|c| {
                (c.full_name == req_sig.full_name || c.name == req_sig.name)
                    && c.params.len() == req_sig.params.len()
                    && c.params
                        .iter()
                        .zip(req_sig.params.iter())
                        .all(|(a, b)| a.type_name == b.type_name)
                    && c.results == req_sig.results
            });
            if matched.is_none() {
                return Err(CompositionError::IncompatibleContract {
                    component: name.to_string(),
                    reason: format!(
                        "replacement is missing compatible signature for exported function '{}'",
                        req_sig.full_name
                    ),
                });
            }
        }

        let sha256 = sha256_hex(new_wasm_bytes);
        self.components.insert(
            name.to_string(),
            RegisteredComponent {
                component: candidate,
                sha256: sha256.clone(),
                signatures: candidate_sigs,
            },
        );
        Ok(sha256)
    }

    /// Executes a multi-component pipeline where each step runs in an isolated ephemeral `Store`
    /// and returns the final values alongside a structured [`ApplicationExecutionReport`].
    ///
    /// # Errors
    ///
    /// Returns `(CompositionError, ApplicationExecutionReport)` with exact component/function
    /// error attribution if any step fails.
    #[allow(clippy::result_large_err)]
    pub fn invoke_pipeline(
        &self,
        correlation_id: impl Into<String>,
        steps: &[PipelineStep],
        limits: &ExecutionLimits,
        capability_usage: CapabilityUsageReport,
    ) -> Result<
        (Vec<Val>, ApplicationExecutionReport),
        (CompositionError, ApplicationExecutionReport),
    > {
        let correlation_id = correlation_id.into();
        let mut traces = Vec::with_capacity(steps.len());
        let mut total_fuel: u64 = 0;
        let mut current_vals: Vec<Val> = Vec::new();

        for step in steps {
            let Some(reg) = self.components.get(&step.component) else {
                let err = CompositionError::ComponentNotFound(step.component.clone());
                let report = ApplicationExecutionReport {
                    correlation_id,
                    app_name: self.app_name.clone(),
                    success: false,
                    total_fuel_consumed: total_fuel,
                    steps: traces,
                    capability_usage,
                    error_component: Some(step.component.clone()),
                    error_message: Some(err.to_string()),
                };
                return Err((err, report));
            };

            let call_args = step.args.as_deref().unwrap_or(&current_vals);
            let target_fn = reg
                .signatures
                .iter()
                .find(|f| f.full_name == step.function || f.name == step.function)
                .map_or(step.function.as_str(), |f| f.full_name.as_str());

            match reg
                .component
                .invoke_with_limits(target_fn, call_args, limits)
            {
                Ok(inv) => {
                    total_fuel = total_fuel.saturating_add(inv.fuel_consumed.unwrap_or(0));
                    traces.push(ComponentExecutionTrace {
                        component: step.component.clone(),
                        function: target_fn.to_string(),
                        sha256: reg.sha256.clone(),
                        fuel_consumed: inv.fuel_consumed,
                        success: true,
                        error: None,
                    });
                    current_vals = inv.values;
                }
                Err(runtime_err) => {
                    let msg = runtime_err.to_string();
                    traces.push(ComponentExecutionTrace {
                        component: step.component.clone(),
                        function: target_fn.to_string(),
                        sha256: reg.sha256.clone(),
                        fuel_consumed: None,
                        success: false,
                        error: Some(msg.clone()),
                    });
                    let err = CompositionError::ExecutionFailed {
                        component: step.component.clone(),
                        function: target_fn.to_string(),
                        message: msg.clone(),
                    };
                    let report = ApplicationExecutionReport {
                        correlation_id,
                        app_name: self.app_name.clone(),
                        success: false,
                        total_fuel_consumed: total_fuel,
                        steps: traces,
                        capability_usage,
                        error_component: Some(step.component.clone()),
                        error_message: Some(msg),
                    };
                    return Err((err, report));
                }
            }
        }

        let report = ApplicationExecutionReport {
            correlation_id,
            app_name: self.app_name.clone(),
            success: true,
            total_fuel_consumed: total_fuel,
            steps: traces,
            capability_usage,
            error_component: None,
            error_message: None,
        };
        Ok((current_vals, report))
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}
