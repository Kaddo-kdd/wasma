//! Integration tests for `WI-039` — Runtime Cancellation & Resource Budget Enforcement
//! (`ADR-022`, `INI-043`).
//!
//! Verifies:
//! - Effective cancellation of slow/blocked external operations on deadline with zero orphan tasks
//!   (`active_tasks() == 0`) and zero leaked outbound connection permits (`active_outgoing_connections() == 0`).
//! - Streaming response size enforcement (`max_output_bytes`) during body reading.
//! - Stability across repeated timeout and normal invocations.

#![cfg(feature = "wasi-http")]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

use wasma_runtime::{
    CapabilityBudget, DEFAULT_MAX_HTTP_BODY_BYTES, ExecutionLimits, HostPolicy, HttpMethod,
    HttpRequest, OutgoingHttpBackend, OutgoingHttpPolicy, WASI_HTTP_OUTGOING_HANDLER_0_2_0,
    WasiHttpHost,
};

const OUTBOUND_COMPONENT_BYTES: &[u8] = include_bytes!("fixtures/wasi_http_outbound.wasm");

fn host_policy_with_outgoing() -> HostPolicy {
    let mut p = HostPolicy::deny_all();
    p.allow_wit_interface(WASI_HTTP_OUTGOING_HANDLER_0_2_0);
    p
}

#[test]
fn wi039_timeout_cancels_stalled_external_call_with_zero_orphan_tasks_or_leaked_conns() {
    // Upstream server accepts connection and stalls for 10 seconds without replying
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind stalled server");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for _ in 0..3 {
            if let Ok((mut stream, _)) = listener.accept() {
                thread::spawn(move || {
                    let mut buf = [0u8; 512];
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
                    let _ = stream.read(&mut buf);
                    thread::sleep(Duration::from_secs(10));
                });
            }
        }
    });

    let mut policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["http".to_string()],
        block_private_networks: false,
        timeout_ms: 5_000,
        max_response_bytes: 4096,
        ..OutgoingHttpPolicy::default()
    };
    policy.allow_destination("127.0.0.1", Some(port));

    let host = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy,
            budget: CapabilityBudget {
                max_external_calls: 2,
                timeout_ms: 5_000,
                max_output_bytes: 4096,
                max_concurrency: 1,
                ..CapabilityBudget::default()
            },
        },
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        250, // tight 250ms request deadline
    )
    .expect("init host");

    let mut headers = BTreeMap::new();
    headers.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port}/stall"),
    );
    let req = HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers,
        body: Vec::new(),
    };

    // Repeat 3 times to prove zero leaked concurrency permits or orphaned tasks
    for iteration in 0..3 {
        let started = Instant::now();
        let resp = host.handle(&req);
        let elapsed = started.elapsed();

        assert_eq!(
            resp.status,
            504,
            "iteration {iteration}: expected 504 timeout, got {} {:?}",
            resp.status,
            resp.body_utf8()
        );
        assert!(
            elapsed < Duration::from_secs(2),
            "iteration {iteration}: cancellation took too long ({elapsed:?})"
        );

        // Give aborted tasks a brief moment to complete Drop cleanup
        thread::sleep(Duration::from_millis(50));
        assert_eq!(
            host.active_tasks(),
            0,
            "iteration {iteration}: orphaned guest task remained after timeout!"
        );
        assert_eq!(
            host.active_outgoing_connections(),
            0,
            "iteration {iteration}: leaked outgoing connection permit after timeout!"
        );
    }
}

#[test]
fn wi039_streaming_max_output_bytes_rejects_oversized_response() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind big response server");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let big = "A".repeat(2048);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{big}",
                big.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();
        }
    });

    let mut policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["http".to_string()],
        block_private_networks: false,
        timeout_ms: 2_000,
        max_response_bytes: 256,
        ..OutgoingHttpPolicy::default()
    };
    policy.allow_destination("127.0.0.1", Some(port));

    let host = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy,
            budget: CapabilityBudget {
                max_external_calls: 2,
                timeout_ms: 2_000,
                max_output_bytes: 256,
                ..CapabilityBudget::default()
            },
        },
        ExecutionLimits {
            fuel_budget: Some(5_000_000),
            ..ExecutionLimits::default()
        },
        DEFAULT_MAX_HTTP_BODY_BYTES,
        256,
        2_000,
    )
    .expect("init host");

    let mut headers = BTreeMap::new();
    headers.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port}/huge"),
    );
    let resp = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers,
        body: Vec::new(),
    });
    assert_ne!(
        resp.status,
        200,
        "oversized upstream response must be rejected during streaming, got: {:?}",
        resp.body_utf8()
    );
    assert_eq!(host.active_tasks(), 0);
    assert_eq!(host.active_outgoing_connections(), 0);
}
