//! Native WASI HTTP Preview 2 (`wasi:http/incoming-handler@0.2.x`) host runtime (`WI-032`, `ADR-020`).
//!
//! Executes externally compiled or Wasma-composed WebAssembly Component Model HTTP components
//! exporting `wasi:http/incoming-handler@0.2.x` under strict security invariants:
//!
//! - **Per-request ephemeral isolation (`ADR-005`):** fresh `Store`, `WasiCtx`, `WasiHttpCtx`,
//!   `ResourceTable`, and `StoreLimits` per incoming HTTP request.
//! - **Selective `Requested ∩ Granted` linking (`ADR-004`, `ADR-013`):** never uses wholesale
//!   `add_to_linker`; `wasi:sockets/*` and `wasi:filesystem/*` are never linked, and
//!   `wasi:http/outgoing-handler` is linked only when explicitly authorized by [`HostPolicy`].
//! - **Resource containment:** enforces `fuel` (with `fuel_async_yield_interval`), `epoch_deadline`,
//!   `StoreLimits` (linear memory & tables), request/response body size caps, and wall-clock timeout.

use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::time::Duration;

use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use wasmtime::component::{Component as WtComponent, Linker, ResourceTable};
use wasmtime::{Config, Engine as WtEngine, Store, StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiImpl, WasiView};
use wasmtime_wasi_http::bindings::ProxyPre;
use wasmtime_wasi_http::bindings::http::types::{ErrorCode, Scheme};
use wasmtime_wasi_http::body::HyperIncomingBody;
use wasmtime_wasi_http::types::{
    HostFutureIncomingResponse, IncomingResponse, OutgoingRequestConfig,
};
use wasmtime_wasi_http::{WasiHttpCtx, WasiHttpImpl, WasiHttpView};

use crate::capabilities::{CapabilityBudget, CapabilityProvider, CapabilityRequest};
use crate::error::RuntimeError;
use crate::http::{
    DEFAULT_MAX_HTTP_BODY_BYTES, HttpMethod, HttpRequest, HttpResponse, MockHttpProvider,
    OutgoingHttpError, OutgoingHttpPolicy, WASI_HTTP_OUTGOING_HANDLER_0_2_0,
};
use crate::inspect::ComponentInspection;
use crate::limits::ExecutionLimits;
use crate::policy::HostPolicy;

/// Default fuel budget per WASI HTTP request when none is specified.
pub const DEFAULT_WASI_HTTP_FUEL: u64 = 10_000_000;

/// Fuel interval at which async WASI HTTP guests yield back to the Tokio scheduler.
pub const DEFAULT_FUEL_YIELD_INTERVAL: u64 = 10_000;

/// Default per-request wall-clock execution timeout in milliseconds.
pub const DEFAULT_WASI_HTTP_TIMEOUT_MS: u64 = 5_000;

/// Returns `true` if a statically inspected component exports `wasi:http/incoming-handler@0.2.x`.
#[must_use]
pub fn is_wasi_http_component(inspection: &ComponentInspection) -> bool {
    inspection
        .exports
        .iter()
        .any(|e| e.name.starts_with("wasi:http/incoming-handler@0.2"))
        || inspection
            .functions
            .iter()
            .any(|f| f.full_name.starts_with("wasi:http/incoming-handler@0.2"))
}

/// Pluggable outgoing HTTP transport backend for `wasi:http/outgoing-handler@0.2.x` (`WI-033`).
#[derive(Clone, Default)]
pub enum OutgoingHttpBackend {
    /// Deny all outgoing HTTP requests (default).
    #[default]
    Denied,
    /// Real HTTP/1.1 transport governed by [`OutgoingHttpPolicy`] (DNS SSRF & redirect guards)
    /// and [`CapabilityBudget`] (call quotas, concurrent connections, payload sizes, timeouts).
    Real {
        policy: OutgoingHttpPolicy,
        budget: CapabilityBudget,
    },
    /// Deterministic offline [`MockHttpProvider`] (zero network sockets).
    Mock(Arc<MockHttpProvider>),
}

struct OutgoingConnGuard {
    counter: Arc<AtomicUsize>,
}

impl Drop for OutgoingConnGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::SeqCst);
    }
}

fn try_acquire_conn(counter: &Arc<AtomicUsize>, limit: usize) -> Option<OutgoingConnGuard> {
    loop {
        let cur = counter.load(Ordering::SeqCst);
        if cur >= limit {
            return None;
        }
        if counter
            .compare_exchange(cur, cur + 1, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
        {
            return Some(OutgoingConnGuard {
                counter: Arc::clone(counter),
            });
        }
    }
}

struct WasiHttpRequestState {
    wasi: WasiCtx,
    http: WasiHttpCtx,
    table: ResourceTable,
    limits: StoreLimits,
    outgoing: OutgoingHttpBackend,
    outgoing_calls: Arc<AtomicU32>,
    outgoing_active_conns: Arc<AtomicUsize>,
}

impl WasiHttpRequestState {
    fn new_ephemeral(
        limits: &ExecutionLimits,
        outgoing: OutgoingHttpBackend,
        outgoing_active_conns: Arc<AtomicUsize>,
    ) -> Self {
        let mut lb = StoreLimitsBuilder::new();
        if let Some(inst) = limits.instance_limits {
            lb = lb
                .memory_size(inst.max_memory_bytes)
                .table_elements(inst.max_table_elements as usize);
        }
        Self {
            // Deny-by-default WASI context: no host env, no preopened dirs, no host stdio inheritance.
            wasi: WasiCtxBuilder::new().build(),
            http: WasiHttpCtx::new(),
            table: ResourceTable::new(),
            limits: lb.build(),
            outgoing,
            outgoing_calls: Arc::new(AtomicU32::new(0)),
            outgoing_active_conns,
        }
    }
}

impl WasiView for WasiHttpRequestState {
    fn ctx(&mut self) -> &mut WasiCtx {
        &mut self.wasi
    }

    fn table(&mut self) -> &mut ResourceTable {
        &mut self.table
    }
}

impl WasiHttpView for WasiHttpRequestState {
    fn ctx(&mut self) -> &mut WasiHttpCtx {
        &mut self.http
    }

    fn table(&mut self) -> &mut ResourceTable {
        &mut self.table
    }

    /// Outgoing HTTP interceptor (`WI-033`): enforces `OutgoingHttpPolicy` (allowlists, DNS-resolved
    /// IP SSRF checks, redirect guards) and `CapabilityBudget` (or delegates to offline
    /// `MockHttpProvider`). Denied by default.
    fn send_request(
        &mut self,
        request: http::Request<wasmtime_wasi_http::body::HyperOutgoingBody>,
        config: OutgoingRequestConfig,
    ) -> wasmtime_wasi_http::HttpResult<HostFutureIncomingResponse> {
        let backend = self.outgoing.clone();
        let calls = Arc::clone(&self.outgoing_calls);
        let active_conns = Arc::clone(&self.outgoing_active_conns);

        match backend {
            OutgoingHttpBackend::Denied => Err(ErrorCode::HttpRequestDenied.into()),
            OutgoingHttpBackend::Mock(provider) => {
                let handle = wasmtime_wasi::runtime::spawn(async move {
                    Ok(execute_mock_outgoing(&provider, request, config).await)
                });
                Ok(HostFutureIncomingResponse::pending(handle))
            }
            OutgoingHttpBackend::Real { policy, budget } => {
                let handle = wasmtime_wasi::runtime::spawn(async move {
                    Ok(execute_real_outgoing(
                        &policy,
                        &budget,
                        &calls,
                        &active_conns,
                        request,
                        config,
                    )
                    .await)
                });
                Ok(HostFutureIncomingResponse::pending(handle))
            }
        }
    }
}

fn type_annotate_wasi<T, F>(val: F) -> F
where
    F: Fn(&mut T) -> WasiImpl<&mut T>,
{
    val
}

fn type_annotate_http<T, F>(val: F) -> F
where
    F: Fn(&mut T) -> WasiHttpImpl<&mut T>,
{
    val
}

/// Hosts an externally compiled or composed `wasi:http/incoming-handler@0.2.x` component
/// with per-request ephemeral `Store` isolation and selective `Requested ∩ Granted` linking.
pub struct WasiHttpHost {
    pre: Arc<ProxyPre<WasiHttpRequestState>>,
    rt: tokio::runtime::Runtime,
    limits: ExecutionLimits,
    outgoing: OutgoingHttpBackend,
    outgoing_active_conns: Arc<AtomicUsize>,
    max_request_bytes: usize,
    max_response_bytes: usize,
    timeout: Duration,
}

impl WasiHttpHost {
    /// Compiles and pre-instantiates a `wasi:http/incoming-handler@0.2.x` component under
    /// strict selective linking governed by `policy` (outgoing HTTP denied by default).
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeError`] if the component fails to compile, violates policy, or does
    /// not export `wasi:http/incoming-handler@0.2.x`.
    pub fn from_bytes(
        bytes: &[u8],
        policy: &HostPolicy,
        limits: ExecutionLimits,
        max_request_bytes: usize,
        max_response_bytes: usize,
        timeout_ms: u64,
    ) -> Result<Self, RuntimeError> {
        Self::from_bytes_with_outgoing(
            bytes,
            policy,
            OutgoingHttpBackend::Denied,
            limits,
            max_request_bytes,
            max_response_bytes,
            timeout_ms,
        )
    }

    /// Compiles and pre-instantiates a `wasi:http/incoming-handler@0.2.x` component with an
    /// explicit pluggable [`OutgoingHttpBackend`] (`Denied`, `Real`, or `Mock`) (`WI-033`).
    ///
    /// # Errors
    ///
    /// Returns [`RuntimeError`] if the component fails to compile, violates policy, or does
    /// not export `wasi:http/incoming-handler@0.2.x`.
    pub fn from_bytes_with_outgoing(
        bytes: &[u8],
        policy: &HostPolicy,
        outgoing: OutgoingHttpBackend,
        limits: ExecutionLimits,
        max_request_bytes: usize,
        max_response_bytes: usize,
        timeout_ms: u64,
    ) -> Result<Self, RuntimeError> {
        let mut config = Config::new();
        config.wasm_component_model(true);
        config.async_support(true);
        config.consume_fuel(true);
        config.epoch_interruption(true);
        config.native_unwind_info(true);

        let engine = WtEngine::new(&config).map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
        let component = WtComponent::new(&engine, bytes)
            .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;

        let mut linker: Linker<WasiHttpRequestState> = Linker::new(&engine);
        link_selective_wasi_http(&mut linker, policy)?;

        let instance_pre = linker.instantiate_pre(&component).map_err(|e| {
            RuntimeError::LoadFailed(format!(
                "WASI HTTP selective linking rejected component imports: {e}"
            ))
        })?;
        let pre = ProxyPre::new(instance_pre).map_err(|e| {
            RuntimeError::LoadFailed(format!(
                "Component does not satisfy wasi:http/proxy (incoming-handler@0.2.x): {e}"
            ))
        })?;

        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| RuntimeError::LoadFailed(format!("Failed to start Tokio runtime: {e}")))?;

        Ok(Self {
            pre: Arc::new(pre),
            rt,
            limits,
            outgoing,
            outgoing_active_conns: Arc::new(AtomicUsize::new(0)),
            max_request_bytes: max_request_bytes.min(DEFAULT_MAX_HTTP_BODY_BYTES),
            max_response_bytes: max_response_bytes.min(DEFAULT_MAX_HTTP_BODY_BYTES),
            timeout: Duration::from_millis(timeout_ms.max(100)),
        })
    }

    /// Synchronously handles one incoming [`HttpRequest`] inside a fresh ephemeral `Store`.
    #[must_use]
    pub fn handle(&self, req: &HttpRequest) -> HttpResponse {
        self.rt.block_on(self.handle_async(req))
    }

    /// Asynchronously handles one incoming [`HttpRequest`] inside a fresh ephemeral `Store`.
    #[allow(clippy::too_many_lines)]
    #[must_use]
    pub async fn handle_async(&self, req: &HttpRequest) -> HttpResponse {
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

        let hyper_req = match build_hyper_request(req) {
            Ok(r) => r,
            Err(msg) => {
                return HttpResponse::json(
                    400,
                    &serde_json::json!({
                        "error": "E_INVALID_HTTP_REQUEST",
                        "message": msg
                    }),
                    None,
                );
            }
        };

        let fuel_budget = self.limits.fuel_budget.unwrap_or(DEFAULT_WASI_HTTP_FUEL);
        let mut store = Store::new(
            self.pre.engine(),
            WasiHttpRequestState::new_ephemeral(
                &self.limits,
                self.outgoing.clone(),
                Arc::clone(&self.outgoing_active_conns),
            ),
        );
        store.limiter(|s| &mut s.limits);
        if let Err(err) = store.set_fuel(fuel_budget) {
            return HttpResponse::json(
                500,
                &serde_json::json!({
                    "error": "E_FUEL_CONFIG_FAILED",
                    "message": err.to_string()
                }),
                None,
            );
        }
        let _ = store.fuel_async_yield_interval(Some(DEFAULT_FUEL_YIELD_INTERVAL));
        store.set_epoch_deadline(1);

        let (sender, receiver) = tokio::sync::oneshot::channel();
        let incoming_req = match store
            .data_mut()
            .new_incoming_request(Scheme::Http, hyper_req)
        {
            Ok(r) => r,
            Err(err) => {
                return HttpResponse::json(
                    500,
                    &serde_json::json!({
                        "error": "E_WASI_HTTP_REQUEST_INIT_FAILED",
                        "message": err.to_string()
                    }),
                    None,
                );
            }
        };
        let outparam = match store.data_mut().new_response_outparam(sender) {
            Ok(o) => o,
            Err(err) => {
                return HttpResponse::json(
                    500,
                    &serde_json::json!({
                        "error": "E_WASI_HTTP_OUTPARAM_INIT_FAILED",
                        "message": err.to_string()
                    }),
                    None,
                );
            }
        };

        let pre = Arc::clone(&self.pre);
        let max_response_bytes = self.max_response_bytes;

        let exec_future = async move {
            let task = tokio::task::spawn(async move {
                let proxy = pre
                    .instantiate_async(&mut store)
                    .await
                    .map_err(|e| format!("instantiation failed: {e}"))?;

                proxy
                    .wasi_http_incoming_handler()
                    .call_handle(&mut store, incoming_req, outparam)
                    .await
                    .map_err(|e| format!("guest trapped: {e}"))?;

                let fuel_consumed = store
                    .get_fuel()
                    .ok()
                    .map(|rem| fuel_budget.saturating_sub(rem));
                Ok::<Option<u64>, String>(fuel_consumed)
            });

            match receiver.await {
                Ok(Ok(resp)) => {
                    let status = resp.status().as_u16();
                    let mut headers = BTreeMap::new();
                    for (k, v) in resp.headers() {
                        if let Ok(val_str) = v.to_str() {
                            headers.insert(k.as_str().to_string(), val_str.to_string());
                        }
                    }
                    let collected = resp
                        .into_body()
                        .collect()
                        .await
                        .map_err(|e| format!("failed to read guest response body: {e}"))?;
                    let body = collected.to_bytes().to_vec();
                    let fuel_consumed = match task.await {
                        Ok(Ok(fuel)) => fuel,
                        Ok(Err(err)) => return Err(err),
                        Err(join_err) => return Err(format!("guest task failed: {join_err}")),
                    };
                    if body.len() > max_response_bytes {
                        return Ok(HttpResponse::json(
                            502,
                            &serde_json::json!({
                                "error": "E_RESPONSE_TOO_LARGE",
                                "limit_bytes": max_response_bytes,
                                "actual_bytes": body.len()
                            }),
                            fuel_consumed,
                        ));
                    }
                    Ok(HttpResponse {
                        status,
                        headers,
                        body,
                        fuel_consumed,
                    })
                }
                Ok(Err(err_code)) => Err(format!("guest returned WASI HTTP error: {err_code:?}")),
                Err(_) => match task.await {
                    Ok(Err(trap)) => Err(format!("guest trapped before setting response: {trap}")),
                    Ok(Ok(_)) => {
                        Err("guest exited without invoking response-outparam::set".to_string())
                    }
                    Err(join_err) => Err(format!("guest task panicked: {join_err}")),
                },
            }
        };

        match tokio::time::timeout(self.timeout, exec_future).await {
            Ok(Ok(resp)) => resp,
            Ok(Err(msg)) => HttpResponse::json(
                500,
                &serde_json::json!({
                    "error": "E_WASI_HTTP_EXECUTION_FAILED",
                    "message": msg
                }),
                None,
            ),
            Err(_) => HttpResponse::json(
                504,
                &serde_json::json!({
                    "error": "E_WASI_HTTP_TIMEOUT",
                    "timeout_ms": self.timeout.as_millis()
                }),
                None,
            ),
        }
    }
}

/// Selectively links only the WASI interfaces required for `wasi:http/incoming-handler@0.2.x`
/// plus optional interfaces explicitly granted by `policy` (`Requested ∩ Granted`).
///
/// Never links `wasi:sockets/*` or `wasi:filesystem/*`.
fn link_selective_wasi_http(
    linker: &mut Linker<WasiHttpRequestState>,
    policy: &HostPolicy,
) -> Result<(), RuntimeError> {
    let wasi_closure = type_annotate_wasi::<WasiHttpRequestState, _>(|t| WasiImpl(t));
    let http_closure = type_annotate_http::<WasiHttpRequestState, _>(|t| WasiHttpImpl(t));

    // Minimal baseline required by `wasi:http/types` and `wasi:io` streams/poll for incoming requests.
    wasmtime_wasi::bindings::io::error::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    wasmtime_wasi::bindings::io::poll::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    wasmtime_wasi::bindings::io::streams::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    wasmtime_wasi::bindings::clocks::monotonic_clock::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    wasmtime_wasi::bindings::clocks::wall_clock::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    wasmtime_wasi::bindings::random::random::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;

    // Sandboxed (sink/empty, non-inherited) stdio interfaces mandated by the standard
    // `wasi:http/proxy@0.2.x` world so externally compiled `wasm32-wasip2` components link cleanly.
    wasmtime_wasi::bindings::cli::stdin::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    wasmtime_wasi::bindings::cli::stdout::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    wasmtime_wasi::bindings::cli::stderr::add_to_linker_get_host(linker, wasi_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;

    // Always link `wasi:http/types` for incoming-handler resource types.
    wasmtime_wasi_http::bindings::http::types::add_to_linker_get_host(linker, http_closure)
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;

    // Strictly opt-in interfaces (`Requested ∩ Granted`):
    // `wasi:http/outgoing-handler` is ONLY linked when explicitly granted by `HostPolicy`.
    // `wasi:sockets/*`, `wasi:filesystem/*`, and `wasi:cli/environment` are NEVER linked.
    if policy.is_wit_interface_allowed(WASI_HTTP_OUTGOING_HANDLER_0_2_0) {
        wasmtime_wasi_http::bindings::http::outgoing_handler::add_to_linker_get_host(
            linker,
            http_closure,
        )
        .map_err(|e| RuntimeError::LoadFailed(e.to_string()))?;
    }

    Ok(())
}

fn build_hyper_request<E: 'static>(
    req: &HttpRequest,
) -> Result<http::Request<BoxBody<Bytes, E>>, String> {
    let method = match req.method {
        HttpMethod::Get => http::Method::GET,
        HttpMethod::Post => http::Method::POST,
        HttpMethod::Put => http::Method::PUT,
        HttpMethod::Patch => http::Method::PATCH,
        HttpMethod::Delete => http::Method::DELETE,
        HttpMethod::Head => http::Method::HEAD,
        HttpMethod::Options => http::Method::OPTIONS,
    };

    let uri = if req.path.starts_with('/') {
        req.path.clone()
    } else {
        format!("/{}", req.path)
    };

    let mut builder = http::Request::builder().method(method).uri(&uri);
    let mut has_host = false;
    for (k, v) in &req.headers {
        if k.eq_ignore_ascii_case("host") {
            has_host = true;
        }
        builder = builder.header(k.as_str(), v.as_str());
    }
    if !has_host {
        builder = builder.header("host", "localhost");
    }
    let body: BoxBody<Bytes, E> = Full::new(Bytes::from(req.body.clone()))
        .map_err(|never| match never {})
        .boxed();
    builder
        .body(body)
        .map_err(|e| format!("invalid HTTP request metadata: {e}"))
}

fn map_outgoing_err(err: &OutgoingHttpError) -> ErrorCode {
    match err {
        OutgoingHttpError::SsrfBlocked { .. } => ErrorCode::DestinationIpProhibited,
        OutgoingHttpError::DestinationDenied { .. }
        | OutgoingHttpError::SchemeDenied { .. }
        | OutgoingHttpError::MethodDenied { .. }
        | OutgoingHttpError::HeaderDenied { .. } => ErrorCode::HttpRequestDenied,
        OutgoingHttpError::InvalidUrl { .. } => ErrorCode::HttpRequestUriInvalid,
        OutgoingHttpError::PayloadLimitExceeded { actual_bytes, .. } => {
            ErrorCode::HttpResponseBodySize(Some(*actual_bytes as u64))
        }
    }
}

fn extract_method_and_url(
    request: &http::Request<wasmtime_wasi_http::body::HyperOutgoingBody>,
    use_tls: bool,
) -> Result<(HttpMethod, String, BTreeMap<String, String>), ErrorCode> {
    let method =
        HttpMethod::parse(request.method().as_str()).ok_or(ErrorCode::HttpRequestMethodInvalid)?;

    let uri = request.uri();
    let scheme = uri
        .scheme_str()
        .unwrap_or(if use_tls { "https" } else { "http" });
    let authority = uri
        .authority()
        .map(http::uri::Authority::as_str)
        .or_else(|| request.headers().get("host").and_then(|v| v.to_str().ok()))
        .ok_or(ErrorCode::HttpRequestUriInvalid)?;
    let path_and_query = uri.path_and_query().map_or("/", |pq| pq.as_str());
    let full_url = format!("{scheme}://{authority}{path_and_query}");

    let mut headers = BTreeMap::new();
    for (k, v) in request.headers() {
        if let Ok(val) = v.to_str() {
            headers.insert(k.as_str().to_string(), val.to_string());
        }
    }

    Ok((method, full_url, headers))
}

fn build_incoming_response(
    resp: &HttpResponse,
    between_bytes_timeout: Duration,
) -> Result<IncomingResponse, ErrorCode> {
    let mut builder = http::Response::builder().status(resp.status);
    for (k, v) in &resp.headers {
        builder = builder.header(k.as_str(), v.as_str());
    }
    let body: HyperIncomingBody = Full::new(Bytes::from(resp.body.clone()))
        .map_err(|never| match never {})
        .boxed();
    let http_resp = builder
        .body(body)
        .map_err(|_| ErrorCode::InternalError(Some("invalid response headers".to_string())))?;
    Ok(IncomingResponse {
        resp: http_resp,
        worker: None,
        between_bytes_timeout,
    })
}

async fn execute_mock_outgoing(
    provider: &MockHttpProvider,
    request: http::Request<wasmtime_wasi_http::body::HyperOutgoingBody>,
    config: OutgoingRequestConfig,
) -> Result<IncomingResponse, ErrorCode> {
    let (method, url, headers) = extract_method_and_url(&request, config.use_tls)?;
    let collected = request
        .into_body()
        .collect()
        .await
        .map_err(|_| ErrorCode::HttpRequestDenied)?;
    let body = collected.to_bytes().to_vec();

    let payload = serde_json::to_vec(&HttpRequest {
        method,
        path: url,
        headers,
        body,
    })
    .map_err(|_| ErrorCode::InternalError(Some("serialize mock http request".to_string())))?;

    let cap_req = CapabilityRequest::new(WASI_HTTP_OUTGOING_HANDLER_0_2_0, "handle", payload);
    match provider.invoke(&cap_req) {
        Ok(cap_resp) => {
            let resp: HttpResponse = serde_json::from_slice(&cap_resp.payload)
                .map_err(|_| ErrorCode::InternalError(Some("decode mock response".to_string())))?;
            build_incoming_response(&resp, config.between_bytes_timeout)
        }
        Err(err) => Err(ErrorCode::InternalError(Some(err.to_string()))),
    }
}

#[allow(clippy::too_many_lines)]
async fn execute_real_outgoing(
    policy: &OutgoingHttpPolicy,
    budget: &CapabilityBudget,
    calls_counter: &Arc<AtomicU32>,
    active_conns: &Arc<AtomicUsize>,
    request: http::Request<wasmtime_wasi_http::body::HyperOutgoingBody>,
    config: OutgoingRequestConfig,
) -> Result<IncomingResponse, ErrorCode> {
    let (mut method, mut current_url, headers) = extract_method_and_url(&request, config.use_tls)?;
    let collected = request
        .into_body()
        .collect()
        .await
        .map_err(|_| ErrorCode::HttpRequestDenied)?;
    let req_body = collected.to_bytes().to_vec();

    if req_body.len() > budget.max_input_bytes {
        return Err(ErrorCode::HttpRequestBodySize(Some(req_body.len() as u64)));
    }

    let max_resp_bytes = policy.max_response_bytes.min(budget.max_output_bytes);
    let effective_timeout_ms = policy.timeout_ms.min(budget.timeout_ms).max(50);
    let total_timeout = Duration::from_millis(effective_timeout_ms);

    let max_conns = (budget.max_concurrency as usize).max(1);
    let _conn_guard =
        try_acquire_conn(active_conns, max_conns).ok_or(ErrorCode::ConnectionLimitReached)?;

    let mut redirects_followed: u8 = 0;

    let work = async {
        loop {
            // 1. Charge external call budget (independent of guest fuel).
            let call_num = calls_counter.fetch_add(1, Ordering::SeqCst) + 1;
            if call_num > budget.max_external_calls {
                return Err(ErrorCode::HttpRequestDenied);
            }

            // 2. Syntactic policy check (scheme, host allowlist, port, method, headers, static SSRF).
            policy
                .authorize_request(method, &current_url, &headers)
                .map_err(|e| map_outgoing_err(&e))?;

            let (scheme, host, port, path_and_query) = parse_target_parts(&current_url)?;
            if scheme != "http" {
                // Plain HTTP/1.1 socket transport; HTTPS requires TLS connector (deferred if needed).
                return Err(ErrorCode::TlsProtocolError);
            }

            // 3. DNS resolution + resolved-IP SSRF guard (mitigates DNS rebinding).
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), port))
                .await
                .map_err(|_| {
                    ErrorCode::DnsError(
                        wasmtime_wasi_http::bindings::http::types::DnsErrorPayload {
                            rcode: Some("NXDOMAIN".to_string()),
                            info_code: None,
                        },
                    )
                })?
                .collect();
            if addrs.is_empty() {
                return Err(ErrorCode::DestinationNotFound);
            }
            let ips: Vec<IpAddr> = addrs.iter().map(SocketAddr::ip).collect();
            policy
                .validate_resolved_ips(&host, &ips)
                .map_err(|e| map_outgoing_err(&e))?;

            // 4. Dial the exact validated SocketAddr (no second DNS lookup).
            let validated_addr = addrs[0];
            let resp = send_http1_over_tcp(
                validated_addr,
                &host,
                port,
                method,
                &path_and_query,
                &headers,
                &req_body,
                max_resp_bytes,
            )
            .await?;

            // 5. Handle HTTP redirects under the exact same policy + max_redirects cap.
            if matches!(resp.status, 301 | 302 | 303 | 307 | 308) {
                if let Some(location) = resp.headers.get("location") {
                    if redirects_followed >= policy.max_redirects {
                        return Err(ErrorCode::HttpRequestDenied);
                    }
                    redirects_followed += 1;
                    current_url = resolve_redirect_url(&scheme, &host, port, location)?;
                    if resp.status == 303 {
                        method = HttpMethod::Get;
                    }
                    continue;
                }
            }

            return build_incoming_response(&resp, config.between_bytes_timeout);
        }
    };

    tokio::time::timeout(total_timeout, work)
        .await
        .map_err(|_| ErrorCode::ConnectionTimeout)?
}

fn parse_target_parts(url: &str) -> Result<(String, String, u16, String), ErrorCode> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or(ErrorCode::HttpRequestUriInvalid)?;
    let (authority, path_tail) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let default_port = if scheme.eq_ignore_ascii_case("https") {
        443
    } else {
        80
    };
    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let (ipv6, tail) = bracketed
            .split_once(']')
            .ok_or(ErrorCode::HttpRequestUriInvalid)?;
        let port = if let Some(p) = tail.strip_prefix(':') {
            p.parse::<u16>()
                .map_err(|_| ErrorCode::HttpRequestUriInvalid)?
        } else {
            default_port
        };
        (ipv6.to_string(), port)
    } else if let Some((h, p)) = authority.rsplit_once(':') {
        let port = p
            .parse::<u16>()
            .map_err(|_| ErrorCode::HttpRequestUriInvalid)?;
        (h.to_string(), port)
    } else {
        (authority.to_string(), default_port)
    };
    Ok((
        scheme.to_ascii_lowercase(),
        host,
        port,
        path_tail.to_string(),
    ))
}

fn resolve_redirect_url(
    scheme: &str,
    host: &str,
    port: u16,
    location: &str,
) -> Result<String, ErrorCode> {
    let trimmed = location.trim();
    if trimmed.contains("://") {
        Ok(trimmed.to_string())
    } else if trimmed.starts_with('/') {
        Ok(format!("{scheme}://{host}:{port}{trimmed}"))
    } else {
        Err(ErrorCode::HttpRequestUriInvalid)
    }
}

#[allow(clippy::too_many_arguments)]
async fn send_http1_over_tcp(
    addr: SocketAddr,
    host: &str,
    port: u16,
    method: HttpMethod,
    path_and_query: &str,
    headers: &BTreeMap<String, String>,
    body: &[u8],
    max_response_bytes: usize,
) -> Result<HttpResponse, ErrorCode> {
    let mut stream = TcpStream::connect(addr)
        .await
        .map_err(|_| ErrorCode::ConnectionRefused)?;

    let mut wire = format!(
        "{} {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\nContent-Length: {}\r\n",
        method.as_str(),
        path_and_query,
        host,
        port,
        body.len()
    );
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("host")
            || k.eq_ignore_ascii_case("connection")
            || k.eq_ignore_ascii_case("content-length")
        {
            continue;
        }
        wire.push_str(k);
        wire.push_str(": ");
        wire.push_str(v);
        wire.push_str("\r\n");
    }
    wire.push_str("\r\n");

    stream
        .write_all(wire.as_bytes())
        .await
        .map_err(|_| ErrorCode::ConnectionWriteTimeout)?;
    if !body.is_empty() {
        stream
            .write_all(body)
            .await
            .map_err(|_| ErrorCode::ConnectionWriteTimeout)?;
    }
    stream
        .flush()
        .await
        .map_err(|_| ErrorCode::ConnectionWriteTimeout)?;

    // Read response bounded to headers (16 KiB) + max_response_bytes + 1 sentinel byte.
    let read_cap = max_response_bytes.saturating_add(16 * 1024 + 1);
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream
            .read(&mut buf)
            .await
            .map_err(|_| ErrorCode::ConnectionReadTimeout)?;
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
        if raw.len() > read_cap {
            return Err(ErrorCode::HttpResponseBodySize(Some(raw.len() as u64)));
        }
    }

    let header_end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or(ErrorCode::HttpProtocolError)?;
    let head_str =
        std::str::from_utf8(&raw[..header_end]).map_err(|_| ErrorCode::HttpProtocolError)?;
    let body_bytes = raw[header_end + 4..].to_vec();
    if body_bytes.len() > max_response_bytes {
        return Err(ErrorCode::HttpResponseBodySize(Some(
            body_bytes.len() as u64
        )));
    }

    let mut lines = head_str.lines();
    let status_line = lines.next().ok_or(ErrorCode::HttpProtocolError)?;
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or(ErrorCode::HttpProtocolError)?;

    let mut resp_headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            resp_headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    Ok(HttpResponse {
        status,
        headers: resp_headers,
        body: body_bytes,
        fuel_consumed: None,
    })
}
