//! Agent-Native runtime — loads WASM Component Model artifacts and executes
//! them without requiring Cargo, Rust toolchain or an LLM at runtime.
//!
//! # Design invariants
//!
//! Per ADR-001 and ADR-002, this crate must depend only on `agent-native-ir`
//! and Wasmtime. It must not reach into `agent-native-compiler`, any LLM
//! adapter or Kaddo. The workflow lint `cargo tree -p agent-native-runtime
//! --edges normal` enforces this invariant.
//!
//! Per ADR-005 (baseline operativa), each invocation runs in a fresh
//! `wasmtime::Store`; instances are not reused across tenants until
//! INIT-06-03 provides isolation guarantees.
//!
//! # Public API
//!
//! The public surface provides six primary entry points:
//!
//! - [`Engine`] — a reusable Wasmtime engine configured for Component Model execution.
//! - [`Component`] — a loaded component ready for invocation (`invoke`, `invoke_with_host_ctx`).
//! - [`HostPolicy`] — declarative deny-by-default capability policy for host imports.
//! - [`RuntimeError`] — typed failure taxonomy per ADR-004.
//! - [`Resolver`] — content-addressed artifact cache keyed by SHA-256 for repeated loads.
//! - [`Val`] — re-export of `wasmtime::component::Val` for typed argument passing and return lifting.
//!
//! # Usage Example
//!
//! ```no_run
//! use wasma_runtime::{Engine, HostPolicy, RuntimeError, Val};
//!
//! fn run_artifact(wasm_bytes: &[u8]) -> Result<Vec<Val>, RuntimeError> {
//!     let engine = Engine::new()?;
//!     let mut policy = HostPolicy::deny_all();
//!     // Allow specific host interfaces if required:
//!     // policy.allow_wit_interface("an:host/logging@0.1.0");
//!
//!     let component = engine.load_component_with_policy(wasm_bytes, &policy)?;
//!     let results = component.invoke("ops#calculate", &[Val::S32(21)])?;
//!     Ok(results)
//! }
//! ```

pub mod app_manifest;
pub mod capabilities;
pub mod composition;
pub mod engine;
pub mod error;
pub mod http;
pub mod inspect;
pub mod invoke;
pub mod limits;
pub mod manifest;
pub mod policy;
pub mod resolver;
pub mod tenant;
pub mod testing;
pub mod wasi;
/// Native WASI HTTP Preview 2 (`wasi:http/incoming-handler@0.2.x`) host runtime (`WI-032`).
#[cfg(feature = "wasi-http")]
pub mod wasi_http;
/// Experimental bounded host-side concurrency with fresh instances per request.
///
/// This API is opt-in and is not part of the default runtime surface.
#[cfg(feature = "experimental-workers")]
pub mod workers;

pub use app_manifest::{
    APP_INSPECTION_SCHEMA_VERSION, AppManifestDiagnostic, AppManifestError, ApplicationComponent,
    ApplicationEntrypoint, ApplicationInspection, ApplicationKind, ApplicationLimits,
    ApplicationManifest, CURRENT_APP_MANIFEST_VERSION, CliArgKind, CliArgSpec, CliCommandSpec,
    CliProfile, DEFAULT_CLI_WORLD, DEFAULT_HTTP_WORLD, HttpInputBinding, HttpInputSource,
    HttpProfile, HttpProfileMode, HttpResponseSpec, HttpRouteSpec,
};
pub use capabilities::{
    CapabilityBudget, CapabilityError, CapabilityExpectation, CapabilityMeter, CapabilityProvider,
    CapabilityRegistry, CapabilityRequest, CapabilityResponse, CapabilityUsageReport,
    MockCapabilityProvider, RecordedCapabilityCall,
};
pub use composition::{
    ApplicationExecutionReport, ComponentExecutionTrace, ComposedApplication, CompositionError,
    PipelineStep,
};
pub use engine::{Component, Engine};
pub use error::{IoStream, PolicyError, RuntimeError};
pub use http::{
    DEFAULT_MAX_HTTP_BODY_BYTES, HttpAppHost, HttpMethod, HttpRequest, HttpResponse, HttpRoute,
    HttpRouter, HttpTestCase, HttpTestCaseOutcome, MockHttpProvider, OutgoingHttpError,
    OutgoingHttpPolicy, WASI_HTTP_INCOMING_HANDLER_0_2_0, WASI_HTTP_OUTGOING_HANDLER_0_2_0,
    WASI_HTTP_TYPES_0_2_0, is_blocked_ssrf_host, is_blocked_ssrf_ip, run_http_test_suite,
};
pub use inspect::{
    ArtifactType, ComponentInspection, ExportDescriptor, FunctionSignature,
    INSPECTION_SCHEMA_VERSION, ImportDescriptor, ParamDescriptor,
};
pub use limits::{ExecutionLimits, InstanceLimits, InvocationReport};
pub use manifest::{
    CURRENT_MANIFEST_VERSION, ComponentManifest, CoreImport, ManifestCapabilities, WitOperation,
};
pub use policy::{
    HostPolicy, WASI_CLI_ENVIRONMENT_0_2_0, WASI_CLI_EXIT_0_2_0, WASI_CLI_STDERR_0_2_0,
    WASI_CLI_STDIN_0_2_0, WASI_CLI_STDOUT_0_2_0, WASI_CLOCKS_WALL_CLOCK_0_2_0,
    WASI_FILESYSTEM_PREOPENS_0_2_0, WASI_FILESYSTEM_TYPES_0_2_0, WASI_IO_ERROR_0_2_0,
    WASI_IO_POLL_0_2_0, WASI_IO_STREAMS_0_2_0,
};
pub use resolver::Resolver;
pub use tenant::{Tenant, TenantConfig, TenantId};
pub use wasi::{
    DEFAULT_MAX_OUTPUT_BYTES, WasiCommandReport, WasiInvocationReport, WasiIoConfig, WasiIoOutput,
    WasiPreopenedDir,
};
#[cfg(feature = "wasi-http")]
pub use wasi_http::{
    DEFAULT_FUEL_YIELD_INTERVAL, DEFAULT_WASI_HTTP_FUEL, DEFAULT_WASI_HTTP_TIMEOUT_MS,
    OutgoingHttpBackend, OutgoingTlsConfig, WasiHttpHost, is_wasi_http_component,
};
pub use wasmtime::component::Val;
