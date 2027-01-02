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
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full};
use wasmtime::component::{Component as WtComponent, Linker, ResourceTable};
use wasmtime::{Config, Engine as WtEngine, Store, StoreLimits, StoreLimitsBuilder};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiImpl, WasiView};
use wasmtime_wasi_http::bindings::ProxyPre;
use wasmtime_wasi_http::bindings::http::types::{ErrorCode, Scheme};
use wasmtime_wasi_http::types::{HostFutureIncomingResponse, OutgoingRequestConfig};
use wasmtime_wasi_http::{WasiHttpCtx, WasiHttpImpl, WasiHttpView};

use crate::error::RuntimeError;
use crate::http::{
    DEFAULT_MAX_HTTP_BODY_BYTES, HttpMethod, HttpRequest, HttpResponse,
    WASI_HTTP_OUTGOING_HANDLER_0_2_0,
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

struct WasiHttpRequestState {
    wasi: WasiCtx,
    http: WasiHttpCtx,
    table: ResourceTable,
    limits: StoreLimits,
}

impl WasiHttpRequestState {
    fn new_ephemeral(limits: &ExecutionLimits) -> Self {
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

    /// Deny-by-default outbound HTTP override (`WI-032`). Real authorized outbound transport
    /// with DNS/SSRF/redirect enforcement is wired in `WI-033`.
    fn send_request(
        &mut self,
        _request: http::Request<wasmtime_wasi_http::body::HyperOutgoingBody>,
        _config: OutgoingRequestConfig,
    ) -> wasmtime_wasi_http::HttpResult<HostFutureIncomingResponse> {
        Err(ErrorCode::HttpRequestDenied.into())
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
    max_request_bytes: usize,
    max_response_bytes: usize,
    timeout: Duration,
}

impl WasiHttpHost {
    /// Compiles and pre-instantiates a `wasi:http/incoming-handler@0.2.x` component under
    /// strict selective linking governed by `policy`.
    ///
    /// Any component importing unauthorized interfaces (e.g., `wasi:filesystem/*`,
    /// `wasi:sockets/*`, or `wasi:http/outgoing-handler` without explicit grant) is rejected
    /// before handling any request.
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
            WasiHttpRequestState::new_ephemeral(&self.limits),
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
