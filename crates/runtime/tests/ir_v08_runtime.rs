//! End-to-end verification, compilation, Wasmtime execution, and fuel-bound tests
//! for Semantic IR v0.8 (`--experimental`, WI-021 / IR-P4, ADR-012):
//! - `list<i64>` and `list<i32>` parameters & returns
//! - `list.new`, `list.len`, safe `list.get -> option<T>`, bounded `list.sum`, bounded `list.count_gte`
//! - deterministic fuel containment (`RuntimeError::FuelExhausted`) on large lists

use serde_json::json;
use wasma_compiler::{CompileContext, compile_ir_to_wasm, compile_ir_to_wasm_with_context};
use wasma_ir::verify_ir;
use wasma_runtime::{Engine, ExecutionLimits, RuntimeError, Val};

#[allow(clippy::too_many_lines)]
fn sample_v08_ir() -> serde_json::Value {
    json!({
      "ir_version": "0.8",
      "spec_version": 1,
      "functions": [
        {
          "name": "cart_total_cents",
          "export": true,
          "params": [{ "name": "prices", "type": "list<i64>" }],
          "returns": "i64",
          "requirements": ["IR08-SUM"],
          "body": {
            "op": "list.sum",
            "value": { "op": "param", "name": "prices" }
          }
        },
        {
          "name": "count_high_value",
          "export": true,
          "params": [
            { "name": "prices", "type": "list<i64>" },
            { "name": "threshold", "type": "i64" }
          ],
          "returns": "i32",
          "requirements": ["IR08-COUNT"],
          "body": {
            "op": "list.count_gte",
            "value": { "op": "param", "name": "prices" },
            "threshold": { "op": "param", "name": "threshold" }
          }
        },
        {
          "name": "safe_item_at",
          "export": true,
          "params": [
            { "name": "prices", "type": "list<i64>" },
            { "name": "idx", "type": "i32" }
          ],
          "returns": "option<i64>",
          "requirements": ["IR08-GET"],
          "body": {
            "op": "list.get",
            "value": { "op": "param", "name": "prices" },
            "index": { "op": "param", "name": "idx" }
          }
        },
        {
          "name": "default_tiers",
          "export": true,
          "params": [],
          "returns": "list<i64>",
          "requirements": ["IR08-NEW"],
          "body": {
            "op": "list.new",
            "type": "list<i64>",
            "items": [
              { "op": "const", "type": "i64", "value": 1000 },
              { "op": "const", "type": "i64", "value": 5000 },
              { "op": "const", "type": "i64", "value": 10000 }
            ]
          }
        }
      ]
    })
}

#[test]
fn ir_v08_is_stable_by_default() {
    let ir = sample_v08_ir();
    let diags = verify_ir(&ir);
    assert!(
        diags.is_empty(),
        "expected v0.8 to verify without --experimental (ADR-016), got: {diags:?}"
    );
    let wasm = compile_ir_to_wasm(&ir).expect("v0.8 must compile by default (ADR-016)");
    assert!(!wasm.is_empty());
}

#[test]
fn ir_v08_bounded_lists_execute_and_respect_fuel_limits() {
    let ir = sample_v08_ir();
    let ctx = CompileContext::default().with_experimental(true);
    let wasm = compile_ir_to_wasm_with_context(&ir, &ctx).expect("v0.8 IR must compile");

    let engine = Engine::new().expect("engine");
    let component = engine.load_component(&wasm).expect("load v0.8 component");

    let items = Val::List(vec![Val::S64(1500), Val::S64(4200), Val::S64(9800)]);

    // 1. list.sum
    assert_eq!(
        component
            .invoke("cart-total-cents", std::slice::from_ref(&items))
            .expect("list.sum"),
        vec![Val::S64(15_500)]
    );

    // 2. list.count_gte
    assert_eq!(
        component
            .invoke("count-high-value", &[items.clone(), Val::S64(4000)])
            .expect("list.count_gte"),
        vec![Val::S32(2)]
    );

    // 3. safe list.get (in-bounds, negative, and out-of-bounds)
    assert_eq!(
        component
            .invoke("safe-item-at", &[items.clone(), Val::S32(1)])
            .expect("list.get in-bounds"),
        vec![Val::Option(Some(Box::new(Val::S64(4200))))]
    );
    assert_eq!(
        component
            .invoke("safe-item-at", &[items.clone(), Val::S32(-1)])
            .expect("list.get negative"),
        vec![Val::Option(None)]
    );
    assert_eq!(
        component
            .invoke("safe-item-at", &[items, Val::S32(99)])
            .expect("list.get oob"),
        vec![Val::Option(None)]
    );

    // 4. list.new returned to host
    assert_eq!(
        component.invoke("default-tiers", &[]).expect("list.new"),
        vec![Val::List(vec![
            Val::S64(1000),
            Val::S64(5000),
            Val::S64(10_000)
        ])]
    );

    // 5. Fuel containment on a 200-element list with tight fuel budget (ADR-012)
    let large = Val::List((0..200).map(Val::S64).collect());
    let tight = ExecutionLimits::unmetered().with_fuel(50);
    let err = component
        .invoke_with_limits("cart-total-cents", &[large], &tight)
        .expect_err("tight fuel must stop large list iteration");
    assert!(matches!(err, RuntimeError::FuelExhausted { limit: 50 }));
}
