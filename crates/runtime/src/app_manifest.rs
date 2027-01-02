//! Declarative, versioned application manifests for Wasma (`PLAN-003` / `INI-032` / `ADR-014`).
//!
//! An [`ApplicationManifest`] describes a Wasma application (CLI, HTTP, or standalone component),
//! its components, WIT contracts, entrypoint, dependency graph, requested capabilities,
//! internal/external resource budgets, static configuration, and declarative test references.
//!
//! # Security invariant (`ADR-004`, `ADR-013`, `ADR-014`)
//!
//! Capabilities declared under `capabilities` represent **untrusted requests** (`Requested`).
//! Declaring a capability in an application manifest **never** grants permission to use it.
//! Effective authorization is always computed via [`ApplicationManifest::effective_policy`],
//! enforcing `Requested ∩ Granted` against an authoritative [`HostPolicy`].

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::PolicyError;
use crate::manifest::{CURRENT_MANIFEST_VERSION, ComponentManifest, ManifestCapabilities};
use crate::policy::HostPolicy;

/// Supported schema version for application manifests.
pub const CURRENT_APP_MANIFEST_VERSION: &str = "1.0";

/// Schema version for [`ApplicationInspection`] JSON output.
pub const APP_INSPECTION_SCHEMA_VERSION: &str = "1.0";

/// Default WIT world for `cli` applications (`wasi:cli/command@0.2.0`).
pub const DEFAULT_CLI_WORLD: &str = "wasi:cli/command@0.2.0";

/// Default WIT world for `http` applications (`wasi:http/proxy@0.2.0`).
pub const DEFAULT_HTTP_WORLD: &str = "wasi:http/proxy@0.2.0";

/// Supported application modalities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ApplicationKind {
    /// WASI Command CLI application.
    Cli,
    /// WASI HTTP application (`incoming-handler` / `proxy`).
    Http,
    /// Pure Component Model library/business-rules component.
    Component,
}

impl<'de> Deserialize<'de> for ApplicationKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        match raw.as_str() {
            "cli" => Ok(Self::Cli),
            "http" => Ok(Self::Http),
            "component" => Ok(Self::Component),
            other => Err(serde::de::Error::custom(format!(
                "invalid application kind '{other}'; expected 'cli', 'http', or 'component'"
            ))),
        }
    }
}

impl ApplicationKind {
    /// Canonical lowercase name of this modality.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Http => "http",
            Self::Component => "component",
        }
    }
}

/// Entrypoint definition linking the application modality to a component and WIT contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationEntrypoint {
    /// Name of the component in `components` acting as entrypoint.
    pub component: String,
    /// Target WIT world (defaults to `wasi:cli/command@0.2.0` for `cli` and
    /// `wasi:http/proxy@0.2.0` for `http`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<String>,
    /// Exported function name (required for `component` when `world` is omitted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<String>,
}

/// Individual component participating in an application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationComponent {
    /// Unique component identifier within the application (kebab-case).
    pub name: String,
    /// Relative path to the component artifact (`.wasm`) or Semantic IR (`.json`).
    pub source: String,
    /// Optional path to the WIT contract file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wit: Option<String>,
    /// Optional expected SHA-256 hex digest (64 hex chars).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Names of other components within this manifest that this component depends on.
    #[serde(default)]
    pub depends_on: Vec<String>,
}

/// Declarative internal (guest) and external (capability) resource budgets.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationLimits {
    /// Guest instruction fuel budget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuel: Option<u64>,
    /// Maximum guest linear memory in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_memory_bytes: Option<usize>,
    /// Maximum guest WebAssembly table elements.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_table_elements: Option<usize>,
    /// Maximum wall-clock duration per invocation in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    /// Maximum number of external host/capability calls per invocation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_external_calls: Option<u32>,
    /// Maximum input stream / request payload bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_input_bytes: Option<usize>,
    /// Maximum output stream / response payload bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_bytes: Option<usize>,
    /// Maximum concurrent invocations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_concurrency: Option<u32>,
}

/// HTTP serving modality declared in `wasma.app.yaml` (`WI-035` / `WI-036`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum HttpProfileMode {
    /// Function-based HTTP host bridge (default, backward-compatible with `manifest_version: "1.0"`).
    #[default]
    Function,
    /// Native WASI HTTP Preview 2 (`wasi:http/incoming-handler@0.2.0`) composed adapter.
    WasiHttp,
}

impl<'de> Deserialize<'de> for HttpProfileMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        match raw.trim() {
            "function" => Ok(Self::Function),
            "wasi-http" => Ok(Self::WasiHttp),
            other => Err(serde::de::Error::custom(format!(
                "invalid http.mode '{other}'; expected 'function' or 'wasi-http'"
            ))),
        }
    }
}

impl HttpProfileMode {
    /// Canonical kebab-case representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::WasiHttp => "wasi-http",
        }
    }
}

/// Source of an HTTP input parameter binding (`WI-035` / `WI-036`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HttpInputSource {
    Body,
    Path,
    Query,
    Header,
}

impl<'de> Deserialize<'de> for HttpInputSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        match raw.trim() {
            "body" => Ok(Self::Body),
            "path" => Ok(Self::Path),
            "query" => Ok(Self::Query),
            "header" => Ok(Self::Header),
            other => Err(serde::de::Error::custom(format!(
                "invalid http input source '{other}'; expected 'body', 'path', 'query', or 'header'"
            ))),
        }
    }
}

/// Declarative binding from an HTTP request component to a business function parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpInputBinding {
    /// Parameter or field name.
    pub name: String,
    /// Where to extract the value (`body`, `path`, `query`, `header`).
    pub source: HttpInputSource,
    /// Optional expected IR type hint (`i32`, `i64`, `bool`, `string`).
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub ty: Option<String>,
}

/// Declarative HTTP response configuration for a route.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpResponseSpec {
    /// HTTP status code on success (default `200`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Response `Content-Type` header (default `application/json`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
}

/// Declarative HTTP route mapping in `wasma.app.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpRouteSpec {
    /// HTTP method (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, `OPTIONS`).
    pub method: String,
    /// Path pattern (e.g. `/discount` or `/orders/{id}` or `/orders/:id`).
    pub path: String,
    /// Exported business function name.
    pub function: String,
    /// Optional explicit parameter bindings (`body`, `path`, `query`, `header`).
    #[serde(default)]
    pub inputs: Vec<HttpInputBinding>,
    /// When `true` (default for typed routes), reject unknown extra JSON body fields (`WI-040`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict_body: Option<bool>,
    /// Optional response status and content-type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<HttpResponseSpec>,
}

/// Optional additive HTTP application profile (`WI-035` / `WI-036` / `WI-040`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpProfile {
    /// Serving modality (`function` default, or `wasi-http`).
    #[serde(default)]
    pub mode: HttpProfileMode,
    /// Declarative routes bound to pure business functions.
    #[serde(default)]
    pub routes: Vec<HttpRouteSpec>,
}

/// CLI argument kind (`WI-040`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CliArgKind {
    /// Positional argument.
    #[default]
    Positional,
    /// Named `--flag value` / `--flag=value` option.
    Option,
}

impl<'de> Deserialize<'de> for CliArgKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        match raw.trim() {
            "positional" | "pos" => Ok(Self::Positional),
            "option" | "flag" | "opt" => Ok(Self::Option),
            other => Err(serde::de::Error::custom(format!(
                "invalid cli arg kind '{other}'; expected 'positional' or 'option'"
            ))),
        }
    }
}

/// Declarative CLI argument or option binding (`WI-040`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CliArgSpec {
    /// Argument or flag name (`kebab-case` or `snake_case`).
    pub name: String,
    /// Positional or named option.
    #[serde(default)]
    pub kind: CliArgKind,
    /// Expected type (`i32`, `i64`, `bool`).
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub ty: Option<String>,
    /// Whether this argument is required (default `true` for positional, `false` for option with default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Optional default value when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// Declarative CLI subcommand mapping in `wasma.app.yaml` (`WI-040`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CliCommandSpec {
    /// Subcommand name (e.g. `discount`, `tax`).
    pub name: String,
    /// Human-readable description for auto-generated `--help`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Exported business function name.
    pub function: String,
    /// Typed positional arguments and options.
    #[serde(default)]
    pub args: Vec<CliArgSpec>,
}

/// Optional additive CLI application profile (`WI-040`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CliProfile {
    /// Subcommands bound to pure business functions.
    #[serde(default)]
    pub commands: Vec<CliCommandSpec>,
}

/// Declarative, versioned Wasma application manifest (`manifest_version: "1.0"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationManifest {
    /// Schema version (must be `"1.0"`).
    pub manifest_version: String,
    /// Application identifier (kebab-case).
    pub name: String,
    /// Application semantic version (`X.Y.Z`).
    pub version: String,
    /// Application modality (`cli`, `http`, or `component`).
    pub kind: ApplicationKind,
    /// Entrypoint component and contract.
    pub entrypoint: ApplicationEntrypoint,
    /// Optional additive HTTP profile (routes, input bindings, and `function` vs `wasi-http` mode).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http: Option<HttpProfile>,
    /// Optional additive CLI profile (subcommands, positional args, and typed options — `WI-040`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cli: Option<CliProfile>,
    /// Components belonging to this application.
    pub components: Vec<ApplicationComponent>,
    /// Optional list of WIT contracts exposed or required by this application.
    #[serde(default)]
    pub contracts: Vec<String>,
    /// Untrusted requested capabilities (`Requested`). Never auto-granted.
    #[serde(default)]
    pub capabilities: ManifestCapabilities,
    /// Internal and external resource limits.
    #[serde(default)]
    pub limits: ApplicationLimits,
    /// Optional non-sensitive static configuration key-value map.
    #[serde(default)]
    pub config: BTreeMap<String, String>,
    /// Optional paths to declarative YAML acceptance test suites.
    #[serde(default)]
    pub tests: Vec<String>,
}

/// Actionable validation error produced when parsing or verifying an [`ApplicationManifest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppManifestDiagnostic {
    pub code: String,
    pub path: String,
    pub message: String,
}

impl AppManifestDiagnostic {
    fn new(code: &str, path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            path: path.into(),
            message: message.into(),
        }
    }
}

/// Error returned when parsing or validating an [`ApplicationManifest`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AppManifestError {
    /// Syntax or schema mismatch during YAML/JSON deserialization.
    #[error("failed to parse application manifest: {0}")]
    ParseError(String),
    /// One or more semantic validation checks failed.
    #[error("application manifest validation failed with {} error(s)", .0.len())]
    ValidationFailed(Vec<AppManifestDiagnostic>),
}

/// Machine-readable static inspection summary of an [`ApplicationManifest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ApplicationInspection {
    pub schema_version: String,
    pub manifest_version: String,
    pub name: String,
    pub version: String,
    pub kind: ApplicationKind,
    pub entrypoint_component: String,
    pub resolved_world: Option<String>,
    pub entrypoint_function: Option<String>,
    pub component_count: usize,
    pub components: Vec<String>,
    pub contracts: Vec<String>,
    pub requested_wit_interfaces: Vec<String>,
    pub requested_wit_operations: usize,
    pub requested_core_imports: usize,
    pub limits: ApplicationLimits,
    pub test_suites: Vec<String>,
}

impl ApplicationManifest {
    /// Parses and semantically validates an [`ApplicationManifest`] from YAML.
    ///
    /// # Errors
    ///
    /// Returns [`AppManifestError::ParseError`] on syntax/unknown-field errors, or
    /// [`AppManifestError::ValidationFailed`] when semantic checks fail.
    pub fn from_yaml_str(yaml_str: &str) -> Result<Self, AppManifestError> {
        let manifest: Self = serde_yaml2::from_str(yaml_str)
            .map_err(|e| AppManifestError::ParseError(e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Parses and semantically validates an [`ApplicationManifest`] from JSON.
    ///
    /// # Errors
    ///
    /// Returns [`AppManifestError::ParseError`] on syntax/unknown-field errors, or
    /// [`AppManifestError::ValidationFailed`] when semantic checks fail.
    pub fn from_json_str(json_str: &str) -> Result<Self, AppManifestError> {
        let manifest: Self = serde_json::from_str(json_str)
            .map_err(|e| AppManifestError::ParseError(e.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Resolves the effective WIT world for this application based on `kind` and `entrypoint.world`.
    #[must_use]
    pub fn resolved_world(&self) -> Option<&str> {
        if let Some(world) = self.entrypoint.world.as_deref() {
            Some(world)
        } else {
            match self.kind {
                ApplicationKind::Cli => Some(DEFAULT_CLI_WORLD),
                ApplicationKind::Http => Some(DEFAULT_HTTP_WORLD),
                ApplicationKind::Component => None,
            }
        }
    }

    /// Computes the effective [`HostPolicy`] via strict intersection `Requested ∩ Granted`.
    ///
    /// Capabilities declared in the manifest are untrusted requests and are never granted
    /// unless also authorized by `granted`.
    #[must_use]
    pub fn effective_policy(&self, granted: &HostPolicy) -> HostPolicy {
        let comp = ComponentManifest {
            version: CURRENT_MANIFEST_VERSION.to_string(),
            name: Some(self.name.clone()),
            capabilities: self.capabilities.clone(),
        };
        comp.effective_policy(granted)
    }

    /// Returns a static, machine-readable inspection view of the application manifest.
    #[must_use]
    pub fn inspect(&self) -> ApplicationInspection {
        ApplicationInspection {
            schema_version: APP_INSPECTION_SCHEMA_VERSION.to_string(),
            manifest_version: self.manifest_version.clone(),
            name: self.name.clone(),
            version: self.version.clone(),
            kind: self.kind,
            entrypoint_component: self.entrypoint.component.clone(),
            resolved_world: self.resolved_world().map(ToOwned::to_owned),
            entrypoint_function: self.entrypoint.function.clone(),
            component_count: self.components.len(),
            components: self.components.iter().map(|c| c.name.clone()).collect(),
            contracts: self.contracts.clone(),
            requested_wit_interfaces: self.capabilities.wit_interfaces.clone(),
            requested_wit_operations: self.capabilities.wit_operations.len(),
            requested_core_imports: self.capabilities.core_imports.len(),
            limits: self.limits.clone(),
            test_suites: self.tests.clone(),
        }
    }

    /// Performs full semantic verification of the application manifest.
    ///
    /// # Errors
    ///
    /// Returns [`AppManifestError::ValidationFailed`] containing every diagnostic detected.
    #[allow(clippy::too_many_lines)]
    pub fn validate(&self) -> Result<(), AppManifestError> {
        let mut diags = Vec::new();

        if self.manifest_version != CURRENT_APP_MANIFEST_VERSION {
            diags.push(AppManifestDiagnostic::new(
                "E_UNSUPPORTED_MANIFEST_VERSION",
                "/manifest_version",
                format!(
                    "unsupported manifest_version '{}'; expected '{}'",
                    self.manifest_version, CURRENT_APP_MANIFEST_VERSION
                ),
            ));
        }

        if !is_valid_kebab_ident(&self.name) {
            diags.push(AppManifestDiagnostic::new(
                "E_INVALID_APP_NAME",
                "/name",
                format!(
                    "invalid application name '{}'; expected lowercase kebab-case identifier",
                    self.name
                ),
            ));
        }

        if !is_valid_semver(&self.version) {
            diags.push(AppManifestDiagnostic::new(
                "E_INVALID_APP_VERSION",
                "/version",
                format!(
                    "invalid semantic version '{}'; expected MAJOR.MINOR.PATCH",
                    self.version
                ),
            ));
        }

        if self.components.is_empty() {
            diags.push(AppManifestDiagnostic::new(
                "E_EMPTY_COMPONENTS",
                "/components",
                "application manifest must declare at least one component",
            ));
        }

        let mut comp_names = HashSet::new();
        let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
        for (idx, comp) in self.components.iter().enumerate() {
            let base = format!("/components/{idx}");
            if !is_valid_kebab_ident(&comp.name) {
                diags.push(AppManifestDiagnostic::new(
                    "E_INVALID_COMPONENT_NAME",
                    format!("{base}/name"),
                    format!("invalid component name '{}'", comp.name),
                ));
            }
            if !comp_names.insert(comp.name.as_str()) {
                diags.push(AppManifestDiagnostic::new(
                    "E_DUPLICATE_COMPONENT",
                    format!("{base}/name"),
                    format!("duplicate component name '{}'", comp.name),
                ));
            }
            if comp.source.trim().is_empty() {
                diags.push(AppManifestDiagnostic::new(
                    "E_EMPTY_COMPONENT_SOURCE",
                    format!("{base}/source"),
                    format!(
                        "component '{}' must specify a non-empty source path",
                        comp.name
                    ),
                ));
            }
            if let Some(sha) = comp.sha256.as_deref() {
                if !is_valid_sha256_hex(sha) {
                    diags.push(AppManifestDiagnostic::new(
                        "E_INVALID_SHA256",
                        format!("{base}/sha256"),
                        format!(
                            "component '{}' has invalid sha256 '{}'; expected 64 hex characters",
                            comp.name, sha
                        ),
                    ));
                }
            }
            graph.insert(
                comp.name.as_str(),
                comp.depends_on.iter().map(String::as_str).collect(),
            );
        }

        // Validate component dependency references and acyclicity.
        for (idx, comp) in self.components.iter().enumerate() {
            for dep in &comp.depends_on {
                if dep == &comp.name {
                    diags.push(AppManifestDiagnostic::new(
                        "E_SELF_DEPENDENCY",
                        format!("/components/{idx}/depends_on"),
                        format!("component '{}' cannot depend on itself", comp.name),
                    ));
                } else if !comp_names.contains(dep.as_str()) {
                    diags.push(AppManifestDiagnostic::new(
                        "E_UNKNOWN_COMPONENT_DEPENDENCY",
                        format!("/components/{idx}/depends_on"),
                        format!(
                            "component '{}' depends on unknown component '{dep}'",
                            comp.name
                        ),
                    ));
                }
            }
        }
        if let Some(cycle_node) = find_dependency_cycle(&graph) {
            diags.push(AppManifestDiagnostic::new(
                "E_DEPENDENCY_CYCLE",
                "/components",
                format!("cyclic component dependency detected involving '{cycle_node}'"),
            ));
        }

        // Entrypoint checks.
        if !comp_names.contains(self.entrypoint.component.as_str()) {
            diags.push(AppManifestDiagnostic::new(
                "E_UNKNOWN_ENTRYPOINT_COMPONENT",
                "/entrypoint/component",
                format!(
                    "entrypoint component '{}' is not declared in /components",
                    self.entrypoint.component
                ),
            ));
        }
        if let Some(world) = self.entrypoint.world.as_deref() {
            if !is_valid_wit_ref(world) {
                diags.push(AppManifestDiagnostic::new(
                    "E_INVALID_ENTRYPOINT_WORLD",
                    "/entrypoint/world",
                    format!("invalid WIT world identifier '{world}'"),
                ));
            }
        }
        if self.kind == ApplicationKind::Component
            && self.entrypoint.world.is_none()
            && self
                .entrypoint
                .function
                .as_deref()
                .is_none_or(|f| f.trim().is_empty())
        {
            diags.push(AppManifestDiagnostic::new(
                "E_MISSING_ENTRYPOINT_FUNCTION",
                "/entrypoint/function",
                "component application requires entrypoint.function when entrypoint.world is omitted",
            ));
        }

        // Contracts validation.
        let mut seen_contracts = HashSet::new();
        for (idx, contract) in self.contracts.iter().enumerate() {
            if !is_valid_wit_ref(contract) {
                diags.push(AppManifestDiagnostic::new(
                    "E_INVALID_CONTRACT",
                    format!("/contracts/{idx}"),
                    format!("invalid WIT contract identifier '{contract}'"),
                ));
            } else if !seen_contracts.insert(contract.as_str()) {
                diags.push(AppManifestDiagnostic::new(
                    "E_DUPLICATE_CONTRACT",
                    format!("/contracts/{idx}"),
                    format!("duplicate WIT contract '{contract}'"),
                ));
            }
        }

        // Delegate capability validation to ComponentManifest (reuses ADR-004 rules).
        let cap_check = ComponentManifest {
            version: CURRENT_MANIFEST_VERSION.to_string(),
            name: Some(self.name.clone()),
            capabilities: self.capabilities.clone(),
        };
        if let Err(err) = cap_check.validate() {
            diags.push(AppManifestDiagnostic::new(
                policy_error_code(&err),
                "/capabilities",
                err.to_string(),
            ));
        }

        // Resource limit checks (reject zero budgets where positive values are required).
        validate_limits(&self.limits, &mut diags);

        // Optional additive HTTP profile validation (WI-036 / WI-040).
        if let Some(http) = &self.http {
            validate_http_profile(http, &mut diags);
        }

        // Optional additive CLI profile validation (WI-040).
        if let Some(cli) = &self.cli {
            validate_cli_profile(cli, &mut diags);
        }

        // Test suite references.
        for (idx, test_path) in self.tests.iter().enumerate() {
            if test_path.trim().is_empty() {
                diags.push(AppManifestDiagnostic::new(
                    "E_EMPTY_TEST_PATH",
                    format!("/tests/{idx}"),
                    "test suite path cannot be empty",
                ));
            }
        }

        if diags.is_empty() {
            Ok(())
        } else {
            Err(AppManifestError::ValidationFailed(diags))
        }
    }
}

fn normalize_route_pattern(path: &str) -> String {
    path.split('/')
        .map(|seg| {
            if (seg.starts_with('{') && seg.ends_with('}') && seg.len() > 2)
                || (seg.starts_with(':') && seg.len() > 1)
            {
                "{*}"
            } else {
                seg
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn is_supported_manifest_type(ty: &str) -> bool {
    matches!(
        ty.trim(),
        "i32" | "i64" | "bool" | "string" | "record" | "list" | "option" | "result"
    )
}

fn validate_http_profile(http: &HttpProfile, diags: &mut Vec<AppManifestDiagnostic>) {
    let mut seen_routes = HashSet::new();
    let mut seen_normalized = HashSet::new();
    for (idx, route) in http.routes.iter().enumerate() {
        let method_upper = route.method.trim().to_ascii_uppercase();
        let valid_method = matches!(
            method_upper.as_str(),
            "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS"
        );
        if !valid_method {
            diags.push(AppManifestDiagnostic::new(
                "E_INVALID_HTTP_METHOD",
                format!("/http/routes/{idx}/method"),
                format!("unsupported HTTP method '{}'", route.method),
            ));
        }
        if !route.path.starts_with('/') {
            diags.push(AppManifestDiagnostic::new(
                "E_INVALID_HTTP_PATH",
                format!("/http/routes/{idx}/path"),
                format!("HTTP route path '{}' must start with '/'", route.path),
            ));
        }
        if route.function.trim().is_empty() {
            diags.push(AppManifestDiagnostic::new(
                "E_EMPTY_ROUTE_FUNCTION",
                format!("/http/routes/{idx}/function"),
                "HTTP route function name cannot be empty",
            ));
        }
        if valid_method && !seen_routes.insert((method_upper.clone(), route.path.clone())) {
            diags.push(AppManifestDiagnostic::new(
                "E_DUPLICATE_HTTP_ROUTE",
                format!("/http/routes/{idx}"),
                format!("duplicate HTTP route '{} {}'", route.method, route.path),
            ));
        } else if valid_method {
            let norm = normalize_route_pattern(&route.path);
            if !seen_normalized.insert((method_upper, norm)) {
                diags.push(AppManifestDiagnostic::new(
                    "E_AMBIGUOUS_HTTP_ROUTE",
                    format!("/http/routes/{idx}/path"),
                    format!(
                        "ambiguous HTTP route '{} {}' collides with an existing parameterized route",
                        route.method, route.path
                    ),
                ));
            }
        }
        let mut seen_inputs = HashSet::new();
        for (i_idx, input) in route.inputs.iter().enumerate() {
            if input.name.trim().is_empty() {
                diags.push(AppManifestDiagnostic::new(
                    "E_EMPTY_HTTP_INPUT_NAME",
                    format!("/http/routes/{idx}/inputs/{i_idx}/name"),
                    "HTTP input binding name cannot be empty",
                ));
            } else if !seen_inputs.insert(input.name.clone()) {
                diags.push(AppManifestDiagnostic::new(
                    "E_DUPLICATE_HTTP_INPUT",
                    format!("/http/routes/{idx}/inputs/{i_idx}/name"),
                    format!("duplicate HTTP input binding '{}'", input.name),
                ));
            }
            if let Some(ty) = input.ty.as_deref() {
                if !is_supported_manifest_type(ty) {
                    diags.push(AppManifestDiagnostic::new(
                        "E_UNSUPPORTED_HTTP_INPUT_TYPE",
                        format!("/http/routes/{idx}/inputs/{i_idx}/type"),
                        format!(
                            "unsupported HTTP input type '{ty}'; expected i32, i64, bool, string, record, list, option, or result"
                        ),
                    ));
                }
            }
        }
        if let Some(resp) = &route.response {
            if let Some(status) = resp.status {
                if !(100..=599).contains(&status) {
                    diags.push(AppManifestDiagnostic::new(
                        "E_INVALID_HTTP_STATUS",
                        format!("/http/routes/{idx}/response/status"),
                        format!("HTTP status code {status} must be between 100 and 599"),
                    ));
                }
            }
        }
    }
}

fn validate_cli_profile(cli: &CliProfile, diags: &mut Vec<AppManifestDiagnostic>) {
    let mut seen_cmds = HashSet::new();
    for (idx, cmd) in cli.commands.iter().enumerate() {
        if cmd.name.trim().is_empty() {
            diags.push(AppManifestDiagnostic::new(
                "E_EMPTY_CLI_COMMAND",
                format!("/cli/commands/{idx}/name"),
                "CLI command name cannot be empty",
            ));
        } else if !seen_cmds.insert(cmd.name.trim().to_string()) {
            diags.push(AppManifestDiagnostic::new(
                "E_DUPLICATE_CLI_COMMAND",
                format!("/cli/commands/{idx}/name"),
                format!("duplicate CLI command '{}'", cmd.name),
            ));
        }
        if cmd.function.trim().is_empty() {
            diags.push(AppManifestDiagnostic::new(
                "E_EMPTY_CLI_FUNCTION",
                format!("/cli/commands/{idx}/function"),
                "CLI command function name cannot be empty",
            ));
        }
        let mut seen_args = HashSet::new();
        for (a_idx, arg) in cmd.args.iter().enumerate() {
            if arg.name.trim().is_empty() {
                diags.push(AppManifestDiagnostic::new(
                    "E_EMPTY_CLI_ARG_NAME",
                    format!("/cli/commands/{idx}/args/{a_idx}/name"),
                    "CLI argument name cannot be empty",
                ));
            } else if !seen_args.insert(arg.name.trim().to_string()) {
                diags.push(AppManifestDiagnostic::new(
                    "E_DUPLICATE_CLI_ARG",
                    format!("/cli/commands/{idx}/args/{a_idx}/name"),
                    format!(
                        "duplicate CLI argument '{}' in command '{}'",
                        arg.name, cmd.name
                    ),
                ));
            }
            if let Some(ty) = arg.ty.as_deref() {
                if !matches!(ty.trim(), "i32" | "i64" | "bool") {
                    diags.push(AppManifestDiagnostic::new(
                        "E_UNSUPPORTED_CLI_ARG_TYPE",
                        format!("/cli/commands/{idx}/args/{a_idx}/type"),
                        format!("unsupported CLI argument type '{ty}'; expected i32, i64, or bool"),
                    ));
                }
            }
        }
    }
}

fn validate_limits(limits: &ApplicationLimits, diags: &mut Vec<AppManifestDiagnostic>) {
    if limits.fuel == Some(0) {
        diags.push(AppManifestDiagnostic::new(
            "E_INVALID_LIMIT",
            "/limits/fuel",
            "fuel budget must be greater than 0",
        ));
    }
    if limits.max_memory_bytes == Some(0) {
        diags.push(AppManifestDiagnostic::new(
            "E_INVALID_LIMIT",
            "/limits/max_memory_bytes",
            "max_memory_bytes must be greater than 0",
        ));
    }
    if limits.max_table_elements == Some(0) {
        diags.push(AppManifestDiagnostic::new(
            "E_INVALID_LIMIT",
            "/limits/max_table_elements",
            "max_table_elements must be greater than 0",
        ));
    }
    if limits.timeout_ms == Some(0) {
        diags.push(AppManifestDiagnostic::new(
            "E_INVALID_LIMIT",
            "/limits/timeout_ms",
            "timeout_ms must be greater than 0",
        ));
    }
    if limits.max_concurrency == Some(0) {
        diags.push(AppManifestDiagnostic::new(
            "E_INVALID_LIMIT",
            "/limits/max_concurrency",
            "max_concurrency must be greater than 0",
        ));
    }
}

fn policy_error_code(err: &PolicyError) -> &'static str {
    match err {
        PolicyError::ParseError(_) => "E_CAPABILITY_PARSE",
        PolicyError::UnsupportedVersion(_) => "E_CAPABILITY_VERSION",
        PolicyError::InvalidIdentifier(_) => "E_INVALID_CAPABILITY_IDENTIFIER",
        PolicyError::WildcardForbidden(_) => "E_WILDCARD_FORBIDDEN",
        PolicyError::DuplicateDeclaration(_) => "E_DUPLICATE_CAPABILITY",
    }
}

fn is_valid_kebab_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    let mut prev_hyphen = false;
    for ch in chars {
        if ch == '-' {
            if prev_hyphen {
                return false;
            }
            prev_hyphen = true;
        } else if ch.is_ascii_lowercase() || ch.is_ascii_digit() {
            prev_hyphen = false;
        } else {
            return false;
        }
    }
    !prev_hyphen
}

fn is_valid_semver(s: &str) -> bool {
    let core = s.split('-').next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_valid_wit_ref(s: &str) -> bool {
    if s.is_empty() || s.contains('*') || s.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((ns_pkg, iface)) = s.split_once('/') else {
        return false;
    };
    let Some((ns, pkg)) = ns_pkg.split_once(':') else {
        return false;
    };
    !ns.is_empty() && !pkg.is_empty() && !iface.is_empty()
}

fn find_dependency_cycle<'a>(graph: &HashMap<&'a str, Vec<&'a str>>) -> Option<&'a str> {
    // 0 = unvisited, 1 = visiting, 2 = visited
    let mut state: HashMap<&'a str, u8> = HashMap::new();
    for &node in graph.keys() {
        if state.get(node).copied().unwrap_or(0) == 0 {
            if let Some(cycle) = dfs_cycle(node, graph, &mut state) {
                return Some(cycle);
            }
        }
    }
    None
}

fn dfs_cycle<'a>(
    node: &'a str,
    graph: &HashMap<&'a str, Vec<&'a str>>,
    state: &mut HashMap<&'a str, u8>,
) -> Option<&'a str> {
    state.insert(node, 1);
    if let Some(neighbors) = graph.get(node) {
        for &next in neighbors {
            if !graph.contains_key(next) {
                continue;
            }
            match state.get(next).copied().unwrap_or(0) {
                1 => return Some(next),
                0 => {
                    if let Some(cycle) = dfs_cycle(next, graph, state) {
                        return Some(cycle);
                    }
                }
                _ => {}
            }
        }
    }
    state.insert(node, 2);
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::{WASI_CLI_STDERR_0_2_0, WASI_CLI_STDOUT_0_2_0};

    const VALID_CLI_YAML: &str = r#"
manifest_version: "1.0"
name: "pricing-cli"
version: "0.1.0"
kind: cli
entrypoint:
  component: "pricing"
components:
  - name: "pricing"
    source: "pricing.wasm"
    wit: "pricing.wit"
    depends_on: ["discounts"]
  - name: "discounts"
    source: "discounts.wasm"
contracts:
  - "wasma:pricing/calc@0.1.0"
capabilities:
  wit_interfaces:
    - "wasi:cli/stdout@0.2.0"
    - "wasi:cli/stderr@0.2.0"
limits:
  fuel: 100000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_external_calls: 0
  max_output_bytes: 65536
  max_concurrency: 1
config:
  currency: "USD"
tests:
  - "tests/pricing.yaml"
"#;

    #[test]
    fn parses_valid_cli_manifest_and_resolves_default_world() {
        let manifest = ApplicationManifest::from_yaml_str(VALID_CLI_YAML).expect("valid manifest");
        assert_eq!(manifest.kind, ApplicationKind::Cli);
        assert_eq!(manifest.resolved_world(), Some(DEFAULT_CLI_WORLD));

        let inspection = manifest.inspect();
        assert_eq!(inspection.schema_version, APP_INSPECTION_SCHEMA_VERSION);
        assert_eq!(inspection.component_count, 2);
        assert_eq!(inspection.requested_wit_interfaces.len(), 2);
    }

    #[test]
    fn requested_capabilities_never_self_grant() {
        let manifest = ApplicationManifest::from_yaml_str(VALID_CLI_YAML).expect("valid manifest");
        // Host only grants stdout, not stderr.
        let mut granted = HostPolicy::deny_all();
        granted.allow_wit_interface(WASI_CLI_STDOUT_0_2_0);

        let effective = manifest.effective_policy(&granted);
        assert!(effective.is_wit_interface_allowed(WASI_CLI_STDOUT_0_2_0));
        assert!(!effective.is_wit_interface_allowed(WASI_CLI_STDERR_0_2_0));
    }

    #[test]
    fn rejects_dependency_cycle_and_unknown_entrypoint() {
        let bad_yaml = r#"
manifest_version: "1.0"
name: "cyclic-app"
version: "0.1.0"
kind: http
entrypoint:
  component: "missing"
components:
  - name: "a"
    source: "a.wasm"
    depends_on: ["b"]
  - name: "b"
    source: "b.wasm"
    depends_on: ["a"]
limits:
  fuel: 0
"#;
        let err = ApplicationManifest::from_yaml_str(bad_yaml).unwrap_err();
        let AppManifestError::ValidationFailed(diags) = err else {
            panic!("expected ValidationFailed, got {err:?}");
        };
        let codes: Vec<&str> = diags.iter().map(|d| d.code.as_str()).collect();
        assert!(codes.contains(&"E_DEPENDENCY_CYCLE"), "codes: {codes:?}");
        assert!(
            codes.contains(&"E_UNKNOWN_ENTRYPOINT_COMPONENT"),
            "codes: {codes:?}"
        );
        assert!(codes.contains(&"E_INVALID_LIMIT"), "codes: {codes:?}");
    }

    #[test]
    fn rejects_unknown_fields_and_wildcards() {
        let unknown_field = r#"
manifest_version: "1.0"
name: "bad"
version: "0.1.0"
kind: cli
entrypoint:
  component: "main"
components:
  - name: "main"
    source: "main.wasm"
extra_field: true
"#;
        assert!(matches!(
            ApplicationManifest::from_yaml_str(unknown_field),
            Err(AppManifestError::ParseError(_))
        ));

        let wildcard_cap = r#"
manifest_version: "1.0"
name: "bad-cap"
version: "0.1.0"
kind: cli
entrypoint:
  component: "main"
components:
  - name: "main"
    source: "main.wasm"
capabilities:
  wit_interfaces:
    - "wasi:cli/*@0.2.0"
"#;
        let err = ApplicationManifest::from_yaml_str(wildcard_cap).unwrap_err();
        assert!(matches!(err, AppManifestError::ValidationFailed(_)));
    }
}
