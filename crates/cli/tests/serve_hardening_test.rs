//! Production hardening integration tests for `wasma serve` (`WI-034`).
//!
//! Validates:
//! - AC-01: Bounded connection & execution concurrency under burst load (200 / 503, zero crashes).
//! - AC-02: Strict HTTP/1.1 protocol validation (400 malformed, 413 oversized body, 431 oversized headers).
//! - AC-03: `strictest-wins` limit precedence (`min(manifest, cli_flag)` — flags cannot weaken manifest).
//! - AC-04: Separate `/healthz` (liveness) and `/readyz` (readiness) probes + graceful drain.
//! - AC-05: Startup SHA-256 integrity check rejects tampered `.wasm` against `.integrity.json` before binding.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().unwrap().port()
}

fn send_http(port: u16, raw_request: &str) -> String {
    let mut last_err = None;
    for _ in 0..40 {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(mut stream) => {
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .expect("set timeout");
                stream
                    .write_all(raw_request.as_bytes())
                    .expect("write request");
                let mut resp = String::new();
                let _ = stream.read_to_string(&mut resp);
                return resp;
            }
            Err(err) => {
                last_err = Some(err);
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
    panic!("failed to connect to 127.0.0.1:{port}: {last_err:?}");
}

fn setup_built_http_app(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let temp = std::env::temp_dir().join(format!("wasma_hardening_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);

    let init_status = Command::new(bin)
        .args(["init", temp.to_str().unwrap(), "--template", "http"])
        .status()
        .expect("wasma init");
    assert!(init_status.success());

    let manifest = temp.join("wasma.app.yaml");
    let dist = temp.join("dist");
    let build_status = Command::new(bin)
        .args([
            "build",
            manifest.to_str().unwrap(),
            "--output",
            dist.to_str().unwrap(),
        ])
        .status()
        .expect("wasma build");
    assert!(build_status.success());

    (temp, manifest, dist)
}

#[test]
fn wi034_strictest_wins_and_protocol_validation_400_413_431_and_probes() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let (temp, manifest, _dist) = setup_built_http_app("strictest");

    // Tighten manifest limits to known values
    let yaml = std::fs::read_to_string(&manifest).expect("read manifest");
    let tightened = yaml
        .replace("max_input_bytes: 65536", "max_input_bytes: 64")
        .replace("max_concurrency: 4", "max_concurrency: 2");
    std::fs::write(&manifest, tightened).expect("write tightened manifest");

    let port = free_port();
    // Pass MORE PERMISSIVE CLI flags than manifest — strictest-wins MUST keep manifest limits!
    let child = Command::new(bin)
        .args([
            "serve",
            manifest.to_str().unwrap(),
            "--bind",
            &format!("127.0.0.1:{port}"),
            "--route",
            "POST:/discount=compute_discount",
            "--fuel",
            "999999999",
            "--max-concurrency",
            "100",
            "--max-request-bytes",
            "65536",
            "--max-requests",
            "5",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    // 1. /healthz (liveness) -> 200 OK
    let health = send_http(
        port,
        "GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(health.starts_with("HTTP/1.1 200 OK"), "health: {health}");

    // 2. /readyz (readiness) -> 200 OK ("status":"ready")
    let ready = send_http(
        port,
        "GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(ready.starts_with("HTTP/1.1 200 OK"), "ready: {ready}");
    assert!(ready.contains("\"status\":\"ready\""));

    // 3. Oversized body (> 64 bytes from manifest, despite --max-request-bytes 65536) -> 413
    let big_body = format!("[{}]", "1,".repeat(50));
    let req_413 = format!(
        "POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{big_body}",
        big_body.len()
    );
    let resp_413 = send_http(port, &req_413);
    assert!(
        resp_413.starts_with("HTTP/1.1 413"),
        "expected 413 Payload Too Large (strictest-wins max_input_bytes=64), got: {resp_413}"
    );

    // 4. Oversized headers (> 16 KiB) -> 431 Request Header Fields Too Large
    let huge_header = "x".repeat(20_000);
    let req_431 = format!(
        "GET /healthz HTTP/1.1\r\nHost: localhost\r\nX-Huge: {huge_header}\r\nConnection: close\r\n\r\n"
    );
    let resp_431 = send_http(port, &req_431);
    assert!(
        resp_431.starts_with("HTTP/1.1 431"),
        "expected 431 Request Header Fields Too Large, got: {resp_431}"
    );

    // 5. Malformed HTTP/1.1 request line -> 400 Bad Request
    let resp_400 = send_http(port, "INVALID_GARBAGE_LINE\r\n\r\n");
    assert!(
        resp_400.starts_with("HTTP/1.1 400"),
        "expected 400 Bad Request, got: {resp_400}"
    );

    let output = child.wait_with_output().expect("wait wasma serve");
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("\"fuel_budget\":100000")
            && stderr.contains("\"max_concurrency\":2")
            && stderr.contains("\"max_request_bytes\":64"),
        "strictest-wins must preserve manifest limits in startup log: {stderr}"
    );

    let _ = std::fs::remove_dir_all(&temp);
}

#[test]
fn wi034_startup_integrity_rejects_tampered_wasm_before_binding() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let (temp, manifest, dist) = setup_built_http_app("tamper");

    // Tamper with dist/app.wasm so its SHA-256 no longer matches .integrity.json
    let wasm_path = dist.join("app.wasm");
    let mut bytes = std::fs::read(&wasm_path).expect("read app.wasm");
    bytes.push(0x00);
    std::fs::write(&wasm_path, &bytes).expect("write tampered app.wasm");

    let port = free_port();
    let output = Command::new(bin)
        .args([
            "--format",
            "json",
            "serve",
            manifest.to_str().unwrap(),
            "--bind",
            &format!("127.0.0.1:{port}"),
        ])
        .output()
        .expect("run wasma serve on tampered wasm");

    assert!(
        !output.status.success(),
        "wasma serve must reject tampered artifact at startup"
    );
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        combined.contains("E_INTEGRITY_MISMATCH"),
        "expected E_INTEGRITY_MISMATCH diagnostic, got: {combined}"
    );

    let _ = std::fs::remove_dir_all(&temp);
}

#[test]
fn wi034_bounded_concurrency_survives_burst_load_without_errors() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let (temp, manifest, _dist) = setup_built_http_app("burst");
    let port = free_port();
    let total_reqs: u64 = 24;

    let child = Command::new(bin)
        .args([
            "serve",
            manifest.to_str().unwrap(),
            "--bind",
            &format!("127.0.0.1:{port}"),
            "--route",
            "POST:/discount=compute_discount",
            "--max-concurrency",
            "2",
            "--max-requests",
            &total_reqs.to_string(),
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    let handles: Vec<_> = (0..total_reqs)
        .map(|i| {
            thread::spawn(move || {
                let body = "[2000, 5]";
                let req = format!(
                    "POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nX-Request-Id: burst-{i}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let resp = send_http(port, &req);
                assert!(
                    resp.starts_with("HTTP/1.1 200 OK")
                        || resp.starts_with("HTTP/1.1 503 Service Unavailable"),
                    "burst request {i} must return 200 or 503, got: {resp}"
                );
                if resp.starts_with("HTTP/1.1 200 OK") {
                    assert!(resp.contains("\"result\":1995"));
                }
            })
        })
        .collect();

    for h in handles {
        h.join().expect("burst worker");
    }

    let output = child.wait_with_output().expect("wait wasma serve");
    assert!(
        output.status.success(),
        "server must exit cleanly after burst drain: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let _ = std::fs::remove_dir_all(&temp);
}
