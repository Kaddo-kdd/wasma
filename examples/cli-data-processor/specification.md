# Specification — CLI Data Processor

## Problem Statement

Provide a deterministic, resource-bounded WASI CLI tool with three subcommands for validating, normalizing, and scoring numeric telemetry records:
1. `validate(value: i32, min_val: i32, max_val: i32) -> bool`:
   - Returns `true` iff `min_val <= value && value <= max_val`.
2. `normalize(value: i32, scale_pct: i32) -> i32`:
   - Returns `-1` if `scale_pct <= 0`, otherwise `(value * scale_pct) / 100`.
3. `score(latency_ms: i32, error_count: i32) -> i32`:
   - Starts from `100`, subtracts `error_count * 20` and `latency_ms / 50`, clamped to `0` minimum.
