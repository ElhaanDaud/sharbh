# Agent Skills (`SKILL.md`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [anthropics/skills](https://github.com/anthropics/skills)
* **Access & License:** Open standard, **Apache-2.0 / Open Spec** (stewarded under the Linux Foundation's Agentic AI Foundation, `AAIF`)
* **Language / Stack:** Portable directory bundle (`SKILL.md` with YAML frontmatter plus optional `scripts/`, `references/`, and `assets/`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Agent Skills (`SKILL.md`)** (AAIF)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/skills` | stars `209,999` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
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
