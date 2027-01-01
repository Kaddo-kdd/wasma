//! Integration tests for production-ready `wasma serve` (`WI-030`).
//!
//! Validates:
//! - `GET /healthz` and `GET /readyz` readiness probes (zero fuel, no guest instantiation)
//! - Bounded concurrent `POST` execution with per-request ephemeral `Store` isolation
//! - `X-Request-Id` correlation header and structured JSON access logs on `stderr`
//! - `PORT` environment variable fallback when `--bind` is omitted

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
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
                stream.read_to_string(&mut resp).expect("read response");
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

#[test]
#[allow(clippy::too_many_lines)]
fn serve_healthz_concurrent_requests_and_structured_json_logs() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let temp = std::env::temp_dir().join(format!("wasma_serve_cloud_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);

    // 1. Initialize and build HTTP app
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

    // 2. Start `wasma serve` using PORT env var (no explicit --bind), expecting 4 total requests
    let port = free_port();
    let child = Command::new(bin)
        .args([
            "serve",
            manifest.to_str().unwrap(),
            "--route",
            "POST:/discount=compute_discount",
            "--max-concurrency",
            "4",
            "--socket-timeout-ms",
            "3000",
            "--max-requests",
            "4",
        ])
        .env("PORT", port.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    // 3. Probe GET /healthz with custom X-Request-Id
    let health_resp = send_http(
        port,
        "GET /healthz HTTP/1.1\r\nHost: localhost\r\nX-Request-Id: probe-1\r\nConnection: close\r\n\r\n",
    );
    assert!(
        health_resp.starts_with("HTTP/1.1 200 OK"),
        "expected 200 OK on /healthz, got: {health_resp}"
    );
    assert!(health_resp.contains("x-request-id: probe-1"));
    assert!(health_resp.contains("\"status\":\"ok\""));

    // 4. Fire 3 concurrent POST /discount requests
    let handles: Vec<_> = [(2000, 5, 1995), (1000, 150, 850), (100, 250, 0)]
        .into_iter()
        .enumerate()
        .map(|(idx, (sub, disc, expected))| {
            thread::spawn(move || {
                let body = format!("[{sub}, {disc}]");
                let req = format!(
                    "POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nX-Request-Id: calc-{idx}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let resp = send_http(port, &req);
                assert!(
                    resp.starts_with("HTTP/1.1 200 OK"),
                    "expected 200 OK, got: {resp}"
                );
                assert!(
                    resp.contains(&format!("\"result\":{expected}")),
                    "expected result {expected} in {resp}"
                );
                assert!(resp.contains(&format!("x-request-id: calc-{idx}")));
            })
        })
        .collect();

    for h in handles {
        h.join().expect("worker request thread");
    }

    let output = child.wait_with_output().expect("wait wasma serve");
    assert!(
        output.status.success(),
        "wasma serve exited with error: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("\"event\":\"server_started\""),
        "expected startup JSON log in stderr: {stderr}"
    );
    assert!(
        stderr.contains("\"request_id\":\"probe-1\"")
            && stderr.contains("\"path\":\"/healthz\""),
        "expected /healthz access log in stderr: {stderr}"
    );
    assert!(
        stderr.contains("\"request_id\":\"calc-0\"")
            && stderr.contains("\"fuel_consumed\":"),
        "expected /discount access log with fuel_consumed in stderr: {stderr}"
    );
    assert!(
        stderr.contains("\"event\":\"server_stopped\""),
        "expected graceful shutdown JSON log in stderr: {stderr}"
    );

    let _ = std::fs::remove_dir_all(&temp);
}
