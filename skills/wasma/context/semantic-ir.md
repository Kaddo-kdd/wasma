# Canonical Semantic IR Agent Reference (v0.5 & v0.6 Stable per ADR-010)

Version: `0.1.0` · Source of truth: `crates/ir/src/model.rs` & `crates/ir/src/verifier.rs`.

## 1. Supported Types

| Type | IR Version | WIT Mapping | Notes |
| :--- | :--- | :--- | :--- |
| `i32` | `0.5` (stable) | `s32` | 32-bit signed integer (`-2147483648..=2147483647`). |
| `bool` | `0.5` (stable) | `bool` | Boolean (`true` / `false`). |
| `<record_name>` | `0.5` (stable) | `record <kebab-name>` | Must be declared in top-level `types` array. |
| `string` | `0.6` (stable, ADR-010) | `string` | UTF-8 string. No `--experimental` flag required. |
| `result<T, E>` | `0.6` (stable, ADR-010) | `result<T, E>` | Flat typed result where `T` and `E` are `i32`, `bool`, `string`, or declared record (nested `result` rejected). |
| `i64` | `0.7` (`--experimental`) | `s64` | 64-bit signed integer; supports `checked_add/sub/mul/div`, `mul_div_round` (ADR-011), and `let`/`local`. |
| `option<T>` | `0.7` (`--experimental`) | `option<T>` | Flat optional (`i32`, `i64`, `bool`, `string`, `Record`) with `option.some`, `option.none`, `option.is_some`, `option.unwrap_or`. |
| `list<T>` | `0.8` (`--experimental`) | `list<T>` | Bounded list (`i32`, `i64`, `bool`) with `list.new`, `list.len`, safe `list.get -> option<T>`, `list.sum`, `list.count_gte` (ADR-012). |

## 2. Top-Level Document Structure (v0.5)

```json
{
  "ir_version": "0.5",
  "spec_version": 1,
  "wit_contract": {
    "package": "myorg:domain@0.1.0",
    "world": "my-world",
    "export_interface": "calculator",
    "import_interfaces": [],
    "wit_file": "wit/my-world.wit"
  },
  "types": [
    {
      "name": "quote_result",
      "fields": [
        { "name": "amount", "type": "i32" },
        { "name": "valid", "type": "bool" }
      ]
    }
  ],
  "functions": [
    {
      "name": "compute",
      "export": true,
      "wit_interface": "calculator",
      "params": [
        { "name": "input", "type": "i32" }
      ],
      "returns": "quote_result",
      "requirements": ["REQ-01"],
      "body": { "...": "..." }
    }
  ]
}
```

- Internal helper functions are supported with `"export": false` (omit `"wit_interface"`).
- `wit_contract.wit_file` is resolved relative to the current working directory when running `wasma build`.

## 3. Exact Supported Operations (`op`)

### Stable (`ir_version: "0.5"`)

| `op` | Fields | Types |
| :--- | :--- | :--- |
| `const` | `type`, `value` | `i32` (integer) or `bool` (boolean) |
| `param` | `name` | Parameter declared in current function |
| `not` | `operand` | `bool -> bool` |
| `add` | `left`, `right` | `(i32, i32) -> i32` |
| `sub` | `left`, `right` | `(i32, i32) -> i32` |
| `mul` | `left`, `right` | `(i32, i32) -> i32` |
| `div_s` | `left`, `right` | `(i32, i32) -> i32` (signed integer division; divisor `0` traps) |
| `lt_s` | `left`, `right` | `(i32, i32) -> bool` (`left < right`) |
| `gte_s` | `left`, `right` | `(i32, i32) -> bool` (`left >= right`) |
| `eq` | `left`, `right` | `(i32, i32) -> bool` or `(bool, bool) -> bool` |
| `and` | `left`, `right` | `(bool, bool) -> bool` |
| `or` | `left`, `right` | `(bool, bool) -> bool` |
| `if` | `condition`, `then`, `else` | `condition: bool`; `then` and `else` MUST have identical type |
| `call` | `function`, `args` | Calls another function in the same IR document |
| `call_import` | `import`, `args` | Calls a declared host import |
| `record.construct` | `type`, `fields` | Constructs declared record; every field must match declared type |
| `record.get` | `target`, `field` | Reads field from a record expression |

### Experimental (`ir_version: "0.6"` + `--experimental`)

- `const` with `"type": "string"`
- `string.len` (`operand`) → `i32`
- `string.concat` (`left`, `right`) → `string`
- `result.ok` (`type`, `value`), `result.err` (`type`, `value`)
- `result.is_ok` (`operand`) → `bool`
- `result.unwrap_ok` (`operand`), `result.unwrap_err` (`operand`)

## 4. Forbidden / Non-Existent Opcodes (Do NOT Invent)

| Do NOT write | Use instead in IR v0.5 |
| :--- | :--- |
| `gt_s(a, b)` | `lt_s(b, a)` |
| `lte_s(a, b)` | `not(lt_s(b, a))` |
| `ne(a, b)` | `not(eq(a, b))` |
| `rem_s` / `mod` | `sub(a, mul(div_s(a, b), b))` (guard `b != 0` and overflow) |
| `let`, `var`, `block`, `loop` | Pure expressions and internal helper functions (`"export": false`) |
| `f32`, `f64`, `i64` | Integer cents / basis points in `i32` |

## 5. `i32` Overflow Prevention Pattern

WebAssembly `i32.mul` wraps modulo $2^{32}$ silently. When computing percentages like `floor(amount * pct / 100)`:

- If `pct` divides `100` cleanly (`0`, `5`, `10`, `20`, `25`, `50`), divide directly (`0`, `amount / 20`, `amount / 10`, `amount / 5`, `amount / 4`, `amount / 2`) — zero intermediate overflow across `[0, i32::MAX]`.
- Otherwise, enforce an explicit upper bound on `amount` (e.g. `amount <= i32::MAX / max_pct`) and return a documented error sentinel/code when exceeded.
