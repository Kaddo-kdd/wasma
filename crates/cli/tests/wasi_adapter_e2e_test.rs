//! End-to-end tests for WI-036:
//! - Deterministic WASI HTTP (`wasi:http/incoming-handler@0.2.0`) and WASI CLI
//!   (`wasi:cli/run@0.2.0`) adapter composition over the exact same pure Semantic IR component.
//! - Declarative `http:` manifest profile with `path`, `query`, `header`, and `body` bindings.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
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

fn pure_discount_ir() -> &'static str {
    r#"{
  "ir_version": "0.1",
  "spec_version": 1,
  "functions": [
    {
      "name": "compute_discount",
      "export": true,
      "requirements": ["REQ-DISCOUNT-01"],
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
    }
  ]
}"#
}

#[test]
#[allow(clippy::too_many_lines)]
fn wi036_same_pure_component_runs_as_wasi_http_and_wasi_cli() {
    let base = std::env::temp_dir().join(format!("wasma_wi036_reuse_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let http_dir = base.join("http-app");
    let cli_dir = base.join("cli-app");
    std::fs::create_dir_all(&http_dir).expect("mkdir http");
    std::fs::create_dir_all(&cli_dir).expect("mkdir cli");

    // Exact same pure Semantic IR business component in both HTTP and CLI apps.
    std::fs::write(http_dir.join("component.json"), pure_discount_ir()).expect("write http ir");
    std::fs::write(cli_dir.join("component.json"), pure_discount_ir()).expect("write cli ir");

    let http_manifest = r#"manifest_version: "1.0"
name: "discount-http"
version: "0.1.0"
kind: http
entrypoint:
  component: "pricing"
  function: "compute_discount"
http:
  mode: wasi-http
  routes:
    - method: POST
      path: /discount
      function: compute_discount
components:
  - name: "pricing"
    source: "component.json"
limits:
  fuel: 2000000
  max_memory_bytes: 16777216
  timeout_ms: 5000
  max_concurrency: 4
"#;
    let http_manifest_path = http_dir.join("wasma.app.yaml");
    std::fs::write(&http_manifest_path, http_manifest).expect("write http manifest");

    let cli_manifest = r#"manifest_version: "1.0"
name: "discount-cli"
version: "0.1.0"
kind: cli
entrypoint:
  component: "pricing"
  function: "compute_discount"
components:
  - name: "pricing"
    source: "component.json"
limits:
  fuel: 2000000
  max_memory_bytes: 16777216
"#;
    let cli_manifest_path = cli_dir.join("wasma.app.yaml");
    std::fs::write(&cli_manifest_path, cli_manifest).expect("write cli manifest");

    // 1. Verify and build HTTP app -> produces dist/discount-http.wasi-http.wasm
    let http_dist = http_dir.join("dist");
    let build_http = Command::new(wasma_bin())
        .args([
            "build",
            http_manifest_path.to_str().unwrap(),
            "--output",
            http_dist.to_str().unwrap(),
        ])
        .output()
        .expect("build http app");
    assert!(
        build_http.status.success(),
        "http build failed: {}",
        String::from_utf8_lossy(&build_http.stderr)
    );
    let wasi_http_wasm = http_dist.join("discount-http.wasi-http.wasm");
    assert!(
        wasi_http_wasm.exists(),
        "expected deterministic WASI HTTP adapter at {}",
        wasi_http_wasm.display()
    );

    // 2. Serve the composed native WASI HTTP component via `wasma serve wasma.app.yaml`
    let port = free_port();
    let mut child = Command::new(wasma_bin())
        .args([
            "serve",
            http_manifest_path.to_str().unwrap(),
            "--bind",
            &format!("127.0.0.1:{port}"),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wasma serve");

    wait_for_healthz(port);

    let post_resp = send_raw_http(
        port,
        b"POST /discount HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: 10\r\nConnection: close\r\n\r\n[2000,150]",
    );
    assert!(
        post_resp.contains("200 OK")
            && post_resp
                .to_ascii_lowercase()
                .contains("x-wasma-adapter: wasi-http")
            && post_resp.contains("{\"result\":1850}"),
        "unexpected WASI HTTP POST response: {post_resp}"
    );

    let get_resp = send_raw_http(
        port,
        b"GET /discount/2000/150 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(
        get_resp.contains("200 OK") && get_resp.contains("{\"result\":1850}"),
        "unexpected WASI HTTP GET path-param response: {get_resp}"
    );

    let _ = child.kill();
    let _ = child.wait();

    // 3. Build CLI app from the exact same pure component -> produces dist/discount-cli.wasi-cli.wasm
    let cli_dist = cli_dir.join("dist");
    let build_cli = Command::new(wasma_bin())
        .args([
            "build",
            cli_manifest_path.to_str().unwrap(),
            "--output",
            cli_dist.to_str().unwrap(),
        ])
        .output()
        .expect("build cli app");
    assert!(
        build_cli.status.success(),
        "cli build failed: {}",
        String::from_utf8_lossy(&build_cli.stderr)
    );
    let wasi_cli_wasm = cli_dist.join("discount-cli.wasi-cli.wasm");
    assert!(
        wasi_cli_wasm.exists(),
        "expected deterministic WASI CLI adapter at {}",
        wasi_cli_wasm.display()
    );

    // Confirm identical pure business core SHA-256 across HTTP and CLI builds!
    let http_core = std::fs::read(http_dist.join("pricing.wasm")).expect("read http core");
    let cli_core = std::fs::read(cli_dist.join("pricing.wasm")).expect("read cli core");
    assert_eq!(
        http_core, cli_core,
        "pure business core must be byte-for-byte identical across HTTP and CLI"
    );

    // 4. Execute the composed WASI CLI command (`wasi:cli/run@0.2.0`) via `wasma exec`
    let exec_out = Command::new(wasma_bin())
        .args([
            "exec",
            wasi_cli_wasm.to_str().unwrap(),
            "--allow-stdio",
            "--allow-env",
            "--fuel",
            "2000000",
            "--",
            "2000",
            "150",
        ])
        .output()
        .expect("run wasma exec on composed wasi-cli adapter");
    assert!(
        exec_out.status.success(),
        "wasma exec failed: stdout={} stderr={}",
        String::from_utf8_lossy(&exec_out.stdout),
        String::from_utf8_lossy(&exec_out.stderr)
    );
    let stdout = String::from_utf8_lossy(&exec_out.stdout);
    assert_eq!(stdout.trim(), "1850");

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn wi036_function_mode_declarative_path_query_and_header_bindings() {
    let base = std::env::temp_dir().join(format!("wasma_wi036_bindings_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).expect("mkdir");
    std::fs::write(base.join("component.json"), pure_discount_ir()).expect("write ir");

    let manifest = r#"manifest_version: "1.0"
name: "discount-bindings"
version: "0.1.0"
kind: http
entrypoint:
  component: "pricing"
  function: "compute_discount"
http:
  mode: function
  routes:
    - method: GET
      path: /discount/{subtotal}
      function: compute_discount
      inputs:
        - name: subtotal
          source: path
          type: i32
        - name: discount
          source: query
          type: i32
    - method: GET
      path: /header-discount/:subtotal
      function: compute_discount
      inputs:
        - name: subtotal
          source: path
          type: i32
        - name: x-discount
          source: header
          type: i32
components:
  - name: "pricing"
    source: "component.json"
limits:
  fuel: 100000
  max_memory_bytes: 16777216
"#;
    let manifest_path = base.join("wasma.app.yaml");
    std::fs::write(&manifest_path, manifest).expect("write manifest");

    let dist = base.join("dist");
    let build = Command::new(wasma_bin())
        .args([
            "build",
            manifest_path.to_str().unwrap(),
            "--output",
            dist.to_str().unwrap(),
        ])
        .output()
        .expect("build");
    assert!(
        build.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );

    let port = free_port();
    let mut child = Command::new(wasma_bin())
        .args([
            "serve",
            manifest_path.to_str().unwrap(),
            "--bind",
            &format!("127.0.0.1:{port}"),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn serve");

    wait_for_healthz(port);

    let resp_pq = send_raw_http(
        port,
        b"GET /discount/2000?discount=250 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(
        resp_pq.contains("200 OK") && resp_pq.contains("\"result\":1750"),
        "expected path+query binding result 1750, got: {resp_pq}"
    );

    let resp_header = send_raw_http(
        port,
        b"GET /header-discount/3000 HTTP/1.1\r\nHost: localhost\r\nX-Discount: 400\r\nConnection: close\r\n\r\n",
    );
    assert!(
        resp_header.contains("200 OK") && resp_header.contains("\"result\":2600"),
        "expected path+header binding result 2600, got: {resp_header}"
    );

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&base);
}
