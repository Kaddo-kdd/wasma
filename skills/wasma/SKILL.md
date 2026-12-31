---
name: wasma
version: 0.1.0
description: Build, verify, compile, test, inspect, and execute deterministic WebAssembly components from functional specifications using the Wasma CLI. Provider-agnostic skill for AI coding agents with terminal access.
compatibility:
  wasma_cli: ">=0.1.0 (with inspect and --args-json)"
  semantic_ir: "0.5 (stable), 0.6 (experimental)"
---

# Wasma Agent Skill

Use this skill whenever the user wants to transform a functional specification (Markdown or natural language business rules) into a verified, tested, and resource-bounded WebAssembly Component Model artifact using `wasma`.

> **Core principle:** Build with AI. Verify with contracts. Run without AI.
> You generate declarative artifacts (Semantic IR JSON, WIT contract, YAML acceptance tests). `wasma` performs static verification, deterministic compilation, contract inspection, and bounded execution.

---

## Bundled Context Pack (Read Before Generating Artifacts)

Before writing any Semantic IR, WIT, or YAML file, read the canonical references bundled with this skill:

1. `context/semantic-ir.md` — Exact Semantic IR v0.5 (stable) and v0.6 (experimental) schemas, supported opcodes, forbidden/non-existent opcodes, and `i32` overflow-safe patterns.
2. `context/wit-and-testing.md` — WIT naming conventions (`kebab-case` vs `snake_case`) and YAML acceptance suite format.
3. `context/cli-reference.json` — Machine-readable reference of `wasma` subcommands, flags, exit codes, and recovery patterns.
4. `COMPATIBILITY.md` — Version compatibility matrix between this skill, `wasma` CLI, and Semantic IR.

---

## Non-Negotiable Guardrails

1. **Never invent Semantic IR operations.** Use ONLY opcodes listed in `context/semantic-ir.md`. If a requirement needs an unsupported feature (e.g. floats, unbounded loops, arbitrary host I/O), stop and report the exact gap instead of hallucinating syntax.
2. **Never weaken acceptance tests.** Do NOT delete, relax, or alter expected outputs of acceptance cases derived from the specification to make a broken implementation pass.
3. **Never modify business requirements without explicit user authorization.** If the specification is ambiguous, stop and ask the user before generating artifacts.
4. **Never fabricate execution results.** Every verification, build, test, inspect, and run result reported to the user must come from an actual `wasma` command executed in the terminal.
5. **Bounded repair loop.** Limit automatic fix-and-reverify cycles to **at most 5 iterations**. If verification or tests still fail after 5 iterations, stop and report the exact diagnostics to the user.
6. **Bounded execution & fuel discipline.** Always pass an explicit `--fuel` budget when invoking `wasma run`. Never remove fuel limits or escalate fuel indefinitely; if `FuelExhausted` occurs, inspect whether the budget is genuinely too small or the component has a logic issue, and stay within authorized limits.
7. **Provider independence.** Never hardcode LLM API keys, secrets, or provider-specific SDKs into generated artifacts.

---

## 12-Step Autonomous Workflow

Follow these steps in order:

1. **Check CLI availability:** Run `wasma --version`. Confirm `wasma` is installed and accessible.
2. **Interpret the specification:** Read the user's Markdown specification or requirements. Identify:
   - Exported functions, parameters, types, and return types.
   - Explicit business rules, boundary values (including `0`, negative sentinels, `i32::MIN`, `i32::MAX`), and overflow risks.
   - Any ambiguities — if found, stop and clarify with the user.
3. **Generate WIT contract (`*.wit`):** Define package, world, exported interface, records, and functions using canonical WIT `kebab-case`.
4. **Generate Semantic IR (`*.json`):** Author valid Semantic IR v0.5 (or v0.6 only if `--experimental` is explicitly requested) using ONLY opcodes in `context/semantic-ir.md`. Avoid `i32` intermediate multiplication overflow on large inputs.
5. **Generate YAML acceptance suite (`*.yaml`):** Cover happy paths, exact tier boundaries, invalid/negative inputs, and numeric limits (`i32::MIN`/`i32::MAX`). Keep acceptance expectations faithful to the specification.
6. **Verify statically:** Run:
   ```bash
   wasma --format json verify <spec.json>
   ```
   (Add `--experimental` only for IR v0.6.)
7. **Diagnose and repair (if verification fails):** Parse the diagnostic code/path, fix the IR or WIT artifact (without altering business rules), and repeat Step 6 (max 5 iterations).
8. **Compile the component:** Run from the directory expected by `wit_contract.wit_file`:
   ```bash
   wasma --format json build <spec.json> --output <component.wasm>
   ```
9. **Run acceptance tests:** Run:
   ```bash
   wasma --format json test --suite <suite.yaml> --component <component.wasm>
   ```
   If any case fails, fix the Semantic IR implementation (never weaken the test), re-verify, rebuild, and re-test (within the 5-iteration budget).
10. **Inspect the compiled artifact:** Run:
    ```bash
    wasma --format json inspect <component.wasm>
    ```
    Confirm `artifact_type`, `imports`, `exports`, and exact callable `full_name` signatures.
11. **Execute with typed arguments and fuel budget:** Run representative invocations using `wasma --format json run` with explicit `--fuel` and `--args-json` (or typed positional args):
    ```bash
    wasma --format json run \
      --component <component.wasm> \
      --function "<full_name>" \
      --fuel 100000 \
      --args-json '{...}'
    ```
    Verify `success: true`, expected results, and recorded `fuel_consumed`.
12. **Deliver verifiable evidence:** Report to the user:
    - Generated file paths (`*.json`, `*.wit`, `*.yaml`, `*.wasm`) and SHA-256 hash.
    - Exact `verify`, `build`, `test` (passed/total), `inspect`, and `run` (including `fuel_consumed`) outcomes observed.
    - Any known limitations or open questions.
