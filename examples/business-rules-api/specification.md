# Specification — Business Rules API

## Problem Statement

Provide a deterministic, zero-LLM commerce business rules service that computes:
1. `compute_discount(subtotal_cents: i32, tier_pct: i32) -> i32`:
   - Reject negative `subtotal_cents` or `tier_pct` outside `0..=50` by returning `-1`.
   - Compute `subtotal_cents - ((subtotal_cents * tier_pct) / 100)`.
2. `compute_tax(amount_cents: i64, rate_pct: i64) -> i64`:
   - Reject negative `amount_cents` or `rate_pct` outside `0..=30` by returning `-1`.
   - Compute `(amount_cents * rate_pct) / 100`.
3. `is_vip_eligible(completed_orders: i32, account_active: bool) -> bool`:
   - Eligible iff `completed_orders >= 5` and `account_active == true`.

## Non-Functional Requirements

- Pure business logic in `Semantic IR v1.0` (`component.json`) with zero HTTP/CLI/network imports.
- Reusable identically from Multi-Route Native WASI HTTP (`wasma.app.yaml`) and Typed WASI CLI (`wasma.cli.yaml`).
- Verified with independent YAML acceptance tests (`tests/suite.yaml`) covering positive, boundary, and business-error cases.
