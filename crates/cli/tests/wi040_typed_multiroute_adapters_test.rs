//! End-to-end integration tests for `WI-040` — Typed Multi-route WASI HTTP & CLI Adapter Generation.

use std::collections::BTreeMap;
use std::process::Command;

use wasma_runtime::{
    ApplicationManifest, ExecutionLimits, HostPolicy, HttpMethod, HttpRequest, WasiHttpHost,
};

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

fn multi_function_ir_json() -> &'static str {
    r#"{
  "ir_version": "1.0",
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
    },
    {
      "name": "compute_tax",
      "export": true,
      "requirements": ["REQ-TAX-01"],
      "params": [
        { "name": "amount", "type": "i64" },
        { "name": "rate_pct", "type": "i64" }
      ],
      "returns": "i64",
      "body": {
        "op": "div_s",
        "left": {
          "op": "mul",
          "left": { "op": "param", "name": "amount" },
          "right": { "op": "param", "name": "rate_pct" }
        },
        "right": { "op": "const", "type": "i64", "value": 100 }
      }
    },
    {
      "name": "is_vip_eligible",
      "export": true,
      "requirements": ["REQ-VIP-01"],
      "params": [
        { "name": "orders", "type": "i32" },
        { "name": "active", "type": "bool" }
      ],
      "returns": "bool",
      "body": {
        "op": "and",
        "left": {
          "op": "gte_s",
          "left": { "op": "param", "name": "orders" },
          "right": { "op": "const", "type": "i32", "value": 5 }
        },
        "right": { "op": "param", "name": "active" }
      }
    }
  ]
}"#
}

#[test]
#[allow(clippy::too_many_lines)]
fn wi040_multiroute_http_and_cli_reuse_same_pure_business_component_deterministically() {
    let dir = std::env::temp_dir().join(format!("wasma_wi040_e2e_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");

    std::fs::write(dir.join("component.json"), multi_function_ir_json()).expect("write IR");

    let http_manifest = r#"manifest_version: "1.0"
name: "commerce-api"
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
      strict_body: true
      inputs:
        - name: subtotal
          source: body
          type: i32
        - name: discount
          source: body
          type: i32
      response:
        status: 201
        content_type: application/json
    - method: GET
      path: /tax/{amount}
      function: compute_tax
      inputs:
        - name: amount
          source: path
          type: i64
        - name: rate
          source: query
          type: i64
    - method: POST
      path: /vip
      function: is_vip_eligible
      strict_body: true
      inputs:
        - name: x-orders
          source: header
          type: i32
        - name: active
          source: body
          type: bool
components:
  - name: "app"
    source: "component.json"
limits:
  fuel: 500000
  max_memory_bytes: 16777216
"#;
    let http_yaml = dir.join("http.app.yaml");
    std::fs::write(&http_yaml, http_manifest).expect("write http manifest");

    // AC-07: Build twice into two separate directories and verify bit-for-bit identical SHA-256.
    let dist_a = dir.join("dist_a");
    let dist_b = dir.join("dist_b");
    for out_dir in [&dist_a, &dist_b] {
        let out = Command::new(wasma_bin())
            .args([
                "build",
                http_yaml.to_str().unwrap(),
                "--output",
                out_dir.to_str().unwrap(),
            ])
            .output()
            .expect("run wasma build http");
        assert!(
            out.status.success(),
            "HTTP build failed:\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let wasm_a = std::fs::read(dist_a.join("commerce-api.wasi-http.wasm")).expect("read adapter A");
    let wasm_b = std::fs::read(dist_b.join("commerce-api.wasi-http.wasm")).expect("read adapter B");
    assert_eq!(
        wasm_a, wasm_b,
        "WASI HTTP adapter must be byte-for-byte deterministic"
    );

    // Execute the composed 3-route Native WASI HTTP component directly via WasiHttpHost.
    let limits = ExecutionLimits {
        fuel_budget: Some(500_000),
        ..ExecutionLimits::default()
    };
    let host = WasiHttpHost::from_bytes(
        &wasm_a,
        &HostPolicy::deny_all(),
        limits,
        65_536,
        65_536,
        5_000,
    )
    .expect("load composed 3-route WASI HTTP component");

    // Route 1: POST /discount (body i32 + custom status 201)
    let r1 = host.handle(&HttpRequest {
        method: HttpMethod::Post,
        path: "/discount".to_string(),
        headers: BTreeMap::new(),
        body: br#"{"subtotal": 2000, "discount": 150}"#.to_vec(),
    });
    assert_eq!(r1.status, 201);
    assert_eq!(String::from_utf8_lossy(&r1.body), r#"{"result":1850}"#);

    // AC-03: Strict JSON rejects unexpected extra field.
    let r1_extra = host.handle(&HttpRequest {
        method: HttpMethod::Post,
        path: "/discount".to_string(),
        headers: BTreeMap::new(),
        body: br#"{"subtotal": 2000, "discount": 150, "extra": 1}"#.to_vec(),
    });
    assert_eq!(r1_extra.status, 400);
    assert!(String::from_utf8_lossy(&r1_extra.body).contains("E_UNEXPECTED_FIELD"));

    // AC-03: Type mismatch rejected.
    let r1_bad_ty = host.handle(&HttpRequest {
        method: HttpMethod::Post,
        path: "/discount".to_string(),
        headers: BTreeMap::new(),
        body: br#"{"subtotal": "not_an_int", "discount": 150}"#.to_vec(),
    });
    assert_eq!(r1_bad_ty.status, 400);
    assert!(String::from_utf8_lossy(&r1_bad_ty.body).contains("E_TYPE_MISMATCH"));

    // Route 2: GET /tax/{amount}?rate=10 (i64 path + query bindings)
    let r2 = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/tax/50000?rate=10".to_string(),
        headers: BTreeMap::new(),
        body: Vec::new(),
    });
    assert_eq!(r2.status, 200);
    assert_eq!(String::from_utf8_lossy(&r2.body), r#"{"result":5000}"#);

    // Route 3: POST /vip (header i32 + body bool -> bool)
    let mut vip_headers = BTreeMap::new();
    vip_headers.insert("x-orders".to_string(), "7".to_string());
    let r3 = host.handle(&HttpRequest {
        method: HttpMethod::Post,
        path: "/vip".to_string(),
        headers: vip_headers,
        body: br#"{"active": true}"#.to_vec(),
    });
    assert_eq!(r3.status, 200);
    assert_eq!(String::from_utf8_lossy(&r3.body), r#"{"result":true}"#);

    // Method not allowed (405) and route not found (404).
    let r_405 = host.handle(&HttpRequest {
        method: HttpMethod::Delete,
        path: "/discount".to_string(),
        headers: BTreeMap::new(),
        body: Vec::new(),
    });
    assert_eq!(r_405.status, 405);

    let r_404 = host.handle(&HttpRequest {
        method: HttpMethod::Get,
        path: "/unknown".to_string(),
        headers: BTreeMap::new(),
        body: Vec::new(),
    });
    assert_eq!(r_404.status, 404);

    // AC-05 & AC-06: Reuse the EXACT same component.json for a multi-command typed WASI CLI app.
    let cli_manifest = r#"manifest_version: "1.0"
name: "commerce-cli"
version: "0.1.0"
kind: cli
entrypoint:
  component: "app"
cli:
  commands:
    - name: discount
      description: "Compute net price"
      function: compute_discount
      args:
        - name: subtotal
          kind: positional
          type: i32
          required: true
        - name: discount
          kind: option
          type: i32
          default: "0"
    - name: vip
      description: "Evaluate VIP eligibility"
      function: is_vip_eligible
      args:
        - name: orders
          kind: positional
          type: i32
          required: true
        - name: active
          kind: option
          type: bool
          default: "true"
components:
  - name: "app"
    source: "component.json"
limits:
  fuel: 500000
"#;
    let cli_yaml = dir.join("cli.app.yaml");
    let dist_cli = dir.join("dist_cli");
    std::fs::write(&cli_yaml, cli_manifest).expect("write cli manifest");

    let build_cli = Command::new(wasma_bin())
        .args([
            "build",
            cli_yaml.to_str().unwrap(),
            "--output",
            dist_cli.to_str().unwrap(),
        ])
        .output()
        .expect("run wasma build cli");
    assert!(
        build_cli.status.success(),
        "CLI build failed: {}",
        String::from_utf8_lossy(&build_cli.stderr)
    );

    let cli_wasm = dist_cli.join("commerce-cli.wasi-cli.wasm");
    let exec_discount = Command::new(wasma_bin())
        .args([
            "exec",
            cli_wasm.to_str().unwrap(),
            "--allow-stdio",
            "--fuel",
            "500000",
            "--",
            "discount",
            "2000",
            "--discount",
            "150",
            "--json",
        ])
        .output()
        .expect("exec cli discount");
    assert!(
        exec_discount.status.success(),
        "CLI discount failed: {}",
        String::from_utf8_lossy(&exec_discount.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&exec_discount.stdout).trim(),
        r#"{"command":"discount","result":1850}"#
    );

    let exec_vip = Command::new(wasma_bin())
        .args([
            "exec",
            cli_wasm.to_str().unwrap(),
            "--allow-stdio",
            "--fuel",
            "500000",
            "--",
            "vip",
            "7",
            "--active",
            "true",
        ])
        .output()
        .expect("exec cli vip");
    assert!(exec_vip.status.success());
    assert_eq!(String::from_utf8_lossy(&exec_vip.stdout).trim(), "true");

    let exec_help = Command::new(wasma_bin())
        .args([
            "exec",
            cli_wasm.to_str().unwrap(),
            "--allow-stdio",
            "--fuel",
            "500000",
            "--",
            "--help",
        ])
        .output()
        .expect("exec cli help");
    assert!(exec_help.status.success());
    let help_text = String::from_utf8_lossy(&exec_help.stdout);
    assert!(help_text.contains("discount") && help_text.contains("vip"));

    let exec_bad = Command::new(wasma_bin())
        .args([
            "exec",
            cli_wasm.to_str().unwrap(),
            "--allow-stdio",
            "--fuel",
            "500000",
            "--",
            "vip",
            "not_an_int",
        ])
        .output()
        .expect("exec cli bad arg");
    assert!(
        !exec_bad.status.success(),
        "invalid typed CLI argument must exit non-zero"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wi040_manifest_rejects_ambiguous_routes_and_unsupported_types_explicitly() {
    let ambiguous_yaml = r#"manifest_version: "1.0"
name: "ambiguous-api"
version: "0.1.0"
kind: http
entrypoint:
  component: "app"
http:
  mode: wasi-http
  routes:
    - method: GET
      path: /items/{id}
      function: f1
    - method: GET
      path: /items/{slug}
      function: f2
components:
  - name: "app"
    source: "component.json"
"#;
    let err = ApplicationManifest::from_yaml_str(ambiguous_yaml)
        .expect_err("ambiguous parameterized routes must be rejected");
    let msg = format!("{err:?}");
    assert!(msg.contains("E_AMBIGUOUS_HTTP_ROUTE"), "got: {msg}");

    let bad_type_yaml = r#"manifest_version: "1.0"
name: "bad-type-api"
version: "0.1.0"
kind: http
entrypoint:
  component: "app"
http:
  mode: wasi-http
  routes:
    - method: POST
      path: /calc
      function: f1
      inputs:
        - name: x
          source: body
          type: float128
components:
  - name: "app"
    source: "component.json"
"#;
    let err2 = ApplicationManifest::from_yaml_str(bad_type_yaml)
        .expect_err("unsupported input type must be rejected explicitly");
    let msg2 = format!("{err2:?}");
    assert!(
        msg2.contains("E_UNSUPPORTED_HTTP_INPUT_TYPE"),
        "got: {msg2}"
    );
}
