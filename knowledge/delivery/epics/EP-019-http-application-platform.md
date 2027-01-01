---
type: epic
id: EP-019
title: HTTP Application Platform
status: in-progress
outcome: >-
  Arquitectura HTTP dual (Function-based HTTP preservada + Native WASI HTTP
  entrante y saliente) con políticas estrictas de red (DNS/redirecciones/SSRF),
  interoperabilidad multi-host verificada, pruebas declarativas HTTP y
  endurecimiento productivo de wasma serve.
plan: PLAN-003
milestone: M3
---

# HTTP Application Platform

## Reconciliación arquitectónica (`ADR-020`, 2027-01-01)

`EP-019` había sido marcada como `completed` tras `WI-028`, pero la auditoría frente a `ADR-013` y `PLAN-003` M3 verificó que `WI-028` y `WI-030` entregaron únicamente la modalidad **Function-based HTTP**, `OutgoingHttpPolicy` sintáctica, `MockHttpProvider` offline y una base inicial de `wasma serve`.

Se reconcilia `EP-019` a `in-progress` junto con `INI-040`..`INI-043`, materializando los Work Items incrementales `WI-031`..`WI-037` bajo `ADR-020` sin eliminar ni romper las capacidades entregadas en `WI-028` y `WI-030`.
