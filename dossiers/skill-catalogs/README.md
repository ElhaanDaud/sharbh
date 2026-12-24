# Skill Catalogs and Domain Guideline Packs

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Access & License:** Mixed `MIT`, `Apache-2.0`, per-skill terms, and unverified catalog entries
* **Language / Stack:** Markdown `SKILL.md` packs, Python, Go, JavaScript, and `MCP` tool wrappers
* **Sharbh Verdict:** **Interop**
* **Source / Distribution:** [anthropics/skills](https://github.com/anthropics/skills) | [google/agents-cli](https://github.com/google/agents-cli) | [davila7/claude-code-templates](https://github.com/davila7/claude-code-templates) | [jetbrains/go-modern-guidelines](https://github.com/jetbrains/go-modern-guidelines)
* **Scope:** 9 external skill catalogs and language guideline repositories
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/skills` | stars `210,401` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Installer scripts and `google/agents-cli` run from shell terminals. |
| **TUI** | None | Catalogs provide static files or CLI flags rather than terminal dashboards. |
| **Desktop GUI** | None | No entry ships a native desktop workspace. |
| **IDE** | Partial | Skills install into `Claude Code`, `Codex`, `Cursor`, `Copilot`, `Windsurf`, or `Gemini CLI`. |
| **Web** | None | Catalogs distribute via Git repos, registries, or local folders. |
| **Mobile** | None | No entry ships a native iOS or Android client. |
| **Tablet** | None | No entry ships an iPadOS or Android tablet layout. |
| **TV** | None | No entry ships a 10-foot monitor interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Progressive-disclosure `SKILL.md` format:** Loads tiny YAML frontmatter stubs upfront and reads full Markdown instructions only when triggered, saving system-prompt tokens.
* **Language idiom packs:** Official and community guides (`jetbrains/go-modern-guidelines`, `morganlinton/beautifulrust`) encode current compiler/std idioms directly for coding agents.
* **Template installers:** `google/agents-cli` and `claude-code-templates` copy skill folders into vendor-specific directories (`.claude/skills`, `.agents/skills`).
* **Per-skill license variance:** Individual skills inside large community catalogs sometimes mix `MIT`, `Apache-2.0`, `CC-BY`, or unstated terms.

---

## Core Concepts and Technical Mechanisms

This cluster covers nine optional external `SKILL.md` catalogs, language rule packs, and specialized tool wrappers that users load selectively as audited `Interop` inputs rather than bundling into Sharbh core.

* **Lazy frontmatter stubs:** Keeps idle system prompts tiny by indexing `name` + `description` metadata before loading full `SKILL.md` bodies on match.
* **Domain idiom encoding:** `beautifulrust` (`MIT`, `2,364` stars) and `go-modern-guidelines` (`Apache-2.0`, `4,051` stars) teach agents tested `Clippy` and modern `Go` idioms.
* **Massive multi-CLI catalogs:** `alirezarezvani/claude-skills` (`MIT`, `31,448` stars) packages `410+` skills and `120+` agent roles across multiple coding CLIs.
* **Vendor official packs:** `anthropics/skills` ships official skills (such as `frontend-design`) while `google/agents-cli` (`Apache-2.0`, `6,615` stars) targets Google Cloud agent deployment.
* **Localized skill packs:** `superpowers-zh` (`MIT`, `8,753` stars) translates `Superpowers` into Chinese and adds 4 original skills for 26 tools.
* **Tool-wrapping `MCP` skills:** `kajisho5/ffmpeg-skill` (`MIT`, `17,964` stars) exposes 41 local `FFmpeg` tools over `MCP` for cuts, captions, and loudness.
* **Template/hook bundles:** `davila7/claude-code-templates` installs pre-built commands, hooks, `MCP` configs, and settings.
* **Unverified license risk:** `davila7/claude-code-templates`, `dipoleml/dipoleml-catalog` (`NOASSERTION`), and per-folder `anthropics/skills` require per-file license review before reuse.
* **Executable script hazard:** Helper `Python`/`JS`/shell scripts inside community skill packs run arbitrary code unless isolated by `srx-sandbox` and `Cedar`.
* **Cryptographic provenance gap:** Git-cloned skill folders lack `sigstore` attestations, requiring hash pinning inside `srx-skill`.

```mermaid
flowchart LR
    Cat["External Skill Catalogs (9 Repos)"] --> Stub["Frontmatter Stub (Name + Description)"]
    Stub --> Match{"Task Trigger Match"}
    Match -- "Active" --> Full["Load Full SKILL.md + Helpers"]
    Full --> Gate["Sharbh TrustRank + Policy Gate"]
    Gate --> Agent["srx-agent / External CLI"]
```

| Tool | Repository | License | Stack | Distinct Mechanism | Sources |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Claude Code Templates** | `davila7/claude-code-templates` | Unverified (not in harvest) | Markdown, JSON | Installs ready-made agents, commands, hooks, `MCP` configs, and project settings. | `awesome-ade.md` |
| **Claude Skills** | `alirezarezvani/claude-skills` | `MIT` | Python, Markdown | Packages 410+ skills, 120+ agent roles, scripts, and references for multiple CLIs. | `topic-ai-coding-agent.json` (31,448 stars) |
| **Anthropic Skills** | `anthropics/skills` | Varies per skill | Markdown | Distributes official Agent Skills, such as `frontend-design` rules against generic UI. | `awesome-ai-design.md`, `awesome-claude-code.md` |
| **BeautifulRust** | `morganlinton/beautifulrust` | `MIT` | Python, Rust, Markdown | Supplies skills for idiomatic Rust code, review, and port work with a tested Clippy config. | `topic-coding-agent.json` (2,364 stars) |
| **Go Modern Guidelines** | `jetbrains/go-modern-guidelines` | `Apache-2.0` | Go, Markdown | Teaches coding agents current Go idioms, standard library patterns, and language updates. | `topic-coding-agent.json` (4,051 stars) |
| **Superpowers ZH** | `jnmetacode/superpowers-zh` | `MIT` | JavaScript, Markdown | Localizes the Superpowers skill pack into Chinese and adds four original skills for 26 tools. | `topic-agentic-coding.json` (8,753 stars) |
| **DipoleML Catalog** | `dipoleml/dipoleml-catalog` | Unverified (`NOASSERTION`) | Markdown, JSON | Curates `MCP` servers, skills, and plugins for Raven Chat App and DCode Agentic Harness. | `topic-ade.json` |
| **FFmpeg Skill** | `kajisho5/ffmpeg-skill` | `MIT` | Python, FFmpeg, `MCP` | Exposes 41 local FFmpeg tools over `MCP` for cuts, captions, loudness, and platform exports. | `topic-coding-agent.json` (17,964 stars) |
| **Google Agents CLI** | `google/agents-cli` | `Apache-2.0` | Python | Supplies CLI commands and skills to build, test, and deploy agents on Google Cloud. | `topic-coding-agent.json` (6,615 stars) |

---

## Release Notes and Feature Evolution

* **Verified snapshot (`2026-12-20`, `manual`):** Umbrella spanning 9 external `SKILL.md` / guideline repositories (`MIT`/`Apache-2.0` plus mixed per-skill terms).
* **Cross-CLI convergence:** Standard `SKILL.md` frontmatter lets identical rule packs load across `.agents/skills/` and the Core 6 coding CLIs.
* **Sharbh intake status (verified `2026-12-20`):** Optional read-only **`Interop`** packs loaded via hash-pinned `srx-skill`; zero bulk bundling into Sharbh core.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `SKILL.md` frontmatter | Trigger stub | Lazy `50–100`-token discovery header | Indexed by `srx-skill` |
| `.agents/skills/` | Canonical dir | Repo-local audited skills | Rendered by `flow agents` |
| Helper scripts (`.py`/`.sh`) | Executable | Bundled automation in skill dirs | Isolated in `srx-sandbox` |
| Hash pin + license check | Loader gate | Verifies digest & allowlist pre-load | Enforced by `srx-skill` |
| `clippy` / `go vet` | Deterministic | Real compiler/linter checks | Paired with prose guides |

---

## Developer Workflow Analysis

1. **Selective opt-in import:** Developer picks one audited skill (e.g., `beautifulrust` or `go-modern-guidelines`); `srx-skill` checks its license and pins the commit hash.
2. **Progressive-disclosure activation:** Only matching frontmatter stubs stay in idle context; the full `SKILL.md` loads strictly when the task matches.
3. **Sandboxed helper execution:** Bundled scripts (such as `ffmpeg-skill`) execute under `Cedar` policy, OS isolation, and explicit egress caps, paired with deterministic linters.

---

## Empirical Metrics and Benchmarks

* **Context-window savings:** Loading frontmatter stubs upfront avoids dumping full catalogs into every turn (`Unmeasured` exact token ratio inside Sharbh CI).
* **Skill-adherence variance:** Natural-language Markdown guidelines improve style consistency but cannot match deterministic compiler/linter gates (`Unmeasured`).
* **Catalog drift:** Community packs frequently lag language/toolchain releases without automated CI checks.

---

## Security Posture, CVEs, and User Pain Points

* **Prompt-injection via third-party skills:** Imported `SKILL.md` files and bundled helper scripts execute inside agent context with elevated persuasion if not tagged lower `TrustRank`.
* **Hidden shell/Python helpers:** Executable scripts inside skill folders run arbitrary host commands unless gated by `srx-sandbox` and `Cedar` policies.
* **Mixed per-skill licensing:** Reusing arbitrary catalog entries blindly risks pulling non-allowlisted licenses into `MIT` repositories.
* **No cryptographic signing:** Git-cloned skill folders commonly lack `sigstore` provenance attestations.
* **CVE status:** `Undisclosed` across catalog snapshots; treat unpinned remote skill updates as untrusted supply-chain input.

---

## SWOT Analysis

* **Strengths:** Portable `SKILL.md` format; deep domain idioms (`beautifulrust`, `go-modern-guidelines`, `ffmpeg-skill`); low adoption barrier across CLIs.
* **Weaknesses:** Unverified per-skill licenses; hidden Python/shell helper scripts; no `sigstore` signing; prose drifts behind toolchain releases.
* **Opportunities:** Combine progressive-disclosure `srx-skill` loading with `sigstore-rs` verification and deterministic `clippy`/`go vet`/`LSP` checks.
* **Threats:** Malicious PRs inside huge community catalogs inject prompt instructions or trojanized helper scripts.

### Strategic Takeaways

* Never bulk-import community skill catalogs into Sharbh's `Apache-2.0` core or auto-execute bundled helper scripts.
* Enforce hash pinning, license checks, lower `TrustRank` tagging, and `srx-sandbox` isolation on every imported skill pack.

---

## Competitive Positioning and TCO

| Dimension | `Skill Catalogs` (`9` external repos) | Raw System Prompt Dumps | `srx-skill` + Deterministic Linters | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Mixed `MIT`/`Apache-2.0`/unstated | `$0` (high token burn) | `MIT` (`$0` local) | Core strictly `MIT` |
| **Token Overhead** | Low if lazy; huge if bulk-loaded | Very high every turn | `50–100`-token lazy stubs | `<1k` minimal prompt |
| **Execution Safety** | Unsandboxed scripts if raw | Prose only | `srx-sandbox` + `Cedar` | Fail-closed helpers |
| **Verification Strength** | Advisory Markdown prose | Advisory prose | Paired w/ `clippy`/`go vet`/`LSP` | Deterministic gates |
| **Sharbh Status** | Optional hash-pinned `Interop` | Anti-pattern | Built-in progressive loader | `sigstore-rs` ready |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Polyglot Dev** | Load current Rust/Go idioms fast. | Massive catalogs bloat prompts. | Zero; pick audited packs. | Lazy `50–100` stubs. |
| **Security Eng** | Block rogue skill helper scripts. | Unpinned Git clones run host cmds. | Zero; hash-pin + sandbox. | `Cedar` + `srx-sandbox`. |
| **OSS Maintainer** | Keep `MIT` license purity intact. | Mixed per-folder catalog terms. | Low; CI license gate. | Zero bulk bundling. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious fork mimics popular catalog. | Repo URL + hash pinning. | Verify signed tags via `sigstore-rs`. |
| **Tampering** | Upstream push injects prompt backdoor. | Commit-hash pinning in `srx-skill`. | Tag third-party text lower `TrustRank`. |
| **Repudiation** | Unknown skill version altered output. | Local lock hash record. | Store loaded skill SHA in `srx-audit.db`. |
| **Information Disclosure** | Helper script exfiltrates repo secrets. | `srx-sandbox` + egress proxy. | Default-deny network for skill scripts. |
| **Denial of Service** | Bulk load of 410+ skills exhausts ctx. | Lazy frontmatter activation. | Cap max active skills per task. |
| **Elevation of Privilege** | Mixed-license skill contaminates core. | Per-skill license allowlist. | Block unverified packs from core tree. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prompt injection in `SKILL.md`** | Critical | Medium | Hijacked agent edits/cmds | `TrustRank` + `Cedar` gate | Pin audited SHA; drop suspect pack. |
| **Malicious helper script run** | Critical | Low | Host compromise / secret theft | `srx-sandbox` block | Disable script exec; inspect diff. |
| **Context bloat degrades accuracy** | Medium | High | Missed tools / wasted tokens | Token meter telemetry | Enforce lazy frontmatter stubs only. |
| **License violation on import** | High | Medium | Non-allowlisted code in repo | License scan CI | Quarantine unverified/mixed folders. |
| **Stale language idioms** | Low | High | Deprecated API suggestions | `clippy` / `go vet` fail | Prefer compiler/linter truth over prose. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot developers, CLI prompt tinkerers, and agent platform teams loading `SKILL.md` idiom packs across 9 clustered repositories (`210,401` stars on `anthropics/skills`). |
| **Positioning & Messaging** | Portable progressive-disclosure `SKILL.md` rules, language guides (`beautifulrust`, `go-modern-guidelines`), and `MCP` tool wrappers (`ffmpeg-skill`, `google/agents-cli`). |
| **Distribution & Acquisition Channels** | GitHub repos, template installers (`claude-code-templates`), `.agents/skills/` or `.claude/skills/` directories, and community topic lists. |
| **Pricing, Packaging & Monetization** | Mixed `MIT` (`claude-skills`, `beautifulrust`, `superpowers-zh`, `ffmpeg-skill`), `Apache-2.0` (`go-modern-guidelines`, `google/agents-cli`), per-skill, and unverified (`claude-code-templates`, `dipoleml-catalog`) licenses (`$0`); revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-cost copy or CLI template install seeds `Claude Code`, `Codex`, `Cursor`, `Copilot`, `Windsurf`, and `Gemini CLI` in seconds. |
| **Ecosystem, Partnerships & Moats** | Cross-CLI `SKILL.md` frontmatter convergence and vendor backing from Anthropic, Google, and JetBrains accelerate community pack growth. |
| **Retention, Expansion & Risks** | Mixed per-file licenses, un-sandboxed Python/shell helper scripts, missing `sigstore` signatures, prompt injection, and stale prose degrade safety and accuracy. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Import vetted external `SKILL.md` packs selectively via `srx-skill` (`FF-SKL-002`) with commit-hash pinning, license checks, and `50–100`-token lazy frontmatter stubs.
* **Zero-lock-in land-and-expand path:** Tag external instructions at lower `TrustRank` and run helper scripts like `ffmpeg-skill` inside `srx-sandbox` under `Cedar` egress limits (`ADR-0004`, `ADR-0005`). Pair guides with `clippy`, `go vet`, and `LSP` checks (`ADR-0002`, `ADR-0003`).
* **Boundary messaging:** Block bulk bundling of mixed-license or unverified catalogs (`claude-code-templates`, `dipoleml-catalog`) from `MIT` `srx`, keeping packs optional and `sigstore-rs` verifiable.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* **Focused domain knowledge:** Packs like `BeautifulRust`, `Go Modern Guidelines`, and `FFmpeg Skill` encode concrete idioms and machine-readable contracts.
* **Low adoption barrier:** Standard `SKILL.md` directories transfer across many coding CLIs with minimal setup.

### How Sharbh Outperforms or Uses It

* **Policy-gated `SKILL.md` loader:** `srx-skill` imports external catalogs strictly as optional, read-only `Interop` packs with hash pinning and license checks (`ADR-0001`, `ADR-0006`, `FF-SKL-002`).
* **Progressive disclosure:** Activates only relevant language or media skills per task (`50–100`-token stubs) instead of full-catalog prompt loads (`ADR-0004`, `ADR-0005`).
* **Deterministic tool contracts + sandboxed helpers:** Pairs optional guidance with real `clippy`, `go vet`, and `LSP` diagnostics, running helper scripts such as `ffmpeg-skill` inside `srx-sandbox` under `Cedar` policy and explicit egress limits (`ADR-0002`, `ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Zero unpinned auto-execution of scripts inside community skill repositories.
* Zero bulk bundling of third-party catalogs inside the Sharbh core binary or `MIT` source tree.
* Zero mixed-license contamination from repositories with per-file or unverified licenses.
* Zero token waste from unconditional injection of hundreds of unrelated persona files.

---

## Primary Sources

* [anthropics/skills](https://github.com/anthropics/skills)
* [google/agents-cli](https://github.com/google/agents-cli)
* [davila7/claude-code-templates](https://github.com/davila7/claude-code-templates)
* [alirezarezvani/claude-skills](https://github.com/alirezarezvani/claude-skills)
* [jetbrains/go-modern-guidelines](https://github.com/jetbrains/go-modern-guidelines)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Agent Skills Dossier](../agent-skills/README.md)
* [AGENTS.md Dossier](../agents-md/README.md)
* [Superpowers Dossier](../superpowers/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
