# Wasma Agent Skill & Context Pack Compatibility Matrix

| Skill / Context Pack Version | Supported `wasma` CLI | Required CLI Capabilities | Semantic IR | Status |
| :--- | :--- | :--- | :--- | :--- |
| **`0.3.0`** | `0.5.3+` | `init`, `verify`, `build` (with WASI HTTP/CLI adapter composition), `test`, `inspect`, `profile`, `run`, `exec`, `serve` (`function` + `wasi-http`), `publish`, `--format json` | **`0.5`–`1.0` (all stable, ADR-010/016/019)** | Current |
| **`0.2.0`** | `0.5.0+` | `init`, `verify`, `build`, `test`, `inspect`, `profile`, `run`, `exec`, `serve`, `publish`, `--format json` | **`0.5`–`1.0` (all stable, ADR-010/016/019)** | Supported |
| **`0.1.0`** | `0.3.0+` | `verify`, `build`, `test`, `inspect`, `profile`, `run --fuel --args-json`, `publish`, `--format json` | `0.5` & `0.6` (stable, ADR-010); `0.7` & `0.8` (`--experimental`, ADR-011/012) | Legacy |

## Supported Agents (Provider-Agnostic)

This skill relies exclusively on standard Markdown instructions, JSON references, and local terminal access to `wasma`. It requires **no MCP server** and **no vendor-specific LLM SDK**:

- **Claude Code** — Copy `skills/wasma/` into `.claude/skills/wasma/` or reference `skills/wasma/SKILL.md`.
- **Codex** — Reference `skills/wasma/SKILL.md` in project instructions (`AGENTS.md`) or skills directory.
- **OpenCode** — Load `skills/wasma/SKILL.md` and `skills/wasma/context/` as project skill/context.
- **Antigravity** — Load `skills/wasma/SKILL.md` as a workspace or global skill.
