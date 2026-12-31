use std::path::Path;
use std::process::Command;

fn discount_rules_wasm() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/business-rules/discount_rules.wasm")
}

fn discount_rules_suite() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/business-rules/suite.yaml")
}

#[test]
fn cli_profile_measures_fuel_per_function_and_recommends_budget() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let wasm = discount_rules_wasm();
    let suite = discount_rules_suite();

    let out = Command::new(bin)
        .args([
            "--format",
            "json",
            "profile",
            "--component",
            wasm.to_str().unwrap(),
            "--suite",
            suite.to_str().unwrap(),
            "--fuel-ceiling",
            "100000",
            "--safety-margin",
            "3.0",
        ])
        .output()
        .expect("run wasma profile");

    assert!(
        out.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let json: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid json");
    assert_eq!(json["success"], true);
    assert_eq!(json["schema_version"], "1.0");
    assert_eq!(json["fuel_ceiling"], 100_000);
    assert!(
        json["empirical_note"]
            .as_str()
            .unwrap_or("")
            .contains("Empirical")
    );

    let funcs = json["functions"].as_array().expect("functions array");
    assert_eq!(funcs.len(), 2);
    for f in funcs {
        assert!(f["cases_evaluated"].as_u64().unwrap_or(0) > 0);
        assert_eq!(f["cases_succeeded"], f["cases_evaluated"]);
        assert_eq!(f["fuel_exhausted_count"], 0);
        let max_fuel = f["max_fuel"].as_u64().unwrap_or(0);
        let rec = f["recommended_budget"].as_u64().unwrap_or(0);
        assert!(max_fuel > 0);
        assert_eq!(rec, max_fuel * 3);
        assert_eq!(f["exceeds_max_budget"], false);
    }
}

#[test]
fn cli_profile_enforces_max_budget_and_fuel_ceiling_guardrails() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let wasm = discount_rules_wasm();
    let suite = discount_rules_suite();

    // Recommended budget exceeds --max-budget 10 -> exit code 1
    let over_budget = Command::new(bin)
        .args([
            "--format",
            "json",
            "profile",
            "--component",
            wasm.to_str().unwrap(),
            "--suite",
            suite.to_str().unwrap(),
            "--max-budget",
            "10",
        ])
        .output()
        .expect("run wasma profile over max-budget");
    assert_eq!(over_budget.status.code(), Some(1));
    let over_json: serde_json::Value = serde_json::from_slice(&over_budget.stdout).expect("json");
    assert_eq!(over_json["success"], false);

    // Fuel ceiling too small (1) -> detects FuelExhausted -> exit code 1
    let exhausted = Command::new(bin)
        .args([
            "--format",
            "json",
            "profile",
            "--component",
            wasm.to_str().unwrap(),
            "--suite",
            suite.to_str().unwrap(),
            "--fuel-ceiling",
            "1",
        ])
        .output()
        .expect("run wasma profile exhausted");
    assert_eq!(exhausted.status.code(), Some(1));
    let ex_json: serde_json::Value = serde_json::from_slice(&exhausted.stdout).expect("json");
    assert_eq!(ex_json["success"], false);
    assert!(
        ex_json["cases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["status"] == "fuel-exhausted")
    );

    // Zero fuel ceiling (attempt to disable limits) -> exit code 2 with structured diagnostic (INI-016)
    let zero_ceiling = Command::new(bin)
        .args([
            "--format",
            "json",
            "profile",
            "--component",
            wasm.to_str().unwrap(),
            "--suite",
            suite.to_str().unwrap(),
            "--fuel-ceiling",
            "0",
        ])
        .output()
        .expect("run wasma profile zero ceiling");
    assert_eq!(zero_ceiling.status.code(), Some(2));
    let z_json: serde_json::Value = serde_json::from_slice(&zero_ceiling.stdout).expect("json");
    assert_eq!(z_json["success"], false);
    assert_eq!(z_json["schema_version"], "1.0");
    assert_eq!(z_json["operation"], "profile");
    assert_eq!(z_json["error_code"], "E_INVALID_FUEL_CEILING");
    assert_eq!(z_json["category"], "validation");
    assert_eq!(z_json["exit_code"], 2);
}

#[test]
fn cli_inspect_emits_versioned_structured_diagnostics_on_error() {
    let bin = env!("CARGO_BIN_EXE_wasma");

    let missing = Command::new(bin)
        .args(["--format", "json", "inspect", "nonexistent_component.wasm"])
        .output()
        .expect("run wasma inspect missing");
    assert_eq!(missing.status.code(), Some(2));
    let json: serde_json::Value = serde_json::from_slice(&missing.stdout).expect("json");
    assert_eq!(json["success"], false);
    assert_eq!(json["schema_version"], "1.0");
    assert_eq!(json["operation"], "inspect");
    assert_eq!(json["error_code"], "E_COMPONENT_NOT_FOUND");
    assert_eq!(json["category"], "io");
    assert_eq!(json["exit_code"], 2);
    assert_eq!(json["artifact_path"], "nonexistent_component.wasm");
}
