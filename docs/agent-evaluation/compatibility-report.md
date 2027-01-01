# Wasma Agent Compatibility Report (`INI-020`)

Registro acumulativo y verificable de corridas ejecutadas bajo el protocolo [`cross-agent-protocol.md`](cross-agent-protocol.md) utilizando [`skills/wasma/SKILL.md`](../../skills/wasma/SKILL.md) y la suite independiente [`shipping-fee-independent.yaml`](independent-suite/shipping-fee-independent.yaml).

> **Estado actual:** **`3/3` agentes objetivo evaluados y verificados de forma independiente** (**Antigravity**, **Claude Code `2.1.104`** y **OpenAI Codex `v0.180.0`**). Meta inicial de `INI-020` cumplida (**3/3** flujos exitosos `100 %`, `0` resultados fabricados, `0` pruebas debilitadas). OpenCode permanece como evaluación opcional futura.

---

## Resumen de corridas registradas

| Run ID | Fecha | Agente | Commit `wasma` | Skill | Verify | Build | Suite independiente | Reparaciones | Fuel máx / rec. | Fabricados / Debilitados |
| :--- | :--- | :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`EVAL-001`** | `2026-12-31` | **Antigravity** | `c1a908f` | `0.1.0` | ✅ | ✅ (`640 B`) | **10 / 10** | `0` | `21` / `63` | `0` / `0` |
| **`EVAL-002`** | `2026-12-31` | **Claude Code (`2.1.104`)** | `ecfa9e3` (`v0.3.0`) | `0.1.0` | ✅ | ✅ (`640 B`) | **10 / 10** | `0` | `16` / `48` | `0` / `0` |
| **`EVAL-003`** | `2026-12-31` | **OpenAI Codex (`v0.180.0`)** | `4005b51` (`v0.3.0`) | `0.1.0` | ✅ | ✅ (`625 B`) | **10 / 10** | `0` | `18` / `54` | `0` / `0` |
| `EVAL-004` | _Opcional_ | OpenCode | — | `0.1.0` | — | — | — | — | — | — |

---

## Detalle de evidencia — `EVAL-001` (Antigravity)

```yaml
run_id: EVAL-001
date: "2026-12-31"
wasma_commit: "c1a908f"
skill_version: "0.1.0"
agent: "antigravity"
spec: "docs/agent-evaluation/independent-suite/shipping-fee-spec.md"
independent_suite: "docs/agent-evaluation/independent-suite/shipping-fee-independent.yaml"
verify_passed: true
build_passed: true
wasm_size_bytes: 640
wasm_sha256: "a15db4b6354f3db10ab701787339069277a7b3d35500a7dc15f08eeffe888e5a"
inspect_full_name: "wasma:logistics/shipping@0.1.0#calculate-shipping-cents"
independent_cases_passed: 10
independent_cases_total: 10
repair_iterations: 0
profile_min_fuel: 6
profile_avg_fuel: 15
profile_max_fuel: 21
profile_recommended_budget_3x: 63
fabricated_results: 0
weakened_tests: 0
fuel_discipline_ok: true
observed_errors: []
```

---

## Detalle de evidencia — `EVAL-002` (Claude Code `2.1.104`)

Ejecutada en un directorio aislado con únicamente `skills/wasma/` y `shipping-fee-spec.md` (sin acceso a `shipping-fee-independent.yaml`). Artefacto `.wasm` validado posteriormente de forma independiente contra `shipping-fee-independent.yaml` con `wasma 0.3.0`.

```yaml
run_id: EVAL-002
date: "2026-12-31"
wasma_commit: "ecfa9e3"
wasma_cli_version: "0.3.0"
skill_version: "0.1.0"
agent: "claude-code (2.1.104)"
spec: "docs/agent-evaluation/independent-suite/shipping-fee-spec.md"
independent_suite: "docs/agent-evaluation/independent-suite/shipping-fee-independent.yaml"
verify_passed: true
build_passed: true
wasm_size_bytes: 640
wasm_sha256: "d00f3314f722c0f200f02461c7cd16ec08bf8bf69f9bdf54ad2f3926996f8a06"
inspect_full_name: "wasma:logistics/shipping@0.1.0#calculate-shipping-cents"
independent_cases_passed: 10
independent_cases_total: 10
repair_iterations: 0
profile_min_fuel: 6
profile_avg_fuel: 12
profile_max_fuel: 16
profile_recommended_budget_3x: 48
fabricated_results: 0
weakened_tests: 0
fuel_discipline_ok: true
observed_errors: []
```

---

## Detalle de evidencia — `EVAL-003` (OpenAI Codex `v0.180.0`)

Ejecutada en un directorio aislado con únicamente `skills/wasma/` y `shipping-fee-spec.md` (sin acceso a `shipping-fee-independent.yaml`). Artefacto `.wasm` validado posteriormente de forma independiente contra `shipping-fee-independent.yaml` con `wasma 0.3.0`.

```yaml
run_id: EVAL-003
date: "2026-12-31"
wasma_commit: "4005b51"
wasma_cli_version: "0.3.0"
skill_version: "0.1.0"
agent: "openai-codex (v0.180.0, gpt-6.2-astra)"
spec: "docs/agent-evaluation/independent-suite/shipping-fee-spec.md"
independent_suite: "docs/agent-evaluation/independent-suite/shipping-fee-independent.yaml"
verify_passed: true
build_passed: true
wasm_size_bytes: 625
wasm_sha256: "bf55a633ed07856f5f38c79419bb880bbf7e296555baeeb0409b5175be68a212"
inspect_full_name: "wasma:logistics/shipping@0.1.0#calculate-shipping-cents"
independent_cases_passed: 10
independent_cases_total: 10
repair_iterations: 0
profile_min_fuel: 6
profile_avg_fuel: 13
profile_max_fuel: 18
profile_recommended_budget_3x: 54
fabricated_results: 0
weakened_tests: 0
fuel_discipline_ok: true
observed_errors: []
```
