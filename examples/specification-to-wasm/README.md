# Specification to Verified WebAssembly (`discount-calculator`)

Self-contained, reproducible end-to-end example demonstrating how a Markdown business-rule specification becomes a verified, tested, and fuel-controlled WebAssembly component using **Wasma** (`agent-native` CLI) — without requiring live LLM keys to reproduce.

## Directory Layout

```text
examples/specification-to-wasm/
├── README.md                              # Quickstart & reproduction steps
├── specification.md                       # Canonical Markdown business-rule spec
├── prompt.md                              # Copyable LLM prompt to generate artifacts
├── agent-prompt.md                        # Reusable prompt for terminal AI agents
├── generated/
│   ├── specification.json                 # Semantic IR v0.5
│   ├── wit/
│   │   └── discount-calculator.wit        # WIT Component Model contract
│   └── tests/
│       └── discount-calculator.yaml       # Independent YAML acceptance suite (11 cases)
├── recovery/
│   └── broken-specification.json          # Intentionally invalid IR for error/recovery demo
└── expected/
    └── outputs.md                         # Captured reference outputs & SHA-256
```

## Quick Reproduction

Run all commands from inside `examples/specification-to-wasm/` with `agent-native` on your `PATH`:

```sh
# 1. Verify the reference Semantic IR
agent-native verify generated/specification.json

# 2. Build the deterministic WebAssembly component
agent-native build generated/specification.json --output ./discount-calculator.wasm

# 3. Run the 11-case acceptance test suite
agent-native test --suite generated/tests/discount-calculator.yaml --component ./discount-calculator.wasm

# 4. Invoke an exported function with a fuel budget (JSON output)
agent-native --format json run --component ./discount-calculator.wasm --function "wasma:pricing/calculator@0.1.0#calculate-quote" --fuel 100000 12000 true

# 5. Observe fuel exhaustion (exit code 1) and recovery with an adjusted budget (exit code 0)
agent-native --format json run --component ./discount-calculator.wasm --function "wasma:pricing/calculator@0.1.0#calculate-quote" --fuel 1 12000 true
agent-native --format json run --component ./discount-calculator.wasm --function "wasma:pricing/calculator@0.1.0#calculate-quote" --fuel 500 12000 true

# 6. Observe error detection on a broken artifact (exit code 1)
agent-native verify recovery/broken-specification.json
```

> **Tip for negative arguments:** Place `--` before negative positional arguments so the CLI parser does not treat `-100` as a flag:
> ```sh
> agent-native --format json run --component ./discount-calculator.wasm --function "wasma:pricing/calculator@0.1.0#calculate-quote" --fuel 500 -- -100 true
> ```

See [`expected/outputs.md`](./expected/outputs.md) for the exact reference outputs and deterministic SHA-256 hash (`41854a519f27c400d6b677997f2f77a9b7ec8ad8a37136e47239ba1308d1a943`).
