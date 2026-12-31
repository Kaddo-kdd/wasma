use std::path::Path;
use std::process::Command;

#[test]
fn cli_inspect_json_and_human_on_component_model_artifact() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let wasm_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/business-rules/discount_rules.wasm");

    // Machine-readable JSON output
    let json_out = Command::new(bin)
        .args(["--format", "json", "inspect"])
        .arg(&wasm_path)
        .output()
        .expect("run wasma inspect --format json");
    assert!(
        json_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&json_out.stderr)
    );
    let payload: serde_json::Value =
        serde_json::from_slice(&json_out.stdout).expect("valid JSON output");
    assert_eq!(payload["success"], true);
    assert_eq!(payload["schema_version"], "1.0");
    assert_eq!(payload["artifact_type"], "component-model");
    assert_eq!(payload["sha256"].as_str().map(str::len), Some(64));
    assert!(payload["size_bytes"].as_u64().unwrap_or(0) > 0);
    let funcs = payload["functions"].as_array().expect("functions array");
    assert_eq!(funcs.len(), 2);
    assert!(
        funcs
            .iter()
            .any(|f| f["full_name"] == "wasma:examples/rules@0.1.0#evaluate-discount")
    );

    // Human-readable output
    let human_out = Command::new(bin)
        .arg("inspect")
        .arg(&wasm_path)
        .output()
        .expect("run wasma inspect");
    assert!(human_out.status.success());
    let stdout = String::from_utf8_lossy(&human_out.stdout);
    assert!(stdout.contains("Artifact Type: component-model"));
    assert!(stdout.contains("wasma:examples/rules@0.1.0#evaluate-discount("));
    assert!(stdout.contains("wasma:examples/rules@0.1.0#is-eligible-for-tier("));
}

#[test]
fn cli_inspect_reports_exit_code_2_for_missing_file_and_1_for_invalid_bytes() {
    let bin = env!("CARGO_BIN_EXE_wasma");

    let missing = Command::new(bin)
        .args(["--format", "json", "inspect", "does_not_exist.wasm"])
        .output()
        .expect("run wasma inspect missing");
    assert_eq!(missing.status.code(), Some(2));
    let missing_json: serde_json::Value =
        serde_json::from_slice(&missing.stdout).expect("json error");
    assert_eq!(missing_json["success"], false);
    assert_eq!(missing_json["exit_code"], 2);

    let tmp_bad = std::env::temp_dir().join("wasma_inspect_invalid_test.wasm");
    std::fs::write(&tmp_bad, b"not valid wasm bytes").expect("write temp file");
    let invalid = Command::new(bin)
        .args(["--format", "json", "inspect"])
        .arg(&tmp_bad)
        .output()
        .expect("run wasma inspect invalid");
    let _ = std::fs::remove_file(&tmp_bad);
    assert_eq!(invalid.status.code(), Some(1));
    let invalid_json: serde_json::Value =
        serde_json::from_slice(&invalid.stdout).expect("json error");
    assert_eq!(invalid_json["success"], false);
    assert_eq!(invalid_json["exit_code"], 1);
}
