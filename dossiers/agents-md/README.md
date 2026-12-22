# `AGENTS.md` (`agentsmd/agents.md`)

* **Category:** Section 7. Spec-Driven Planning, Memory & Instruction Conventions
* **Source / Distribution:** [agentsmd/agents.md](https://github.com/agentsmd/agents.md) | [agents.md](https://agents.md)
* **Access & License:** Open convention, **MIT** (AAIF ecosystem standard; zero proprietary lock-in)
* **Language / Stack:** Plain **Markdown** root and nested directory instruction files (`AGENTS.md`)
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentsmd/agents.md` | SPDX `MIT` | stars `26,152` | pushed `2026-09-10` | verified `2026-12-21` (`github-api`)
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
* **Single-source runtime rendering:** Keeps `.agents/rules/` canonical and generates `CLAUDE.md` and `GEMINI.md` via `cargo xtask flow agents render` to prevent silent rule drift.
* **Drift verification in CI:** Detects hand-edited or stale generated shim files automatically with `cargo xtask flow agents check`.
* **No executable frontmatter:** Stays deliberately plain Markdown with zero embedded YAML hooks or script-execution blocks to minimize implicit execution risks.
* **Strict trust downgrade (`TrustRank::RepoUnverified`):** Treats cloned-repository `AGENTS.md` strictly as advisory prose that can never weaken `Cedar` policies, sandboxes, or egress tiers.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Universal `MIT` vendor-neutral convention (`26,131` stars) supported across major CLIs, IDEs, and web agents. | Advisory prose only — cannot enforce permissions, license gates, or OS sandboxes alone. |
| Plain Markdown with zero proprietary SDK schema; diffs and nests cleanly inside Git monorepos. | Cloned-repo `AGENTS.md` acts as an indirect prompt-injection vector if treated as trusted policy. |
| Hierarchical root-to-package scoping keeps build/test guidance concise and boosts KV-cache reuse. | Teams bloat files past thousands of tokens with stale rules that burn quota on every turn. |
| Zero hidden script-execution blocks; works uniformly across local and cloud coding agents. | Legacy filenames (`CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.windsurfrules`) still require rendering shims. |

| Opportunities | Threats |
| :--- | :--- |
| Render all Core-6 runtime front doors cleanly from one canonical `.agents/rules/` source. | Treating untrusted repo Markdown as high-trust overrides lets attackers weaken safety gates. |
| Cap inline Zone 0 budget (`<= 1,000` tokens) and push long procedures into lazy `SKILL.md` bundles. | Silent rot occurs when scripts or crates rename without CI drift checks (`agents check`). |
| Classify every repo `AGENTS.md` strictly as `TrustRank::RepoUnverified` under `Cedar`. | Conflicting nested instructions dilute model attention and waste per-turn tokens. |
| Pair concise Markdown rules with deterministic `cargo xtask` checks that enforce invariants mechanically. | Vendor-specific config formats (`.kiro/`, `.claude/settings.json`) try to recapture lock-in. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Keep `AGENTS.md` as Sharbh's `Foundation` repo convention rendered across Core-6 runtimes via `cargo xtask flow agents render`.
* **WO (Weaknesses + Opportunities):** Enforce Zone 0 token caps (`<= 1,000` tok) and CI drift gates (`agents check`) backed by mechanical `Cedar` policies.
* **ST (Strengths + Threats):** Keep rules strictly plain non-executable Markdown classified as `TrustRank::RepoUnverified` so cloned repos cannot weaken security.
* **WT (Weaknesses + Threats):** Never maintain divergent hand-edited copies across `CLAUDE.md`/`GEMINI.md`/`.cursorrules` or execute embedded snippets automatically.

## Competitive Positioning and TCO

| Dimension | `AGENTS.md` (`MIT`) | Direct Rivals (`.cursorrules` / `.kiro/` / `CLAUDE.md`) | Sharbh (`.agents/` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `MIT` open convention; \$0 license with zero tooling lock-in. | Vendor-specific rule files duplicate upkeep across tools. | Single canonical `.agents/rules/` rendered free to Core-6 runtimes. |
| **Idle Footprint** | Inline token tax scales with file length; Sharbh caps Zone 0 `<= 1,000` tok. | Bloated rule dumps multiply token cost on every turn. | Hard Zone 0 budget (`<= 1,000` tok) + lazy `SKILL.md` stubs. |
| **Offline / Air-Gap** | 100% offline plain Markdown checked into Git. | Same plain text; proprietary schemas tie to vendor IDEs. | 100% offline local rendering and CI drift verification. |
| **Extensibility** | Root + nested `<pkg>/AGENTS.md` overrides; zero executable blocks. | `.kiro/` adds proprietary specs/hooks; `.claude/` adds JSON. | Pairs plain `AGENTS.md` with `SKILL.md`, `hooks.yaml`, and `Cedar`. |
| **Governance / License** | `MIT` (`agentsmd/agents.md`, `26,131` stars; AAIF standard). | Proprietary or single-vendor conventions. | `MIT` core repo with zero vendor lock-in. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Polyglot Team Lead** | Write build, test, and commit rules once and share them across every developer's agent. | Vendors keep reading `CLAUDE.md`, `GEMINI.md`, and `.cursorrules` separately. | Low: plain Markdown transfers cleanly with zero migration tool. | One-command `cargo xtask flow agents render` / `check` across Core-6. |
| **Security Engineer** | Accept contributor PRs without cloned-repo instructions disabling policy gates. | Naive agents let `AGENTS.md` override system security rules silently. | Low: classify repo files cleanly without changing repo format. | Strict `TrustRank::RepoUnverified` floor enforced by `Cedar` policies. |
| **Token-Budget Operator** | Keep base system prompts small so local and cloud models stay sharp and affordable. | Teams append stale prose until `AGENTS.md` costs thousands of tokens/turn. | Low: split procedures into lazy `SKILL.md` directories cleanly. | Zone 0 `<= 1,000` token cap + automated CI check for stale drift. |

## STRIDE Threat Model

| Threat Category | Attack Vector in `AGENTS.md` | Current Mitigation (Open Spec) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Cloned repo places malicious nested `AGENTS.md` impersonating global rules. | Hierarchical directory scoping only; no trust tags. | Tag repo rules `TrustRank::RepoUnverified` below `UserGlobal` `Cedar` floor. |
| **Tampering** | Indirect prompt injection inside repo `AGENTS.md` tries to skip tests or weaken security. | Plain Markdown excludes executable hook syntax. | Never grant `AGENTS.md` authority over `Cedar`, sandbox, or egress tiers. |
| **Repudiation** | Divergent hand-edited shim files cause different agents to follow different rules. | None inside convention itself; relies on repo discipline. | CI `cargo xtask flow agents check` blocks unrendered drift on every commit. |
| **Information Disclosure** | Adversarial instruction in `AGENTS.md` asks agent to print `.env` or secrets. | Plain text convention only; relies on host policy engine. | Host `Cedar` + `ByoProxyInjected` deny secret reads/egress regardless of prompt. |
| **Denial of Service** | Massive multi-thousand-token `AGENTS.md` drains context and quota every turn. | Recommends keeping files concise manually. | Enforce Zone 0 `<= 1,000` token cap with overflow warnings in `srx-agent`. |
| **Elevation of Privilege** | Tool automatically executes shell snippets embedded inside Markdown code fences. | Convention forbids hidden executable syntax by design. | Treat all Markdown code blocks strictly as inert text data. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cloned repo injects malicious rule text** | High | High | Agent attempts unsafe command or secret exfiltration. | `Cedar` policy denial on `RepoUnverified`-triggered action. | Ignore unsafe instruction; keep `UserGlobal` security floor immutable. |
| **File bloats past thousands of tokens** | Medium | High | High API cost, slow turns, and diluted model focus. | Zone 0 token meter exceeds `1,000` token budget. | Trim stale rules and move long playbooks into lazy `SKILL.md` files. |
| **Shims drift (`CLAUDE.md` vs. `GEMINI.md`)** | Medium | High | Different agents run contradictory commands/rules. | `cargo xtask flow agents check` CI failure. | Edit `.agents/rules/` only and run `cargo xtask flow agents render`. |
| **Prose rule assumed to enforce hard security** | High | Medium | Contributor skips test/license gate when LLM forgets prose. | Failed CI check or PR review discovery. | Compile hard invariants into `Cedar` policies and `cargo xtask` hooks. |
| **Contradictory nested `<pkg>/AGENTS.md`** | Low | Medium | Agent oscillates between root and crate build flags. | Duplicate/conflicting command output during task run. | Deduplicate shared rules to root; keep crate files strictly delta-only. |
| **Auto-run of fenced shell snippet in docs** | Critical | Low | Arbitrary host execution when opening untrusted repo. | Static review / sandbox policy deny alert. | Never execute Markdown code blocks automatically without explicit consent. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot engineering leads, platform teams, and AI tool vendors who need one repo-level instruction file across multiple coding agents. |
| **Positioning & Messaging** | Positions `AGENTS.md` as a vendor-neutral `README.md` for coding agents that stops fragmented `CLAUDE.md`, `GEMINI.md`, and `.cursorrules` files. |
| **Distribution & Acquisition Channels** | Expands through AAIF ecosystem adoption, vendor docs (`Codex CLI`, `OpenCode`, `Gemini CLI`, `Goose`, `Cursor`, `Zed`), and `26,152` GitHub stars. |
| **Pricing, Packaging & Monetization** | Operates as a `$0` `MIT` open convention (`agentsmd/agents.md`) with zero commercial SaaS, paid tiers, or proprietary schema fees. |
| **Sales Motion & Adoption Loop** | Zero-friction repo adoption: commit a plain Markdown root or nested `<pkg>/AGENTS.md` file and every compliant agent loads it automatically. |
| **Ecosystem, Partnerships & Moats** | Network-effect moat backed by rival IDE and CLI vendors under `MIT`, reinforced by plain-text Git diffs and zero executable syntax. |
| **Retention, Expansion & Risks** | Instruction files bloat past `1,000` tokens, shims drift across vendor filenames, and untrusted repo text creates indirect prompt-injection risk. |

### Sharbh Counter-GTM Playbook

* Adopt `AGENTS.md` as a `Foundation` repo standard, credit AAIF conventions, and wrap intake behind `srx-agent` trust classification (`ADR-0003`, `ADR-0006`).
* Render Core-6 runtime shims from `.agents/rules/` via `cargo xtask flow agents render` and verify zero drift in CI with `cargo xtask flow agents check`.
* Keep `AGENTS.md` wrapped as advisory `TrustRank::RepoUnverified` prose under `Cedar` rather than fork the format, so Sharbh preserves cross-tool compatibility.

---

## How Sharbh Surpasses or Uses This

### What Makes `AGENTS.md` Effective Today

* Universal `MIT` vendor-neutral convention (`26k+` stars) unifying build, test, and style instructions across competing coding agents.
* Simple plain-Markdown nesting works directly inside Git version control and diffs.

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
