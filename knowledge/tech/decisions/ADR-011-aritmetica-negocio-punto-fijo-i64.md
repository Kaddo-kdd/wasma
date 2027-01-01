---
type: adr
id: ADR-011
status: accepted
date: 2026-12-31
related_work_items:
  - WI-021
code:
  - crates/ir/src/verifier.rs
  - crates/compiler/src/codegen.rs
  - crates/runtime/tests/ir_v07_runtime.rs
---

# ADR-011 — Aritmética de negocio con enteros `i64` en unidades menores y redondeo explícito

## Context

Las reglas de negocio reales (descuentos, impuestos, comisiones, intereses, tarifas de envío) requieren precisión exacta en valores monetarios y porcentajes sin introducir flotantes IEEE-754 (`f32`/`f64`), que son propensos a errores binarios de representación (`0.1 + 0.2 != 0.3`) y ambigüedad de redondeo.

En `WI-021` (`IR-P3`) se evaluó si introducir un tipo `decimal` dedicado en WIT o estandarizar enteros escalados `i64` con operadores explícitos de escala y redondeo.

## Decision

1. **Representación canónica:** los montos monetarios se representan como enteros `i64` en **unidades menores** (p. ej. centavos) y las tasas/porcentajes como enteros `i64` en **puntos básicos (bps)** o numerador/denominador explícitos (`1500 / 10000` = `15.00 %`).
2. **Interoperabilidad WIT nativa:** al usar `s64` y `result<s64, string>`, todo componente es 100 % interoperable con cualquier host WebAssembly Component Model (Rust, Node.js/TS, Go, Python) sin tipos decimales propietarios.
3. **Operador explícito `mul_div_round` en Semantic IR v0.7 (`--experimental`):**
   - Firma: `mul_div_round(value: i64, numerator: i64, denominator: i64, rounding: "trunc" | "half_up") -> result<i64, string>`.
   - **Overflow y división por cero:** `denominator == 0` retorna `Err("division_by_zero")`; cualquier desbordamiento en `value * numerator` o `i64::MIN / -1` retorna `Err("overflow")` (ADR-004 fail-explicit, sin traps silenciosos).
   - **Modos de redondeo deterministas:**
     - `"trunc"`: truncamiento hacia cero (`product / denominator`).
     - `"half_up"`: redondeo comercial mitad-lejos-de-cero (cuando `2 * |rem| >= |denominator|`, ajusta en `+1` si `product` y `denominator` tienen el mismo signo o `-1` si tienen signo opuesto).

## Consequences

- Cero aritmética de punto flotante en el IR: determinismo bit-a-bit cross-platform garantizado.
- Los agentes de IA pueden expresar tasas, impuestos y comisiones sin errores de redondeo implícitos ni overflow silencioso de `i32`.
- El soporte de aritmética de 128 bits intermedia queda como ampliación futura opcional si algún dominio excede `i64::MAX` en `value * numerator`.
