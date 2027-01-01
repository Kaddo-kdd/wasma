//! Extensible host capability providers, external resource budgets, and deterministic mocks
//! (`PLAN-003` / `EP-017` / `INI-034`, `INI-035`, `INI-036` / `ADR-015`).
//!
//! # Security & resource invariants
//!
//! - **Deny-by-default (`ADR-004`):** every capability call is checked against the effective
//!   [`HostPolicy`] (`Requested ∩ Granted`) **before** reaching any provider.
//! - **Dual budgets (`ADR-013`, `ADR-015`):** external capability quotas (calls, bytes,
//!   wall-clock timeout, open handles, concurrency) are enforced independently of WASM fuel.
//! - **Deterministic testing (`INI-036`):** [`MockCapabilityProvider`] enables offline
//!   simulation of external responses, failure injection, and call assertions.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::app_manifest::ApplicationLimits;
use crate::policy::HostPolicy;

/// A single request directed to a host capability provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityRequest {
    /// Canonical WIT interface identifier (e.g. `"wasi:http/outgoing-handler@0.2.0"`).
    pub interface: String,
    /// Operation name within the interface (e.g. `"handle"`).
    pub operation: String,
    /// Serialized request payload bytes.
    pub payload: Vec<u8>,
}

impl CapabilityRequest {
    /// Creates a new capability request.
    #[must_use]
    pub fn new(
        interface: impl Into<String>,
        operation: impl Into<String>,
        payload: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            interface: interface.into(),
            operation: operation.into(),
            payload: payload.into(),
        }
    }
}

/// Response returned by a host capability provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityResponse {
    /// Serialized response payload bytes.
    pub payload: Vec<u8>,
}

impl CapabilityResponse {
    /// Creates a new capability response.
    #[must_use]
    pub fn new(payload: impl Into<Vec<u8>>) -> Self {
        Self {
            payload: payload.into(),
        }
    }
}

/// Typed error taxonomy for capability resolution, resource budgets, and provider failures.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CapabilityError {
    /// Capability was not permitted by the effective `Requested ∩ Granted` policy.
    #[error("capability denied by policy: '{interface}#{operation}'")]
    Denied {
        interface: String,
        operation: String,
    },
    /// No provider was registered for the authorized WIT interface.
    #[error("no capability provider registered for interface '{interface}'")]
    ProviderNotFound { interface: String },
    /// Maximum external call quota was exceeded.
    #[error("external call quota exceeded (max {max_calls} calls)")]
    CallQuotaExceeded { max_calls: u32 },
    /// Input payload exceeded the configured byte limit.
    #[error("capability input size {actual_bytes} exceeds limit of {max_bytes} bytes")]
    InputSizeExceeded {
        actual_bytes: usize,
        max_bytes: usize,
    },
    /// Output payload exceeded the configured byte limit.
    #[error("capability output size {actual_bytes} exceeds limit of {max_bytes} bytes")]
    OutputSizeExceeded {
        actual_bytes: usize,
        max_bytes: usize,
    },
    /// Elapsed wall-clock time exceeded the configured timeout budget.
    #[error("capability timeout exceeded ({elapsed_ms}ms > {timeout_ms}ms)")]
    TimeoutExceeded { elapsed_ms: u64, timeout_ms: u64 },
    /// Maximum simultaneous open handles exceeded.
    #[error("open handle limit exceeded (max {max_handles} handles)")]
    HandleLimitExceeded { max_handles: u32 },
    /// Maximum concurrent capability executions exceeded.
    #[error("concurrency limit exceeded (max {max_concurrency})")]
    ConcurrencyLimitExceeded { max_concurrency: u32 },
    /// Provider-level failure (e.g. simulated network error or upstream failure).
    #[error("capability provider failure ({code}): {message}")]
    ProviderFailure { code: String, message: String },
}

/// Resource budget for external capability calls, independent of WASM guest fuel (`INI-035`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityBudget {
    /// Maximum cumulative wall-clock duration across capability calls in milliseconds.
    pub timeout_ms: u64,
    /// Maximum number of external capability calls per invocation.
    pub max_external_calls: u32,
    /// Maximum input payload bytes per call.
    pub max_input_bytes: usize,
    /// Maximum output payload bytes per call.
    pub max_output_bytes: usize,
    /// Maximum simultaneously open resource handles.
    pub max_open_handles: u32,
    /// Maximum concurrent capability operations.
    pub max_concurrency: u32,
}

impl Default for CapabilityBudget {
    fn default() -> Self {
        Self {
            timeout_ms: 5_000,
            max_external_calls: 0,
            max_input_bytes: 1024 * 1024,
            max_output_bytes: 1024 * 1024,
            max_open_handles: 16,
            max_concurrency: 1,
        }
    }
}

impl CapabilityBudget {
    /// Builds a [`CapabilityBudget`] from declarative [`ApplicationLimits`], applying safe
    /// deny-by-default defaults for any omitted field.
    #[must_use]
    pub fn from_limits(limits: &ApplicationLimits) -> Self {
        let def = Self::default();
        Self {
            timeout_ms: limits.timeout_ms.unwrap_or(def.timeout_ms),
            max_external_calls: limits.max_external_calls.unwrap_or(def.max_external_calls),
            max_input_bytes: limits.max_input_bytes.unwrap_or(def.max_input_bytes),
            max_output_bytes: limits.max_output_bytes.unwrap_or(def.max_output_bytes),
            max_open_handles: def.max_open_handles,
            max_concurrency: limits.max_concurrency.unwrap_or(def.max_concurrency),
        }
    }
}

/// Snapshot of external capability usage recorded during an invocation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CapabilityUsageReport {
    pub calls_executed: u32,
    pub total_input_bytes: usize,
    pub total_output_bytes: usize,
    pub elapsed_ms: u64,
    pub peak_open_handles: u32,
}

/// Stateful per-invocation meter enforcing [`CapabilityBudget`] quotas.
#[derive(Debug, Clone)]
pub struct CapabilityMeter {
    budget: CapabilityBudget,
    calls_executed: u32,
    total_input_bytes: usize,
    total_output_bytes: usize,
    elapsed_ms: u64,
    open_handles: u32,
    peak_open_handles: u32,
    active_concurrency: u32,
}

impl CapabilityMeter {
    /// Creates a new meter governed by `budget`.
    #[must_use]
    pub const fn new(budget: CapabilityBudget) -> Self {
        Self {
            budget,
            calls_executed: 0,
            total_input_bytes: 0,
            total_output_bytes: 0,
            elapsed_ms: 0,
            open_handles: 0,
            peak_open_handles: 0,
            active_concurrency: 0,
        }
    }

    /// Returns the configured budget.
    #[must_use]
    pub const fn budget(&self) -> &CapabilityBudget {
        &self.budget
    }

    /// Returns a structured usage snapshot.
    #[must_use]
    pub const fn report(&self) -> CapabilityUsageReport {
        CapabilityUsageReport {
            calls_executed: self.calls_executed,
            total_input_bytes: self.total_input_bytes,
            total_output_bytes: self.total_output_bytes,
            elapsed_ms: self.elapsed_ms,
            peak_open_handles: self.peak_open_handles,
        }
    }

    /// Acquires a resource handle, rejecting if `max_open_handles` would be exceeded.
    ///
    /// # Errors
    ///
    /// Returns [`CapabilityError::HandleLimitExceeded`] if the handle limit is reached.
    pub fn acquire_handle(&mut self) -> Result<(), CapabilityError> {
        if self.open_handles >= self.budget.max_open_handles {
            return Err(CapabilityError::HandleLimitExceeded {
                max_handles: self.budget.max_open_handles,
            });
        }
        self.open_handles += 1;
        if self.open_handles > self.peak_open_handles {
            self.peak_open_handles = self.open_handles;
        }
        Ok(())
    }

    /// Releases a previously acquired handle.
    pub fn release_handle(&mut self) {
        self.open_handles = self.open_handles.saturating_sub(1);
    }

    /// Records elapsed host wall-clock time and enforces `timeout_ms`.
    ///
    /// # Errors
    ///
    /// Returns [`CapabilityError::TimeoutExceeded`] if accumulated duration exceeds `timeout_ms`.
    pub fn charge_duration(&mut self, duration: Duration) -> Result<(), CapabilityError> {
        let added_ms = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
        self.elapsed_ms = self.elapsed_ms.saturating_add(added_ms);
        if self.elapsed_ms > self.budget.timeout_ms {
            return Err(CapabilityError::TimeoutExceeded {
                elapsed_ms: self.elapsed_ms,
                timeout_ms: self.budget.timeout_ms,
            });
        }
        Ok(())
    }

    fn begin_call(&mut self, input_len: usize) -> Result<(), CapabilityError> {
        if self.active_concurrency >= self.budget.max_concurrency {
            return Err(CapabilityError::ConcurrencyLimitExceeded {
                max_concurrency: self.budget.max_concurrency,
            });
        }
        if self.calls_executed >= self.budget.max_external_calls {
            return Err(CapabilityError::CallQuotaExceeded {
                max_calls: self.budget.max_external_calls,
            });
        }
        if input_len > self.budget.max_input_bytes {
            return Err(CapabilityError::InputSizeExceeded {
                actual_bytes: input_len,
                max_bytes: self.budget.max_input_bytes,
            });
        }
        self.active_concurrency += 1;
        self.calls_executed += 1;
        self.total_input_bytes = self.total_input_bytes.saturating_add(input_len);
        Ok(())
    }

    fn finish_call(&mut self, output_len: usize) -> Result<(), CapabilityError> {
        self.active_concurrency = self.active_concurrency.saturating_sub(1);
        if output_len > self.budget.max_output_bytes {
            return Err(CapabilityError::OutputSizeExceeded {
                actual_bytes: output_len,
                max_bytes: self.budget.max_output_bytes,
            });
        }
        self.total_output_bytes = self.total_output_bytes.saturating_add(output_len);
        Ok(())
    }
}

/// Extensible trait implemented by host capability providers (`INI-034`).
pub trait CapabilityProvider: Send + Sync {
    /// Canonical WIT interface identifier served by this provider.
    fn interface_id(&self) -> &str;

    /// Executes an authorized capability operation.
    ///
    /// # Errors
    ///
    /// Returns [`CapabilityError`] if the operation fails or is unsupported.
    fn invoke(&self, req: &CapabilityRequest) -> Result<CapabilityResponse, CapabilityError>;
}

/// Registry mapping canonical WIT interfaces to host [`CapabilityProvider`] instances.
#[derive(Default)]
pub struct CapabilityRegistry {
    providers: HashMap<String, Arc<dyn CapabilityProvider>>,
}

impl CapabilityRegistry {
    /// Creates an empty registry (no providers registered).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a capability provider for its declared `interface_id()`.
    pub fn register(&mut self, provider: Arc<dyn CapabilityProvider>) {
        self.providers
            .insert(provider.interface_id().to_string(), provider);
    }

    /// Returns `true` if a provider is registered for `interface`.
    #[must_use]
    pub fn has_provider(&self, interface: &str) -> bool {
        self.providers.contains_key(interface)
    }

    /// Resolves and invokes a capability request strictly enforcing:
    /// 1. `effective_policy` (`Requested ∩ Granted`),
    /// 2. `meter` quotas (concurrency, call count, input size, timeout, output size),
    /// 3. provider lookup and invocation.
    ///
    /// # Errors
    ///
    /// Returns [`CapabilityError`] on policy denial, quota violation, missing provider, or
    /// provider execution error.
    pub fn invoke(
        &self,
        effective_policy: &HostPolicy,
        meter: &mut CapabilityMeter,
        req: &CapabilityRequest,
    ) -> Result<CapabilityResponse, CapabilityError> {
        let allowed = effective_policy.is_wit_interface_allowed(&req.interface)
            || effective_policy.is_wit_operation_allowed(&req.interface, &req.operation);
        if !allowed {
            return Err(CapabilityError::Denied {
                interface: req.interface.clone(),
                operation: req.operation.clone(),
            });
        }

        let provider = self.providers.get(&req.interface).ok_or_else(|| {
            CapabilityError::ProviderNotFound {
                interface: req.interface.clone(),
            }
        })?;

        meter.begin_call(req.payload.len())?;
        let start = std::time::Instant::now();
        let outcome = provider.invoke(req);
        let elapsed = start.elapsed();

        match outcome {
            Ok(resp) => {
                meter.finish_call(resp.payload.len())?;
                meter.charge_duration(elapsed)?;
                Ok(resp)
            }
            Err(err) => {
                meter.active_concurrency = meter.active_concurrency.saturating_sub(1);
                Err(err)
            }
        }
    }
}

/// Recorded call captured by [`MockCapabilityProvider`] for deterministic assertions (`INI-036`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedCapabilityCall {
    pub interface: String,
    pub operation: String,
    pub payload: Vec<u8>,
}

/// Declarative expectation verified against recorded mock calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityExpectation {
    pub interface: String,
    pub operation: String,
    pub expected_payload: Option<Vec<u8>>,
}

/// Deterministic in-memory mock provider for testing external capabilities offline (`INI-036`).
#[derive(Debug)]
pub struct MockCapabilityProvider {
    interface: String,
    scripted: Mutex<VecDeque<Result<CapabilityResponse, CapabilityError>>>,
    recorded: Mutex<Vec<RecordedCapabilityCall>>,
}

impl MockCapabilityProvider {
    /// Creates a mock provider for `interface`.
    #[must_use]
    pub fn new(interface: impl Into<String>) -> Self {
        Self {
            interface: interface.into(),
            scripted: Mutex::new(VecDeque::new()),
            recorded: Mutex::new(Vec::new()),
        }
    }

    /// Enqueues a scripted successful response.
    pub fn push_ok(&self, payload: impl Into<Vec<u8>>) {
        if let Ok(mut q) = self.scripted.lock() {
            q.push_back(Ok(CapabilityResponse::new(payload)));
        }
    }

    /// Enqueues a scripted error (e.g. simulated upstream timeout or 5xx).
    pub fn push_err(&self, err: CapabilityError) {
        if let Ok(mut q) = self.scripted.lock() {
            q.push_back(Err(err));
        }
    }

    /// Returns a clone of all calls received so far in exact order.
    #[must_use]
    pub fn recorded_calls(&self) -> Vec<RecordedCapabilityCall> {
        self.recorded.lock().map(|r| r.clone()).unwrap_or_default()
    }

    /// Verifies that the recorded calls match `expected` in exact count, order, and payload.
    ///
    /// # Errors
    ///
    /// Returns a descriptive mismatch message if any expectation fails.
    pub fn assert_calls(&self, expected: &[CapabilityExpectation]) -> Result<(), String> {
        let actual = self.recorded_calls();
        if actual.len() != expected.len() {
            return Err(format!(
                "expected {} capability call(s) on '{}', observed {}",
                expected.len(),
                self.interface,
                actual.len()
            ));
        }
        for (idx, (act, exp)) in actual.iter().zip(expected.iter()).enumerate() {
            if act.interface != exp.interface || act.operation != exp.operation {
                return Err(format!(
                    "call #{idx}: expected '{}#{}', got '{}#{}'",
                    exp.interface, exp.operation, act.interface, act.operation
                ));
            }
            if let Some(exp_payload) = &exp.expected_payload {
                if &act.payload != exp_payload {
                    return Err(format!(
                        "call #{idx} on '{}#{}': payload mismatch",
                        act.interface, act.operation
                    ));
                }
            }
        }
        Ok(())
    }
}

impl CapabilityProvider for MockCapabilityProvider {
    fn interface_id(&self) -> &str {
        &self.interface
    }

    fn invoke(&self, req: &CapabilityRequest) -> Result<CapabilityResponse, CapabilityError> {
        if let Ok(mut rec) = self.recorded.lock() {
            rec.push(RecordedCapabilityCall {
                interface: req.interface.clone(),
                operation: req.operation.clone(),
                payload: req.payload.clone(),
            });
        }
        let next = self.scripted.lock().ok().and_then(|mut q| q.pop_front());
        next.unwrap_or_else(|| {
            Err(CapabilityError::ProviderFailure {
                code: "E_MOCK_EXHAUSTED".to_string(),
                message: format!(
                    "no scripted response remaining for '{}#{}'",
                    req.interface, req.operation
                ),
            })
        })
    }
}
