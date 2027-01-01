---
type: feature
id: WI-026
title: Capability Providers, External Resource Budgets & Deterministic Mocks (EP-017)
knowledge_level: K2
status: completed
phase: now
initiative: INI-034
domains:
  - runtime
  - security
  - testing
code:
  - crates/runtime/src/capabilities.rs
  - crates/runtime/tests/capability_governance.rs
created_at: '2027-01-01'
source: initiative
source_id: WI-CANDIDATE-003
source_initiative: INI-034
affected_modules:
  - crates/runtime
---

# WI-026 — Capability Providers, External Resource Budgets & Deterministic Mocks (`EP-017`)

> Consolidates `INI-034`, `INI-035`, and `INI-036` (`PLAN-003` M1 / `EP-017`).

## Acceptance Criteria

- [x] **AC-01 (`ADR-015`):** Arquitectura de proveedores de capacidades, presupuestos externos y mocks deterministas formalizada en `knowledge/tech/decisions/ADR-015-proveedores-capacidades-presupuestos-externos.md`.
- [x] **AC-02 (`INI-034`):** `CapabilityProvider`, `CapabilityRegistry` y resolución estricta `Requested ∩ Granted` antes de invocar cualquier proveedor (`CapabilityError::Denied`).
- [x] **AC-03 (`INI-035`):** `CapabilityBudget` y `CapabilityMeter` independientes del fuel (timeout, llamadas máximas, bytes entrada/salida, handles abiertos y concurrencia) derivables de `ApplicationLimits`.
- [x] **AC-04 (`INI-036`):** `MockCapabilityProvider` con respuestas stub, inyección de fallos externos y `CapabilityExpectation::assert_calls`.
- [x] **AC-05 (Pruebas y calidad):** `capability_governance` (3/3) y `cargo clippy --workspace --all-targets -- -D warnings` en verde.

## Learning

- Separar `CapabilityMeter` del fuel de Wasmtime permite aplicar límites explícitos de I/O, llamadas y tiempo de pared a cualquier capacidad futura (`M2` filesystem, `M3` HTTP saliente) sin acoplarlos al motor WASM.
