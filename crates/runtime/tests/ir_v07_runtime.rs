//! End-to-end verification, compilation, and Wasmtime execution tests for
//! Semantic IR v0.7 (`--experimental`, WI-021 / IR-P2):
//! - `i64` scalar arithmetic & comparisons
//! - checked arithmetic (`checked_add`, `checked_sub`, `checked_mul`, `checked_div`)
//!   returning explicit `result<i64, string>` (`"overflow"` / `"division_by_zero"`)
//! - immutable `let` / `local` bindings
//! - flat `option<T>` (`option.some`, `option.none`, `option.is_some`, `option.unwrap_or`)

use serde_json::json;
use wasma_compiler::{CompileContext, compile_ir_to_wasm, compile_ir_to_wasm_with_context};
use wasma_ir::verify_ir;
use wasma_runtime::{Engine, Val};

#[allow(clippy::too_many_lines)]
fn sample_v07_ir() -> serde_json::Value {
    json!({
      "ir_version": "0.7",
      "spec_version": 1,
      "functions": [
        {
          "name": "checked_sum_scaled",
          "export": true,
          "params": [
            { "name": "a", "type": "i64" },
            { "name": "b", "type": "i64" }
          ],
          "returns": "result<i64, string>",
          "requirements": ["IR07-CHECKED-ADD"],
          "body": {
            "op": "checked_add",
            "left": { "op": "param", "name": "a" },
            "right": { "op": "param", "name": "b" }
          }
        },
        {
          "name": "checked_mul_i64",
          "export": true,
          "params": [
            { "name": "a", "type": "i64" },
            { "name": "b", "type": "i64" }
          ],
          "returns": "result<i64, string>",
          "requirements": ["IR07-CHECKED-MUL"],
          "body": {
            "op": "checked_mul",
            "left": { "op": "param", "name": "a" },
            "right": { "op": "param", "name": "b" }
          }
        },
        {
          "name": "checked_div_i64",
          "export": true,
          "params": [
            { "name": "a", "type": "i64" },
            { "name": "b", "type": "i64" }
          ],
          "returns": "result<i64, string>",
          "requirements": ["IR07-CHECKED-DIV"],
          "body": {
            "op": "checked_div",
            "left": { "op": "param", "name": "a" },
            "right": { "op": "param", "name": "b" }
          }
        },
        {
          "name": "let_discount_i64",
          "export": true,
          "params": [
            { "name": "subtotal", "type": "i64" }
          ],
          "returns": "i64",
          "requirements": ["IR07-LET"],
          "body": {
            "op": "let",
            "name": "doubled",
            "value": {
              "op": "mul",
              "left": { "op": "param", "name": "subtotal" },
              "right": { "op": "const", "type": "i64", "value": 2 }
            },
            "body": {
              "op": "add",
              "left": { "op": "local", "name": "doubled" },
              "right": { "op": "const", "type": "i64", "value": 500 }
            }
          }
        },
        {
          "name": "positive_or_none",
          "export": true,
          "params": [
            { "name": "x", "type": "i64" }
          ],
          "returns": "option<i64>",
          "requirements": ["IR07-OPTION"],
          "body": {
            "op": "if",
            "condition": {
              "op": "gte_s",
              "left": { "op": "param", "name": "x" },
              "right": { "op": "const", "type": "i64", "value": 0 }
            },
            "then": {
              "op": "option.some",
              "type": "option<i64>",
              "value": { "op": "param", "name": "x" }
            },
            "else": {
              "op": "option.none",
              "type": "option<i64>"
            }
          }
        },
        {
          "name": "unwrap_positive",
          "export": true,
          "params": [
            { "name": "x", "type": "i64" },
            { "name": "fallback", "type": "i64" }
          ],
          "returns": "i64",
          "requirements": ["IR07-OPTION-UNWRAP"],
          "body": {
            "op": "option.unwrap_or",
            "value": {
              "op": "call",
              "function": "positive_or_none",
              "args": [{ "op": "param", "name": "x" }]
            },
            "default": { "op": "param", "name": "fallback" }
          }
        }
      ]
    })
}

#[test]
fn ir_v07_requires_experimental_flag() {
    let ir = sample_v07_ir();
    let diags = verify_ir(&ir);
    assert!(
        diags.iter().any(|d| d.code == "E_EXPERIMENTAL_IR_VERSION"),
        "expected E_EXPERIMENTAL_IR_VERSION for v0.7 without --experimental, got: {diags:?}"
    );
    let err = compile_ir_to_wasm(&ir).expect_err("v0.7 without --experimental must fail");
    assert!(err.iter().any(|d| d.code == "E_EXPERIMENTAL_IR_VERSION"));
}

#[test]
fn ir_v07_i64_checked_arithmetic_let_and_option_execute_end_to_end() {
    let ir = sample_v07_ir();
    let ctx = CompileContext::default().with_experimental(true);
    let wasm = compile_ir_to_wasm_with_context(&ir, &ctx).expect("v0.7 IR must compile");

    let engine = Engine::new().expect("engine");
    let component = engine.load_component(&wasm).expect("load v0.7 component");

    // 1. checked_add beyond i32::MAX -> Ok
    let sum_ok = component
        .invoke(
            "checked-sum-scaled",
            &[Val::S64(5_000_000_000), Val::S64(7_000_000_000)],
        )
        .expect("checked_add ok");
    assert_eq!(
        sum_ok,
        vec![Val::Result(Ok(Some(Box::new(Val::S64(12_000_000_000)))))]
    );

    // 2. checked_add overflow -> Err("overflow")
    let sum_ovf = component
        .invoke("checked-sum-scaled", &[Val::S64(i64::MAX), Val::S64(1)])
        .expect("checked_add overflow");
    assert_eq!(
        sum_ovf,
        vec![Val::Result(Err(Some(Box::new(Val::String(
            "overflow".to_string()
        )))))]
    );

    // 3. checked_mul overflow -> Err("overflow")
    let mul_ovf = component
        .invoke("checked-mul-i64", &[Val::S64(i64::MAX), Val::S64(2)])
        .expect("checked_mul overflow");
    assert_eq!(
        mul_ovf,
        vec![Val::Result(Err(Some(Box::new(Val::String(
            "overflow".to_string()
        )))))]
    );

    // 4. checked_div by zero -> Err("division_by_zero")
    let div_zero = component
        .invoke("checked-div-i64", &[Val::S64(100), Val::S64(0)])
        .expect("checked_div zero");
    assert_eq!(
        div_zero,
        vec![Val::Result(Err(Some(Box::new(Val::String(
            "division_by_zero".to_string()
        )))))]
    );

    // 5. checked_div MIN / -1 -> Err("overflow")
    let div_ovf = component
        .invoke("checked-div-i64", &[Val::S64(i64::MIN), Val::S64(-1)])
        .expect("checked_div overflow");
    assert_eq!(
        div_ovf,
        vec![Val::Result(Err(Some(Box::new(Val::String(
            "overflow".to_string()
        )))))]
    );

    // 6. let / local immutable binding on i64
    let let_res = component
        .invoke("let-discount-i64", &[Val::S64(3_000_000_000)])
        .expect("let binding");
    assert_eq!(let_res, vec![Val::S64(6_000_000_500)]);

    // 7. option<i64> Some & None + unwrap_or
    let opt_some = component
        .invoke("positive-or-none", &[Val::S64(42_000_000_000)])
        .expect("option some");
    assert_eq!(
        opt_some,
        vec![Val::Option(Some(Box::new(Val::S64(42_000_000_000))))]
    );

    let opt_none = component
        .invoke("positive-or-none", &[Val::S64(-5)])
        .expect("option none");
    assert_eq!(opt_none, vec![Val::Option(None)]);

    let unwrapped = component
        .invoke("unwrap-positive", &[Val::S64(-5), Val::S64(999)])
        .expect("option unwrap_or");
    assert_eq!(unwrapped, vec![Val::S64(999)]);
}

#[test]
#[allow(clippy::too_many_lines)]
fn ir_v07_business_arithmetic_mul_div_round_adr_011() {
    let ir = json!({
      "ir_version": "0.7",
      "spec_version": 1,
      "functions": [
        {
          "name": "tax_half_up",
          "export": true,
          "params": [
            { "name": "cents", "type": "i64" },
            { "name": "bps", "type": "i64" }
          ],
          "returns": "result<i64, string>",
          "requirements": ["ADR011-HALF-UP"],
          "body": {
            "op": "mul_div_round",
            "value": { "op": "param", "name": "cents" },
            "numerator": { "op": "param", "name": "bps" },
            "denominator": { "op": "const", "type": "i64", "value": 10000 },
            "rounding": "half_up"
          }
        },
        {
          "name": "tax_trunc",
          "export": true,
          "params": [
            { "name": "cents", "type": "i64" },
            { "name": "bps", "type": "i64" }
          ],
          "returns": "result<i64, string>",
          "requirements": ["ADR011-TRUNC"],
          "body": {
            "op": "mul_div_round",
            "value": { "op": "param", "name": "cents" },
            "numerator": { "op": "param", "name": "bps" },
            "denominator": { "op": "const", "type": "i64", "value": 10000 },
            "rounding": "trunc"
          }
        },
        {
          "name": "scale_custom",
          "export": true,
          "params": [
            { "name": "v", "type": "i64" },
            { "name": "num", "type": "i64" },
            { "name": "den", "type": "i64" }
          ],
          "returns": "result<i64, string>",
          "requirements": ["ADR011-ERRORS"],
          "body": {
            "op": "mul_div_round",
            "value": { "op": "param", "name": "v" },
            "numerator": { "op": "param", "name": "num" },
            "denominator": { "op": "param", "name": "den" },
            "rounding": "half_up"
          }
        }
      ]
    });

    let ctx = CompileContext::default().with_experimental(true);
    let wasm = compile_ir_to_wasm_with_context(&ir, &ctx).expect("mul_div_round IR must compile");
    let engine = Engine::new().expect("engine");
    let component = engine.load_component(&wasm).expect("load component");

    // $19.99 (1999 cents) * 15.00% (1500 bps / 10000) = 299.85 -> half_up: 300, trunc: 299
    assert_eq!(
        component
            .invoke("tax-half-up", &[Val::S64(1999), Val::S64(1500)])
            .expect("half_up"),
        vec![Val::Result(Ok(Some(Box::new(Val::S64(300)))))]
    );
    assert_eq!(
        component
            .invoke("tax-trunc", &[Val::S64(1999), Val::S64(1500)])
            .expect("trunc"),
        vec![Val::Result(Ok(Some(Box::new(Val::S64(299)))))]
    );

    // Exact .5 tie: 105 * 1 / 2 = 52.5 -> half_up: 53; negative -105 * 1 / 2 = -52.5 -> half_up: -53
    assert_eq!(
        component
            .invoke("scale-custom", &[Val::S64(105), Val::S64(1), Val::S64(2)])
            .expect("tie pos"),
        vec![Val::Result(Ok(Some(Box::new(Val::S64(53)))))]
    );
    assert_eq!(
        component
            .invoke("scale-custom", &[Val::S64(-105), Val::S64(1), Val::S64(2)])
            .expect("tie neg"),
        vec![Val::Result(Ok(Some(Box::new(Val::S64(-53)))))]
    );

    // Division by zero & overflow -> explicit Err
    assert_eq!(
        component
            .invoke("scale-custom", &[Val::S64(100), Val::S64(5), Val::S64(0)])
            .expect("div zero"),
        vec![Val::Result(Err(Some(Box::new(Val::String(
            "division_by_zero".to_string()
        )))))]
    );
    assert_eq!(
        component
            .invoke(
                "scale-custom",
                &[Val::S64(i64::MAX), Val::S64(2), Val::S64(10)]
            )
            .expect("overflow"),
        vec![Val::Result(Err(Some(Box::new(Val::String(
            "overflow".to_string()
        )))))]
    );
}
