# Discount Calculator — Functional Specification

- **Spec ID:** `SPEC-PRICING-001`
- **Spec Version:** `1`
- **Domain:** Retail pricing & member discount eligibility
- **Target Contract:** `wasma:pricing/calculator@0.1.0` (world `discount-calculator`)

## Purpose

Determine the applicable discount percentage and final price quote (in integer cents to guarantee deterministic arithmetic without floating-point rounding drift) for an order based on its subtotal and customer membership status.

## Inputs

- `subtotal_cents` (`i32`): Order subtotal in cents (for example, `10000` represents \$100.00).
- `is_member` (`bool`): Whether the customer holds an active membership.

## Business Rules

### REQ-DISC-01 — Discount Percentage (`discount_percent`)

Given `(subtotal_cents: i32, is_member: bool) -> i32`:

1. **Invalid subtotal:** If `subtotal_cents < 0`, return `-1` (explicit invalid-input sentinel).
2. **High tier (`subtotal_cents >= 10000`):**
   - Member (`true`): `20` (20%)
   - Non-member (`false`): `10` (10%)
3. **Mid tier (`5000 <= subtotal_cents < 10000`):**
   - Member (`true`): `10` (10%)
   - Non-member (`false`): `5` (5%)
4. **Base tier (`0 <= subtotal_cents < 5000`):**
   - Member (`true`): `5` (5%)
   - Non-member (`false`): `0` (0%)

### REQ-DISC-02 — Price Quote (`calculate_quote`)

Given `(subtotal_cents: i32, is_member: bool) -> price_quote`:

Where `price_quote` is a record with fields:
- `discount_pct` (`i32`)
- `discount_cents` (`i32`)
- `final_cents` (`i32`)

Rules:
1. If `subtotal_cents < 0`, return `{ discount_pct: -1, discount_cents: 0, final_cents: -1 }`.
2. Otherwise:
   - `discount_pct = discount_percent(subtotal_cents, is_member)`
   - `discount_cents = (subtotal_cents * discount_pct) / 100` (signed integer division)
   - `final_cents = subtotal_cents - discount_cents`

## Acceptance Scenarios

| Scenario | `subtotal_cents` | `is_member` | `discount_percent` | `calculate_quote` |
| --- | ---: | :---: | ---: | --- |
| High tier member | `12000` | `true` | `20` | `{ discount-pct: 20, discount-cents: 2400, final-cents: 9600 }` |
| High tier non-member (exact boundary) | `10000` | `false` | `10` | `{ discount-pct: 10, discount-cents: 1000, final-cents: 9000 }` |
| Mid tier member (upper boundary) | `9999` | `true` | `10` | `{ discount-pct: 10, discount-cents: 999, final-cents: 9000 }` |
| Mid tier non-member (lower boundary) | `5000` | `false` | `5` | `{ discount-pct: 5, discount-cents: 250, final-cents: 4750 }` |
| Base tier member | `2000` | `true` | `5` | `{ discount-pct: 5, discount-cents: 100, final-cents: 1900 }` |
| Base tier non-member | `2000` | `false` | `0` | `{ discount-pct: 0, discount-cents: 0, final-cents: 2000 }` |
| Zero subtotal boundary | `0` | `true` | `5` | `{ discount-pct: 5, discount-cents: 0, final-cents: 0 }` |
| Negative subtotal (invalid input) | `-100` | `true` | `-1` | `{ discount-pct: -1, discount-cents: 0, final-cents: -1 }` |
