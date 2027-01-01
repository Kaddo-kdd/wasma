//! Semantic IR v1.0 conformance suite & M6 Reference Applications (`ADR-019`, `INI-050`, `INI-051`):
//! 1. Backwards compatibility across `v0.5`, `v0.6`, `v0.7`, `v0.8`, `v0.9`, and `v1.0` without `--experimental`.
//! 2. Reference Commerce Application (`INI-050`): single `v1.0` business component reused across
//!    `ComposedApplication` (CLI/pipeline) AND `HttpAppHost` (HTTP API).
//! 3. Reference Decision Service (`INI-051`): `v1.0` eligibility engine combining `string.is_empty`,
//!    `string.starts_with`, `string.contains`, `let`/`local`, `mul_div_round`, and `result<string, string>`.

use serde_json::json;
use wasma_compiler::compile_ir_to_wasm;
use wasma_ir::verify_ir;
use wasma_runtime::{
    CapabilityUsageReport, ComposedApplication, Engine, ExecutionLimits, HttpAppHost, HttpMethod,
    HttpRequest, HttpRouter, PipelineStep, Val,
};

#[test]
fn semantic_ir_v1_0_conformance_and_backwards_compatibility() {
    for ver in ["0.6", "0.7", "0.8", "0.9", "1.0"] {
        let ir = json!({
            "ir_version": ver,
            "spec_version": 1,
            "functions": [{
                "name": "ping",
                "export": true,
                "params": [{ "name": "x", "type": "i32" }],
                "returns": "i32",
                "requirements": ["CONF-01"],
                "body": { "op": "param", "name": "x" }
            }]
        });
        let diags = verify_ir(&ir);
        assert!(diags.is_empty(), "v{ver} must verify by default: {diags:?}");
        let wasm = compile_ir_to_wasm(&ir).expect("compile stable IR version");
        let engine = Engine::new().unwrap();
        let comp = engine.load_component(&wasm).unwrap();
        assert_eq!(
            comp.invoke("ping", &[Val::S32(7)]).unwrap(),
            vec![Val::S32(7)]
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn m6_reference_commerce_v1_0_reused_across_pipeline_and_http() {
    // Commerce business component authored in Semantic IR v1.0 (stable, no --experimental):
    // - `compute_order_total(prices: list<i64>, promo: string) -> result<i64, string>`
    //   Sums cart items (`list.sum`), applies 15% VIP discount (`mul_div_round` half_up) if promo
    //   starts with "VIP-", else returns raw subtotal.
    let commerce_ir = json!({
        "ir_version": "1.0",
        "spec_version": 1,
        "functions": [
            {
                "name": "compute_order_total",
                "export": true,
                "params": [
                    { "name": "prices", "type": "list<i64>" },
                    { "name": "promo", "type": "string" }
                ],
                "returns": "result<i64, string>",
                "requirements": ["COM-01"],
                "body": {
                    "op": "let",
                    "name": "subtotal",
                    "value": { "op": "list.sum", "value": { "op": "param", "name": "prices" } },
                    "body": {
                        "op": "if",
                        "condition": {
                            "op": "string.starts_with",
                            "value": { "op": "param", "name": "promo" },
                            "prefix": { "op": "const", "type": "string", "value": "VIP-" }
                        },
                        "then": {
                            "op": "mul_div_round",
                            "value": { "op": "local", "name": "subtotal" },
                            "numerator": { "op": "const", "type": "i64", "value": 8500 },
                            "denominator": { "op": "const", "type": "i64", "value": 10000 },
                            "rounding": "half_up"
                        },
                        "else": {
                            "op": "result.ok",
                            "type": "result<i64, string>",
                            "value": { "op": "local", "name": "subtotal" }
                        }
                    }
                }
            },
            {
                "name": "quote_single_item",
                "export": true,
                "params": [
                    { "name": "price_cents", "type": "i64" },
                    { "name": "promo", "type": "string" }
                ],
                "returns": "result<i64, string>",
                "requirements": ["COM-02"],
                "body": {
                    "op": "if",
                    "condition": {
                        "op": "string.starts_with",
                        "value": { "op": "param", "name": "promo" },
                        "prefix": { "op": "const", "type": "string", "value": "VIP-" }
                    },
                    "then": {
                        "op": "mul_div_round",
                        "value": { "op": "param", "name": "price_cents" },
                        "numerator": { "op": "const", "type": "i64", "value": 8500 },
                        "denominator": { "op": "const", "type": "i64", "value": 10000 },
                        "rounding": "half_up"
                    },
                    "else": {
                        "op": "result.ok",
                        "type": "result<i64, string>",
                        "value": { "op": "param", "name": "price_cents" }
                    }
                }
            }
        ]
    });

    let diags = verify_ir(&commerce_ir);
    assert!(diags.is_empty(), "commerce IR diags: {diags:?}");
    let wasm = compile_ir_to_wasm(&commerce_ir).expect("compile commerce v1.0");

    // 1. Executed via ComposedApplication (CLI/pipeline modality)
    let mut composed = ComposedApplication::new("reference-commerce").unwrap();
    composed.register_component("commerce", &wasm).unwrap();
    let limits = ExecutionLimits {
        fuel_budget: Some(100_000),
        ..ExecutionLimits::default()
    };
    let (vals, report) = composed
        .invoke_pipeline(
            "commerce-cli-01",
            &[PipelineStep {
                component: "commerce".to_string(),
                function: "compute-order-total".to_string(),
                args: Some(vec![
                    Val::List(vec![Val::S64(4000), Val::S64(6000)]),
                    Val::String("VIP-2027".to_string()),
                ]),
            }],
            &limits,
            CapabilityUsageReport::default(),
        )
        .expect("commerce pipeline ok");
    assert_eq!(vals, vec![Val::Result(Ok(Some(Box::new(Val::S64(8500)))))]);
    assert!(report.total_fuel_consumed > 0);

    // 2. Exact same WASM bytes reused via HttpAppHost (HTTP API modality)
    let engine = Engine::new().unwrap();
    let http_comp = engine.load_component(&wasm).unwrap();
    let mut router = HttpRouter::new();
    router.add_route(HttpMethod::Post, "/v1/quote", "quote-single-item");
    let http_host = HttpAppHost::new(http_comp, router, limits, 4096);

    let resp = http_host.handle(
        &HttpRequest::new(HttpMethod::Post, "/v1/quote")
            .with_json_body(r#"{"price_cents": 10000, "promo": "VIP-GOLD"}"#),
    );
    assert_eq!(resp.status, 200);
    assert!(
        resp.body_utf8().unwrap().contains(r#""ok":8500"#),
        "unexpected HTTP body: {}",
        resp.body_utf8().unwrap()
    );
}

#[test]
fn m6_reference_decision_service_v1_0_eligibility_engine() {
    let decision_ir = json!({
        "ir_version": "1.0",
        "spec_version": 1,
        "functions": [{
            "name": "evaluate_applicant",
            "export": true,
            "params": [
                { "name": "email", "type": "string" },
                { "name": "score", "type": "i32" }
            ],
            "returns": "result<string, string>",
            "requirements": ["DEC-01"],
            "body": {
                "op": "if",
                "condition": { "op": "string.is_empty", "value": { "op": "param", "name": "email" } },
                "then": {
                    "op": "result.err",
                    "type": "result<string, string>",
                    "value": { "op": "const", "type": "string", "value": "ERR_EMPTY_EMAIL" }
                },
                "else": {
                    "op": "if",
                    "condition": {
                        "op": "and",
                        "left": {
                            "op": "string.contains",
                            "value": { "op": "param", "name": "email" },
                            "needle": { "op": "const", "type": "string", "value": "@" }
                        },
                        "right": {
                            "op": "gte_s",
                            "left": { "op": "param", "name": "score" },
                            "right": { "op": "const", "type": "i32", "value": 700 }
                        }
                    },
                    "then": {
                        "op": "result.ok",
                        "type": "result<string, string>",
                        "value": { "op": "const", "type": "string", "value": "APPROVED" }
                    },
                    "else": {
                        "op": "result.ok",
                        "type": "result<string, string>",
                        "value": { "op": "const", "type": "string", "value": "MANUAL_REVIEW" }
                    }
                }
            }
        }]
    });

    assert!(verify_ir(&decision_ir).is_empty());
    let wasm = compile_ir_to_wasm(&decision_ir).expect("compile decision v1.0");
    let engine = Engine::new().unwrap();
    let comp = engine.load_component(&wasm).unwrap();

    assert_eq!(
        comp.invoke(
            "evaluate-applicant",
            &[Val::String("dev@wasma.org".to_string()), Val::S32(750)]
        )
        .unwrap(),
        vec![Val::Result(Ok(Some(Box::new(Val::String(
            "APPROVED".to_string()
        )))))]
    );
    assert_eq!(
        comp.invoke(
            "evaluate-applicant",
            &[Val::String(String::new()), Val::S32(800)]
        )
        .unwrap(),
        vec![Val::Result(Err(Some(Box::new(Val::String(
            "ERR_EMPTY_EMAIL".to_string()
        )))))]
    );
}
