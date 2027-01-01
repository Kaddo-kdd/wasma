//! Integration and security tests for Wasma HTTP platform (`PLAN-003` / `EP-019` / `WI-028`).

use std::collections::BTreeMap;
use std::sync::Arc;

use wasma_compiler::compile_ir_to_wasm;
use wasma_runtime::{
    CapabilityBudget, CapabilityError, CapabilityMeter, CapabilityRegistry, CapabilityRequest,
    Engine, ExecutionLimits, HostPolicy, HttpAppHost, HttpMethod, HttpRequest, HttpResponse,
    HttpRouter, HttpTestCase, MockHttpProvider, OutgoingHttpError, OutgoingHttpPolicy,
    WASI_HTTP_OUTGOING_HANDLER_0_2_0, run_http_test_suite,
};

#[test]
fn outgoing_http_policy_blocks_ssrf_private_networks_and_unlisted_hosts() {
    let mut policy = OutgoingHttpPolicy::default();
    policy.allow_destination("api.inventory.example", Some(443));
    // Even if someone mistakenly allowlisted metadata IP, SSRF guard still blocks it.
    policy.allow_destination("169.254.169.254", Some(80));
    policy.allowed_schemes = vec!["https".to_string(), "http".to_string()];

    let headers = BTreeMap::new();

    // Allowed public destination
    assert!(
        policy
            .authorize_request(
                HttpMethod::Get,
                "https://api.inventory.example/v1/items",
                &headers
            )
            .is_ok()
    );

    // Cloud metadata endpoint -> SSRF blocked
    assert!(matches!(
        policy.authorize_request(
            HttpMethod::Get,
            "http://169.254.169.254/latest/meta-data/",
            &headers
        ),
        Err(OutgoingHttpError::SsrfBlocked { .. })
    ));

    // Loopback IPv4, RFC1918 private, and IPv6 loopback -> SSRF blocked
    for blocked in [
        "http://127.0.0.1:8080/admin",
        "http://localhost:3000/secret",
        "http://10.0.0.5/internal",
        "http://192.168.1.1/router",
        "http://[::1]:8080/local",
    ] {
        assert!(
            matches!(
                policy.authorize_request(HttpMethod::Get, blocked, &headers),
                Err(OutgoingHttpError::SsrfBlocked { .. })
            ),
            "expected SsrfBlocked for {blocked}"
        );
    }

    // Unlisted public host -> DestinationDenied
    assert!(matches!(
        policy.authorize_request(HttpMethod::Get, "https://evil.example/steal", &headers),
        Err(OutgoingHttpError::DestinationDenied { .. })
    ));

    // Disallowed method -> MethodDenied
    assert!(matches!(
        policy.authorize_request(
            HttpMethod::Delete,
            "https://api.inventory.example/v1/items/1",
            &headers
        ),
        Err(OutgoingHttpError::MethodDenied { .. })
    ));
}

#[test]
fn http_app_host_routes_executes_isolated_and_runs_declarative_suite() {
    let ir = serde_json::json!({
        "ir_version": "0.1",
        "spec_version": 1,
        "functions": [
            {
                "name": "apply_discount",
                "export": true,
                "params": [
                    { "name": "price", "type": "i32" },
                    { "name": "discount", "type": "i32" }
                ],
                "returns": "i32",
                "requirements": ["HTTP-01"],
                "body": {
                    "op": "sub",
                    "left": { "op": "param", "name": "price" },
                    "right": { "op": "param", "name": "discount" }
                }
            }
        ]
    });

    let wasm = compile_ir_to_wasm(&ir).expect("compile pricing component");
    let engine = Engine::new().expect("engine");
    let component = engine.load_component(&wasm).expect("load component");

    let mut router = HttpRouter::new();
    router.add_route(HttpMethod::Post, "/v1/discount", "apply_discount");

    let limits = ExecutionLimits {
        fuel_budget: Some(50_000),
        ..ExecutionLimits::default()
    };
    let host = HttpAppHost::new(component, router, limits, 1024);

    let cases = vec![
        HttpTestCase {
            id: "valid-discount".to_string(),
            method: HttpMethod::Post,
            path: "/v1/discount".to_string(),
            body: Some(r#"[1000, 150]"#.to_string()),
            expected_status: 200,
            expected_body_contains: Some(r#""result":850"#.to_string()),
        },
        HttpTestCase {
            id: "unknown-route-404".to_string(),
            method: HttpMethod::Get,
            path: "/v1/unknown".to_string(),
            body: None,
            expected_status: 404,
            expected_body_contains: Some("E_ROUTE_NOT_FOUND".to_string()),
        },
        HttpTestCase {
            id: "invalid-json-400".to_string(),
            method: HttpMethod::Post,
            path: "/v1/discount".to_string(),
            body: Some("not-json".to_string()),
            expected_status: 400,
            expected_body_contains: Some("E_INVALID_REQUEST_BODY".to_string()),
        },
    ];

    let outcomes = run_http_test_suite(&host, &cases);
    assert_eq!(outcomes.len(), 3);
    for o in &outcomes {
        assert!(o.passed, "case '{}' failed: {:?}", o.id, o.failure_reason);
    }

    // Payload exceeding max_request_bytes (1024) returns 413
    let huge = HttpRequest::new(HttpMethod::Post, "/v1/discount").with_json_body("x".repeat(2048));
    assert_eq!(host.handle(&huge).status, 413);
}

#[test]
fn mock_outgoing_http_provider_enforces_policy_and_capability_budget() {
    let mut http_policy = OutgoingHttpPolicy::default();
    http_policy.allow_destination("inventory.example", Some(443));

    let mock = Arc::new(MockHttpProvider::new(http_policy));
    mock.push_response(HttpResponse::json(
        200,
        &serde_json::json!({ "available": true }),
        None,
    ));

    let mut registry = CapabilityRegistry::new();
    registry.register(mock);

    let mut granted = HostPolicy::deny_all();
    granted.allow_wit_interface(WASI_HTTP_OUTGOING_HANDLER_0_2_0);

    let mut meter = CapabilityMeter::new(CapabilityBudget {
        max_external_calls: 2,
        ..CapabilityBudget::default()
    });

    // Authorized request succeeds
    let req_payload = serde_json::to_vec(&HttpRequest::new(
        HttpMethod::Get,
        "https://inventory.example/sku/42",
    ))
    .unwrap();
    let resp = registry
        .invoke(
            &granted,
            &mut meter,
            &CapabilityRequest::new(WASI_HTTP_OUTGOING_HANDLER_0_2_0, "handle", req_payload),
        )
        .expect("authorized outgoing HTTP succeeds");
    let http_resp: HttpResponse = serde_json::from_slice(&resp.payload).unwrap();
    assert_eq!(http_resp.status, 200);

    // SSRF request rejected by MockHttpProvider policy
    let ssrf_payload = serde_json::to_vec(&HttpRequest::new(
        HttpMethod::Get,
        "http://169.254.169.254/latest/meta-data/",
    ))
    .unwrap();
    let err = registry
        .invoke(
            &granted,
            &mut meter,
            &CapabilityRequest::new(WASI_HTTP_OUTGOING_HANDLER_0_2_0, "handle", ssrf_payload),
        )
        .unwrap_err();
    assert!(matches!(
        err,
        CapabilityError::ProviderFailure { ref code, .. } if code == "E_OUTGOING_HTTP_POLICY_DENIED"
    ));
}
