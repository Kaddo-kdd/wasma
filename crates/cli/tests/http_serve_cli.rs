//! End-to-end TCP smoke test for `wasma serve` (`PLAN-003` / `INI-041`).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::Duration;

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

#[test]
fn cli_serve_handles_live_http_request_with_ephemeral_store() {
    let dir = std::env::temp_dir().join(format!("wasma_serve_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // 1. Compile a real pricing component
    let ir_path = dir.join("pricing.json");
    let wasm_path = dir.join("pricing.wasm");
    std::fs::write(
        &ir_path,
        r#"{
  "ir_version": "0.1",
  "spec_version": 1,
  "functions": [
    {
      "name": "triple",
      "export": true,
      "params": [{ "name": "n", "type": "i32" }],
      "returns": "i32",
      "requirements": ["SRV-01"],
      "body": {
        "op": "mul",
        "left": { "op": "param", "name": "n" },
        "right": { "op": "const", "type": "i32", "value": 3 }
      }
    }
  ]
}"#,
    )
    .unwrap();

    let build = Command::new(wasma_bin())
        .args([
            "build",
            ir_path.to_str().unwrap(),
            "--output",
            wasm_path.to_str().unwrap(),
        ])
        .output()
        .expect("build pricing.wasm");
    assert!(build.status.success());

    // 2. Pick a free local port
    let port = {
        let probe = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
        probe.local_addr().unwrap().port()
    };
    let bind_addr = format!("127.0.0.1:{port}");

    // 3. Start `wasma serve --max-requests 1`
    let mut child = Command::new(wasma_bin())
        .args([
            "serve",
            wasm_path.to_str().unwrap(),
            "--bind",
            &bind_addr,
            "--route",
            "POST:/v1/triple=triple",
            "--fuel",
            "50000",
            "--max-requests",
            "1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    // 4. Connect with retry until listener is ready
    let mut stream = None;
    for _ in 0..40 {
        if let Ok(s) = TcpStream::connect(&bind_addr) {
            stream = Some(s);
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut stream = stream.expect("connect to wasma serve");
    let body = r#"[14]"#;
    let req = format!(
        "POST /v1/triple HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    stream.write_all(req.as_bytes()).unwrap();
    stream.flush().unwrap();

    let mut resp_str = String::new();
    stream.read_to_string(&mut resp_str).unwrap();
    assert!(
        resp_str.starts_with("HTTP/1.1 200 OK"),
        "unexpected response: {resp_str}"
    );
    assert!(
        resp_str.contains(r#""result":42"#),
        "expected result 42 in response: {resp_str}"
    );

    let status = child.wait().expect("wait wasma serve");
    assert!(status.success());

    let _ = std::fs::remove_dir_all(&dir);
}
