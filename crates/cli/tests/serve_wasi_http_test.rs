//! End-to-end dual-mode `wasma serve` integration test for native WASI HTTP (`WI-032`).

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
fn serve_auto_detects_and_runs_external_wasi_http_component() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("runtime")
        .join("tests")
        .join("fixtures")
        .join("wasi_http_echo.wasm");
    assert!(fixture.exists(), "fixture missing: {}", fixture.display());

    let port = free_port();
    let child = Command::new(bin)
        .args([
            "serve",
            fixture.to_str().unwrap(),
            "--bind",
            &format!("127.0.0.1:{port}"),
            "--fuel",
            "5000000",
            "--max-requests",
            "2",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    let health = send_http(
        port,
        "GET /healthz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(health.starts_with("HTTP/1.1 200 OK"), "health: {health}");

    let body = "ping-wasi-http";
    let req = format!(
        "POST /created?source=cli HTTP/1.1\r\nHost: localhost\r\nX-Client-Tag: dual-mode\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let resp = send_http(port, &req);
    assert!(
        resp.starts_with("HTTP/1.1 201 Created"),
        "expected 201 Created from WASI HTTP guest, got: {resp}"
    );
    assert!(resp.contains("x-wasma-guest: native-wasi-http"));
    assert!(resp.contains("\"path\":\"/created?source=cli\""));
    assert!(resp.contains("\"tag\":\"dual-mode\""));
    assert!(resp.contains("\"body\":\"ping-wasi-http\""));
    assert!(resp.contains("\"counter\":1"));

    let out = child.wait_with_output().expect("wait wasma serve");
    assert!(out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("\"mode\":\"wasi-http\""),
        "expected startup log to report wasi-http mode: {stderr}"
    );
}
