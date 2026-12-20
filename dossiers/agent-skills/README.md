# Agent Skills (`SKILL.md`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [anthropics/skills](https://github.com/anthropics/skills)
* **Access & License:** Open standard, **Apache-2.0 / Open Spec** (Agentic AI Foundation / AAIF portable format)
* **Language / Stack:** Portable directory bundle (`SKILL.md` with YAML frontmatter + optional `scripts/`, `references/`, `assets/`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **Agent Skills (`SKILL.md`)** (AAIF)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/skills` | stars `209,999` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Loaded as discovery stubs by CLI agents (`Claude Code`, `Codex CLI`, `Gemini CLI`). |
| **TUI** | None | Renders inside host agent terminal interfaces. |
| **Desktop GUI** | Indirect | Discovered inside desktop ADEs (`Cursor`, `Antigravity`, `srx-ui`). |
| **IDE** | Full | Primary portable format under `.agents/skills/` and compatible IDE skill loaders. |
| **Web** | None | Open specification and repository bundle only. |
| **Mobile** | None | No mobile runtime ships. |
| **Tablet** | None | No tablet runtime ships. |
| **TV** | None | No TV runtime ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Frontmatter contract:** Each `SKILL.md` starts with YAML `name` and `description` fields indexed at session startup.
* **Companion directories:** Optional `scripts/`, `references/`, and `assets/` folders stay unloaded until an instruction references them directly.
* **Portable root layout:** Installed inside `.agents/skills/<name>/SKILL.md` across AAIF-compatible coding runtimes.

---

## Core Concepts & Technical Mechanisms

`SKILL.md` standardizes reusable procedural agent workflows as self-contained directories rather than monolithic system prompts. Its primary engineering mechanism is **three-tier progressive disclosure**:

| Tier | Loaded When | Token Budget | Contents |
| :--- | :--- | :--- | :--- |
| **Tier 1: Discovery Stub** | Session startup | ~50–100 tokens per skill | YAML frontmatter (`name`, `description`, trigger criteria) indexed for matching. |
| **Tier 2: Instructions Body** | Skill triggered by task or user | On-demand (hundreds–few thousand tokens) | Full procedural Markdown instructions, checklists, and tool expectations. |
| **Tier 3: Lazy Resources** | Explicitly referenced during execution | Zero until opened | Companion `scripts/`, `references/`, schemas, and static `assets/`. |

This keeps idle prompt bloat bounded even when dozens of specialized skills are installed across a repository or organization.

* **YAML frontmatter discovery:** Loads only `name` and `description` stubs into the boot index (`~50–100` tokens each).
* **On-demand body injection:** Reads the full `SKILL.md` checklist only when a task or slash command matches the stub.
* **Zero-cost lazy assets:** Defers `scripts/`, `references/`, and static `assets/` until explicitly referenced during execution.
* **Multi-agent portability:** Shares one directory format across `Claude Code`, `Cursor`, `Codex`, `Gemini CLI`, and Sharbh `.agents/skills/`.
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

* **Adoption snapshot:** `209,999` GitHub stars (`anthropics/skills`, pushed `2026-12-17`).
* **Prompt footprint:** Uses `~50–100` tokens per Tier 1 stub and `0` idle tokens for Tier 3 `references/` and `scripts/`.
* **Trigger accuracy:** Exact false-positive activation rates across large overlapping skill catalogs remain `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Mutable `scripts/` TOCTOU:** Running scripts straight from editable workspace paths permits post-review tampering.
* **Unpinned launcher risk:** Skills calling `npx` or `uvx` fetch unverified remote code outside lockfile pinning.
* **Advisory prose ceiling:** Markdown checklists cannot enforce OS sandboxing or `Red -> Green` TDD under context pressure.
* **Description collisions (pain point):** Broad YAML descriptions cause wrong skills to activate or override each other.

---

## Architectural Trade-offs & Limitations

* **TOCTOU & supply-chain execution risk:** Skills bundle executable `scripts/` alongside Markdown instructions. Loading skills from mutable directories or running unpinned `npx`/`uvx` commands inside scripts exposes developer hosts to post-review tampering and prompt-injection escalation.
* **Advisory prose only:** Markdown rules cannot mechanically enforce sandboxing, TDD red-green ordering, or worktree boundaries on their own; an agent can ignore or hallucinate compliance under context pressure.
* **No native trust-rank tracking:** Standard `SKILL.md` specs do not distinguish verified repo-pinned skills from untrusted community downloads pasted into a workspace.
* **Frontmatter collision/overshadowing:** Poorly written descriptions cause false-positive activation or conflicting instructions when multiple skills overlap.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Minimal, portable, human-auditable directory convention supported across modern coding agents.
* Three-tier progressive disclosure prevents prompt-window exhaustion and matches small local LLM context budgets.

### How Sharbh Outperforms or Uses It
* **Default procedural playbook format (`Foundation`) inside `srx-agent`:**
  * Loads YAML discovery stubs once at session boot into a bounded index; fetches `SKILL.md` body and `references/` lazily.
  * **CAS-pinned immutable execution (no TOCTOU):** On install/trust, Sharbh hashes the full skill directory into content-addressed storage (CAS), verifies optional **Sigstore** bundles pinning `(OIDC issuer, subject, repo)`, and opens verified scripts via pinned file descriptors rather than re-reading mutable filesystem paths.
  * **Capability-attenuated script execution:** `scripts/` never inherit host credentials or `srxd` sockets; they run inside `srx-sandbox` under `Cedar` `AgentPolicyGate` rules and explicit `TrustRank × ActionRisk` bounds.
  * **Deterministic hook binding:** Skills can declare typed preconditions/postconditions compiled into Sharbh's Rust Task DAG IR so critical checks run mechanically rather than relying on LLM obedience.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never executes `scripts/` from unverified, mutable paths or unpinned `npx`/`uvx` launchers.
* Never grants third-party skills ambient network egress or permission to bypass `srx-oracle` holdout isolation.
* Never injects full bodies of unused skills into every turn's prompt context.

---

## Primary Sources

* [anthropics/skills GitHub Repository](https://github.com/anthropics/skills)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
