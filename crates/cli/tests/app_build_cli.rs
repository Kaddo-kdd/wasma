//! End-to-end CLI tests for `wasma build <wasma.app.yaml>` (`INI-033` / `WI-025`).

use std::process::Command;

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

#[test]
#[allow(clippy::too_many_lines)]
fn cli_builds_application_manifest_and_emits_integrity_metadata() {
    let dir = std::env::temp_dir().join(format!("wasma_app_build_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // 1. Minimal valid Semantic IR v0.1 component
    let ir_path = dir.join("calc.json");
    std::fs::write(
        &ir_path,
        r#"{
  "ir_version": "0.1",
  "spec_version": 1,
  "functions": [
    {
      "name": "double",
      "export": true,
      "params": [{ "name": "x", "type": "i32" }],
      "returns": "i32",
      "requirements": ["REQ-01"],
      "body": {
        "op": "mul",
        "left": { "op": "param", "name": "x" },
        "right": { "op": "const", "type": "i32", "value": 2 }
      }
    }
  ]
}"#,
    )
    .unwrap();

    // 2. Valid ApplicationManifest pointing to calc.json
    let manifest_path = dir.join("wasma.app.yaml");
    std::fs::write(
        &manifest_path,
        r#"manifest_version: "1.0"
name: "calc-app"
version: "0.1.0"
kind: component
entrypoint:
  component: "calc"
  function: "double"
components:
  - name: "calc"
    source: "calc.json"
limits:
  fuel: 50000
"#,
    )
    .unwrap();

    let out_dir = dir.join("dist");
    let build_out = Command::new(wasma_bin())
        .args([
            "--format",
            "json",
            "build",
            manifest_path.to_str().unwrap(),
            "--output",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("run wasma build app");

    assert!(
        build_out.status.success(),
        "build failed: stdout={} stderr={}",
        String::from_utf8_lossy(&build_out.stdout),
        String::from_utf8_lossy(&build_out.stderr)
    );

    let report: serde_json::Value =
        serde_json::from_slice(&build_out.stdout).expect("valid build json");
    assert_eq!(report["success"], true);
    assert_eq!(report["app_name"], "calc-app");
    assert_eq!(report["components"].as_array().unwrap().len(), 1);
    assert!(out_dir.join("calc.wasm").exists());
    assert!(out_dir.join("calc-app.integrity.json").exists());

    // 3. Reject when entrypoint.function is missing from component exports
    let bad_manifest = dir.join("missing-fn.app.yaml");
    std::fs::write(
        &bad_manifest,
        r#"manifest_version: "1.0"
name: "bad-entry"
version: "0.1.0"
kind: component
entrypoint:
  component: "calc"
  function: "nonexistent"
components:
  - name: "calc"
    source: "calc.json"
"#,
    )
    .unwrap();

    let bad_out = Command::new(wasma_bin())
        .args([
            "--format",
            "json",
            "build",
            bad_manifest.to_str().unwrap(),
            "--output",
            out_dir.to_str().unwrap(),
        ])
        .output()
        .expect("run wasma build bad");
    assert_eq!(bad_out.status.code(), Some(1));
    let bad_json: serde_json::Value =
        serde_json::from_slice(&bad_out.stdout).expect("valid bad json");
    assert_eq!(bad_json["success"], false);
    assert_eq!(
        bad_json["diagnostics"][0]["code"],
        "E_ENTRYPOINT_FUNCTION_NOT_FOUND"
    );

    let _ = std::fs::remove_dir_all(&dir);
}
