//! Integration tests for native `wasi:http/incoming-handler@0.2.x` runtime (`WI-032`).
//!
//! Executes the externally compiled `wasm32-wasip2` component (`tests/fixtures/wasi_http_echo.wasm`)
//! to prove:
//! - AC-01 & AC-02: full control over status, headers, method, path+query, and body via WASI HTTP resources.
//! - AC-03: per-request ephemeral `Store` & `ResourceTable` isolation (guest static counter stays `1`).
//! - AC-04: fuel, payload size (`413`), and response size (`502`) containment.
//! - AC-05: selective `Requested ∩ Granted` linking rejects `wasi:sockets/*`, `wasi:filesystem/*`,
//!   and unauthorized `wasi:http/outgoing-handler` before instantiation.

#![cfg(feature = "wasi-http")]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread;

use wasma_runtime::{
    DEFAULT_MAX_HTTP_BODY_BYTES, DEFAULT_WASI_HTTP_TIMEOUT_MS, Engine, ExecutionLimits, HostPolicy,
    HttpMethod, HttpRequest, InstanceLimits, WasiHttpHost, is_wasi_http_component,
};

const ECHO_COMPONENT_BYTES: &[u8] = include_bytes!("fixtures/wasi_http_echo.wasm");

#[test]
fn wi032_executes_external_wasi_http_component_with_full_request_response_fidelity() {
    // 1. Static inspection detects native `wasi:http/incoming-handler@0.2.x` export
    let sync_engine = Engine::new().expect("sync engine");
    let comp = sync_engine
        .load_component(ECHO_COMPONENT_BYTES)
        .expect("load external component");
    assert!(
        is_wasi_http_component(&comp.inspect()),
        "external wasm32-wasip2 component must be detected as WASI HTTP"
    );

    // 2. Host under deny-all policy (no outgoing HTTP, no filesystem, no sockets)
    let host = WasiHttpHost::from_bytes(
        ECHO_COMPONENT_BYTES,
        &HostPolicy::deny_all(),
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            instance_limits: Some(InstanceLimits::default()),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("initialize WasiHttpHost");

    // 3. POST /created?tier=vip with custom header & body -> 201 Created + custom response headers
    let mut headers = BTreeMap::new();
    headers.insert("x-client-tag".to_string(), "alpha-tenant".to_string());
    let req = HttpRequest {
        method: HttpMethod::Post,
        path: "/created?tier=vip".to_string(),
        headers,
        body: b"hello from host".to_vec(),
    };
    let resp = host.handle(&req);
    assert_eq!(
        resp.status,
        201,
        "guest must control HTTP 201 status; body={}",
        String::from_utf8_lossy(&resp.body)
    );
    assert_eq!(
        resp.headers.get("x-wasma-guest").map(String::as_str),
        Some("native-wasi-http")
    );
    assert_eq!(
        resp.headers.get("x-guest-counter").map(String::as_str),
        Some("1")
    );
    assert!(
        resp.fuel_consumed.is_some_and(|f| f > 0),
        "fuel_consumed must be measured"
    );

    let json: serde_json::Value =
        serde_json::from_slice(&resp.body).expect("guest response is JSON");
    assert_eq!(json["method"], "POST");
    assert_eq!(json["path"], "/created?tier=vip");
    assert_eq!(json["tag"], "alpha-tenant");
    assert_eq!(json["body"], "hello from host");
    assert_eq!(json["counter"], 1);

    // 4. GET /not-found -> 404 Not Found
    let resp_404 = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/not-found".to_string(),
        headers: BTreeMap::new(),
        body: Vec::new(),
    });
    assert_eq!(resp_404.status, 404);
}

#[test]
fn wi032_ephemeral_store_prevents_state_leakage_across_concurrent_requests() {
    let host = Arc::new(
        WasiHttpHost::from_bytes(
            ECHO_COMPONENT_BYTES,
            &HostPolicy::deny_all(),
            ExecutionLimits {
                fuel_budget: Some(5_000_000),
                ..ExecutionLimits::default()
            },
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_WASI_HTTP_TIMEOUT_MS,
        )
        .expect("init WasiHttpHost"),
    );

    let handles: Vec<_> = (0..6)
        .map(|i| {
            let h = Arc::clone(&host);
            thread::spawn(move || {
                let resp = h.handle(&HttpRequest {
                    method: HttpMethod::Get,
                    path: format!("/req/{i}"),
                    headers: BTreeMap::new(),
                    body: Vec::new(),
                });
                assert_eq!(resp.status, 200);
                let json: serde_json::Value =
                    serde_json::from_slice(&resp.body).expect("valid JSON");
                assert_eq!(
                    json["counter"], 1,
                    "guest static counter must always be 1 (fresh Store per request)"
                );
            })
        })
        .collect();

    for handle in handles {
        handle.join().expect("request thread");
    }
}

#[test]
fn wi032_enforces_payload_response_and_fuel_limits() {
    // 1. Payload size cap -> 413
    let host_small_req = WasiHttpHost::from_bytes(
        ECHO_COMPONENT_BYTES,
        &HostPolicy::deny_all(),
        ExecutionLimits::default(),
        16,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init host");
    let resp_413 = host_small_req.handle(&HttpRequest {
        method: HttpMethod::Post,
        path: "/echo".to_string(),
        headers: BTreeMap::new(),
        body: vec![b'x'; 64],
    });
    assert_eq!(resp_413.status, 413);

    // 2. Response size cap -> 502
    let host_small_resp = WasiHttpHost::from_bytes(
        ECHO_COMPONENT_BYTES,
        &HostPolicy::deny_all(),
        ExecutionLimits::default(),
        DEFAULT_MAX_HTTP_BODY_BYTES,
        16,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init host");
    let resp_502 = host_small_resp.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/echo".to_string(),
        headers: BTreeMap::new(),
        body: Vec::new(),
    });
    assert_eq!(resp_502.status, 502);

    // 3. Exhausted fuel budget -> controlled 500 error (no host crash)
    let host_tiny_fuel = WasiHttpHost::from_bytes(
        ECHO_COMPONENT_BYTES,
        &HostPolicy::deny_all(),
        ExecutionLimits {
            fuel_budget: Some(10),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init host");
    let resp_fuel = host_tiny_fuel.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/echo".to_string(),
        headers: BTreeMap::new(),
        body: Vec::new(),
    });
    assert_eq!(resp_fuel.status, 500);
    assert!(
        String::from_utf8_lossy(&resp_fuel.body).contains("E_WASI_HTTP_EXECUTION_FAILED"),
        "expected controlled fuel trap diagnostic"
    );
}

#[test]
fn wi032_rejects_unauthorized_wasi_imports_at_load_time() {
    for (label, wat_src) in [
        (
            "wasi:http/outgoing-handler",
            r#"(component (import "wasi:http/outgoing-handler@0.2.0" (instance (export "handle" (func)))))"#,
        ),
        (
            "wasi:sockets/tcp",
            r#"(component (import "wasi:sockets/tcp@0.2.0" (instance (export "create-tcp-socket" (func)))))"#,
        ),
        (
            "wasi:filesystem/types",
            r#"(component (import "wasi:filesystem/types@0.2.0" (instance (export "filesystem-error-code" (func)))))"#,
        ),
    ] {
        let bytes = wat::parse_str(wat_src).expect("parse wat");
        let res = WasiHttpHost::from_bytes(
            &bytes,
            &HostPolicy::deny_all(),
            ExecutionLimits::default(),
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_WASI_HTTP_TIMEOUT_MS,
        );
        assert!(
            res.is_err(),
            "component importing unauthorized '{label}' must be rejected before instantiation"
        );
    }
}
