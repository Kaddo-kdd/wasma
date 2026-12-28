# Expected Outputs (Captured Reference Evidence)

> **Transparency notice:** These outputs were captured by executing the real `agent-native` CLI (`target/release/agent-native`) against the versioned files in this directory. They are provided as reproducible reference evidence — run the commands locally to verify on your machine.

## 1. Error Detection (`recovery/broken-specification.json`)

```text
$ agent-native verify recovery/broken-specification.json
Verification FAILED: recovery/broken-specification.json
Found 1 error(s):
  [E_IF_BRANCH_TYPE] 'if' branches must return the same type, found then='bool' and else='i32'. (at $.functions[0].body)
# Exit code: 1
```

## 2. Verification (`generated/specification.json`)

```text
$ agent-native verify generated/specification.json
Verification SUCCESSFUL: generated/specification.json
Type: Semantic IR
Status: Valid (0 errors)
# Exit code: 0
```

## 3. Build

```text
$ agent-native build generated/specification.json --output ./discount-calculator.wasm
Build SUCCESSFUL: Component 'unnamed_component'
Mode:       synthesizer
WASM Size:  1286 bytes
SHA-256:    41854a519f27c400d6b677997f2f77a9b7ec8ad8a37136e47239ba1308d1a943
Output:     ./discount-calculator.wasm
# Exit code: 0
```

## 4. Acceptance Test Suite

```text
$ agent-native test --suite generated/tests/discount-calculator.yaml --component ./discount-calculator.wasm
Test Suite:  discount-calculator-acceptance
Component:   ./discount-calculator.wasm
Results:     11 total, 11 passed, 0 failed, 0 errored

  [Pass] high-tier-member-percent
  [Pass] high-tier-non-member-boundary-percent
  [Pass] mid-tier-member-upper-boundary
  [Pass] mid-tier-non-member-lower-boundary
  [Pass] base-tier-member
  [Pass] base-tier-non-member
  [Pass] zero-subtotal-boundary
  [Pass] negative-subtotal-error-sentinel
  [Pass] quote-high-tier-member
  [Pass] quote-mid-tier-non-member
  [Pass] quote-negative-subtotal

Suite Result: PASSED
# Exit code: 0
```

## 5. Execution (`agent-native run`) & Fuel Control

### Successful invocation (`calculate-quote`, `--fuel 100000`)

```json
{
  "success": true,
  "component_path": "./discount-calculator.wasm",
  "function_name": "wasma:pricing/calculator@0.1.0#calculate-quote",
  "results": [
    {
      "discount-cents": 2400,
      "discount-pct": 20,
      "final-cents": 9600
    }
  ],
  "results_formatted": [
    "Record([(\"discount-pct\", S32(20)), (\"discount-cents\", S32(2400)), (\"final-cents\", S32(9600))])"
  ],
  "fuel_consumed": 73
}
```

### Fuel exhaustion (`--fuel 1`)

```json
{
  "success": false,
  "component_path": "./discount-calculator.wasm",
  "function_name": "wasma:pricing/calculator@0.1.0#calculate-quote",
  "results": [],
  "results_formatted": [],
  "error": "Execution failed: Computational fuel exhausted (budget: 1 units)"
}
```
*(Exit code: `1`)*

### Adjusted fuel budget (`--fuel 500`)

Returns `success: true`, `fuel_consumed: 73`, exit code `0`.

### Negative positional argument (`-- -100 true`)

```json
{
  "success": true,
  "component_path": "./discount-calculator.wasm",
  "function_name": "wasma:pricing/calculator@0.1.0#calculate-quote",
  "results": [
    {
      "discount-cents": 0,
      "discount-pct": -1,
      "final-cents": -1
    }
  ],
  "results_formatted": [
    "Record([(\"discount-pct\", S32(-1)), (\"discount-cents\", S32(0)), (\"final-cents\", S32(-1))])"
  ],
  "fuel_consumed": 21
}
```
