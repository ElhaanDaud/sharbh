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

## Core Concepts & Technical Mechanisms

`SKILL.md` standardizes reusable procedural agent workflows as self-contained directories rather than monolithic system prompts. Its primary engineering mechanism is **three-tier progressive disclosure**:

| Tier | Loaded When | Token Budget | Contents |
| :--- | :--- | :--- | :--- |
| **Tier 1: Discovery Stub** | Session startup | ~50–100 tokens per skill | YAML frontmatter (`name`, `description`, trigger criteria) indexed for matching. |
| **Tier 2: Instructions Body** | Skill triggered by task or user | On-demand (hundreds–few thousand tokens) | Full procedural Markdown instructions, checklists, and tool expectations. |
| **Tier 3: Lazy Resources** | Explicitly referenced during execution | Zero until opened | Companion `scripts/`, `references/`, schemas, and static `assets/`. |

This keeps idle prompt bloat bounded even when dozens of specialized skills are installed across a repository or organization.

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

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 7, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
