# Agent Skills (`SKILL.md`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [anthropics/skills](https://github.com/anthropics/skills)
* **Access & License:** Open standard, **Apache-2.0 / Open Spec** (stewarded under the Linux Foundation's Agentic AI Foundation, `AAIF`)
* **Language / Stack:** Portable directory bundle (`SKILL.md` with YAML frontmatter plus optional `scripts/`, `references/`, and `assets/`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Agent Skills (`SKILL.md`)** (AAIF)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/skills` | stars `210,401` | pushed `2026-12-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Loaded as discovery stubs by CLI agents (`Claude Code`, `Codex CLI`, `Gemini CLI`) and synced by `cargo xtask flow agents render`. |
| **TUI** | Partial | Skill invocation menus and slash-command pickers inside host agent terminal interfaces. |
| **Desktop GUI** | Indirect | Discovered, reviewed, and pinned inside desktop ADEs (`Cursor`, `Antigravity`, `srx-ui`). |
| **IDE** | Full | Primary portable format under `.agents/skills/` and compatible IDE skill loaders. |
| **Web** | Partial | Skill catalogs and public directory portals (`agentskills.io`). |
| **Mobile** | None | No mobile runtime ships. |
| **Tablet** | None | No tablet runtime ships. |
| **TV** | None | No TV runtime ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Directory layout contract:** Each skill lives at `.agents/skills/<skill-name>/SKILL.md` with optional `scripts/`, `references/`, and `assets/` siblings.
* **Frontmatter constraints:** Validation rejects uppercase/underscore `name` values, names exceeding 64 characters, or descriptions exceeding 1,024 characters.
* **Experimental tool allowlist:** `allowed-tools` declares pre-approved tool scopes (treated as advisory unless enforced mechanically by host policy engines).
* **Ecosystem spec site:** Canonical format guidance lives at `agentskills.io` under AAIF multi-vendor governance.

---

## Core Concepts & Technical Mechanisms

The Agent Skills open standard (`SKILL.md`, donated by Anthropic to the Linux Foundation's **AAIF**) packages reusable procedural workflows as self-contained directories rather than monolithic system prompts.

* **Three-tier progressive disclosure:** Loads only lightweight discovery stubs at session boot, activating full Markdown bodies on trigger and opening companion scripts or docs lazily.
* **Required YAML frontmatter:** Enforces `name` (max 64 chars, kebab-case lowercase/digits/hyphens, no reserved vendor names) and `description` (max 1,024 chars acting as the activation trigger).
* **Optional frontmatter metadata:** Supports `license`, `compatibility` (max 500 chars), arbitrary `metadata` key-values, and experimental `allowed-tools` declarations.
* **Level 1 (Discovery, ~50–100 tokens):** Indexes `name` and `description` across dozens or hundreds of installed skills with minimal baseline prompt cost.
* **Level 2 (Activation, recommended under 500 lines):** Reads the full `SKILL.md` body into model context only when user intent matches the skill trigger.
* **Level 3 (Execution, zero idle tokens):** Opens `references/`, `assets/`, or executes `scripts/` strictly on demand so script source stays out of context and only stdout enters the turn.
* **Multi-agent portability:** Shares one directory format across `Claude Code`, `Cursor`, `Codex`, `Gemini CLI`, `GitHub Copilot`, and Sharbh `.agents/skills/`.
* **Execution boundary gap:** Standard `SKILL.md` bundles omit cryptographic pinning, leaving mutable `scripts/` open to TOCTOU tampering.
* **Canonical repo layout:** Stores each bundle at `.agents/skills/<skill-name>/SKILL.md` alongside optional `scripts/`, `references/`, and `assets/` siblings synced via `cargo xtask flow agents render`.
* **Advisory `allowed-tools` gap:** Frontmatter `allowed-tools` declarations stay advisory prose unless host policy engines (`Cedar`) enforce capability bounds mechanically.

```mermaid
flowchart LR
    T1["Tier 1: YAML Stub (50-100 tok)"] --> T2["Tier 2: SKILL.md Body (On Trigger)"]
    T2 --> T3["Tier 3: Lazy scripts/ references/ assets/"]
    T3 --> Gate["Sharbh CAS-FD + Sigstore + Cedar Gate"]
```

---

## Release Notes and Feature Evolution

* **AAIF Open Format (`pushed 2026-12-17`, `209,999` stars, `Apache-2.0`):** Standardized `SKILL.md` progressive disclosure across major coding agents, decoupling procedural playbooks from vendor-locked system prompts.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Field / Dir | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Discovery metadata** | `SKILL.md` YAML `name`, `description` | Indexed once at startup (`~50–100` tokens) | Bounded `srx-agent` skill registry |
| **Procedural body** | `SKILL.md` Markdown body | Loaded lazily on match or `/skill` trigger | Read-only CAS blob slice |
| **Executable helpers** | `scripts/` subdirectory | Runs on demand during skill execution | Pinned FD + `Sigstore` + `srx-sandbox` |
| **Reference material** | `references/`, `assets/` | Zero idle tokens until opened | Lazy `srx-index` resource loader |
| **Canonical path** | `.agents/skills/<name>/SKILL.md` | Shared across compatible runtimes | Synced by `cargo xtask flow agents render` |

---

## Developer Workflow Analysis

1. **Author stub and body:** Developer writes a short `SKILL.md` YAML `name`/`description` stub plus concise procedural Markdown steps.
2. **Attach lazy resources:** Developer places helper `scripts/`, schemas, and `references/` in sibling folders without bloating base prompts.
3. **Discover at boot:** Agent indexes only Tier 1 stubs at startup so dozens of skills stay affordable in context.
4. **Verify and run safely:** Sharbh hashes installed bundles into CAS, checks `Sigstore` attestations, and confines `scripts/` inside `srx-sandbox`.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `209,999` GitHub stars (`anthropics/skills`, pushed `2026-12-17`, AAIF open spec).
* **Prompt footprint:** Uses `~50–100` tokens per Tier 1 stub and `0` idle tokens for Tier 3 `references/` and `scripts/`; recommended bodies stay under 500 lines.
* **Trigger accuracy:** Exact false-positive activation rates across 50+ overlapping skills remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Mutable `scripts/` TOCTOU:** Running scripts straight from editable workspace paths permits post-review tampering.
* **Unpinned launcher risk:** Skills calling `npx` or `uvx` fetch unverified remote code outside lockfile pinning.
* **Advisory prose ceiling:** Markdown checklists cannot enforce OS sandboxing or TDD ordering under context pressure.
* **Description collisions (pain point):** Broad YAML descriptions cause wrong skills to activate or override each other.
* **Unenforced `allowed-tools`:** Relying solely on frontmatter `allowed-tools` fails unless backed by kernel-level `Cedar` policy evaluation.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive open ecosystem (`209,999` stars, `Apache-2.0` / AAIF) supported across major coding agents. | Standard bundles omit cryptographic pinning, leaving mutable `scripts/` open to TOCTOU tampering. |
| Three-tier progressive disclosure (`~50–100` tok stub, lazy body, `0` idle tok `scripts/`/`references/`). | Frontmatter `allowed-tools` is advisory only unless backed by kernel-level `Cedar` policies. |
| Simple human-auditable Markdown + YAML layout compatible with small local LLM context windows. | Broad YAML `description` fields collide across `50+` installed skills and mis-trigger workflows. |
| Strict kebab-case `name` (`<= 64` chars) and `description` (`<= 1,024` chars) keep discovery uniform. | Ecosystem skills calling `npx`/`uvx` fetch unverified remote code outside lockfile pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Hash trusted skill bundles into immutable `CAS` with optional `Sigstore` `(OIDC issuer, subject, repo)` pins. | Mutable workspace `scripts/` allow post-review modification between inspection and execution. |
| Execute `scripts/` via pinned file descriptors inside `srx-sandbox` with zero host API keys. | Third-party skill packs may embed prompt injections or silently request ambient network egress. |
| Compile critical skill preconditions into deterministic Rust `Task DAG IR` gates rather than prose alone. | Overlapping trigger descriptions degrade routing accuracy as skill catalogs grow past `50+`. |
| Keep `.agents/skills/` canonical and synced across Core-6 agent runtimes cleanly via `cargo xtask`. | Unenforced `allowed-tools` creates false security assurance for enterprise reviewers. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt `SKILL.md` (`AAIF`) as Sharbh's `Foundation` playbook format with lazy Level 1–3 loading inside `srx-agent`.
* **WO (Weaknesses + Opportunities):** Add `CAS` hashing, optional `Sigstore` attestation, pinned-FD `scripts/` execution, and `Cedar`-enforced capability bounds.
* **ST (Strengths + Threats):** Keep base prompts lean (`<= 8` inline stubs in Zone 0) while banning unpinned `npx`/`uvx` launchers and ambient network egress.
* **WT (Weaknesses + Threats):** Never execute `scripts/` from mutable untrusted paths or trust `allowed-tools` prose without mechanical `srx-sandbox` isolation.

## Competitive Positioning and TCO

| Dimension | Agent Skills (`SKILL.md`) | Direct Rivals (monolithic prompts / bespoke plugins) | Sharbh (`.agents/skills/` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` AAIF open spec; \$0 license with portable bundles. | Monolithic prompts: high recurring token burn. Bespoke: lock-in. | `MIT` core adding `CAS` + `Sigstore` + `Cedar` over open `SKILL.md`. |
| **Idle Footprint** | `~50–100` tok/stub; `0` idle tok `scripts/`/`references/`. | Full prompts burn thousands of idle tokens every turn. | Zone 0 capped with lazy `CAS` blob fetch on match only. |
| **Offline / Air-Gap** | 100% offline plain Markdown and local scripts. | Cloud marketplaces depend on network registries. | 100% offline `CAS`-pinned bundles with zero `npx`/`uvx`. |
| **Extensibility** | `SKILL.md`, `scripts/`, `references/`, `assets/`, `allowed-tools`. | Vendor plugin SDKs lock tools to one host. | Open `SKILL.md` + compiled `Task DAG IR` precondition hooks. |
| **Governance / License** | `Apache-2.0` / AAIF (`anthropics/skills`, `209,999` stars). | Proprietary/fragmented extension formats. | `MIT` core repo with `Sigstore` verification option. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Workflow Author** | Package repeatable engineering playbooks once for `Claude Code`, `Codex`, `Gemini`, and `Cursor`. | Broad descriptions collide across large skill catalogs; prose checks get skipped. | Low: standard `.agents/skills/` directories stay portable across tools. | Open `SKILL.md` loader + compiled `Task DAG IR` precondition hooks. |
| **AppSec Reviewer** | Approve team skills safely without TOCTOU `scripts/` tampering or `npx`/`uvx` downloads. | Standard bundles lack cryptographic pins and real `allowed-tools` enforcement. | Low: wrap existing `SKILL.md` bundles with `CAS` + `Sigstore` hashes. | Pinned-FD `srx-sandbox` execution + `Cedar` capability limits. |
| **Local-LLM User** | Keep dozens of specialized playbooks available inside tight local context windows. | Trigger accuracy across `50+` overlapping skills remains `Unmeasured`. | Low: tiny YAML stubs need zero rewrites across providers. | Strict Level 1–3 progressive disclosure keeping idle context lean. |

## STRIDE Threat Model

| Threat Category | Attack Vector in `SKILL.md` | Current Mitigation (Open Spec) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious skill copies trusted `name` or calls unpinned `npx`/`uvx` package. | Lowercase kebab-case `name` validation (`<= 64` chars). | Verify `CAS` hash + optional `Sigstore` `(OIDC issuer, subject, repo)` bundle. |
| **Tampering** | Editable `scripts/` modified between human review and execution (TOCTOU). | None inside base directory spec. | Execute strictly from immutable `CAS`-pinned file descriptors. |
| **Repudiation** | Skill script runs destructive commands with no link to bundle digest. | Git history on local skill folder only. | Record `(skill_hash, script_fd_digest, exit_code)` inside `srx-audit` WAL. |
| **Information Disclosure** | Third-party skill script reads host API keys or opens `srxd` sockets. | Advisory `allowed-tools` YAML key only. | Run inside `srx-sandbox` with zero host API keys and zero `srxd` sockets. |
| **Denial of Service** | Oversized `SKILL.md` (`>500` lines) or `50+` stubs crowd prompt context. | Recommends keeping bodies under `500` lines manually. | Enforce stub budget, lazy Level 2/3 loading, and script timeouts. |
| **Elevation of Privilege** | Skill claims broad `allowed-tools` or attempts to bypass `srx-oracle`. | Relies on host permission engine outside spec. | Enforce `Cedar` deny-wins policies regardless of frontmatter claims. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **TOCTOU edit modifies `scripts/` post-review** | Critical | Medium | Unreviewed code executes with skill privileges. | `CAS` digest mismatch on pinned-FD open. | Abort execution fail-closed and require re-review / re-pin. |
| **Skill invokes unpinned `npx`/`uvx` remote code** | Critical | High | Supply-chain malware runs during skill execution. | Static skill audit flagging network launchers. | Block unpinned launchers; require local pinned binaries inside sandbox. |
| **Broad YAML descriptions collide and misfire** | Medium | High | Wrong playbook loads and corrupts task steps. | Unexpected `/skill` activation trace in UI. | Narrow descriptions (`<= 1,024` chars) and support explicit `/skill` invoke. |
| **Advisory `allowed-tools` trusted without `Cedar`** | High | Medium | Skill invokes forbidden shell or network tools. | `Cedar` audit check on skill runtime grant. | Treat frontmatter strictly as requested max; enforce with `Cedar`. |
| **Full skill bodies dumped into base prompt** | Medium | Medium | Bloated token cost and lost context window. | Zone 0 token meter exceeds cap. | Load Level 1 stubs only at boot; fetch bodies lazily on trigger. |
| **LLM skips mandatory TDD/check step in prose** | High | High | Broken or unverified patch marks task complete. | Failed `srx-verify` / `srx-oracle` gate. | Compile critical skill preconditions into `Task DAG IR` gates. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent workflow authors, AppSec teams, and multi-IDE engineering orgs that share reusable playbooks across `Claude Code`, `Codex`, `Gemini`, and `Cursor`. |
| **Positioning & Messaging** | Universal `AAIF` open standard (`SKILL.md`, `Apache-2.0`) that replaces bloated monolithic prompts with `~50–100`-token discovery stubs and lazy `scripts/`/`references/`. |
| **Distribution & Acquisition Channels** | GitHub (`anthropics/skills`, `210,401` stars, pushed `2026-12-17`), `agentskills.io`, `aaif.io`, and native `.agents/skills/` loaders across Core-6 agent runtimes. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` open specification; ecosystem value flows through reduced baseline token spend and zero vendor lock-in across compatible tools. |
| **Sales Motion & Adoption Loop** | Write one kebab-case `SKILL.md` (`<= 64`-char `name`, `<= 1,024`-char `description`), drop it in `.agents/skills/`, and reuse it across every compatible CLI and IDE. |
| **Ecosystem, Partnerships & Moats** | Anthropic donation to Linux Foundation `AAIF` plus `210,401` GitHub stars establish `SKILL.md` as the cross-vendor standard with massive network effects. |
| **Retention, Expansion & Risks** | Write-once portability cements retention; mutable `scripts/` TOCTOU tampering, unpinned `npx`/`uvx` downloads, advisory `allowed-tools`, and `50+`-skill trigger collisions pose enterprise risks. |

### Sharbh Counter-GTM Playbook

* **Upstream trust & attribution:** Adopt `AAIF` `SKILL.md` (`Apache-2.0`) as Sharbh's `Foundation` format under `.agents/skills/`. Sync bundles across Core-6 runtimes via `cargo xtask flow agents render` with full open-spec attribution.
* **Fork hedge & supply-chain governance:** Fix TOCTOU and unpinned launcher risks without standard breaks: `CAS`-hash bundles, check `Sigstore` attestations, and run `scripts/` via pinned FDs inside `srx-sandbox`. Enforce `Cedar` bounds over `allowed-tools` and compile preconditions into `Task DAG IR`.
* **Boundary messaging:** Wrap and harden standard `SKILL.md` directories in `srx-agent` instead of a proprietary incompatible playbook format.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Minimal, human-auditable open standard governed neutrally under AAIF and supported across major coding agents.
* Three-tier progressive disclosure preserves scarce prompt context even in small local LLM windows.

### How Sharbh Outperforms or Uses It
* **Default `Foundation` playbook format:** `srx-agent` indexes YAML discovery stubs once at session boot and fetches `SKILL.md` bodies and `references/` lazily.
* **CAS-pinned immutable execution:** Hashes trusted skill bundles into `CAS`, verifies optional **Sigstore** bundles pinning `(OIDC issuer, subject, repo)`, and executes scripts via pinned file descriptors (zero TOCTOU).
* **Capability-attenuated `scripts/`:** Runs scripts inside `srx-sandbox` with zero host API keys or `srxd` sockets, enforcing `Cedar` policies and explicit `TrustRank` bounds.
* **Compiled precondition hooks:** Allows critical skill checks to compile into Rust `Task DAG IR` gates rather than relying solely on LLM obedience.

### Structural Weaknesses Sharbh Refuses to Inherit
* No execution of `scripts/` from mutable untrusted paths or unpinned `npx`/`uvx` launchers.
* No ambient network egress or `srx-oracle` bypass permissions for third-party skills.
* No full unused skill bodies dumped into baseline system prompts.

---

## Primary Sources

* [anthropics/skills GitHub repository](https://github.com/anthropics/skills)
* [Agent Skills open specification (`agentskills.io`)](https://agentskills.io/)
* [AAIF foundation governance announcement](https://aaif.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 7, 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
