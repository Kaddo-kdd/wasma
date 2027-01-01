//! Cross-domain comparative evaluation of Semantic IR v0.6 (stable),
//! v0.7 (experimental business arithmetic), and v0.8 (experimental bounded lists)
//! (WI-021 / IR-P5). Verifies independent domain assertions and measures
//! JSON size, compiled `.wasm` size, and empirical fuel consumption.

use serde_json::json;
use wasma_compiler::{CompileContext, compile_ir_to_wasm, compile_ir_to_wasm_with_context};
use wasma_runtime::{Engine, ExecutionLimits, Val};

#[test]
#[allow(clippy::too_many_lines)]
fn cross_domain_ir_evolution_comparative_evaluation() {
    let engine = Engine::new().expect("engine");
    let limits = ExecutionLimits::unmetered().with_fuel(100_000);
    let exp_ctx = CompileContext::default().with_experimental(true);

    // Domain 1: Authorization / Credit Eligibility (IR v0.6 stable — no --experimental)
    let auth_v06 = json!({
      "ir_version": "0.6",
      "spec_version": 1,
      "functions": [
        {
          "name": "approve_credit",
          "export": true,
          "params": [
            { "name": "score", "type": "i32" },
            { "name": "role", "type": "string" }
          ],
          "returns": "result<i32, string>",
          "requirements": ["CREDIT-01"],
          "body": {
            "op": "if",
            "condition": {
              "op": "and",
              "left": {
                "op": "gte_s",
                "left": { "op": "param", "name": "score" },
                "right": { "op": "const", "type": "i32", "value": 700 }
              },
              "right": {
                "op": "eq",
                "left": { "op": "param", "name": "role" },
                "right": { "op": "const", "type": "string", "value": "verified" }
              }
            },
            "then": {
              "op": "result.ok",
              "type": "result<i32, string>",
              "value": { "op": "const", "type": "i32", "value": 50000 }
            },
            "else": {
              "op": "result.err",
              "type": "result<i32, string>",
              "value": { "op": "const", "type": "string", "value": "ineligible" }
            }
          }
        }
      ]
    });
    let auth_json_bytes = serde_json::to_vec(&auth_v06).unwrap().len();
    let auth_wasm = compile_ir_to_wasm(&auth_v06).expect("v0.6 stable compiles without flag");
    let auth_comp = engine.load_component(&auth_wasm).expect("load auth v0.6");
    let auth_ok = auth_comp
        .invoke_with_limits(
            "approve-credit",
            &[Val::S32(750), Val::String("verified".to_string())],
            &limits,
        )
        .expect("auth ok");
    assert_eq!(
        auth_ok.values,
        vec![Val::Result(Ok(Some(Box::new(Val::S32(50_000)))))]
    );
    assert!(auth_ok.fuel_consumed.unwrap_or(0) > 0);
    assert!(auth_json_bytes > 0 && !auth_wasm.is_empty());

    // Domain 2: Commercial Commission & Tax (IR v0.7 --experimental, ADR-011)
    let tax_v07 = json!({
      "ir_version": "0.7",
      "spec_version": 1,
      "functions": [
        {
          "name": "commission_cents",
          "export": true,
          "params": [
            { "name": "gross", "type": "i64" },
            { "name": "bps", "type": "i64" }
          ],
          "returns": "result<i64, string>",
          "requirements": ["COMM-01"],
          "body": {
            "op": "mul_div_round",
            "value": { "op": "param", "name": "gross" },
            "numerator": { "op": "param", "name": "bps" },
            "denominator": { "op": "const", "type": "i64", "value": 10000 },
            "rounding": "half_up"
          }
        }
      ]
    });
    let tax_wasm = compile_ir_to_wasm_with_context(&tax_v07, &exp_ctx).expect("v0.7 compiles");
    let tax_comp = engine.load_component(&tax_wasm).expect("load tax v0.7");
    let tax_ok = tax_comp
        .invoke_with_limits(
            "commission-cents",
            &[Val::S64(250_000), Val::S64(375)],
            &limits,
        )
        .expect("commission ok");
    assert_eq!(
        tax_ok.values,
        vec![Val::Result(Ok(Some(Box::new(Val::S64(9_375)))))]
    );
    assert!(tax_ok.fuel_consumed.unwrap_or(0) > 0);

    // Domain 3: E-Commerce Loyalty Cart Aggregation (IR v0.8 --experimental, ADR-012)
    let cart_v08 = json!({
      "ir_version": "0.8",
      "spec_version": 1,
      "functions": [
        {
          "name": "loyalty_bonus_points",
          "export": true,
          "params": [{ "name": "line_cents", "type": "list<i64>" }],
          "returns": "i64",
          "requirements": ["LOYALTY-01"],
          "body": {
            "op": "let",
            "name": "total",
            "value": { "op": "list.sum", "value": { "op": "param", "name": "line_cents" } },
            "body": {
              "op": "div_s",
              "left": { "op": "local", "name": "total" },
              "right": { "op": "const", "type": "i64", "value": 100 }
            }
          }
        }
      ]
    });
    let cart_wasm = compile_ir_to_wasm_with_context(&cart_v08, &exp_ctx).expect("v0.8 compiles");
    let cart_comp = engine.load_component(&cart_wasm).expect("load cart v0.8");
    let cart_ok = cart_comp
        .invoke_with_limits(
            "loyalty-bonus-points",
            &[Val::List(vec![
                Val::S64(1999),
                Val::S64(3501),
                Val::S64(4500),
            ])],
            &limits,
        )
        .expect("cart ok");
    assert_eq!(cart_ok.values, vec![Val::S64(100)]);
    assert!(cart_ok.fuel_consumed.unwrap_or(0) > 0);
}
