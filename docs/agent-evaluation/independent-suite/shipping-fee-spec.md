# Shipping Fee Calculator — Independent Evaluation Specification

- **Spec ID:** `SPEC-EVAL-SHIPPING-001`
- **Spec Version:** `1`
- **Target Contract:** `wasma:logistics/shipping@0.1.0` (world `shipping-calculator`)

## Purpose

Compute the deterministic shipping fee in integer cents for a parcel based on its weight in grams and whether express delivery is selected.

## Exported Function

`calculate-shipping-cents(weight-grams: s32, is-express: bool) -> s32`

## Business Rules (`REQ-SHIP-01`)

1. **Invalid weight:** If `weight_grams <= 0`, return `-1` (explicit invalid-input sentinel).
2. **Base rate by weight:**
   - Light (`1 <= weight_grams <= 1000`): `500` cents (\$5.00)
   - Medium (`1001 <= weight_grams <= 5000`): `1200` cents (\$12.00)
   - Heavy (`weight_grams > 5000`): `2500` cents (\$25.00)
3. **Express surcharge:**
   - If `is_express == true`, add `1000` cents (\$10.00) to the base rate.
   - If `is_express == false`, add `0`.
4. **Numeric safety:** Must behave deterministically without signed `i32` overflow for all valid `i32` inputs including `i32::MIN` (`-2147483648`) and `i32::MAX` (`2147483647`).
