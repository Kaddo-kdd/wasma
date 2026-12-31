# Wasma Agent Skill & Context Pack Compatibility Matrix

| Skill / Context Pack Version | Supported `wasma` CLI | Required CLI Capabilities | Semantic IR | Status |
| :--- | :--- | :--- | :--- | :--- |
| **`0.1.0`** | `0.1.0+` (post-`INI-014`/`INI-015`, `v0.3.0` target) | `verify`, `build`, `test`, `inspect`, `run --fuel --args-json`, `publish`, `--format json` | `0.5` (stable), `0.6` (`--experimental`) | Current |

## Supported Agents (Provider-Agnostic)

This skill relies exclusively on standard Markdown instructions, JSON references, and local terminal access to `wasma`. It requires **no MCP server** and **no vendor-specific LLM SDK**:

- **Claude Code** — Copy `skills/wasma/` into `.claude/skills/wasma/` or reference `skills/wasma/SKILL.md`.
- **Codex** — Reference `skills/wasma/SKILL.md` in project instructions (`AGENTS.md`) or skills directory.
- **OpenCode** — Load `skills/wasma/SKILL.md` and `skills/wasma/context/` as project skill/context.
- **Antigravity** — Load `skills/wasma/SKILL.md` as a workspace or global skill.
