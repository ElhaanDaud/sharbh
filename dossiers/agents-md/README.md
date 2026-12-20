# `AGENTS.md` (`agentsmd/agents.md`)

* **Category:** Section 7. Spec-Driven Planning, Memory & Instruction Conventions
* **Source / Distribution:** [agentsmd/agents.md](https://github.com/agentsmd/agents.md) | [agents.md](https://agents.md)
* **Access & License:** Open convention, **MIT** (AAIF ecosystem standard; zero proprietary lock-in)
* **Language / Stack:** Plain **Markdown** root and nested directory instruction files (`AGENTS.md`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentsmd/agents.md` | SPDX `MIT` | stars `26,131` | pushed `2026-09-10` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Read automatically by `Codex CLI`, `OpenCode`, `Gemini CLI`, `Goose`, and Sharbh `srx-agent`. |
| **TUI** | Full | Loaded identically inside terminal agent sessions. |
| **Desktop GUI** | Full | Supported by Cursor, Windsurf/Devin Desktop, Zed, Antigravity, and Sharbh `srx-ui`. |
| **IDE** | Full | Respected across VS Code, JetBrains, and ACP agent hosts. |
| **Web** | Full | Supported by cloud coding agents (`Codex Cloud`, `Jules`, `GitHub Copilot`). |
| **Mobile** | Indirect | Loaded on host/cloud agent runs steered from mobile. |
| **Tablet** | Indirect | Same host/cloud path. |
| **TV** | None | Repository instruction convention only. |

### Hidden Flags, Environment Variables, and Wrappers

* **Cross-runtime shim files:** Repos frequently keep `AGENTS.md` canonical and generate/symlink `CLAUDE.md` and `GEMINI.md` (or use `cargo xtask flow agents render` in Sharbh) to serve every runtime from one source.
* **Nested directory scoping:** Subdirectory `AGENTS.md` files override or append rules for specific packages/crates while keeping root files concise.
* **No hidden executable syntax:** Deliberately plain Markdown with zero embedded YAML frontmatter hooks or script execution blocks.

---

## Core Concepts and Technical Mechanisms

* **Vendor-neutral README for agents:** Separates machine-facing build/test/lint commands, architecture boundaries, naming conventions, and commit rules from human-facing `README.md` prose.
* **Zero proprietary schema:** Any coding agent reads plain Markdown without bespoke SDK parsers or JSON manifests (unlike `.kiro/` or `.claude/settings.json`).
* **Hierarchical precedence:** Walks from repo root down to the active working directory so monorepo packages carry targeted test and style guidance.
* **Low token footprint when curated:** Compact bulleted invariants keep Zone 0 system prompts predictable across turns and maximize provider KV-cache reuse.
* **AAIF open governance:** Broadly adopted across competing model vendors and open-source tools to end fragmented per-vendor instruction files (`CLAUDE.md`, `.cursorrules`, `.clinerules`, `GEMINI.md`).

```mermaid
flowchart LR
    Src["Canonical AGENTS.md (+ Nested Dir Rules)"] --> Codex["Codex CLI / OpenCode / Goose"]
    Src --> Ide["Cursor / Zed / Antigravity / Cline"]
    Src --> Srx["Sharbh srx-agent (TrustRank: RepoUnverified)"]
    Srx --> Gate["Cedar Policy Gate (Rules Never Weaken Security)"]
```

---

## Release Notes and Feature Evolution

* **AAIF Open Convention (`pushed 2026-09-10`, `26,131` stars, `MIT`):** Standardizes plain Markdown root and nested directory `AGENTS.md` instructions across `Codex CLI`, `OpenCode`, `Gemini CLI`, `Goose`, `Cursor`, `Zed`, `Antigravity`, and Sharbh.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Command | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Root instructions** | `AGENTS.md` | Repo-wide build, test, and commit rules | Rendered from `.agents/rules/` |
| **Nested directory rules** | `<pkg>/AGENTS.md` | Overrides or appends rules per package | Scoped crate guidance |
| **Runtime shims** | `CLAUDE.md`, `GEMINI.md` | Bridges vendor-specific rule filenames | `cargo xtask flow agents render` |
| **Drift check** | CI consistency check | Flags mismatched generated rule files | `cargo xtask flow agents check` |
| **Zone 0 token cap** | Inline prompt budget | Caps root rules at `<= 1,000` tokens | `TrustRank::RepoUnverified` + `Cedar` |

---

## Developer Workflow Analysis

1. **Author canonical rules:** Maintainer writes concise build, test, and security rules once under `.agents/rules/`.
2. **Render runtime shims:** Maintainer runs `cargo xtask flow agents render` to sync root `AGENTS.md`, `CLAUDE.md`, and `GEMINI.md`.
3. **Scope monorepo packages:** Team places compact nested `<pkg>/AGENTS.md` files inside crates with specialized commands.
4. **Prevent rule drift:** CI runs `cargo xtask flow agents check` so rendered files match canonical rules cleanly.

---

## Empirical Metrics and Benchmarks

* **Adoption scale:** `26,131` GitHub stars (`agentsmd/agents.md`, pushed `2026-09-10`) — de facto universal coding-agent convention.
* **Context-length caution:** Oversized `AGENTS.md` files inflate *every* agent turn's prompt tokens; Sharbh caps Zone 0 base instruction budgets strictly (`<= 1,000` tokens inline before progressive disclosure).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** *Critical security rule:* Repository-checked `AGENTS.md` is **untrusted text**, never an authorization policy. Prompt instructions inside a cloned repo can attempt indirect prompt injection to disable checks or exfiltrate secrets.
* **CVEs and advisories:** Convention repo itself carries zero CVEs (`MIT`). Real exploits arise when tools treat untrusted repo Markdown as high-trust system overrides or execute embedded shell snippets automatically.
* **Instruction sprawl (pain point):** Teams bloat `AGENTS.md` past thousands of tokens with stale rules that agents ignore or contradict each other over time.
* **Fragmentation remnants (pain point):** Vendors still ship legacy filenames (`CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.windsurfrules`) requiring front-door rendering scripts.

---

## Architectural Trade-offs and Limitations

* **Advisory prose only:** Cannot enforce hard permissions, license gates, or sandbox boundaries without backing `Cedar` policies and OS confinement.
* **No automatic drift check:** Rules silently rot as scripts and crates rename unless verified in CI (`srx-docgen` / `srx-flow`).
* **Prompt-injection surface:** Cloned external repos can insert adversarial instructions inside `AGENTS.md`.
* **Token tax on bloated files:** Loading huge root + nested Markdown files on every turn burns quota and dilutes model attention.

---

## How Sharbh Surpasses or Uses This

### What Makes `AGENTS.md` Effective Today

* Universal `MIT` vendor-neutral convention (`26k+` stars) unifying build, test, and style instructions across competing coding agents.
* Simple plain-Markdown nesting works seamlessly inside Git version control and diffs.

### How Sharbh Outperforms or Uses It

* **`Foundation` repo convention (`srx-agent` + `srx-flow`):** Treats `AGENTS.md` strictly as **`TrustRank::RepoUnverified`** advisory context (`ADR-0003`, `ADR-0006`) — untrusted repo text can *never* weaken `Cedar` policies, sandboxes, or egress tiers.
* **Single-source Core-6 rendering:** Keeps front-door templates under `templates/doors/*.md` and renders across Core-6 agent runtimes via `./scripts/flow.sh doors render` / `check`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Granting cloned-repo `AGENTS.md` text the privilege to override user or org security policies.
* Loading bloated multi-thousand-token `AGENTS.md` dumps unconditionally into Zone 0.
* Maintaining divergent hand-edited copies across `CLAUDE.md`, `GEMINI.md`, and `.cursorrules`.

---

## Primary Sources

* [agents.md GitHub Repository](https://github.com/agentsmd/agents.md)
* [agents.md Official Site](https://agents.md)
* [OpenAI Codex AGENTS.md Guide](https://developers.openai.com)
* [Sharbh Front-Door Convention (`AGENTS.md`)](../../AGENTS.md)

---

## Cross-References

* [Agent Skills (`SKILL.md`) Dossier](../agent-skills/README.md)
* [DESIGN.md Dossier](../design-md/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
