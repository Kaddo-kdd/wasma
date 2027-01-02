//! Integration tests for real `wasi:http/outgoing-handler@0.2.x`, DNS/redirect SSRF guards,
//! external `CapabilityBudget` enforcement, and offline `MockHttpProvider` parity (`WI-033`).

#![cfg(feature = "wasi-http")]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{IpAddr, TcpListener};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use wasma_runtime::{
    CapabilityBudget, DEFAULT_MAX_HTTP_BODY_BYTES, DEFAULT_WASI_HTTP_TIMEOUT_MS, ExecutionLimits,
    HostPolicy, HttpMethod, HttpRequest, HttpResponse, MockHttpProvider, OutgoingHttpBackend,
    OutgoingHttpPolicy, WASI_HTTP_OUTGOING_HANDLER_0_2_0, WasiHttpHost, is_blocked_ssrf_ip,
};

const OUTBOUND_COMPONENT_BYTES: &[u8] = include_bytes!("fixtures/wasi_http_outbound.wasm");

/// Spawns a controlled local HTTP/1.1 test server that serves `responses` in sequence.
fn spawn_local_http_server(responses: Vec<(String, u64)>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local test server");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for (raw_resp, delay_ms) in responses {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req_buf = [0u8; 2048];
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let _ = stream.read(&mut req_buf);
                if delay_ms > 0 {
                    thread::sleep(Duration::from_millis(delay_ms));
                }
                let _ = stream.write_all(raw_resp.as_bytes());
                let _ = stream.flush();
            }
        }
    });
    port
}

fn outgoing_policy_for_local_port(port: u16, max_redirects: u8) -> OutgoingHttpPolicy {
    let mut policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["http".to_string()],
        block_private_networks: false, // Explicitly disabled ONLY for controlled local loopback test server
        max_redirects,
        timeout_ms: 2_000,
        max_response_bytes: 4096,
        ..OutgoingHttpPolicy::default()
    };
    policy.allow_destination("127.0.0.1", Some(port));
    policy
}

fn host_policy_with_outgoing() -> HostPolicy {
    let mut p = HostPolicy::deny_all();
    p.allow_wit_interface(WASI_HTTP_OUTGOING_HANDLER_0_2_0);
    p
}

#[test]
fn wi033_real_authorized_outbound_http_succeeds_against_local_server() {
    let body = "upstream_ok:42";
    let raw = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let port = spawn_local_http_server(vec![(raw, 0)]);

    let host = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy: outgoing_policy_for_local_port(port, 0),
            budget: CapabilityBudget {
                max_external_calls: 2,
                timeout_ms: 2_000,
                max_output_bytes: 4096,
                ..CapabilityBudget::default()
            },
        },
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init WasiHttpHost");

    let mut headers = BTreeMap::new();
    headers.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port}/quote?sku=1"),
    );
    let resp = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers,
        body: Vec::new(),
    });
    assert_eq!(
        resp.status,
        200,
        "expected 200 OK, got body={}",
        String::from_utf8_lossy(&resp.body)
    );
    let json: serde_json::Value = serde_json::from_slice(&resp.body).expect("JSON");
    assert_eq!(json["upstream_status"], 200);
    assert_eq!(json["upstream_body"], "upstream_ok:42");
}

#[test]
fn wi033_ssrf_resolved_ips_and_unauthorized_redirects_are_blocked() {
    // 1. Direct resolved-IP SSRF guard matrix (loopback, RFC1918, CGNAT, link-local/metadata, IPv6 ULA/link-local/v4-mapped)
    for blocked in [
        "127.0.0.1",
        "10.0.0.1",
        "172.16.0.5",
        "192.168.1.1",
        "100.64.0.1",
        "169.254.169.254",
        "0.0.0.0",
        "::1",
        "fc00::1",
        "fe80::1",
        "::ffff:127.0.0.1",
        "::ffff:169.254.169.254",
    ] {
        let ip: IpAddr = blocked.parse().expect("valid ip");
        assert!(
            is_blocked_ssrf_ip(ip),
            "IP {blocked} must be blocked by SSRF guard"
        );
        let policy = OutgoingHttpPolicy::default();
        assert!(
            policy
                .validate_resolved_ips("public.example", &[ip])
                .is_err(),
            "validate_resolved_ips must reject {blocked} for DNS rebinding defense"
        );
    }
    assert!(!is_blocked_ssrf_ip("93.184.216.34".parse().unwrap()));

    // 2. Denied by default when HostPolicy does not grant outgoing-handler
    assert!(
        WasiHttpHost::from_bytes(
            OUTBOUND_COMPONENT_BYTES,
            &HostPolicy::deny_all(),
            ExecutionLimits::default(),
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_WASI_HTTP_TIMEOUT_MS,
        )
        .is_err(),
        "outbound component must be rejected when HostPolicy denies outgoing-handler"
    );

    // 3. Redirect blocked by default (`max_redirects == 0`) and redirect to cloud metadata blocked even when `max_redirects == 2`
    let redirect_to_metadata =
        "HTTP/1.1 302 Found\r\nLocation: http://169.254.169.254/latest/meta-data/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            .to_string();
    let port = spawn_local_http_server(vec![
        (redirect_to_metadata.clone(), 0),
        (redirect_to_metadata, 0),
    ]);

    for max_redirects in [0u8, 2u8] {
        let host = WasiHttpHost::from_bytes_with_outgoing(
            OUTBOUND_COMPONENT_BYTES,
            &host_policy_with_outgoing(),
            OutgoingHttpBackend::Real {
                policy: outgoing_policy_for_local_port(port, max_redirects),
                budget: CapabilityBudget {
                    max_external_calls: 4,
                    ..CapabilityBudget::default()
                },
            },
            ExecutionLimits {
                fuel_budget: Some(5_000_000),
                ..ExecutionLimits::default()
            },
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_MAX_HTTP_BODY_BYTES,
            DEFAULT_WASI_HTTP_TIMEOUT_MS,
        )
        .expect("init host");

        let mut headers = BTreeMap::new();
        headers.insert(
            "x-target-url".to_string(),
            format!("http://127.0.0.1:{port}/redirect"),
        );
        let resp = host.handle(&HttpRequest {
            method: HttpMethod::Get,
            path: "/proxy".to_string(),
            headers,
            body: Vec::new(),
        });
        assert_eq!(
            resp.status,
            502,
            "redirect to metadata must be blocked (max_redirects={max_redirects}): {}",
            String::from_utf8_lossy(&resp.body)
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn wi033_enforces_external_call_quota_response_size_and_timeout_budgets() {
    // 1. max_external_calls == 1 blocks 2nd call
    let ok_resp = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_string();
    let port_quota = spawn_local_http_server(vec![(ok_resp.clone(), 0), (ok_resp, 0)]);

    let host_quota = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy: outgoing_policy_for_local_port(port_quota, 0),
            budget: CapabilityBudget {
                max_external_calls: 1,
                ..CapabilityBudget::default()
            },
        },
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init host_quota");

    let mut headers = BTreeMap::new();
    headers.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port_quota}/a"),
    );
    headers.insert("x-call-count".to_string(), "2".to_string());
    let resp_quota = host_quota.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers,
        body: Vec::new(),
    });
    assert_eq!(
        resp_quota.status, 502,
        "2nd outbound call must fail when max_external_calls == 1"
    );

    // 2. Response size limit exceeded -> rejected
    let big_body = "x".repeat(128);
    let big_resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{big_body}",
        big_body.len()
    );
    let port_size = spawn_local_http_server(vec![(big_resp, 0)]);
    let mut small_policy = outgoing_policy_for_local_port(port_size, 0);
    small_policy.max_response_bytes = 32;
    let host_size = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy: small_policy,
            budget: CapabilityBudget {
                max_external_calls: 2,
                max_output_bytes: 32,
                ..CapabilityBudget::default()
            },
        },
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init host_size");
    let mut size_headers = BTreeMap::new();
    size_headers.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port_size}/big"),
    );
    let resp_size = host_size.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers: size_headers,
        body: Vec::new(),
    });
    assert_eq!(
        resp_size.status, 502,
        "oversized upstream response must be rejected"
    );

    // 3. Timeout enforced against slow local server
    let slow_resp =
        "HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nslow".to_string();
    let port_slow = spawn_local_http_server(vec![(slow_resp, 600)]);
    let mut fast_timeout_policy = outgoing_policy_for_local_port(port_slow, 0);
    fast_timeout_policy.timeout_ms = 120;
    let host_timeout = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy: fast_timeout_policy,
            budget: CapabilityBudget {
                max_external_calls: 2,
                timeout_ms: 120,
                ..CapabilityBudget::default()
            },
        },
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init host_timeout");
    let mut slow_headers = BTreeMap::new();
    slow_headers.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port_slow}/slow"),
    );
    let resp_timeout = host_timeout.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers: slow_headers,
        body: Vec::new(),
    });
    assert_eq!(
        resp_timeout.status, 502,
        "slow upstream exceeding timeout_ms must be cancelled"
    );
}

#[test]
fn wi033_offline_mock_provider_substitutes_real_transport_without_network() {
    let mut mock_policy = OutgoingHttpPolicy::default();
    mock_policy.allow_destination("api.partner.example", None);
    let mock = Arc::new(MockHttpProvider::new(mock_policy));
    mock.push_response(HttpResponse::json(
        200,
        &serde_json::json!({"price_cents": 4990}),
        None,
    ));

    let host = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Mock(mock),
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init mock-backed host");

    let mut headers = BTreeMap::new();
    headers.insert(
        "x-target-url".to_string(),
        "https://api.partner.example/v1/price".to_string(),
    );
    let resp = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers,
        body: Vec::new(),
    });
    assert_eq!(
        resp.status,
        200,
        "offline MockHttpProvider must serve guest cleanly: {}",
        String::from_utf8_lossy(&resp.body)
    );
    let json: serde_json::Value = serde_json::from_slice(&resp.body).expect("JSON");
    assert_eq!(json["upstream_status"], 200);
    assert!(
        json["upstream_body"]
            .as_str()
            .is_some_and(|s| s.contains("4990"))
    );
}
