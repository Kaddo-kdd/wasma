//! CLI E2E tests for `WI-038` (operator-authorized outbound HTTP via `wasma serve`)
//! and `WI-039` (`--max-output-bytes` enforcement on Function-based HTTP).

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
    for _ in 0..300 {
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

#[test]
fn wi038_cli_serve_enforces_operator_outbound_http_grant_and_denial() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../runtime/tests/fixtures/wasi_http_outbound.wasm");
    assert!(fixture.is_file(), "missing fixture: {}", fixture.display());

    // 1. Without --allow-http-host, deny-by-default must reject loading component that imports outgoing-handler
    let denied_port = free_port();
    let denied_out = Command::new(bin)
        .args([
            "serve",
            fixture.to_str().unwrap(),
            "--mode",
            "wasi-http",
            "--bind",
            &format!("127.0.0.1:{denied_port}"),
            "--max-requests",
            "1",
        ])
        .output()
        .expect("run wasma serve without outbound grant");
    assert!(
        !denied_out.status.success(),
        "wasma serve must reject outgoing-handler component without explicit operator grant"
    );

    // 2. Start local upstream HTTP test server
    let upstream_listener = TcpListener::bind("127.0.0.1:0").expect("bind upstream");
    let upstream_port = upstream_listener.local_addr().unwrap().port();
    thread::spawn(move || {
        if let Ok((mut s, _)) = upstream_listener.accept() {
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            let body = "cli-outbound-ok";
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = s.write_all(resp.as_bytes());
            let _ = s.flush();
        }
    });

    // 3. With explicit operator flags, authorized outbound HTTP succeeds end-to-end via CLI
    let serve_port = free_port();
    let child = Command::new(bin)
        .args([
            "serve",
            fixture.to_str().unwrap(),
            "--mode",
            "wasi-http",
            "--bind",
            &format!("127.0.0.1:{serve_port}"),
            "--allow-http-host",
            &format!("127.0.0.1:{upstream_port}"),
            "--allow-http-scheme",
            "http",
            "--max-external-calls",
            "2",
            "--allow-private-outbound",
            "--max-requests",
            "1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve with outbound grant");

    let req = format!(
        "GET /proxy HTTP/1.1\r\nHost: localhost\r\nX-Target-Url: http://127.0.0.1:{upstream_port}/data\r\nConnection: close\r\n\r\n"
    );
    let resp = send_http(serve_port, &req);
    assert!(
        resp.starts_with("HTTP/1.1 200 OK"),
        "expected 200 OK from authorized CLI outbound call, got: {resp}"
    );
    assert!(
        resp.contains("cli-outbound-ok"),
        "expected upstream payload, got: {resp}"
    );

    let out = child.wait_with_output().expect("wait wasma serve");
    assert!(
        out.status.success(),
        "wasma serve failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn wi039_cli_serve_enforces_max_output_bytes_on_function_mode() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let temp = std::env::temp_dir().join(format!("wasma_wi039_out_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);

    assert!(
        Command::new(bin)
            .args(["init", temp.to_str().unwrap(), "--template", "http"])
            .status()
            .expect("wasma init")
            .success()
    );
    let manifest = temp.join("wasma.app.yaml");
    let dist = temp.join("dist");
    assert!(
        Command::new(bin)
            .args([
                "build",
                manifest.to_str().unwrap(),
                "--output",
                dist.to_str().unwrap(),
            ])
            .status()
            .expect("wasma build")
            .success()
    );

    let port = free_port();
    let child = Command::new(bin)
        .args([
            "serve",
            manifest.to_str().unwrap(),
            "--mode",
            "function",
            "--bind",
            &format!("127.0.0.1:{port}"),
            "--route",
            "POST:/discount=compute_discount",
            "--max-output-bytes",
            "10",
            "--max-requests",
            "1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    let body = "[2000, 5]";
    let req = format!(
        "POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let resp = send_http(port, &req);
    assert!(
        resp.starts_with("HTTP/1.1 502"),
        "expected 502 E_RESPONSE_TOO_LARGE when response exceeds --max-output-bytes 10, got: {resp}"
    );
    assert!(resp.contains("E_RESPONSE_TOO_LARGE"), "got: {resp}");

    let _ = child.wait_with_output();
    let _ = std::fs::remove_dir_all(&temp);
}
