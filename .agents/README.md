# Canonical Agent Instructions (`.agents/`)

This directory holds the single source of truth for all Sharbh agent rules, command doors, skills, and hook configs.

Do not edit generated files under `AGENTS.md`, `.claude/`, `.gemini/`, `.opencode/`, `.cursor/`, or `.codex/` by hand.

## Canonical Sources

| Path | Role |
| :--- | :--- |
| [rules/sharbh.md](./rules/sharbh.md) | Canonical workspace rules, license allowlist, ASD-STE100 standard, and Git workflow. |
| [doors/](./doors/) | Nine front-door command templates (`start`, `fix`, `land`, `promote`, `triage`, `review`, `report`, `scout`, `ship`). |
| [skills/](./skills/) | Hand-authored skills (`worktree-commit/`, `research/`, `design-refresh/`) and generated door skills. |
| [hooks.json](./hooks.json) | Canonical Antigravity `PreToolUse` hook config (best-effort UX hygiene). |

All eight front-doors invoke parallel cold EGM Goldfish subagents (`egm-*`, compiled by `egm-synthesizer`) with zero prior reasoning shared. Deterministic `Bucket D` checks govern heuristic `Bucket N` findings (max disposition `Hold`). Offline `AirgapLocal` runs log `AvailabilityHold` explicitly.

## Projected Runtime Files

Run `cargo xtask flow agents render` (alias: `cargo xtask flow doors render`) to project changes across all Core 6 runtimes:

* **Rules:** `AGENTS.md`, `GEMINI.md`, `.claude/rules/sharbh.md`, `.cursor/rules/sharbh.mdc`.
* **Skills:** `.claude/skills/<skill>/SKILL.md` (mirrored from hand-authored `.agents/skills/`).
* **Doors:** `.agents/skills/<door>/SKILL.md`, `.agents/skills/<door>/agents/openai.yaml`, `.claude/commands/<door>.md`, `.gemini/commands/<door>.toml`, `.opencode/commands/<door>.md`, `.cursor/commands/<door>.md`.
* **Hooks:** `.claude/settings.json`, `.gemini/settings.json`, `.codex/hooks.json`, `.cursor/hooks.json`.

## Verification

Run `cargo xtask flow agents check` to verify zero drift, zero orphans, size caps, and ASD-STE100 rules.
Both `.githooks/pre-commit` and `.github/workflows/docs.yml` run this check automatically.
