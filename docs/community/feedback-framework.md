# Developer Feedback Classification Framework & Adoption Metrics (`INI-028`)

Marco operativo para transformar evidencia del piloto externo (`AN-075`), del *Wasma Community Challenge* (`INI-027`) y de usuarios externos en decisiones priorizadas para `ROADMAP-003`, evitando crecimiento especulativo del backlog.

---

## 1. Taxonomía de fricciones (10 categorías)

| Código | Categoría | Ejemplo típico |
| :--- | :--- | :--- |
| `CAT-01` | **Installation friction** | Fallo de instalador `.msi`/`.pkg`/`.deb`/`.rpm`, PATH o permisos OS. |
| `CAT-02` | **Documentation friction** | Paso ambiguo, comando desactualizado o guía difícil de encontrar. |
| `CAT-03` | **Agent generation failures** | El agente inventa opcodes IR o desajusta nombres WIT `kebab-case`/`snake_case`. |
| `CAT-04` | **Semantic IR limitations** | Requisito legítimo bloqueado por ausencia de tipo u operación en IR v0.5. |
| `CAT-05` | **Compiler defects** | IR válida rechazada por el compilador o WASM inválido emitido. |
| `CAT-06` | **Runtime defects** | Error inesperado en Wasmtime, lifting de tipos o cuotas de fuel/memoria. |
| `CAT-07` | **Integration requirements** | Necesidad de SDK/bindings en Node.js, Python, Go o Java. |
| `CAT-08` | **Missing use cases** | Dominio recurrente que requiere ejemplo de referencia o patrón. |
| `CAT-09` | **Security concerns** | Brecha en políticas `HostPolicy`, límites o verificación de integridad. |
| `CAT-10` | **Performance requirements** | Latencia o throughput insuficiente en un escenario concreto medido. |

## 2. Registro obligatorio por hallazgo

Todo hallazgo debe registrarse con evidencia verificable (sin PII en Git):

```yaml
id: FB-001
source: challenge | pilot-AN-075 | github-issue
participant_anon_id: P-001
wasma_version: "0.1.0"
os: "windows-x64 | macos-arm64 | linux-x64"
category: CAT-03
severity: blocker | high | medium | low
frequency: 1
reproducible_command: "wasma verify ..."
observed_output: "..."
proposed_action: "Crear WI candidato | Actualizar docs | Diferir con justificación"
```

## 3. Reglas de priorización hacia `ROADMAP-003`

1. **Bloqueadores de instalación o seguridad (`blocker`):** promoción inmediata a Work Item P0.
2. **Fricciones recurrentes (`frequency >= 2` o `severity: high`):** candidatas a Work Item en el siguiente milestone.
3. **Solicitudes aisladas sin caso de uso reproducible:** se registran en el inventario pero **no** generan Work Items especulativos.
4. **Honestidad estadística:** todo reporte de adopción debe publicar numerador, denominador, criterio de inclusión y versión exacta evaluada; muestras pequeñas nunca se extrapolan como estadística poblacional.
