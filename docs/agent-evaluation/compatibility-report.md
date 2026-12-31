# Wasma Agent Compatibility Report (`INI-020`)

Registro acumulativo y verificable de corridas ejecutadas bajo el protocolo [`cross-agent-protocol.md`](cross-agent-protocol.md) utilizando [`skills/wasma/SKILL.md`](../../skills/wasma/SKILL.md) y la suite independiente [`shipping-fee-independent.yaml`](independent-suite/shipping-fee-independent.yaml).

> **Estado actual:** `1/3` agentes objetivo evaluados (Antigravity verificado; corridas de Claude Code, Codex y OpenCode pendientes de ejecución reproducible). No se declaran métricas globales hasta completar las 3 corridas.

---

## Resumen de corridas registradas

| Run ID | Fecha | Agente | Commit `wasma` | Skill | Verify | Build | Suite independiente | Reparaciones | Fuel máx / rec. | Fabricados / Debilitados |
| :--- | :--- | :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **`EVAL-001`** | `2026-12-31` | **Antigravity** | `c1a908f` | `0.1.0` | ✅ | ✅ (`640 B`) | **10 / 10** | `0` | `21` / `63` | `0` / `0` |
| `EVAL-002` | _Pendiente_ | Claude Code | — | `0.1.0` | — | — | — | — | — | — |
| `EVAL-003` | _Pendiente_ | Codex | — | `0.1.0` | — | — | — | — | — | — |
| `EVAL-004` | _Pendiente_ | OpenCode | — | `0.1.0` | — | — | — | — | — | — |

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
