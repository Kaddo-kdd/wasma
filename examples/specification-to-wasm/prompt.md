# Prompt — Generate Wasma Artifacts from Specification

Copy and paste the following prompt into any LLM (ChatGPT, Claude, Gemini, local model, etc.) together with the contents of `specification.md`.

```text
You are generating declarative artifacts for Wasma (`agent-native` CLI, Semantic IR v0.5).

Given the functional specification in `specification.md`, produce three files:

1. `generated/wit/discount-calculator.wit`
   - Package: `wasma:pricing@0.1.0`
   - Exported interface: `calculator`
   - World: `discount-calculator` exporting `calculator`
   - Use kebab-case for WIT identifiers (`price-quote`, `discount-pct`, `discount-cents`, `final-cents`, `discount-percent`, `calculate-quote`) and `s32` / `bool` types.

2. `generated/specification.json`
   - `ir_version`: `"0.5"`, `spec_version`: `1`
   - `wit_contract` with `"wit_file": "generated/wit/discount-calculator.wit"` and `"import_interfaces": []`
   - `types`: `price_quote` record with `i32` fields (`discount_pct`, `discount_cents`, `final_cents`)
   - `functions`: `discount_percent` and `calculate_quote` implementing every business rule and requirement ID (`REQ-DISC-01`, `REQ-DISC-02`) from `specification.md`
   - Use only Semantic IR v0.5 operators: `const`, `param`, `if`, `lt_s`, `gte_s`, `add`, `sub`, `mul`, `div_s`, `call`, `record.construct`.

3. `generated/tests/discount-calculator.yaml`
   - Acceptance suite (`suite: discount-calculator-acceptance`, `spec_version: 1`)
   - Use fully qualified WIT function names (`wasma:pricing/calculator@0.1.0#discount-percent` and `wasma:pricing/calculator@0.1.0#calculate-quote`)
   - Include happy paths, boundary cases (`0`, `5000`, `9999`, `10000`), and the negative-subtotal invalid-input sentinel (`-100`).

Constraints:
- Preserve every business rule and edge case verbatim; do not invent extra rules or relax test expectations.
- Output each file cleanly with its exact path so it can be verified with `agent-native verify`, built with `agent-native build`, and tested with `agent-native test`.
```
