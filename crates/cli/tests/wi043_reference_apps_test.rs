//! Automated E2E verification of all 4 `WI-043` Real-world Application Reference Implementations.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

use wasma_runtime::{ExecutionLimits, HostPolicy, HttpMethod, HttpRequest, WasiHttpHost};

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

fn examples_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("examples")
}

fn run_ok(args: &[&str]) -> String {
    let out = Command::new(wasma_bin())
        .args(args)
        .output()
        .expect("spawn wasma");
    assert!(
        out.status.success(),
        "wasma {:?} failed:\nstdout: {}\nstderr: {}",
        args,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
#[allow(clippy::too_many_lines)]
fn wi043_all_four_reference_applications_verify_build_test_and_run_without_llm() {
    let root = examples_root();
    let tmp = std::env::temp_dir().join(format!("wasma_wi043_refs_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("create temp dir");

    // 1. Business Rules API (HTTP + CLI reusing same component.json)
    let br_dir = root.join("business-rules-api");
    let br_http_out = tmp.join("br-http");
    let br_cli_out = tmp.join("br-cli");
    run_ok(&["verify", br_dir.join("wasma.app.yaml").to_str().unwrap()]);
    run_ok(&["verify", br_dir.join("wasma.cli.yaml").to_str().unwrap()]);
    run_ok(&[
        "build",
        br_dir.join("wasma.app.yaml").to_str().unwrap(),
        "--output",
        br_http_out.to_str().unwrap(),
    ]);
    run_ok(&[
        "build",
        br_dir.join("wasma.cli.yaml").to_str().unwrap(),
        "--output",
        br_cli_out.to_str().unwrap(),
    ]);
    run_ok(&[
        "test",
        "--component",
        br_http_out.join("app.wasm").to_str().unwrap(),
        "--suite",
        br_dir.join("tests/suite.yaml").to_str().unwrap(),
    ]);

    let br_wasm = std::fs::read(br_http_out.join("business-rules-api.wasi-http.wasm"))
        .expect("read br wasi-http");
    let br_host = WasiHttpHost::from_bytes(
        &br_wasm,
        &HostPolicy::deny_all(),
        ExecutionLimits {
            fuel_budget: Some(500_000),
            ..ExecutionLimits::default()
        },
        65_536,
        65_536,
        5_000,
    )
    .expect("load br wasi-http");
    let br_resp = br_host.handle(&HttpRequest {
        method: HttpMethod::Post,
        path: "/discount".to_string(),
        headers: BTreeMap::new(),
        body: br#"{"subtotal_cents":10000,"tier_pct":10}"#.to_vec(),
    });
    assert_eq!(br_resp.status, 200);
    assert_eq!(String::from_utf8_lossy(&br_resp.body), r#"{"result":9000}"#);

    let br_cli_stdout = run_ok(&[
        "exec",
        br_cli_out
            .join("business-rules-cli.wasi-cli.wasm")
            .to_str()
            .unwrap(),
        "--allow-stdio",
        "--fuel",
        "500000",
        "--",
        "discount",
        "10000",
        "--tier",
        "10",
    ]);
    assert_eq!(br_cli_stdout.trim(), "9000");

    // 2. External API Integration
    let ext_dir = root.join("external-api-integration");
    let ext_out = tmp.join("ext-api");
    run_ok(&["verify", ext_dir.join("wasma.app.yaml").to_str().unwrap()]);
    run_ok(&[
        "build",
        ext_dir.join("wasma.app.yaml").to_str().unwrap(),
        "--output",
        ext_out.to_str().unwrap(),
    ]);
    run_ok(&[
        "test",
        "--component",
        ext_out.join("app.wasm").to_str().unwrap(),
        "--suite",
        ext_dir.join("tests/suite.yaml").to_str().unwrap(),
    ]);

    // 3. CLI Data Processor
    let cli_dir = root.join("cli-data-processor");
    let cli_out = tmp.join("cli-proc");
    run_ok(&["verify", cli_dir.join("wasma.app.yaml").to_str().unwrap()]);
    run_ok(&[
        "build",
        cli_dir.join("wasma.app.yaml").to_str().unwrap(),
        "--output",
        cli_out.to_str().unwrap(),
    ]);
    run_ok(&[
        "test",
        "--component",
        cli_out.join("app.wasm").to_str().unwrap(),
        "--suite",
        cli_dir.join("tests/suite.yaml").to_str().unwrap(),
    ]);
    let cli_score = run_ok(&[
        "exec",
        cli_out
            .join("cli-data-processor.wasi-cli.wasm")
            .to_str()
            .unwrap(),
        "--allow-stdio",
        "--fuel",
        "500000",
        "--",
        "score",
        "100",
        "--errors",
        "1",
        "--json",
    ]);
    assert_eq!(cli_score.trim(), r#"{"command":"score","result":78}"#);

    // 4. Portable Policy Engine (Embedded run + CLI + HTTP)
    let pol_dir = root.join("portable-policy-engine");
    let pol_http_out = tmp.join("pol-http");
    let pol_cli_out = tmp.join("pol-cli");
    run_ok(&["verify", pol_dir.join("wasma.app.yaml").to_str().unwrap()]);
    run_ok(&["verify", pol_dir.join("wasma.cli.yaml").to_str().unwrap()]);
    run_ok(&[
        "build",
        pol_dir.join("wasma.app.yaml").to_str().unwrap(),
        "--output",
        pol_http_out.to_str().unwrap(),
    ]);
    run_ok(&[
        "build",
        pol_dir.join("wasma.cli.yaml").to_str().unwrap(),
        "--output",
        pol_cli_out.to_str().unwrap(),
    ]);
    run_ok(&[
        "test",
        "--component",
        pol_http_out.join("app.wasm").to_str().unwrap(),
        "--suite",
        pol_dir.join("tests/suite.yaml").to_str().unwrap(),
    ]);

    let pol_cli_out_str = run_ok(&[
        "exec",
        pol_cli_out
            .join("portable-policy-cli.wasi-cli.wasm")
            .to_str()
            .unwrap(),
        "--allow-stdio",
        "--fuel",
        "500000",
        "--",
        "access",
        "5",
        "3",
        "--mfa",
        "true",
    ]);
    assert_eq!(pol_cli_out_str.trim(), "true");

    let pol_wasm = std::fs::read(pol_http_out.join("portable-policy-engine.wasi-http.wasm"))
        .expect("read policy wasi-http");
    let pol_host = WasiHttpHost::from_bytes(
        &pol_wasm,
        &HostPolicy::deny_all(),
        ExecutionLimits {
            fuel_budget: Some(500_000),
            ..ExecutionLimits::default()
        },
        65_536,
        65_536,
        5_000,
    )
    .expect("load policy wasi-http");
    let pol_resp = pol_host.handle(&HttpRequest {
        method: HttpMethod::Post,
        path: "/policy/access".to_string(),
        headers: BTreeMap::new(),
        body: br#"{"role_level":5,"resource_sensitivity":3,"mfa_verified":true}"#.to_vec(),
    });
    assert_eq!(pol_resp.status, 200);
    assert_eq!(
        String::from_utf8_lossy(&pol_resp.body),
        r#"{"result":true}"#
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
