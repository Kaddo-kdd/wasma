//! End-to-end CLI tests for `wasma exec` (`PLAN-003` / `INI-037`, `INI-038`).

use std::process::Command;

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

#[test]
fn cli_exec_help_and_negative_security_checks() {
    // 1. `wasma exec --help` succeeds and documents capability flags
    let help = Command::new(wasma_bin())
        .args(["exec", "--help"])
        .output()
        .expect("run wasma exec --help");
    assert!(help.status.success());
    let help_str = String::from_utf8_lossy(&help.stdout);
    assert!(help_str.contains("--allow-stdio"));
    assert!(help_str.contains("--dir"));
    assert!(help_str.contains("--env"));

    // 2. Rejects path traversal in `--dir` before loading component
    let dir = std::env::temp_dir().join(format!("wasma_exec_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dummy_wasm = dir.join("dummy.wasm");
    std::fs::write(&dummy_wasm, b"\0asm\x01\0\0\0").unwrap();

    let traversal = Command::new(wasma_bin())
        .args([
            "--format",
            "json",
            "exec",
            dummy_wasm.to_str().unwrap(),
            "--dir",
            &format!("{}:../escape:ro", dir.display()),
        ])
        .output()
        .expect("run wasma exec traversal");
    assert_eq!(traversal.status.code(), Some(2));
    let json: serde_json::Value =
        serde_json::from_slice(&traversal.stdout).expect("valid diagnostic json");
    assert_eq!(json["error_code"], "E_INVALID_PREOPEN_DIR");

    // 3. Rejects malformed `--env` without '='
    let bad_env = Command::new(wasma_bin())
        .args([
            "--format",
            "json",
            "exec",
            dummy_wasm.to_str().unwrap(),
            "--env",
            "INVALID_NO_EQUALS",
        ])
        .output()
        .expect("run wasma exec bad env");
    assert_eq!(bad_env.status.code(), Some(2));
    let env_json: serde_json::Value =
        serde_json::from_slice(&bad_env.stdout).expect("valid env diagnostic json");
    assert_eq!(env_json["error_code"], "E_INVALID_ENV_ARG");

    let _ = std::fs::remove_dir_all(&dir);
}
