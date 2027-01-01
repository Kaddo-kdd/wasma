//! End-to-end CLI tests for `ApplicationManifest` verification and inspection (`INI-032` / `WI-024`).

use std::process::Command;

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

#[test]
fn cli_verify_and_inspect_valid_application_manifest() {
    let dir = std::env::temp_dir().join(format!("wasma_app_manifest_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let manifest_path = dir.join("wasma.app.yaml");
    std::fs::write(
        &manifest_path,
        r#"manifest_version: "1.0"
name: "pricing-cli"
version: "0.1.0"
kind: cli
entrypoint:
  component: "pricing"
components:
  - name: "pricing"
    source: "pricing.wasm"
capabilities:
  wit_interfaces:
    - "wasi:cli/stdout@0.2.0"
limits:
  fuel: 100000
  timeout_ms: 5000
tests:
  - "tests/pricing.yaml"
"#,
    )
    .unwrap();

    // 1. Verify (JSON)
    let verify_out = Command::new(wasma_bin())
        .args([
            "--format",
            "json",
            "verify",
            manifest_path.to_str().unwrap(),
        ])
        .output()
        .expect("run wasma verify");
    assert!(
        verify_out.status.success(),
        "verify failed: {}",
        String::from_utf8_lossy(&verify_out.stderr)
    );
    let verify_json: serde_json::Value =
        serde_json::from_slice(&verify_out.stdout).expect("valid verify json");
    assert_eq!(verify_json["valid"], true);
    assert_eq!(verify_json["format_type"], "application_manifest");

    // 2. Inspect (JSON)
    let inspect_out = Command::new(wasma_bin())
        .args([
            "--format",
            "json",
            "inspect",
            manifest_path.to_str().unwrap(),
        ])
        .output()
        .expect("run wasma inspect");
    assert!(
        inspect_out.status.success(),
        "inspect failed: {}",
        String::from_utf8_lossy(&inspect_out.stderr)
    );
    let inspect_json: serde_json::Value =
        serde_json::from_slice(&inspect_out.stdout).expect("valid inspect json");
    assert_eq!(inspect_json["success"], true);
    assert_eq!(inspect_json["artifact_type"], "application_manifest");
    assert_eq!(inspect_json["application"]["name"], "pricing-cli");
    assert_eq!(
        inspect_json["application"]["resolved_world"],
        "wasi:cli/command@0.2.0"
    );

    // 3. Invalid manifest fails with exit code 1 and structured diagnostics
    let bad_path = dir.join("bad.app.yaml");
    std::fs::write(
        &bad_path,
        r#"manifest_version: "1.0"
name: "bad-app"
version: "0.1.0"
kind: http
entrypoint:
  component: "missing"
components:
  - name: "api"
    source: "api.wasm"
limits:
  fuel: 0
"#,
    )
    .unwrap();

    let bad_out = Command::new(wasma_bin())
        .args(["--format", "json", "verify", bad_path.to_str().unwrap()])
        .output()
        .expect("run wasma verify bad");
    assert_eq!(bad_out.status.code(), Some(1));
    let bad_json: serde_json::Value =
        serde_json::from_slice(&bad_out.stdout).expect("valid bad verify json");
    assert_eq!(bad_json["valid"], false);
    assert_eq!(bad_json["error_count"], 2);

    let _ = std::fs::remove_dir_all(&dir);
}
