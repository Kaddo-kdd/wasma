//! Verification and compilation tests for experimental Semantic IR v0.6 (AN-048).

use serde_json::{Value, json};
use wasma_compiler::{
    CompileContext, compile_ir_to_wasm, compile_ir_to_wasm_with_context, sha256_hex,
    validate_wasm_bytes,
};
use wasma_ir::{VerifyOptions, verify_ir, verify_ir_with_options};

#[allow(clippy::too_many_lines)]
fn sample_v06_ir() -> Value {
    json!({
      "ir_version": "0.6",
      "spec_version": 1,
      "functions": [
        {
          "name": "greet",
          "export": true,
          "params": [
            { "name": "name", "type": "string" }
          ],
          "returns": "string",
          "requirements": ["REQ-1"],
          "body": {
            "op": "string.concat",
            "left": { "op": "const", "type": "string", "value": "hello, " },
            "right": { "op": "param", "name": "name" }
          }
        },
        {
          "name": "byte_len",
          "export": true,
          "params": [
            { "name": "text", "type": "string" }
          ],
          "returns": "i32",
          "requirements": ["REQ-2"],
          "body": {
            "op": "string.len",
            "value": { "op": "param", "name": "text" }
          }
        },
        {
          "name": "is_admin",
          "export": true,
          "params": [
            { "name": "role", "type": "string" }
          ],
          "returns": "bool",
          "requirements": ["REQ-3"],
          "body": {
            "op": "eq",
            "left": { "op": "param", "name": "role" },
            "right": { "op": "const", "type": "string", "value": "admin" }
          }
        },
        {
          "name": "safe_div",
          "export": true,
          "params": [
            { "name": "a", "type": "i32" },
            { "name": "b", "type": "i32" }
          ],
          "returns": "result<i32, string>",
          "requirements": ["REQ-4"],
          "body": {
            "op": "if",
            "condition": {
              "op": "eq",
              "left": { "op": "param", "name": "b" },
              "right": { "op": "const", "type": "i32", "value": 0 }
            },
            "then": {
              "op": "result.err",
              "type": "result<i32, string>",
              "value": { "op": "const", "type": "string", "value": "division by zero" }
            },
            "else": {
              "op": "result.ok",
              "type": "result<i32, string>",
              "value": {
                "op": "div_s",
                "left": { "op": "param", "name": "a" },
                "right": { "op": "param", "name": "b" }
              }
            }
          }
        },
        {
          "name": "describe_div",
          "export": true,
          "params": [
            { "name": "a", "type": "i32" },
            { "name": "b", "type": "i32" }
          ],
          "returns": "string",
          "requirements": ["REQ-5"],
          "body": {
            "op": "if",
            "condition": {
              "op": "result.is_ok",
              "value": {
                "op": "call",
                "function": "safe_div",
                "args": [
                  { "op": "param", "name": "a" },
                  { "op": "param", "name": "b" }
                ]
              }
            },
            "then": {
              "op": "const",
              "type": "string",
              "value": "ok"
            },
            "else": {
              "op": "result.unwrap_err",
              "value": {
                "op": "call",
                "function": "safe_div",
                "args": [
                  { "op": "param", "name": "a" },
                  { "op": "param", "name": "b" }
                ]
              },
              "default": {
                "op": "const",
                "type": "string",
                "value": "unexpected ok"
              }
            }
          }
        },
        {
          "name": "div_or_default",
          "export": true,
          "params": [
            { "name": "a", "type": "i32" },
            { "name": "b", "type": "i32" },
            { "name": "fallback", "type": "i32" }
          ],
          "returns": "i32",
          "requirements": ["REQ-6"],
          "body": {
            "op": "result.unwrap_ok",
            "value": {
              "op": "call",
              "function": "safe_div",
              "args": [
                { "op": "param", "name": "a" },
                { "op": "param", "name": "b" }
              ]
            },
            "default": {
              "op": "param",
              "name": "fallback"
            }
          }
        }
      ]
    })
}

#[test]
fn ir_v06_is_stable_by_default_and_compatible_with_experimental_flag() {
    let ir = sample_v06_ir();

    // Per ADR-010, Semantic IR v0.6 is stable by default (no --experimental needed).
    let diags = verify_ir(&ir);
    assert!(
        diags.is_empty(),
        "expected v0.6 to verify without --experimental, got: {diags:?}"
    );

    let wasm_default =
        compile_ir_to_wasm(&ir).expect("compile_ir_to_wasm must succeed for stable v0.6");
    let ctx_exp = CompileContext::default().with_experimental(true);
    let wasm_exp = compile_ir_to_wasm_with_context(&ir, &ctx_exp)
        .expect("legacy --experimental flag must remain backward compatible");

    assert_eq!(
        wasm_default, wasm_exp,
        "stable default and --experimental must emit bit-identical WASM for v0.6"
    );
}

#[test]
fn ir_v06_rejects_nested_result_payload_per_adr_010() {
    let nested = json!({
      "ir_version": "0.6",
      "spec_version": 1,
      "functions": [
        {
          "name": "nested_res",
          "export": true,
          "params": [],
          "returns": "result<result<i32, string>, string>",
          "requirements": ["REQ-NESTED"],
          "body": { "op": "const", "type": "i32", "value": 1 }
        }
      ]
    });
    let diags = verify_ir(&nested);
    assert!(
        diags.iter().any(|d| d.code == "E_UNKNOWN_TYPE"),
        "nested result<T, E> must be rejected in v0.6 stable (flat payload only), got: {diags:?}"
    );
}

#[test]
fn ir_v06_utf8_empty_and_multibyte_strings_compile_deterministically() {
    let utf8_ir = json!({
      "ir_version": "0.6",
      "spec_version": 1,
      "functions": [
        {
          "name": "empty_len",
          "export": true,
          "params": [],
          "returns": "i32",
          "requirements": ["UTF8-EMPTY"],
          "body": {
            "op": "string.len",
            "value": { "op": "const", "type": "string", "value": "" }
          }
        },
        {
          "name": "accent_concat",
          "export": true,
          "params": [{ "name": "who", "type": "string" }],
          "returns": "string",
          "requirements": ["UTF8-MULTI"],
          "body": {
            "op": "string.concat",
            "left": { "op": "const", "type": "string", "value": "¡Hola, " },
            "right": { "op": "param", "name": "who" }
          }
        }
      ]
    });
    let diags = verify_ir(&utf8_ir);
    assert!(diags.is_empty(), "UTF-8 v0.6 IR must verify: {diags:?}");
    let a = compile_ir_to_wasm(&utf8_ir).expect("first UTF-8 compile");
    let b = compile_ir_to_wasm(&utf8_ir).expect("second UTF-8 compile");
    assert_eq!(a, b, "UTF-8 v0.6 compilation must be bit-identical");
}

#[test]
fn ir_v05_rejects_string_and_result_types() {
    let v05_with_string = json!({
      "ir_version": "0.5",
      "spec_version": 1,
      "functions": [
        {
          "name": "bad",
          "export": true,
          "params": [{ "name": "s", "type": "string" }],
          "returns": "string",
          "requirements": ["REQ-1"],
          "body": { "op": "param", "name": "s" }
        }
      ]
    });
    let diags = verify_ir_with_options(
        &v05_with_string,
        &VerifyOptions {
            allow_experimental: true,
        },
    );
    assert!(
        diags.iter().any(|d| d.code == "E_UNKNOWN_TYPE"),
        "expected E_UNKNOWN_TYPE for string in v0.5, got: {diags:?}"
    );

    let v05_with_result = json!({
      "ir_version": "0.5",
      "spec_version": 1,
      "functions": [
        {
          "name": "bad_res",
          "export": true,
          "params": [{ "name": "x", "type": "i32" }],
          "returns": "result<i32, i32>",
          "requirements": ["REQ-1"],
          "body": {
            "op": "result.ok",
            "type": "result<i32, i32>",
            "value": { "op": "param", "name": "x" }
          }
        }
      ]
    });
    let diags_res = verify_ir_with_options(
        &v05_with_result,
        &VerifyOptions {
            allow_experimental: true,
        },
    );
    assert!(
        diags_res.iter().any(|d| d.code == "E_UNKNOWN_TYPE"),
        "expected E_UNKNOWN_TYPE for result<T, E> in v0.5, got: {diags_res:?}"
    );
}

#[test]
fn ir_v06_compiles_deterministically_with_experimental_enabled() {
    let ir = sample_v06_ir();
    let diags = verify_ir_with_options(
        &ir,
        &VerifyOptions {
            allow_experimental: true,
        },
    );
    assert!(
        diags.is_empty(),
        "v0.6 IR should verify cleanly with allow_experimental, got: {diags:?}"
    );

    let ctx = CompileContext::cwd()
        .expect("cwd should resolve")
        .with_experimental(true);
    let wasm1 = compile_ir_to_wasm_with_context(&ir, &ctx).expect("first v0.6 compile must pass");
    let wasm2 = compile_ir_to_wasm_with_context(&ir, &ctx).expect("second v0.6 compile must pass");

    assert_eq!(wasm1, wasm2, "v0.6 compilation must be deterministic");
    assert_eq!(sha256_hex(&wasm1), sha256_hex(&wasm2));
    validate_wasm_bytes(&wasm1).expect("compiled v0.6 component must pass wasmparser validation");
}
