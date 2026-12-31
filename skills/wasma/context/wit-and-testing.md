# WIT Contract & YAML Acceptance Testing Reference

Version: `0.1.0`

## 1. WIT Naming Conventions

- **WIT files (`*.wit`)** use `kebab-case` for worlds, interfaces, records, fields, function names, and parameter names.
- **Semantic IR (`*.json`)** uses `snake_case` for record names, field names, function names, and parameter names; the Wasma compiler maps `snake_case` ↔ `kebab-case` automatically.
- **Callable function identifier** in YAML suites and `wasma run --function`:
  ```text
  <package-namespace>:<package-name>/<interface>@<version>#<function-kebab-name>
  ```
  Example: `wasma:pricing/calculator@0.1.0#calculate-quote`

### Minimal WIT Example

```wit
package wasma:pricing@0.1.0;

interface calculator {
    record price-quote {
        discount-pct: s32,
        discount-cents: s32,
        final-cents: s32,
    }

    discount-percent: func(subtotal-cents: s32, is-member: bool) -> s32;
    calculate-quote: func(subtotal-cents: s32, is-member: bool) -> price-quote;
}

world discount-calculator {
    export calculator;
}
```

## 2. YAML Acceptance Test Suite Contract

```yaml
suite: discount-calculator-acceptance
spec_version: 1
cases:
  - id: quote-high-tier-member
    requirement: REQ-DISC-02
    function: "wasma:pricing/calculator@0.1.0#calculate-quote"
    args: [12000, true]
    expected:
      discount-pct: 20
      discount-cents: 2400
      final-cents: 9600

  - id: quote-i32-max-member
    requirement: REQ-DISC-02
    function: "wasma:pricing/calculator@0.1.0#calculate-quote"
    args: [2147483647, true]
    expected:
      discount-pct: 20
      discount-cents: 429496729
      final-cents: 1717986918
```

### Rules for Acceptance Suites

1. Record fields in `expected` use WIT `kebab-case` (`discount-pct`, `final-cents`).
2. Always include:
   - Representative happy-path cases for each rule/tier.
   - Exact threshold boundaries (`threshold - 1`, `threshold`, `0`).
   - Invalid/negative inputs and `i32::MIN` (`-2147483648`) / `i32::MAX` (`2147483647`).
3. **Independence rule:** Acceptance expectations represent the functional specification. When fixing a failing test, fix the Semantic IR implementation — never weaken or delete acceptance cases without explicit human approval.
