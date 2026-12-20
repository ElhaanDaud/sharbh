# Skill Catalogs and Domain Guideline Packs

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Access & License:** Mixed `MIT`, `Apache-2.0`, per-skill terms, and unverified catalog entries
* **Language / Stack:** Markdown `SKILL.md` packs, Python, Go, JavaScript, and MCP tool wrappers
* **Sharbh Verdict:** **Interop**
* **Scope:** 9 external skill catalogs and language guideline repositories

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Installer scripts and `google/agents-cli` run from shell terminals. |
| **TUI** | None | Catalogs provide static files or CLI flags rather than terminal dashboards. |
| **Desktop GUI** | None | No entry ships a native desktop workspace. |
| **IDE** | Partial | Skills install into Claude Code, Codex, Cursor, Copilot, Windsurf, or Gemini CLI. |
| **Web** | None | Catalogs distribute via Git repos, registries, or local folders. |
| **Mobile** | None | No entry ships a native iOS or Android client. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

---

## Core Concepts and Technical Mechanisms

This group covers nine optional skill catalogs, language rule packs, and specialized tool adapters. Sharbh does not copy these catalogs into its core runtime. Users may load audited packs selectively as optional `Interop` inputs.

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Claude Code Templates** | `davila7/claude-code-templates` | Unverified (not in harvest) | Markdown, JSON | Installs ready-made agents, commands, hooks, MCP configs, and project settings. | `awesome-ade.md` |
| **Claude Skills** | `alirezarezvani/claude-skills` | `MIT` | Python, Markdown | Packages 410+ skills, 120+ agent roles, scripts, and references for multiple CLIs. | `topic-ai-coding-agent.json` (31,448 stars) |
| **Anthropic Skills** | `anthropics/skills` | Varies per skill | Markdown | Distributes official Agent Skills, such as `frontend-design` rules against generic UI. | `awesome-ai-design.md`, `awesome-claude-code.md` |
| **BeautifulRust** | `morganlinton/beautifulrust` | `MIT` | Python, Rust, Markdown | Supplies skills for idiomatic Rust code, review, and port work with a tested Clippy config. | `topic-coding-agent.json` (2,364 stars) |
| **Go Modern Guidelines** | `jetbrains/go-modern-guidelines` | `Apache-2.0` | Go, Markdown | Teaches coding agents current Go idioms, standard library patterns, and language updates. | `topic-coding-agent.json` (4,051 stars) |
| **Superpowers ZH** | `jnmetacode/superpowers-zh` | `MIT` | JavaScript, Markdown | Localizes the Superpowers skill pack into Chinese and adds four original skills for 26 tools. | `topic-agentic-coding.json` (8,753 stars) |
| **DipoleML Catalog** | `dipoleml/dipoleml-catalog` | Unverified (`NOASSERTION`) | Markdown, JSON | Curates MCP servers, skills, and plugins for Raven Chat App and DCode Agentic Harness. | `topic-ade.json` |
| **FFmpeg Skill** | `kajisho5/ffmpeg-skill` | `MIT` | Python, FFmpeg, MCP | Exposes 41 local FFmpeg tools over MCP for cuts, captions, loudness, and platform exports. | `topic-coding-agent.json` (17,964 stars) |
| **Google Agents CLI** | `google/agents-cli` | `Apache-2.0` | Python | Supplies CLI commands and skills to build, test, and deploy agents on Google Cloud. | `topic-coding-agent.json` (6,615 stars) |

---

## Architectural Trade-offs and Limitations

* **Supply-chain exposure:** Community skill repos bundle executable shell and Python scripts alongside Markdown prompts. Unaudited installs widen the local attack surface.
* **License heterogeneity:** Repositories such as `anthropics/skills` vary licenses per folder. Automated bulk imports risk disallowed terms in a project.
* **Context bloat:** Bulk loads of generic role prompts waste tokens and degrade tool-selection precision.
* **Static drift:** Language rules and cloud CLI flags go stale without continuous compiler or test checks against target toolchains.

---

## How Sharbh Surpasses or Uses This

### What Makes These Catalogs Effective Today

* **Focused domain knowledge:** Packs like BeautifulRust, Go Modern Guidelines, and FFmpeg Skill encode concrete idioms and machine-readable contracts.
* **Low adoption barrier:** Standard `SKILL.md` directories transfer across many coding CLIs with minimal setup.

### How Sharbh Outperforms or Uses Them as Interop

* **Policy-gated `SKILL.md` loader:** `srx-skill` imports external catalogs strictly as optional, read-only `Interop` packs with hash pinning and license checks.
* **Progressive disclosure:** Sharbh activates only relevant language or media skills per task instead of full-catalog prompt loads.
* **Deterministic tool contracts:** For Rust and Go rules, Sharbh pairs optional guidance with real `clippy`, `go vet`, and LSP diagnostics.
* **Sandboxed helper execution:** Scripts from catalogs such as `ffmpeg-skill` run under `Cedar` policy and OS isolation with explicit egress limits.

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero unpinned auto-execution of scripts inside community skill repositories.
* Zero bulk bundling of third-party catalogs inside the Sharbh core binary or `MIT` source tree.
* Zero mixed-license contamination from repositories with per-file or unverified licenses.
* Zero token waste from unconditional injection of hundreds of unrelated persona files.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7)
* [Agent Skills Dossier](../agent-skills/README.md)
* [AGENTS.md Dossier](../agents-md/README.md)
* [Superpowers Dossier](../superpowers/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
