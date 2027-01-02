//! WASI HTTP application runtime, SSRF-hardened outbound policy, deterministic mocks,
//! routing and declarative HTTP testing (`PLAN-003` / `EP-019` / `INI-040`..`INI-043`).
//!
//! # Security invariants (`ADR-004`, `ADR-005`, `ADR-013`)
//!
//! - **Per-request isolation:** every incoming HTTP request invokes the component in a fresh
//!   ephemeral Wasmtime `Store` with explicit fuel and memory limits.
//! - **Outbound HTTP deny-by-default & SSRF defense:** outbound requests are blocked unless
//!   explicitly authorized in [`OutgoingHttpPolicy`]; private IPv4/IPv6 ranges, loopback,
//!   link-local and cloud metadata endpoints (`169.254.169.254`) are unconditionally rejected
//!   by default.
//! - **Deterministic offline testing:** [`MockHttpProvider`] and [`run_http_test_suite`] verify
//!   HTTP status codes, headers, bodies and external service failures without network sockets.

use std::collections::{BTreeMap, VecDeque};
use std::net::IpAddr;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use wasmtime::component::Val;

use crate::capabilities::{
    CapabilityError, CapabilityProvider, CapabilityRequest, CapabilityResponse,
};
use crate::engine::Component;
use crate::limits::ExecutionLimits;

/// Canonical WASI HTTP 0.2.0 `incoming-handler` interface identifier.
pub const WASI_HTTP_INCOMING_HANDLER_0_2_0: &str = "wasi:http/incoming-handler@0.2.0";
/// Canonical WASI HTTP 0.2.0 `outgoing-handler` interface identifier.
pub const WASI_HTTP_OUTGOING_HANDLER_0_2_0: &str = "wasi:http/outgoing-handler@0.2.0";
/// Canonical WASI HTTP 0.2.0 `types` interface identifier.
pub const WASI_HTTP_TYPES_0_2_0: &str = "wasi:http/types@0.2.0";

/// Default maximum HTTP request/response payload size (1 MiB).
pub const DEFAULT_MAX_HTTP_BODY_BYTES: usize = 1024 * 1024;

/// Supported HTTP methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

impl HttpMethod {
    /// Parses a case-insensitive HTTP method string.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "GET" => Some(Self::Get),
            "POST" => Some(Self::Post),
            "PUT" => Some(Self::Put),
            "PATCH" => Some(Self::Patch),
            "DELETE" => Some(Self::Delete),
            "HEAD" => Some(Self::Head),
            "OPTIONS" => Some(Self::Options),
            _ => None,
        }
    }

    /// Canonical uppercase string representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
        }
    }
}

impl<'de> Deserialize<'de> for HttpMethod {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw)
            .ok_or_else(|| serde::de::Error::custom(format!("unsupported HTTP method '{raw}'")))
    }
}

/// Typed incoming or outgoing HTTP request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body: Vec<u8>,
}

impl HttpRequest {
    /// Creates a new HTTP request with empty headers and body.
    #[must_use]
    pub fn new(method: HttpMethod, path: impl Into<String>) -> Self {
        Self {
            method,
            path: path.into(),
            headers: BTreeMap::new(),
            body: Vec::new(),
        }
    }

    /// Sets a JSON UTF-8 body and `content-type: application/json`.
    #[must_use]
    pub fn with_json_body(mut self, json: impl Into<String>) -> Self {
        self.headers
            .insert("content-type".to_string(), "application/json".to_string());
        self.body = json.into().into_bytes();
        self
    }
}

/// Typed HTTP response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpResponse {
    pub status: u16,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fuel_consumed: Option<u64>,
}

impl HttpResponse {
    /// Creates a JSON HTTP response.
    #[must_use]
    pub fn json(status: u16, body: &serde_json::Value, fuel_consumed: Option<u64>) -> Self {
        let mut headers = BTreeMap::new();
        headers.insert("content-type".to_string(), "application/json".to_string());
        Self {
            status,
            headers,
            body: body.to_string().into_bytes(),
            fuel_consumed,
        }
    }

    /// Returns the response body decoded as UTF-8.
    ///
    /// # Errors
    ///
    /// Returns UTF-8 error if body is not valid UTF-8.
    pub fn body_utf8(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.body)
    }
}

/// Error taxonomy for outbound HTTP policy and SSRF controls (`INI-042`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OutgoingHttpError {
    /// Target URL could not be parsed.
    #[error("invalid outbound URL '{url}': {reason}")]
    InvalidUrl { url: String, reason: String },
    /// Scheme (`http`/`https`) is not permitted.
    #[error("outbound HTTP scheme '{scheme}' is not permitted")]
    SchemeDenied { scheme: String },
    /// Destination host/port is not in the explicit allowlist.
    #[error("outbound destination '{host}:{port}' is not authorized by policy")]
    DestinationDenied { host: String, port: u16 },
    /// Destination resolves to or specifies a blocked private, loopback, or metadata address.
    #[error("SSRF protection blocked private/metadata destination '{host}'")]
    SsrfBlocked { host: String },
    /// HTTP method is not permitted by policy.
    #[error("outbound HTTP method '{method}' is not permitted by policy")]
    MethodDenied { method: String },
    /// Header is not in the allowed header set (when restricted).
    #[error("outbound HTTP header '{header}' is not permitted by policy")]
    HeaderDenied { header: String },
    /// Request or response exceeded size budget.
    #[error("HTTP payload size {actual_bytes} exceeds limit of {max_bytes} bytes")]
    PayloadLimitExceeded {
        actual_bytes: usize,
        max_bytes: usize,
    },
}

/// Deny-by-default outbound HTTP policy with mandatory SSRF protections (`INI-042`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutgoingHttpPolicy {
    /// Explicitly authorized `(host, optional_port)` destinations. Empty = deny all.
    pub allowed_destinations: Vec<(String, Option<u16>)>,
    /// Allowed URL schemes (defaults to `["https"]`).
    pub allowed_schemes: Vec<String>,
    /// Allowed HTTP methods (defaults to `[GET, POST]`).
    pub allowed_methods: Vec<HttpMethod>,
    /// Optional allowlist of request headers (empty = allow standard non-restricted headers).
    pub allowed_headers: Vec<String>,
    /// Maximum allowed HTTP redirects (default `0` — redirects disabled).
    pub max_redirects: u8,
    /// Timeout budget in milliseconds.
    pub timeout_ms: u64,
    /// Maximum response size in bytes.
    pub max_response_bytes: usize,
    /// Block private IPv4/IPv6, loopback, link-local and cloud metadata hosts (default `true`).
    pub block_private_networks: bool,
}

impl Default for OutgoingHttpPolicy {
    fn default() -> Self {
        Self {
            allowed_destinations: Vec::new(),
            allowed_schemes: vec!["https".to_string()],
            allowed_methods: vec![HttpMethod::Get, HttpMethod::Post],
            allowed_headers: Vec::new(),
            max_redirects: 0,
            timeout_ms: 5_000,
            max_response_bytes: DEFAULT_MAX_HTTP_BODY_BYTES,
            block_private_networks: true,
        }
    }
}

impl OutgoingHttpPolicy {
    /// Authorizes an explicit host (any default port for the scheme) or host+port.
    pub fn allow_destination(&mut self, host: impl Into<String>, port: Option<u16>) {
        self.allowed_destinations
            .push((host.into().to_ascii_lowercase(), port));
    }

    /// Validates an outbound HTTP request URL, method, and headers against this policy and
    /// SSRF network boundary rules.
    ///
    /// # Errors
    ///
    /// Returns [`OutgoingHttpError`] if any policy or SSRF check fails.
    pub fn authorize_request(
        &self,
        method: HttpMethod,
        url: &str,
        headers: &BTreeMap<String, String>,
    ) -> Result<(), OutgoingHttpError> {
        if !self.allowed_methods.contains(&method) {
            return Err(OutgoingHttpError::MethodDenied {
                method: method.as_str().to_string(),
            });
        }

        let (scheme, host, port) = parse_http_url(url)?;
        if !self
            .allowed_schemes
            .iter()
            .any(|s| s.eq_ignore_ascii_case(&scheme))
        {
            return Err(OutgoingHttpError::SchemeDenied { scheme });
        }

        let host_lower = host.to_ascii_lowercase();
        if self.block_private_networks && is_blocked_ssrf_host(&host_lower) {
            return Err(OutgoingHttpError::SsrfBlocked { host: host_lower });
        }

        let dest_allowed = self.allowed_destinations.iter().any(|(h, p)| {
            h.eq_ignore_ascii_case(&host_lower) && p.is_none_or(|allowed_port| allowed_port == port)
        });
        if !dest_allowed {
            return Err(OutgoingHttpError::DestinationDenied {
                host: host_lower,
                port,
            });
        }

        if !self.allowed_headers.is_empty() {
            for h in headers.keys() {
                if !self
                    .allowed_headers
                    .iter()
                    .any(|allowed| allowed.eq_ignore_ascii_case(h))
                {
                    return Err(OutgoingHttpError::HeaderDenied { header: h.clone() });
                }
            }
        }

        Ok(())
    }

    /// Validates all DNS-resolved IP addresses against SSRF network boundaries (`WI-033`).
    ///
    /// Called immediately after DNS resolution and before establishing a TCP connection
    /// (mitigating DNS rebinding attacks where a public hostname resolves to a private/metadata IP).
    ///
    /// # Errors
    ///
    /// Returns [`OutgoingHttpError::SsrfBlocked`] if `block_private_networks` is enabled and any
    /// resolved IP belongs to a blocked private, loopback, link-local, CGNAT, or metadata range.
    pub fn validate_resolved_ips(
        &self,
        host: &str,
        ips: &[IpAddr],
    ) -> Result<(), OutgoingHttpError> {
        if !self.block_private_networks {
            return Ok(());
        }
        for &ip in ips {
            if is_blocked_ssrf_ip(ip) {
                return Err(OutgoingHttpError::SsrfBlocked {
                    host: format!("{host} (resolved to {ip})"),
                });
            }
        }
        Ok(())
    }
}

fn parse_http_url(url: &str) -> Result<(String, String, u16), OutgoingHttpError> {
    let Some((scheme, rest)) = url.split_once("://") else {
        return Err(OutgoingHttpError::InvalidUrl {
            url: url.to_string(),
            reason: "missing scheme '://'".to_string(),
        });
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err(OutgoingHttpError::InvalidUrl {
            url: url.to_string(),
            reason: "empty authority or forbidden userinfo '@'".to_string(),
        });
    }

    let default_port = if scheme.eq_ignore_ascii_case("https") {
        443
    } else if scheme.eq_ignore_ascii_case("http") {
        80
    } else {
        0
    };

    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = bracketed.split_once(']') else {
            return Err(OutgoingHttpError::InvalidUrl {
                url: url.to_string(),
                reason: "unclosed IPv6 bracket".to_string(),
            });
        };
        let port = if let Some(p_str) = tail.strip_prefix(':') {
            p_str
                .parse::<u16>()
                .map_err(|_| OutgoingHttpError::InvalidUrl {
                    url: url.to_string(),
                    reason: format!("invalid port '{p_str}'"),
                })?
        } else {
            default_port
        };
        (ipv6.to_string(), port)
    } else if let Some((h, p_str)) = authority.rsplit_once(':') {
        let port = p_str
            .parse::<u16>()
            .map_err(|_| OutgoingHttpError::InvalidUrl {
                url: url.to_string(),
                reason: format!("invalid port '{p_str}'"),
            })?;
        (h.to_string(), port)
    } else {
        (authority.to_string(), default_port)
    };

    if host.is_empty() {
        return Err(OutgoingHttpError::InvalidUrl {
            url: url.to_string(),
            reason: "empty host".to_string(),
        });
    }

    Ok((scheme.to_ascii_lowercase(), host, port))
}

/// Returns `true` when `ip` belongs to a loopback, private RFC1918/ULA, CGNAT (`100.64.0.0/10`),
/// link-local/cloud-metadata (`169.254.0.0/16`, `fe80::/10`), unspecified, broadcast, or
/// IPv4-mapped IPv6 private address (`WI-033`).
#[must_use]
pub fn is_blocked_ssrf_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || (v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64)
        }
        IpAddr::V6(v6) => {
            v6.is_loopback()
                || v6.is_unspecified()
                || (v6.segments()[0] & 0xfe00) == 0xfc00 // fc00::/7 ULA
                || (v6.segments()[0] & 0xffc0) == 0xfe80 // fe80::/10 link-local
                || v6
                    .to_ipv4_mapped()
                    .is_some_and(|v4| is_blocked_ssrf_ip(IpAddr::V4(v4)))
        }
    }
}

/// Returns `true` when `host` is a loopback, private RFC1918/ULA, link-local, or cloud metadata
/// address that must be blocked by SSRF protections.
#[allow(clippy::case_sensitive_file_extension_comparisons)]
#[must_use]
pub fn is_blocked_ssrf_host(host: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    let trimmed = lower.trim_end_matches('.');
    if trimmed == "localhost"
        || trimmed.ends_with(".localhost")
        || trimmed.ends_with(".local")
        || trimmed.ends_with(".internal")
        || trimmed == "metadata.google.internal"
    {
        return true;
    }

    if let Ok(ip) = trimmed.parse::<IpAddr>() {
        return is_blocked_ssrf_ip(ip);
    }

    false
}

/// Route binding mapping `(method, path)` to an exported component function (`INI-041`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRoute {
    pub method: HttpMethod,
    pub path: String,
    pub function: String,
}

/// Deterministic HTTP router dispatching requests to exported WASM functions (`INI-041`).
#[derive(Debug, Clone, Default)]
pub struct HttpRouter {
    routes: Vec<HttpRoute>,
}

impl HttpRouter {
    /// Creates an empty router.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a route mapping `(method, path)` to an exported component function.
    pub fn add_route(
        &mut self,
        method: HttpMethod,
        path: impl Into<String>,
        function: impl Into<String>,
    ) {
        self.routes.push(HttpRoute {
            method,
            path: path.into(),
            function: function.into(),
        });
    }

    /// Resolves `(method, request_path)` to `(function_name, path_params)`.
    #[must_use]
    pub fn match_route(
        &self,
        method: HttpMethod,
        request_path: &str,
    ) -> Option<(&str, BTreeMap<String, String>)> {
        let clean_path = request_path.split('?').next().unwrap_or(request_path);
        for route in &self.routes {
            if route.method != method {
                continue;
            }
            if let Some(params) = match_path_pattern(&route.path, clean_path) {
                return Some((route.function.as_str(), params));
            }
        }
        None
    }
}

fn match_path_pattern(pattern: &str, actual: &str) -> Option<BTreeMap<String, String>> {
    let p_segs: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let a_segs: Vec<&str> = actual.trim_matches('/').split('/').collect();
    if p_segs.len() != a_segs.len() {
        return None;
    }
    let mut params = BTreeMap::new();
    for (p, a) in p_segs.iter().zip(a_segs.iter()) {
        if let Some(name) = p.strip_prefix(':') {
            params.insert(name.to_string(), (*a).to_string());
        } else if p != a {
            return None;
        }
    }
    Some(params)
}

/// Hosts a compiled Wasma component behind an HTTP router with per-request ephemeral `Store`
/// isolation and explicit payload/fuel/memory limits (`INI-040`, `INI-041`).
pub struct HttpAppHost {
    component: Component,
    router: HttpRouter,
    limits: ExecutionLimits,
    max_request_bytes: usize,
}

impl HttpAppHost {
    /// Creates a new isolated HTTP host for `component` and `router`.
    #[must_use]
    pub const fn new(
        component: Component,
        router: HttpRouter,
        limits: ExecutionLimits,
        max_request_bytes: usize,
    ) -> Self {
        Self {
            component,
            router,
            limits,
            max_request_bytes,
        }
    }

    /// Handles a single incoming HTTP request in a fresh ephemeral `Store`.
    ///
    /// Expects a JSON object or JSON array in `req.body` matching the target exported function's
    /// parameter names/order, and returns a structured JSON [`HttpResponse`].
    #[must_use]
    pub fn handle(&self, req: &HttpRequest) -> HttpResponse {
        if req.body.len() > self.max_request_bytes {
            return HttpResponse::json(
                413,
                &serde_json::json!({
                    "error": "E_PAYLOAD_TOO_LARGE",
                    "limit_bytes": self.max_request_bytes,
                    "actual_bytes": req.body.len()
                }),
                None,
            );
        }

        let Some((func_name, _path_params)) = self.router.match_route(req.method, &req.path) else {
            return HttpResponse::json(
                404,
                &serde_json::json!({
                    "error": "E_ROUTE_NOT_FOUND",
                    "method": req.method.as_str(),
                    "path": req.path
                }),
                None,
            );
        };

        let inspection = self.component.inspect();
        let Some(sig) = inspection
            .functions
            .iter()
            .find(|f| f.full_name == func_name || f.name == func_name)
        else {
            return HttpResponse::json(
                500,
                &serde_json::json!({
                    "error": "E_FUNCTION_NOT_FOUND",
                    "function": func_name
                }),
                None,
            );
        };

        let vals = match decode_json_args(&req.body, &sig.params) {
            Ok(v) => v,
            Err(msg) => {
                return HttpResponse::json(
                    400,
                    &serde_json::json!({
                        "error": "E_INVALID_REQUEST_BODY",
                        "message": msg
                    }),
                    None,
                );
            }
        };

        match self
            .component
            .invoke_with_limits(&sig.full_name, &vals, &self.limits)
        {
            Ok(report) => {
                let result_json = match report.values.as_slice() {
                    [] => serde_json::Value::Null,
                    [single] => val_to_json(single),
                    many => serde_json::Value::Array(many.iter().map(val_to_json).collect()),
                };
                HttpResponse::json(
                    200,
                    &serde_json::json!({
                        "result": result_json,
                        "fuel_consumed": report.fuel_consumed
                    }),
                    report.fuel_consumed,
                )
            }
            Err(err) => HttpResponse::json(
                500,
                &serde_json::json!({
                    "error": "E_RUNTIME_EXECUTION_FAILED",
                    "message": err.to_string()
                }),
                None,
            ),
        }
    }
}

fn decode_json_args(
    body: &[u8],
    params: &[crate::inspect::ParamDescriptor],
) -> Result<Vec<Val>, String> {
    if params.is_empty() {
        return Ok(Vec::new());
    }
    let parsed: serde_json::Value =
        serde_json::from_slice(body).map_err(|e| format!("malformed JSON body: {e}"))?;

    let raw_items: Vec<&serde_json::Value> = match &parsed {
        serde_json::Value::Array(arr) => {
            if arr.len() != params.len() {
                return Err(format!(
                    "expected {} argument(s), got {}",
                    params.len(),
                    arr.len()
                ));
            }
            arr.iter().collect()
        }
        serde_json::Value::Object(map) => {
            let mut ordered = Vec::with_capacity(params.len());
            for p in params {
                let val = map
                    .get(&p.name)
                    .or_else(|| map.get(&p.name.replace('-', "_")))
                    .ok_or_else(|| format!("missing required field '{}'", p.name))?;
                ordered.push(val);
            }
            ordered
        }
        _ => {
            return Err("request body must be a JSON object or array".to_string());
        }
    };

    let mut out = Vec::with_capacity(params.len());
    for (p, v) in params.iter().zip(raw_items.into_iter()) {
        out.push(json_to_val(v, &p.type_name)?);
    }
    Ok(out)
}

fn json_to_val(v: &serde_json::Value, ty: &str) -> Result<Val, String> {
    match ty {
        "s32" | "i32" => v
            .as_i64()
            .and_then(|n| i32::try_from(n).ok())
            .map(Val::S32)
            .ok_or_else(|| format!("expected i32, got {v}")),
        "s64" | "i64" => v
            .as_i64()
            .map(Val::S64)
            .ok_or_else(|| format!("expected i64, got {v}")),
        "bool" => v
            .as_bool()
            .map(Val::Bool)
            .ok_or_else(|| format!("expected bool, got {v}")),
        "string" => v
            .as_str()
            .map(|s| Val::String(s.to_string()))
            .ok_or_else(|| format!("expected string, got {v}")),
        other => Err(format!("unsupported HTTP JSON argument type '{other}'")),
    }
}

fn val_to_json(val: &Val) -> serde_json::Value {
    match val {
        Val::Bool(b) => serde_json::Value::Bool(*b),
        Val::S32(n) => serde_json::json!(n),
        Val::S64(n) => serde_json::json!(n),
        Val::U32(n) => serde_json::json!(n),
        Val::U64(n) => serde_json::json!(n),
        Val::String(s) => serde_json::Value::String(s.clone()),
        Val::Option(opt) => opt
            .as_ref()
            .map_or(serde_json::Value::Null, |v| val_to_json(v)),
        Val::Result(res) => match res {
            Ok(inner) => serde_json::json!({
                "ok": inner.as_ref().map_or(serde_json::Value::Null, |v| val_to_json(v))
            }),
            Err(inner) => serde_json::json!({
                "err": inner.as_ref().map_or(serde_json::Value::Null, |v| val_to_json(v))
            }),
        },
        Val::List(items) => serde_json::Value::Array(items.iter().map(val_to_json).collect()),
        Val::Record(fields) => {
            let mut map = serde_json::Map::new();
            for (k, v) in fields {
                map.insert(k.clone(), val_to_json(v));
            }
            serde_json::Value::Object(map)
        }
        other => serde_json::Value::String(format!("{other:?}")),
    }
}

/// Declarative HTTP acceptance test case (`INI-043`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpTestCase {
    pub id: String,
    pub method: HttpMethod,
    pub path: String,
    #[serde(default)]
    pub body: Option<String>,
    pub expected_status: u16,
    #[serde(default)]
    pub expected_body_contains: Option<String>,
}

/// Outcome of executing a single [`HttpTestCase`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HttpTestCaseOutcome {
    pub id: String,
    pub passed: bool,
    pub actual_status: u16,
    pub fuel_consumed: Option<u64>,
    pub failure_reason: Option<String>,
}

/// Executes a declarative slice of [`HttpTestCase`]s against an [`HttpAppHost`] offline.
#[must_use]
pub fn run_http_test_suite(host: &HttpAppHost, cases: &[HttpTestCase]) -> Vec<HttpTestCaseOutcome> {
    cases
        .iter()
        .map(|case| {
            let mut req = HttpRequest::new(case.method, &case.path);
            if let Some(ref b) = case.body {
                req = req.with_json_body(b.clone());
            }
            let resp = host.handle(&req);
            let mut failure = None;
            if resp.status != case.expected_status {
                failure = Some(format!(
                    "expected status {}, got {}",
                    case.expected_status, resp.status
                ));
            } else if let Some(ref expected_sub) = case.expected_body_contains {
                let body_str = String::from_utf8_lossy(&resp.body);
                if !body_str.contains(expected_sub.as_str()) {
                    failure = Some(format!(
                        "response body '{body_str}' does not contain '{expected_sub}'"
                    ));
                }
            }
            HttpTestCaseOutcome {
                id: case.id.clone(),
                passed: failure.is_none(),
                actual_status: resp.status,
                fuel_consumed: resp.fuel_consumed,
                failure_reason: failure,
            }
        })
        .collect()
}

/// Deterministic offline mock provider for `wasi:http/outgoing-handler@0.2.0` (`INI-042`).
///
/// Enforces [`OutgoingHttpPolicy`] (including SSRF checks) before returning scripted responses.
#[derive(Debug)]
pub struct MockHttpProvider {
    policy: OutgoingHttpPolicy,
    scripted: Mutex<VecDeque<Result<HttpResponse, CapabilityError>>>,
}

impl MockHttpProvider {
    /// Creates a new policy-enforcing HTTP mock provider.
    #[must_use]
    pub const fn new(policy: OutgoingHttpPolicy) -> Self {
        Self {
            policy,
            scripted: Mutex::new(VecDeque::new()),
        }
    }

    /// Enqueues a scripted HTTP response.
    pub fn push_response(&self, resp: HttpResponse) {
        if let Ok(mut q) = self.scripted.lock() {
            q.push_back(Ok(resp));
        }
    }

    /// Enqueues a scripted external failure (e.g. timeout or network error).
    pub fn push_failure(&self, err: CapabilityError) {
        if let Ok(mut q) = self.scripted.lock() {
            q.push_back(Err(err));
        }
    }
}

impl CapabilityProvider for MockHttpProvider {
    fn interface_id(&self) -> &str {
        WASI_HTTP_OUTGOING_HANDLER_0_2_0
    }

    fn invoke(&self, req: &CapabilityRequest) -> Result<CapabilityResponse, CapabilityError> {
        let http_req: HttpRequest =
            serde_json::from_slice(&req.payload).map_err(|e| CapabilityError::ProviderFailure {
                code: "E_INVALID_HTTP_PAYLOAD".to_string(),
                message: e.to_string(),
            })?;

        self.policy
            .authorize_request(http_req.method, &http_req.path, &http_req.headers)
            .map_err(|e| CapabilityError::ProviderFailure {
                code: "E_OUTGOING_HTTP_POLICY_DENIED".to_string(),
                message: e.to_string(),
            })?;

        let next = self.scripted.lock().ok().and_then(|mut q| q.pop_front());
        let resp = next.unwrap_or_else(|| {
            Err(CapabilityError::ProviderFailure {
                code: "E_MOCK_HTTP_EXHAUSTED".to_string(),
                message: "no scripted HTTP response remaining".to_string(),
            })
        })?;

        if resp.body.len() > self.policy.max_response_bytes {
            return Err(CapabilityError::OutputSizeExceeded {
                actual_bytes: resp.body.len(),
                max_bytes: self.policy.max_response_bytes,
            });
        }

        let bytes = serde_json::to_vec(&resp).map_err(|e| CapabilityError::ProviderFailure {
            code: "E_HTTP_SERIALIZE".to_string(),
            message: e.to_string(),
        })?;
        Ok(CapabilityResponse::new(bytes))
    }
}
