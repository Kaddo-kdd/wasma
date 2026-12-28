# Agent Prompt — Autonomous Specification-to-WebAssembly Loop

Use this provider-agnostic prompt with any coding agent that has terminal access (Codex, Claude Code, OpenCode, Antigravity, etc.) and `agent-native` installed in `PATH`.

```text
You are operating inside a repository with `agent-native` (Wasma CLI) available in the terminal.

Goal:
Transform `specification.md` into a verified, compiled, tested, and fuel-budgeted WebAssembly component.

Workflow:
1. Read `specification.md` completely and list all business rules, types, edge cases, and requirement IDs.
2. Generate or update:
   - `generated/wit/discount-calculator.wit`
   - `generated/specification.json` (Semantic IR v0.5)
   - `generated/tests/discount-calculator.yaml` (independent acceptance suite derived strictly from `specification.md`)
3. Run static verification:
   `agent-native verify generated/specification.json`
4. If verification fails (exit code 1):
   - Read every diagnostic code and JSON path (e.g. `E_IF_BRANCH_TYPE`, `E_SCHEMA_INVALID`).
   - Fix only the defective IR/WIT artifact without changing any business rule in `specification.md`.
   - Re-run `agent-native verify generated/specification.json` until exit code is 0.
5. Compile the WebAssembly component:
   `agent-native build generated/specification.json --output ./discount-calculator.wasm`
   Record the output size and deterministic SHA-256 hash.
6. Execute the acceptance test suite:
   `agent-native test --suite generated/tests/discount-calculator.yaml --component ./discount-calculator.wasm`
   - If any test fails, fix the implementation in `generated/specification.json`, rebuild, and re-test.
   - NEVER weaken, delete, or alter acceptance test expectations to force a pass.
7. Inspect the component contract before invoking it:
   - Read `generated/wit/discount-calculator.wit` (or run `wasm-tools component wit ./discount-calculator.wasm` if available) to confirm exact exported function names, parameter order, and types.
8. Estimate and validate a bounded fuel budget using `--format json`:
   - Invoke each exported function with representative and boundary inputs using a controlled initial budget (e.g. `--fuel 10000`).
   - Record `fuel_consumed` from the JSON output.
   - Select a safety-margined budget (e.g. `max_observed * 5`, capped within authorized policy limits) and re-run to confirm exit code 0.
   - NEVER disable `--fuel` or raise budgets unboundedly to mask runaway logic.
9. Report the final deliverable:
   - Paths to all generated artifacts
   - Deterministic SHA-256 of `./discount-calculator.wasm`
   - Verification, test, and `agent-native run` JSON outputs (including `fuel_consumed`).
```
