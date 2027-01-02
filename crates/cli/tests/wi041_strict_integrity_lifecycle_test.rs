//! End-to-end integration tests for `WI-041` — Strict Production Integrity Profile,
//! Lifecycle Probes (`/healthz`, `/startupz`, `/readyz`), `/metrics`, and Sanitized Logs.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::Duration;

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .expect("bind ephemeral port")
        .local_addr()
        .expect("local addr")
        .port()
}

fn send_raw_http(port: u16, req: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect server");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("set timeout");
    stream.write_all(req.as_bytes()).expect("write request");
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    resp
}

fn sample_app_ir() -> &'static str {
    r#"{
  "ir_version": "1.0",
  "spec_version": 1,
  "functions": [{
    "name": "compute_discount",
    "export": true,
    "requirements": ["REQ-01"],
    "params": [
      { "name": "subtotal", "type": "i32" },
      { "name": "discount", "type": "i32" }
    ],
    "returns": "i32",
    "body": {
      "op": "sub",
      "left": { "op": "param", "name": "subtotal" },
      "right": { "op": "param", "name": "discount" }
    }
  }]
}"#
}

#[test]
#[allow(clippy::too_many_lines)]
fn wi041_strict_profile_rejects_missing_invalid_tampered_and_unsafe_flags() {
    let dir = std::env::temp_dir().join(format!("wasma_wi041_strict_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");

    std::fs::write(dir.join("component.json"), sample_app_ir()).expect("write IR");
    let manifest = r#"manifest_version: "1.0"
name: "strict-app"
version: "0.1.0"
kind: http
entrypoint:
  component: "app"
  function: "compute_discount"
http:
  mode: wasi-http
  routes:
    - method: POST
      path: /discount
      function: compute_discount
components:
  - name: "app"
    source: "component.json"
limits:
  fuel: 200000
  max_concurrency: 2
"#;
    let yaml_path = dir.join("wasma.app.yaml");
    let dist_dir = dir.join("dist");
    std::fs::write(&yaml_path, manifest).expect("write manifest");

    let build = Command::new(wasma_bin())
        .args([
            "build",
            yaml_path.to_str().unwrap(),
            "--output",
            dist_dir.to_str().unwrap(),
        ])
        .output()
        .expect("build app");
    assert!(build.status.success(), "build must succeed");

    // 1. Strict mode forbids --allow-private-outbound.
    let bad_flag = Command::new(wasma_bin())
        .args([
            "serve",
            yaml_path.to_str().unwrap(),
            "--strict",
            "--allow-private-outbound",
        ])
        .output()
        .expect("run serve with unsafe flag");
    assert!(!bad_flag.status.success());
    assert!(
        String::from_utf8_lossy(&bad_flag.stderr).contains("E_STRICT_POLICY_VIOLATION"),
        "expected E_STRICT_POLICY_VIOLATION, got: {}",
        String::from_utf8_lossy(&bad_flag.stderr)
    );

    // 2. AC-03: Tampering with the sibling business core `dist/app.wasm` must fail in --strict
    // even though the served entrypoint is `dist/strict-app.wasi-http.wasm`.
    let core_wasm_path = dist_dir.join("app.wasm");
    let original_core = std::fs::read(&core_wasm_path).expect("read core wasm");
    let mut tampered = original_core.clone();
    tampered.push(0x00);
    std::fs::write(&core_wasm_path, &tampered).expect("tamper sibling artifact");

    let tampered_out = Command::new(wasma_bin())
        .args(["serve", yaml_path.to_str().unwrap(), "--strict"])
        .output()
        .expect("run serve strict on tampered sibling");
    assert!(!tampered_out.status.success());
    assert!(
        String::from_utf8_lossy(&tampered_out.stderr).contains("E_INTEGRITY_MISMATCH"),
        "expected E_INTEGRITY_MISMATCH, got: {}",
        String::from_utf8_lossy(&tampered_out.stderr)
    );
    std::fs::write(&core_wasm_path, &original_core).expect("restore core wasm");

    // 3. AC-02: Corrupted .integrity.json rejected in --strict mode.
    let integrity_path = dist_dir.join("strict-app.integrity.json");
    let original_integrity = std::fs::read_to_string(&integrity_path).expect("read integrity");
    std::fs::write(&integrity_path, "{ not valid json").expect("corrupt integrity");

    let corrupt_out = Command::new(wasma_bin())
        .args(["serve", yaml_path.to_str().unwrap(), "--strict"])
        .output()
        .expect("run serve strict on corrupt integrity");
    assert!(!corrupt_out.status.success());
    assert!(
        String::from_utf8_lossy(&corrupt_out.stderr).contains("E_INTEGRITY_MANIFEST_INVALID"),
        "expected E_INTEGRITY_MANIFEST_INVALID, got: {}",
        String::from_utf8_lossy(&corrupt_out.stderr)
    );

    // 4. AC-02: Missing .integrity.json rejected in --strict mode.
    std::fs::remove_file(&integrity_path).expect("remove integrity");
    let missing_out = Command::new(wasma_bin())
        .args(["serve", yaml_path.to_str().unwrap(), "--strict"])
        .output()
        .expect("run serve strict without integrity");
    assert!(!missing_out.status.success());
    assert!(
        String::from_utf8_lossy(&missing_out.stderr).contains("E_STRICT_INTEGRITY_REQUIRED"),
        "expected E_STRICT_INTEGRITY_REQUIRED, got: {}",
        String::from_utf8_lossy(&missing_out.stderr)
    );

    // 5. Restore valid .integrity.json and verify --strict starts, serves /startupz, /readyz,
    // /metrics, and redacts sensitive query secrets from stderr JSON logs.
    std::fs::write(&integrity_path, &original_integrity).expect("restore integrity");
    let port = free_port();
    let child = Command::new(wasma_bin())
        .args([
            "serve",
            yaml_path.to_str().unwrap(),
            "--strict",
            "--bind",
            &format!("127.0.0.1:{port}"),
            "--max-requests",
            "5",
            "--shutdown-grace-ms",
            "2000",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn strict server");

    // Wait for server to bind and answer /healthz (up to 15s for loaded debug CI runners).
    let mut ready = false;
    for _ in 0..300 {
        if let Ok(mut s) = TcpStream::connect(("127.0.0.1", port)) {
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            let _ = s.write_all(
                b"GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            );
            let mut buf = String::new();
            let _ = s.read_to_string(&mut buf);
            if buf.starts_with("HTTP/1.1 200") {
                ready = true;
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(ready, "strict server did not become ready on port {port}");

    let r_startup = send_raw_http(
        port,
        "GET /startupz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(
        r_startup.starts_with("HTTP/1.1 200"),
        "startupz: {r_startup}"
    );
    assert!(r_startup.contains("\"strict_mode\":true"));

    let r_ready = send_raw_http(
        port,
        "GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(r_ready.starts_with("HTTP/1.1 200"), "readyz: {r_ready}");
    assert!(r_ready.contains("\"status\":\"ready\""));

    let r_biz = send_raw_http(
        port,
        "POST /discount?token=supersecret999&rate=10 HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 10\r\nConnection: close\r\n\r\n[2000,150]",
    );
    assert!(r_biz.starts_with("HTTP/1.1 200"), "biz: {r_biz}");
    assert!(r_biz.contains("x-invocation-id:"));

    let r_metrics = send_raw_http(
        port,
        "GET /metrics HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(
        r_metrics.starts_with("HTTP/1.1 200"),
        "metrics: {r_metrics}"
    );
    assert!(r_metrics.contains("\"requests_total\":"));

    let output = child.wait_with_output().expect("wait server exit");
    assert!(output.status.success());
    let stderr_logs = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr_logs.contains("supersecret999"),
        "sensitive query token leaked into logs: {stderr_logs}"
    );
    assert!(
        stderr_logs.contains("token=[REDACTED]"),
        "expected redacted token in logs: {stderr_logs}"
    );
    assert!(
        stderr_logs.contains("\"invocation_id\":"),
        "expected invocation_id in structured logs: {stderr_logs}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
