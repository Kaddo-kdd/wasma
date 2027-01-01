//! End-to-end tests for Semantic IR v0.9 (`--experimental`, ADR-017 / WI-029):
//! - `string.is_empty`
//! - `string.starts_with`
//! - `string.contains`
//! - Fuel exhaustion containment on bounded string scanning.

use serde_json::json;
use wasma_compiler::{CompileContext, compile_ir_to_wasm, compile_ir_to_wasm_with_context};
use wasma_ir::verify_ir;
use wasma_runtime::{Engine, ExecutionLimits, RuntimeError, Val};

fn sample_v09_ir() -> serde_json::Value {
    json!({
        "ir_version": "0.9",
        "spec_version": 1,
        "functions": [
            {
                "name": "is_empty_str",
                "export": true,
                "params": [{ "name": "s", "type": "string" }],
                "returns": "bool",
                "requirements": ["IR09-01"],
                "body": { "op": "string.is_empty", "value": { "op": "param", "name": "s" } }
            },
            {
                "name": "is_api_route",
                "export": true,
                "params": [{ "name": "path", "type": "string" }],
                "returns": "bool",
                "requirements": ["IR09-02"],
                "body": {
                    "op": "string.starts_with",
                    "value": { "op": "param", "name": "path" },
                    "prefix": { "op": "const", "type": "string", "value": "/api/v1/" }
                }
            },
            {
                "name": "has_substring",
                "export": true,
                "params": [
                    { "name": "haystack", "type": "string" },
                    { "name": "needle", "type": "string" }
                ],
                "returns": "bool",
                "requirements": ["IR09-03"],
                "body": {
                    "op": "string.contains",
                    "value": { "op": "param", "name": "haystack" },
                    "needle": { "op": "param", "name": "needle" }
                }
            }
        ]
    })
}

#[test]
fn ir_v09_requires_experimental_flag() {
    let ir = sample_v09_ir();
    let diags = verify_ir(&ir);
    assert!(
        diags.iter().any(|d| d.code == "E_EXPERIMENTAL_IR_VERSION"),
        "expected E_EXPERIMENTAL_IR_VERSION for v0.9 without --experimental, got: {diags:?}"
    );
    let err = compile_ir_to_wasm(&ir).expect_err("v0.9 without --experimental must fail");
    assert!(err.iter().any(|d| d.code == "E_EXPERIMENTAL_IR_VERSION"));
}

#[test]
fn ir_v09_string_predicates_execute_and_respect_fuel_limits() {
    let ir = sample_v09_ir();
    let ctx = CompileContext::default().with_experimental(true);
    let wasm = compile_ir_to_wasm_with_context(&ir, &ctx).expect("v0.9 IR must compile");

    let engine = Engine::new().expect("engine");
    let component = engine.load_component(&wasm).expect("load v0.9 component");

    // 1. string.is_empty
    assert_eq!(
        component
            .invoke("is-empty-str", &[Val::String(String::new())])
            .unwrap(),
        vec![Val::Bool(true)]
    );
    assert_eq!(
        component
            .invoke("is-empty-str", &[Val::String("hello".to_string())])
            .unwrap(),
        vec![Val::Bool(false)]
    );

    // 2. string.starts_with
    assert_eq!(
        component
            .invoke("is-api-route", &[Val::String("/api/v1/orders".to_string())])
            .unwrap(),
        vec![Val::Bool(true)]
    );
    assert_eq!(
        component
            .invoke("is-api-route", &[Val::String("/api".to_string())])
            .unwrap(),
        vec![Val::Bool(false)]
    );
    assert_eq!(
        component
            .invoke("is-api-route", &[Val::String("/v2/orders".to_string())])
            .unwrap(),
        vec![Val::Bool(false)]
    );

    // 3. string.contains (start, middle, end, empty needle, miss, needle > haystack)
    for (h, n, expected) in [
        ("user@company.org", "@company.", true),
        ("prefix-match", "prefix", true),
        ("suffix-match", "match", true),
        ("anything", "", true),
        ("short", "much-longer-needle", false),
        ("hello world", "wasm", false),
    ] {
        assert_eq!(
            component
                .invoke(
                    "has-substring",
                    &[Val::String(h.to_string()), Val::String(n.to_string())]
                )
                .unwrap(),
            vec![Val::Bool(expected)],
            "contains({h:?}, {n:?}) expected {expected}"
        );
    }

    // 4. Fuel exhaustion stops long string scan deterministically
    let big = "a".repeat(2000);
    let tight = ExecutionLimits {
        fuel_budget: Some(150),
        ..ExecutionLimits::default()
    };
    let err = component
        .invoke_with_limits(
            "has-substring",
            &[Val::String(big), Val::String("zzzz".to_string())],
            &tight,
        )
        .unwrap_err();
    assert!(
        matches!(err, RuntimeError::FuelExhausted { .. }),
        "expected FuelExhausted on tight budget, got {err:?}"
    );
}
