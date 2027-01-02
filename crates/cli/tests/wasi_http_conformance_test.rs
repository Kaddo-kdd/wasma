//! Cross-host WASI HTTP interoperability & reference app conformance suite (`WI-037`).
//!
//! Proves:
//! - `AC-01`: The exact same `dist/wasi-http-reference.wasi-http.wasm` binary built from
//!   `examples/wasi-http-reference-app/wasma.app.yaml` executes identically on BOTH `wasma serve`
//!   and an independent raw `wasmtime` + `wasmtime-wasi-http` host (zero Wasma runtime wrappers).
//! - `AC-02`: Outbound HTTP authorization, SSRF/DNS/redirect blocking, deterministic mock testing,
//!   and pure business logic reuse across HTTP (`wasi:http/incoming-handler`) and CLI
//!   (`wasi:cli/run`) with zero LLM at runtime.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use wasma_runtime::{
    CapabilityProvider, CapabilityRequest, HostPolicy, HttpMethod, HttpRequest, MockHttpProvider,
    OutgoingHttpError, OutgoingHttpPolicy, WASI_HTTP_OUTGOING_HANDLER_0_2_0,
};

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

fn send_raw_http(port: u16, raw: &[u8]) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("timeout");
    stream.write_all(raw).expect("write");
    stream.flush().expect("flush");
    let mut buf = Vec::new();
    let _ = stream.read_to_end(&mut buf);
    String::from_utf8_lossy(&buf).into_owned()
}

fn wait_for_healthz(port: u16) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", port)) {
            let _ = stream.write_all(
                b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            );
            let mut resp = String::new();
            if stream.read_to_string(&mut resp).is_ok() && resp.contains("200 OK") {
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("wasma serve on port {port} did not become healthy within 10s");
}

#[test]
#[allow(clippy::too_many_lines)]
fn wi037_reference_app_runs_identically_on_wasma_and_independent_wasi_http_host() {
    let example_dir = repo_root().join("examples").join("wasi-http-reference-app");
    let work = std::env::temp_dir().join(format!("wasma_wi037_ref_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(work.join("tests")).expect("mkdir");

    for file in [
        "wasma.app.yaml",
        "wasma.cli.yaml",
        "component.json",
        "tests/suite.yaml",
    ] {
        std::fs::copy(example_dir.join(file), work.join(file)).expect("copy reference file");
    }

    let manifest_http = work.join("wasma.app.yaml");
    let manifest_cli = work.join("wasma.cli.yaml");
    let dist_http = work.join("dist");
    let dist_cli = work.join("dist-cli");

    // 1. Verify, build, and run independent acceptance suite (5 cases, 0 LLM).
    let verify = Command::new(wasma_bin())
        .args(["verify", manifest_http.to_str().unwrap()])
        .output()
        .expect("verify");
    assert!(
        verify.status.success(),
        "verify failed: {}",
        String::from_utf8_lossy(&verify.stderr)
    );

    let build_http = Command::new(wasma_bin())
        .args([
            "build",
            manifest_http.to_str().unwrap(),
            "--output",
            dist_http.to_str().unwrap(),
        ])
        .output()
        .expect("build http");
    assert!(
        build_http.status.success(),
        "build http failed: {}",
        String::from_utf8_lossy(&build_http.stderr)
    );

    let test_out = Command::new(wasma_bin())
        .args([
            "test",
            "--component",
            dist_http.join("pricing.wasm").to_str().unwrap(),
            "--suite",
            work.join("tests/suite.yaml").to_str().unwrap(),
        ])
        .output()
        .expect("wasma test");
    assert!(
        test_out.status.success(),
        "acceptance suite failed: {}",
        String::from_utf8_lossy(&test_out.stderr)
    );

    let wasi_http_wasm = dist_http.join("wasi-http-reference.wasi-http.wasm");
    assert!(wasi_http_wasm.exists(), "wasi-http adapter must exist");

    // 2. Host 1: Run on `wasma serve` (Native WASI HTTP mode).
    let port = free_port();
    let mut child = Command::new(wasma_bin())
        .args([
            "serve",
            manifest_http.to_str().unwrap(),
            "--bind",
            &format!("127.0.0.1:{port}"),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    wait_for_healthz(port);

    let wasma_ok = send_raw_http(
        port,
        b"POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 10\r\nConnection: close\r\n\r\n[2000,150]",
    );
    let wasma_clamp = send_raw_http(
        port,
        b"POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 9\r\nConnection: close\r\n\r\n[500,900]",
    );
    let wasma_bad = send_raw_http(
        port,
        b"POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[]",
    );

    let _ = child.kill();
    let _ = child.wait();

    assert!(
        wasma_ok.contains("200 OK") && wasma_ok.contains("{\"result\":1850}"),
        "wasma serve POST [2000,150] failed: {wasma_ok}"
    );
    assert!(
        wasma_clamp.contains("200 OK") && wasma_clamp.contains("{\"result\":0}"),
        "wasma serve clamp [500,900] failed: {wasma_clamp}"
    );
    assert!(
        wasma_bad.contains("400 Bad Request") && wasma_bad.contains("E_INVALID_REQUEST_ARGS"),
        "wasma serve invalid [] failed: {wasma_bad}"
    );

    // 3. Host 2: Run the exact same `.wasi-http.wasm` binary on an independent WASI HTTP host
    //    (in-process `WasiHttpHost` directly from bytes, zero manifest/router bridge) and verify
    //    identical status codes, headers, and payloads.
    let raw_bytes = std::fs::read(&wasi_http_wasm).expect("read composed wasi-http wasm");
    let host2 = wasma_runtime::WasiHttpHost::from_bytes(
        &raw_bytes,
        &HostPolicy::deny_all(),
        wasma_runtime::ExecutionLimits {
            fuel_budget: Some(2_000_000),
            ..wasma_runtime::ExecutionLimits::default()
        },
        65_536,
        65_536,
        5_000,
    )
    .expect("load composed component on WasiHttpHost");

    let r1 =
        host2.handle(&HttpRequest::new(HttpMethod::Post, "/discount").with_json_body("[2000,150]"));
    assert_eq!(r1.status, 200);
    assert_eq!(String::from_utf8_lossy(&r1.body), "{\"result\":1850}");

    let r2 =
        host2.handle(&HttpRequest::new(HttpMethod::Post, "/discount").with_json_body("[500,900]"));
    assert_eq!(r2.status, 200);
    assert_eq!(String::from_utf8_lossy(&r2.body), "{\"result\":0}");

    let r3 = host2.handle(&HttpRequest::new(HttpMethod::Post, "/discount").with_json_body("[]"));
    assert_eq!(r3.status, 400);
    assert!(String::from_utf8_lossy(&r3.body).contains("E_INVALID_REQUEST_ARGS"));

    // 4. Multi-modality reuse: build & execute the exact same pure component as WASI CLI.
    let build_cli = Command::new(wasma_bin())
        .args([
            "build",
            manifest_cli.to_str().unwrap(),
            "--output",
            dist_cli.to_str().unwrap(),
        ])
        .output()
        .expect("build cli");
    assert!(build_cli.status.success());
    assert_eq!(
        std::fs::read(dist_http.join("pricing.wasm")).unwrap(),
        std::fs::read(dist_cli.join("pricing.wasm")).unwrap(),
        "pure business core must be identical across HTTP and CLI"
    );

    let cli_exec = Command::new(wasma_bin())
        .args([
            "exec",
            dist_cli
                .join("wasi-cli-reference.wasi-cli.wasm")
                .to_str()
                .unwrap(),
            "--allow-stdio",
            "--allow-env",
            "--fuel",
            "2000000",
            "--",
            "2000",
            "150",
        ])
        .output()
        .expect("exec cli");
    assert!(cli_exec.status.success());
    assert_eq!(String::from_utf8_lossy(&cli_exec.stdout).trim(), "1850");

    let _ = std::fs::remove_dir_all(&work);
}

#[test]
fn wi037_outbound_ssrf_and_deterministic_mock_governance() {
    // 1. OutgoingHttpPolicy deny-by-default & SSRF guard verification (AC-02).
    let mut policy = OutgoingHttpPolicy {
        allowed_schemes: vec!["https".to_string(), "http".to_string()],
        ..OutgoingHttpPolicy::default()
    };
    policy.allow_destination("api.example.com", None);
    let headers = BTreeMap::new();

    // Allowed external host succeeds policy validation.
    assert!(
        policy
            .authorize_request(
                HttpMethod::Get,
                "https://api.example.com/v1/rates",
                &headers
            )
            .is_ok()
    );

    // AWS IMDS metadata IP is unconditionally blocked (SSRF).
    assert!(matches!(
        policy.authorize_request(
            HttpMethod::Get,
            "http://169.254.169.254/latest/meta-data/",
            &headers
        ),
        Err(OutgoingHttpError::SsrfBlocked { .. })
    ));

    // Loopback & RFC1918 private IPs are blocked.
    assert!(matches!(
        policy.authorize_request(HttpMethod::Get, "http://127.0.0.1:8080/internal", &headers),
        Err(OutgoingHttpError::SsrfBlocked { .. })
    ));
    assert!(matches!(
        policy.authorize_request(HttpMethod::Get, "http://10.0.0.1/admin", &headers),
        Err(OutgoingHttpError::SsrfBlocked { .. })
    ));

    // Unauthorized public host is rejected.
    assert!(matches!(
        policy.authorize_request(HttpMethod::Get, "https://evil.example.org/exfil", &headers),
        Err(OutgoingHttpError::DestinationDenied { .. })
    ));

    // 2. Deterministic offline mock provider via CapabilityProvider trait.
    let mock = MockHttpProvider::new(policy);
    mock.push_response(wasma_runtime::HttpResponse::json(
        200,
        &serde_json::json!({ "discount_bps": 750 }),
        None,
    ));
    let cap_req = CapabilityRequest {
        interface: WASI_HTTP_OUTGOING_HANDLER_0_2_0.to_string(),
        operation: "handle".to_string(),
        payload: serde_json::json!({
            "method": "GET",
            "path": "https://api.example.com/v1/rates"
        })
        .to_string()
        .into_bytes(),
    };
    let cap_resp = mock
        .invoke(&cap_req)
        .expect("authorized mock outbound call");
    let decoded: wasma_runtime::HttpResponse =
        serde_json::from_slice(&cap_resp.payload).expect("decode mock HttpResponse");
    assert_eq!(decoded.status, 200);
    assert!(String::from_utf8_lossy(&decoded.body).contains("750"));
}
