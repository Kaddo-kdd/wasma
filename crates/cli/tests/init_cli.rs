//! End-to-end tests for `wasma init --template cli|http` followed by `verify` & `build`
//! (`PLAN-003` / `EP-021` / `INI-047`).

use std::process::Command;

fn wasma_bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasma")
}

#[test]
fn cli_init_scaffolds_verifiable_and_buildable_cli_and_http_projects() {
    let root = std::env::temp_dir().join(format!("wasma_init_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);

    for template in ["cli", "http"] {
        let proj = root.join(format!("demo-{template}"));
        let init_out = Command::new(wasma_bin())
            .args([
                "--format",
                "json",
                "init",
                proj.to_str().unwrap(),
                "--template",
                template,
            ])
            .output()
            .expect("run wasma init");
        assert!(
            init_out.status.success(),
            "init {template} failed: {}",
            String::from_utf8_lossy(&init_out.stderr)
        );
        let init_json: serde_json::Value = serde_json::from_slice(&init_out.stdout).unwrap();
        assert_eq!(init_json["success"], true);
        assert_eq!(init_json["template"], template);

        let manifest = proj.join("wasma.app.yaml");
        let verify_out = Command::new(wasma_bin())
            .args(["--format", "json", "verify", manifest.to_str().unwrap()])
            .output()
            .expect("run wasma verify");
        assert!(verify_out.status.success(), "verify {template} failed");

        let dist = proj.join("dist");
        let build_out = Command::new(wasma_bin())
            .args([
                "--format",
                "json",
                "build",
                manifest.to_str().unwrap(),
                "--output",
                dist.to_str().unwrap(),
            ])
            .output()
            .expect("run wasma build");
        assert!(build_out.status.success(), "build {template} failed");
        assert!(dist.join("app.wasm").exists());
        assert!(
            dist.join(format!("demo-{template}.integrity.json"))
                .exists()
        );
    }

    let _ = std::fs::remove_dir_all(&root);
}
