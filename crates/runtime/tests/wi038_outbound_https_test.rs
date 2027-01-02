//! Integration tests for `WI-038` — Production Outbound HTTP & HTTPS Capability Integration
//! (`ADR-021`, `INI-042`).
//!
//! Verifies:
//! - Real HTTPS request via `wasi:http/outgoing-handler` with verified TLS certificate (AC-01)
//! - Rejection of untrusted certificates and wrong server names / SAN mismatches (AC-02)
//! - Proper HTTP/1.1 framing: `Transfer-Encoding: chunked` and `204 No Content` (AC-05)
//! - Cross-origin redirect policy validation & stripping of `Authorization` / `Cookie` (AC-04)

#![cfg(feature = "wasi-http")]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_rustls::TlsAcceptor;
use wasma_runtime::{
    CapabilityBudget, DEFAULT_MAX_HTTP_BODY_BYTES, DEFAULT_WASI_HTTP_TIMEOUT_MS, ExecutionLimits,
    HostPolicy, HttpMethod, HttpRequest, OutgoingHttpBackend, OutgoingHttpPolicy,
    OutgoingTlsConfig, WASI_HTTP_OUTGOING_HANDLER_0_2_0, WasiHttpHost,
};

const OUTBOUND_COMPONENT_BYTES: &[u8] = include_bytes!("fixtures/wasi_http_outbound.wasm");

fn host_policy_with_outgoing() -> HostPolicy {
    let mut p = HostPolicy::deny_all();
    p.allow_wit_interface(WASI_HTTP_OUTGOING_HANDLER_0_2_0);
    p
}

fn spawn_local_tls_server(san: &str, response_body: &'static str) -> (u16, Vec<u8>) {
    let certified =
        rcgen::generate_simple_self_signed(vec![san.to_string()]).expect("generate test cert");
    let cert_der = certified.cert.der().to_vec();
    let key_der = certified.key_pair.serialize_der();

    let server_cfg = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(cert_der.clone())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_der)),
        )
        .expect("build rustls server config");

    let acceptor = TlsAcceptor::from(Arc::new(server_cfg));
    let std_listener = TcpListener::bind("127.0.0.1:0").expect("bind tls port");
    std_listener.set_nonblocking(true).unwrap();
    let port = std_listener.local_addr().unwrap().port();

    thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async move {
            let listener = tokio::net::TcpListener::from_std(std_listener).unwrap();
            for _ in 0..4 {
                let Ok((tcp, _)) = listener.accept().await else {
                    break;
                };
                let acc = acceptor.clone();
                tokio::spawn(async move {
                    if let Ok(mut tls) = acc.accept(tcp).await {
                        let mut buf = [0u8; 2048];
                        let _ = tls.read(&mut buf).await;
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
                            response_body.len()
                        );
                        let _ = tls.write_all(resp.as_bytes()).await;
                        let _ = tls.shutdown().await;
                    }
                });
            }
        });
    });

    (port, cert_der)
}

fn spawn_local_http_server(
    responses: Vec<String>,
    captured_requests: Option<Arc<Mutex<Vec<String>>>>,
) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind http server");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for raw_resp in responses {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req_buf = [0u8; 4096];
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let n = stream.read(&mut req_buf).unwrap_or(0);
                if let Some(ref cap) = captured_requests {
                    if let Ok(mut list) = cap.lock() {
                        list.push(String::from_utf8_lossy(&req_buf[..n]).into_owned());
                    }
                }
                let _ = stream.write_all(raw_resp.as_bytes());
                let _ = stream.flush();
            }
        }
    });
    port
}

#[test]
#[allow(clippy::too_many_lines)]
fn wi038_real_https_with_verified_tls_and_cert_and_hostname_rejection() {
    // 1. Valid TLS server with SAN = 127.0.0.1
    let (port, ca_der) = spawn_local_tls_server("127.0.0.1", "tls-verified-ok");

    let mut policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["https".to_string()],
        block_private_networks: false, // test-only for local loopback TLS server
        max_redirects: 0,
        timeout_ms: 3_000,
        max_response_bytes: 4096,
        ..OutgoingHttpPolicy::default()
    };
    policy.allow_destination("127.0.0.1", Some(port));

    let budget = CapabilityBudget {
        max_external_calls: 2,
        timeout_ms: 3_000,
        max_output_bytes: 4096,
        ..CapabilityBudget::default()
    };
    let limits = ExecutionLimits {
        fuel_budget: Some(5_000_000),
        ..ExecutionLimits::default()
    };

    // AC-01: Authorized HTTPS with trusted CA succeeds
    let host_trusted = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::RealWithTls {
            policy: policy.clone(),
            budget: budget.clone(),
            tls: OutgoingTlsConfig::webpki_default().with_extra_ca_der(ca_der),
        },
        limits,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init trusted HTTPS host");

    let mut headers = BTreeMap::new();
    headers.insert(
        "x-target-url".to_string(),
        format!("https://127.0.0.1:{port}/secure"),
    );
    let req = HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers: headers.clone(),
        body: Vec::new(),
    };

    let resp = host_trusted.handle(&req);
    assert_eq!(resp.status, 200, "body: {:?}", resp.body_utf8());
    assert!(
        resp.body_utf8().unwrap().contains("tls-verified-ok"),
        "expected TLS body, got: {:?}",
        resp.body_utf8()
    );

    // AC-02a: Untrusted self-signed cert (default WebPKI store only) is REJECTED
    let host_untrusted = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy,
            budget: budget.clone(),
        },
        limits,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init untrusted HTTPS host");

    let untrusted_resp = host_untrusted.handle(&req);
    assert_ne!(
        untrusted_resp.status,
        200,
        "untrusted TLS cert must be rejected, got: {:?}",
        untrusted_resp.body_utf8()
    );

    // AC-02b: Wrong server name (cert issued for wrong.example.test, connecting to 127.0.0.1) is REJECTED
    let (wrong_port, wrong_ca_der) =
        spawn_local_tls_server("wrong.example.test", "should-not-succeed");
    let mut wrong_policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["https".to_string()],
        block_private_networks: false,
        timeout_ms: 3_000,
        max_response_bytes: 4096,
        ..OutgoingHttpPolicy::default()
    };
    wrong_policy.allow_destination("127.0.0.1", Some(wrong_port));

    let host_wrong_san = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::RealWithTls {
            policy: wrong_policy,
            budget,
            tls: OutgoingTlsConfig::webpki_default().with_extra_ca_der(wrong_ca_der),
        },
        limits,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_MAX_HTTP_BODY_BYTES,
        DEFAULT_WASI_HTTP_TIMEOUT_MS,
    )
    .expect("init wrong SAN host");

    let mut wrong_headers = BTreeMap::new();
    wrong_headers.insert(
        "x-target-url".to_string(),
        format!("https://127.0.0.1:{wrong_port}/secure"),
    );
    let wrong_resp = host_wrong_san.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers: wrong_headers,
        body: Vec::new(),
    });
    assert_ne!(
        wrong_resp.status,
        200,
        "TLS hostname/SAN mismatch must be rejected, got: {:?}",
        wrong_resp.body_utf8()
    );
}

#[test]
fn wi038_http_framing_chunked_and_204_no_body() {
    let chunked_resp = concat!(
        "HTTP/1.1 200 OK\r\n",
        "Transfer-Encoding: chunked\r\n",
        "Content-Type: text/plain\r\n",
        "Connection: close\r\n\r\n",
        "6\r\nhello-\r\n",
        "7\r\nchunked\r\n",
        "0\r\n\r\n"
    )
    .to_string();
    let no_content_resp = "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n".to_string();

    let port = spawn_local_http_server(vec![chunked_resp, no_content_resp], None);

    let mut policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["http".to_string()],
        block_private_networks: false,
        timeout_ms: 2_000,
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
    .expect("init host");

    // 1. Chunked transfer encoding decoded cleanly by Hyper
    let mut h1 = BTreeMap::new();
    h1.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port}/chunked"),
    );
    let r1 = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers: h1,
        body: Vec::new(),
    });
    assert_eq!(r1.status, 200);
    assert!(
        r1.body_utf8().unwrap().contains("hello-chunked"),
        "expected decoded chunked body, got: {:?}",
        r1.body_utf8()
    );

    // 2. 204 No Content handled without hanging or framing error
    let mut h2 = BTreeMap::new();
    h2.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port}/empty"),
    );
    let r2 = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers: h2,
        body: Vec::new(),
    });
    assert!(
        r2.status == 200 || r2.status == 204,
        "expected clean 204 handling, got {} {:?}",
        r2.status,
        r2.body_utf8()
    );
}

#[test]
fn wi038_cross_origin_redirect_strips_sensitive_credentials() {
    let captured_b = Arc::new(Mutex::new(Vec::new()));
    let port_b = spawn_local_http_server(
        vec!["HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_string()],
        Some(Arc::clone(&captured_b)),
    );
    let port_a = spawn_local_http_server(
        vec![format!(
            "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{port_b}/dest\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )],
        None,
    );

    let mut policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["http".to_string()],
        block_private_networks: false,
        max_redirects: 1,
        timeout_ms: 2_000,
        max_response_bytes: 4096,
        ..OutgoingHttpPolicy::default()
    };
    policy.allow_destination("127.0.0.1", Some(port_a));
    policy.allow_destination("127.0.0.1", Some(port_b));

    let host = WasiHttpHost::from_bytes_with_outgoing(
        OUTBOUND_COMPONENT_BYTES,
        &host_policy_with_outgoing(),
        OutgoingHttpBackend::Real {
            policy,
            budget: CapabilityBudget {
                max_external_calls: 3,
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
    .expect("init redirect host");

    let mut headers = BTreeMap::new();
    headers.insert(
        "x-target-url".to_string(),
        format!("http://127.0.0.1:{port_a}/start"),
    );
    headers.insert(
        "authorization".to_string(),
        "Bearer super-secret".to_string(),
    );
    headers.insert("cookie".to_string(), "session=secret-cookie".to_string());

    let resp = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/proxy".to_string(),
        headers,
        body: Vec::new(),
    });
    assert_eq!(resp.status, 200, "body: {:?}", resp.body_utf8());

    let received = captured_b.lock().unwrap();
    assert_eq!(
        received.len(),
        1,
        "expected Server B to receive redirected request"
    );
    let raw_b = received[0].to_ascii_lowercase();
    assert!(
        !raw_b.contains("super-secret"),
        "Authorization header leaked across origins: {raw_b}"
    );
    assert!(
        !raw_b.contains("secret-cookie"),
        "Cookie header leaked across origins: {raw_b}"
    );
}
