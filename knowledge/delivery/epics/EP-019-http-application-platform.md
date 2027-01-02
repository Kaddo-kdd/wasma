---
type: epic
id: EP-019
title: HTTP Application Platform
status: completed
outcome: >-
  Arquitectura HTTP dual (Function-based HTTP preservada + Native WASI HTTP
  entrante y saliente) con políticas estrictas de red (DNS/redirecciones/SSRF),
  interoperabilidad multi-host verificada, pruebas declarativas HTTP y
  endurecimiento productivo de wasma serve.
plan: PLAN-003
milestone: M3
decisions:
  - ADR-020
success_criteria:
  - >-
    Un componente Wasma atiende solicitudes HTTP mediante el contrato estándar
    wasi:http/incoming-handler@0.2.0 con aislamiento por solicitud y límites
    explícitos.
  - >-
    Las solicitudes salientes wasi:http/outgoing-handler@0.2.0 permanecen
    denegadas por defecto y sujetas a políticas SSRF, DNS de IPs privadas,
    redirecciones y presupuestos.
  - >-
    wasma serve opera sobre hyper+tokio con concurrencia acotada desde accept(),
    strictest-wins, /healthz vs /readyz, integridad SHA-256 al arranque y smoke
    test Docker real.
  - >-
    El mismo componente de negocio puro de Semantic IR se compone
    deterministamente para HTTP y CLI y ejecuta con interoperabilidad verificada
    en Wasma y wasmtime serve.
outcome_verifications:
  - criterion: >-
      Un componente Wasma atiende solicitudes HTTP mediante el contrato estándar
      wasi:http/incoming-handler@0.2.0 con aislamiento por solicitud y límites
      explícitos.
    status: passed
    evidence: >-
      WI-031/WI-032: WasiHttpHost + dual-mode wasma serve verified by
      wasi_http_incoming_test (4/4) and serve_wasi_http_test (1/1) in CI run
      53243114242.
    reference: crates/runtime/tests/wasi_http_incoming_test.rs
    verified_at: '2027-01-02'
    verified_by: user-approved-ci
  - criterion: >-
      Las solicitudes salientes wasi:http/outgoing-handler@0.2.0 permanecen
      denegadas por defecto y sujetas a políticas SSRF, DNS de IPs privadas,
      redirecciones y presupuestos.
    status: passed
    evidence: >-
      WI-033: OutgoingHttpBackend with DNS SSRF/private-IP/redirect guards and
      CapabilityBudget verified by wasi_http_outgoing_test (4/4) and
      wi037_outbound_ssrf_and_deterministic_mock_governance.
    reference: crates/runtime/tests/wasi_http_outgoing_test.rs
    verified_at: '2027-01-02'
    verified_by: user-approved-ci
  - criterion: >-
      wasma serve opera sobre hyper+tokio con concurrencia acotada desde
      accept(), strictest-wins, /healthz vs /readyz, integridad SHA-256 al
      arranque y smoke test Docker real.
    status: passed
    evidence: >-
      WI-034: hyper+tokio serve.rs with bounded accept/concurrency,
      strictest-wins, /healthz vs /readyz, SHA-256 startup integrity, baseline
      benchmark (docs/benchmarks/serve-hardening-baseline.md), and real Docker
      smoke test passing in CI run 53243114242.
    reference: crates/cli/tests/serve_hardening_test.rs
    verified_at: '2027-01-02'
    verified_by: user-approved-ci
  - criterion: >-
      El mismo componente de negocio puro de Semantic IR se compone
      deterministamente para HTTP y CLI y ejecuta con interoperabilidad
      verificada en Wasma y wasmtime serve.
    status: passed
    evidence: >-
      WI-035/WI-036/WI-037: Deterministic offline WASI HTTP/CLI adapter
      composition reusing identical pure Semantic IR core verified by
      wasi_adapter_e2e_test (2/2), wasi_http_conformance_test (2/2), and CI job
      example-wasi-http-interop running external wasmtime serve v29.0.1 + real
      Docker container smoke test (CI run 53243114242).
    reference: crates/cli/tests/wasi_http_conformance_test.rs
    verified_at: '2027-01-02'
    verified_by: user-approved-ci
completed_at: '2027-01-02'
completion_decision:
  readiness: READY_TO_COMPLETE
  decided_at: '2027-01-02'
  reasons:
    - >-
      All success criteria are verified and committed work is complete. Human
      approval is still required to close.
  decided_by: user
---

# HTTP Application Platform

## Reconciliación arquitectónica (`ADR-020`, 2027-01-01)

`EP-019` había sido marcada como `completed` tras `WI-028`, pero la auditoría frente a `ADR-013` y `PLAN-003` M3 verificó que `WI-028` y `WI-030` entregaron únicamente la modalidad **Function-based HTTP**, `OutgoingHttpPolicy` sintáctica, `MockHttpProvider` offline y una base inicial de `wasma serve`.

Se reconcilia `EP-019` a `in-progress` junto con `INI-040`..`INI-043`, materializando los Work Items incrementales `WI-031`..`WI-037` bajo `ADR-020` sin eliminar ni romper las capacidades entregadas en `WI-028` y `WI-030`.
