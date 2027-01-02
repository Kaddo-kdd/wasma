# Order Discount & Pricing Reference Service (`WI-037`)

## Business Specification

Compute the net payable amount in cents for an order given:

- `subtotal_cents: i32` — gross order amount in cents (`>= 0`).
- `discount_cents: i32` — promotional discount in cents (`>= 0`).

### Rules

1. **REQ-PRICE-01 (Normal discount):** When `subtotal_cents >= discount_cents`, return `subtotal_cents - discount_cents`.
2. **REQ-PRICE-02 (Floor at zero):** When `discount_cents > subtotal_cents`, clamp the net payable amount to `0` (never return a negative payable amount).
3. **REQ-PRICE-03 (Invalid negative subtotal):** When `subtotal_cents < 0`, return `0`.
4. **REQ-PRICE-04 (Invalid negative discount):** When `discount_cents < 0`, ignore the negative discount and return `subtotal_cents` (or `0` if `subtotal_cents < 0`).

## Multi-Modality Reuse

The exact same pure `Semantic IR` business component (`component.json`) is compiled once and executed without an LLM in:

- **Native WASI HTTP (`wasma.app.yaml`):** `wasi:http/incoming-handler@0.2.0` (`wasma serve` **and** external hosts such as `wasmtime serve`).
- **Native WASI CLI (`wasma.cli.yaml`):** `wasi:cli/run@0.2.0` (`wasma exec` **and** `wasmtime run`).
