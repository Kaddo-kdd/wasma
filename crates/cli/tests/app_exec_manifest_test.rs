//! Integration tests for manifest-aware `wasma exec` (`wasma.app.yaml`).

use std::process::Command;

#[test]
fn cli_template_init_build_and_exec_manifest_end_to_end() {
    let bin = env!("CARGO_BIN_EXE_wasma");
    let temp = std::env::temp_dir().join(format!("wasma_exec_manifest_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);

    // 1. Initialize CLI project from template
    let init_out = Command::new(bin)
        .args(["init", temp.to_str().unwrap(), "--template", "cli"])
        .output()
        .expect("run wasma init");
    assert!(
        init_out.status.success(),
        "wasma init failed: {}",
        String::from_utf8_lossy(&init_out.stderr)
    );

    let manifest = temp.join("wasma.app.yaml");
    let dist = temp.join("dist");

    // 2. Negative check: executing before build fails cleanly with E_APP_NOT_BUILT
    let pre_build = Command::new(bin)
        .args(["--format", "json", "exec", manifest.to_str().unwrap()])
        .output()
        .expect("run wasma exec before build");
    assert!(!pre_build.status.success());
    let pre_stdout = String::from_utf8_lossy(&pre_build.stdout);
    let pre_stderr = String::from_utf8_lossy(&pre_build.stderr);
    assert!(
        pre_stdout.contains("E_APP_NOT_BUILT") || pre_stderr.contains("E_APP_NOT_BUILT"),
        "expected E_APP_NOT_BUILT, got stdout={pre_stdout} stderr={pre_stderr}"
    );

    // 3. Build via manifest into dist/
    let build_out = Command::new(bin)
        .args([
            "build",
            manifest.to_str().unwrap(),
            "--output",
            dist.to_str().unwrap(),
        ])
        .output()
        .expect("run wasma build");
    assert!(
        build_out.status.success(),
        "wasma build failed: {}",
        String::from_utf8_lossy(&build_out.stderr)
    );

    // 4. Execute via manifest with positional args
    let exec_out = Command::new(bin)
        .args([
            "--format",
            "json",
            "exec",
            manifest.to_str().unwrap(),
            "--",
            "2000",
            "5",
        ])
        .output()
        .expect("run wasma exec on manifest");
    assert!(
        exec_out.status.success(),
        "wasma exec manifest failed: stdout={} stderr={}",
        String::from_utf8_lossy(&exec_out.stdout),
        String::from_utf8_lossy(&exec_out.stderr)
    );
    let exec_json: serde_json::Value =
        serde_json::from_slice(&exec_out.stdout).expect("valid JSON output");
    assert_eq!(exec_json["success"], true);
    assert_eq!(exec_json["results"][0], 1995);

    // 5. Executing raw contract .wasm directly gives actionable hint
    let raw_wasm = dist.join("app.wasm");
    let raw_out = Command::new(bin)
        .args(["exec", raw_wasm.to_str().unwrap(), "--", "2000", "5"])
        .output()
        .expect("run wasma exec on raw wasm");
    assert!(!raw_out.status.success());
    let raw_stderr = String::from_utf8_lossy(&raw_out.stderr);
    assert!(
        raw_stderr.contains("wasma run") && raw_stderr.contains("wasma.app.yaml"),
        "expected actionable hint in stderr, got: {raw_stderr}"
    );

    let _ = std::fs::remove_dir_all(&temp);
}
