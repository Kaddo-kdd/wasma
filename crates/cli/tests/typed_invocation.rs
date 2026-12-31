use std::path::Path;
use std::process::Command;

fn discount_rules_wasm() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/business-rules/discount_rules.wasm")
}

#[test]
fn cli_run_accepts_negative_positional_args_and_bare_function_names() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let wasm = discount_rules_wasm();

    // Bare function name + negative positional arg without `--`
    let out = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "evaluate_discount",
            "--fuel",
            "100000",
            "-1",
            "1",
            "1",
        ])
        .output()
        .expect("run wasma with negative positional arg");

    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid json");
    assert_eq!(json["success"], true);
    assert_eq!(json["results"][0]["status-code"], 400);
}

#[test]
fn cli_run_supports_args_json_array_and_named_object() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let wasm = discount_rules_wasm();

    // Ordered JSON array
    let array_out = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "wasma:examples/rules@0.1.0#evaluate-discount",
            "--fuel",
            "100000",
            "--args-json",
            "[50000, 3, 6]",
        ])
        .output()
        .expect("run wasma with --args-json array");
    assert!(array_out.status.success());
    let array_json: serde_json::Value = serde_json::from_slice(&array_out.stdout).expect("json");
    assert_eq!(array_json["success"], true);
    assert_eq!(array_json["results"][0]["applied-rate"], 25);
    assert_eq!(array_json["results"][0]["final-amount-cents"], 37500);

    // Named JSON object (kebab-case)
    let kebab_out = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "evaluate-discount",
            "--fuel",
            "100000",
            "--args-json",
            r#"{"order-amount-cents": 20000, "customer-tier": 2, "loyalty-years": 4}"#,
        ])
        .output()
        .expect("run wasma with --args-json kebab object");
    assert!(kebab_out.status.success());
    let kebab_json: serde_json::Value = serde_json::from_slice(&kebab_out.stdout).expect("json");
    assert_eq!(kebab_json["success"], true);
    assert_eq!(kebab_json["results"][0]["applied-rate"], 12);

    // Named JSON object (snake_case)
    let snake_out = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "is_eligible_for_tier",
            "--fuel",
            "100000",
            "--args-json",
            r#"{"customer_tier": 3, "annual_spend_cents": 200000}"#,
        ])
        .output()
        .expect("run wasma with --args-json snake object");
    assert!(snake_out.status.success());
    let snake_json: serde_json::Value = serde_json::from_slice(&snake_out.stdout).expect("json");
    assert_eq!(snake_json["success"], true);
    assert_eq!(snake_json["results"][0], true);
}

#[test]
fn cli_run_rejects_type_mismatch_arity_unknown_keys_and_mixed_inputs() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let wasm = discount_rules_wasm();

    // Mixed positional + --args-json -> exit code 2
    let mixed = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "evaluate-discount",
            "--args-json",
            "[10000, 1, 0]",
            "10000",
        ])
        .output()
        .expect("run mixed");
    assert_eq!(mixed.status.code(), Some(2));

    // Type mismatch in --args-json (string instead of s32; no silent coercion) -> exit code 2
    let bad_type = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "evaluate-discount",
            "--args-json",
            r#"["50000", 3, 6]"#,
        ])
        .output()
        .expect("run bad type");
    assert_eq!(bad_type.status.code(), Some(2));
    let bad_type_json: serde_json::Value = serde_json::from_slice(&bad_type.stdout).expect("json");
    assert_eq!(bad_type_json["success"], false);
    assert!(
        bad_type_json["error"]
            .as_str()
            .unwrap_or("")
            .contains("expected type 's32'")
    );

    // Unknown key in --args-json object -> exit code 2
    let unknown_key = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "is-eligible-for-tier",
            "--args-json",
            r#"{"customer-tier": 1, "annual-spend-cents": 0, "extra": 99}"#,
        ])
        .output()
        .expect("run unknown key");
    assert_eq!(unknown_key.status.code(), Some(2));

    // Missing required parameter -> exit code 2
    let missing_key = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "is-eligible-for-tier",
            "--args-json",
            r#"{"customer-tier": 1}"#,
        ])
        .output()
        .expect("run missing key");
    assert_eq!(missing_key.status.code(), Some(2));

    // Unknown function -> exit code 1 with available functions hint
    let missing_fn = Command::new(bin)
        .args([
            "--format",
            "json",
            "run",
            "--component",
            wasm.to_str().unwrap(),
            "--function",
            "does_not_exist",
        ])
        .output()
        .expect("run missing fn");
    assert_eq!(missing_fn.status.code(), Some(1));
    let missing_fn_json: serde_json::Value =
        serde_json::from_slice(&missing_fn.stdout).expect("json");
    assert!(
        missing_fn_json["error"]
            .as_str()
            .unwrap_or("")
            .contains("available:")
    );
}
