//! Integration tests for multi-component composition, controlled replacement,
//! contract incompatibility rejection, and per-component fuel attribution (`EP-020` / `WI-030`).

use serde_json::json;
use wasma_compiler::compile_ir_to_wasm;
use wasma_runtime::{
    CapabilityUsageReport, ComposedApplication, CompositionError, ExecutionLimits, PipelineStep,
    Val,
};

fn compile_pricing_v1() -> Vec<u8> {
    let ir = json!({
        "ir_version": "0.1",
        "spec_version": 1,
        "functions": [{
            "name": "apply_discount",
            "export": true,
            "params": [{ "name": "subtotal", "type": "i32" }],
            "returns": "i32",
            "requirements": ["COMP-01"],
            "body": {
                "op": "sub",
                "left": { "op": "param", "name": "subtotal" },
                "right": { "op": "const", "type": "i32", "value": 100 }
            }
        }]
    });
    compile_ir_to_wasm(&ir).expect("compile pricing v1")
}

fn compile_pricing_v2_compatible() -> Vec<u8> {
    let ir = json!({
        "ir_version": "0.1",
        "spec_version": 1,
        "functions": [{
            "name": "apply_discount",
            "export": true,
            "params": [{ "name": "subtotal", "type": "i32" }],
            "returns": "i32",
            "requirements": ["COMP-02"],
            "body": {
                "op": "sub",
                "left": { "op": "param", "name": "subtotal" },
                "right": { "op": "const", "type": "i32", "value": 250 }
            }
        }]
    });
    compile_ir_to_wasm(&ir).expect("compile pricing v2")
}

fn compile_incompatible_component() -> Vec<u8> {
    let ir = json!({
        "ir_version": "0.1",
        "spec_version": 1,
        "functions": [{
            "name": "apply_discount",
            "export": true,
            "params": [
                { "name": "a", "type": "i32" },
                { "name": "b", "type": "i32" }
            ],
            "returns": "i32",
            "requirements": ["COMP-BAD"],
            "body": { "op": "add", "left": { "op": "param", "name": "a" }, "right": { "op": "param", "name": "b" } }
        }]
    });
    compile_ir_to_wasm(&ir).expect("compile incompatible")
}

fn compile_loyalty_points() -> Vec<u8> {
    let ir = json!({
        "ir_version": "0.1",
        "spec_version": 1,
        "functions": [{
            "name": "compute_points",
            "export": true,
            "params": [{ "name": "total", "type": "i32" }],
            "returns": "i32",
            "requirements": ["COMP-03"],
            "body": {
                "op": "div_s",
                "left": { "op": "param", "name": "total" },
                "right": { "op": "const", "type": "i32", "value": 10 }
            }
        }]
    });
    compile_ir_to_wasm(&ir).expect("compile loyalty")
}

#[test]
fn composed_pipeline_attributes_fuel_and_validates_component_replacement() {
    let mut app = ComposedApplication::new("commerce-app").expect("app");
    app.register_component("pricing", &compile_pricing_v1())
        .expect("register pricing");
    app.register_component("loyalty", &compile_loyalty_points())
        .expect("register loyalty");

    let limits = ExecutionLimits {
        fuel_budget: Some(50_000),
        ..ExecutionLimits::default()
    };

    let steps = vec![
        PipelineStep {
            component: "pricing".to_string(),
            function: "apply_discount".to_string(),
            args: Some(vec![Val::S32(1000)]),
        },
        PipelineStep {
            component: "loyalty".to_string(),
            function: "compute_points".to_string(),
            args: None, // chained from pricing output (900) -> 90 points
        },
    ];

    let (vals, report) = app
        .invoke_pipeline(
            "corr-001",
            &steps,
            &limits,
            CapabilityUsageReport::default(),
        )
        .expect("pipeline succeeds");
    assert_eq!(vals, vec![Val::S32(90)]);
    assert!(report.success);
    assert_eq!(report.steps.len(), 2);
    assert!(report.total_fuel_consumed > 0);
    assert!(report.steps[0].fuel_consumed.unwrap_or(0) > 0);
    assert!(report.steps[1].fuel_consumed.unwrap_or(0) > 0);

    // Reject incompatible replacement (2 params instead of 1)
    let err = app
        .replace_component("pricing", &compile_incompatible_component())
        .unwrap_err();
    assert!(matches!(err, CompositionError::IncompatibleContract { .. }));

    // Accept compatible replacement (v2: discount 250 instead of 100 -> 750 -> 75 points)
    app.replace_component("pricing", &compile_pricing_v2_compatible())
        .expect("compatible replacement accepted");
    let (vals2, report2) = app
        .invoke_pipeline(
            "corr-002",
            &steps,
            &limits,
            CapabilityUsageReport::default(),
        )
        .expect("pipeline v2 succeeds");
    assert_eq!(vals2, vec![Val::S32(75)]);
    assert_eq!(report2.correlation_id, "corr-002");
}
