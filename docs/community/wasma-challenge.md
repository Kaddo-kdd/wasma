# Wasma Community Challenge — From Spec to WASM (`INI-027`)

Reto abierto de **5 días** para que desarrolladores externos construyan, verifiquen, prueben y ejecuten su propio componente WebAssembly a partir de una especificación funcional usando **Wasma** y cualquier agente de IA de su elección.

> *From spec to wasm.* · **Build with AI. Verify with contracts. Run without AI.**

---

## Objetivo

Validar con casos reales construidos por terceros:
- Facilidad de instalación y onboarding en Linux, macOS y Windows.
- Claridad de la documentación, el *Agent Context Pack* y la *Wasma Agent Skill* (`skills/wasma/`).
- Autonomía real de distintos agentes (Claude Code, Codex, OpenCode, Antigravity u otros) con `wasma verify`, `build`, `test`, `inspect`, `profile` y `run`.
- Fricciones y brechas reales que orientarán `ROADMAP-003`.

## Recorrido del participante (11 pasos · 5 días)

| Día | Pasos | Entregable verificable |
| :--- | :--- | :--- |
| **Día 1 — Instalación y especificación** | 1. Instalar `wasma` desde [wasma.org/docs/installation](https://wasma.org/docs/installation/).<br>2. Redactar `specification.md` propia (reglas de negocio: precios, elegibilidad, tarifas, comisiones, scoring o validaciones). | `wasma --version` + `specification.md` con casos límite explícitos. |
| **Día 2 — Generación con agente IA** | 3. Cargar [`skills/wasma/SKILL.md`](../../skills/wasma/SKILL.md) en tu agente preferido.<br>4. Generar `specification.json` (IR v0.5), `contract.wit` y `suite.yaml`. | Artefactos declarativos iniciales sin inventar opcodes. |
| **Día 3 — Verificación y compilación** | 5. Ejecutar `wasma verify specification.json` y corregir diagnósticos.<br>6. Compilar con `wasma build specification.json -o component.wasm`. | `verify` exit `0` + `.wasm` + SHA-256. |
| **Día 4 — Pruebas, inspección y fuel** | 7. Ejecutar `wasma test --suite suite.yaml --component component.wasm`.<br>8. Inspeccionar con `wasma --format json inspect component.wasm`.<br>9. Invocar con `wasma run --fuel <N> --args-json '{...}'`.<br>10. Perfilar fuel con `wasma profile --component component.wasm --suite suite.yaml`. | 100% casos YAML en verde + reporte de inspección + perfil de fuel. |
| **Día 5 — Entrega y reporte de fricciones** | 11. Compartir repositorio/PR con artefactos + reporte honesto de fricciones encontradas (instalación, docs, agente, IR, CLI). | Entrega reproducible + formulario de fricciones (anónimo, cero PII en Git). |

## Reglas de evaluación reproducible

Una entrega se considera válida cuando un evaluador puede reproducirla desde un entorno limpio con:

```bash
wasma verify specification.json
wasma build specification.json --output ./out.wasm
wasma test --suite suite.yaml --component ./out.wasm
wasma inspect ./out.wasm
wasma profile --component ./out.wasm --suite suite.yaml
```

- **No debilitar pruebas:** los casos de `suite.yaml` deben corresponder fielmente a `specification.md` (incluyendo casos negativos y límites `i32`).
- **Independencia en runtime:** el `.wasm` resultante debe ejecutarse sin acceso a red ni credenciales de LLM.
- **Privacidad:** no incluir datos personales (PII) en el repositorio ni en las entregas; los reportes agregados usan identificadores anónimos (`PARTICIPANT-001`, etc.).
