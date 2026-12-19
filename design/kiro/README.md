# Kiro

* **Category:** Section 3. Code Editors & Full IDEs
* **Access & License:** **Proprietary** AWS software (AWS Customer Agreement / AWS IP License; standalone IDE, VS Code extension, `kiro` CLI, Kiro Crew web/mobile)
* **Language / Stack:** TypeScript/Electron `Code - OSS` fork using Open VSX; Amazon Bedrock backend (Claude / Amazon Nova); local `.kiro/` configuration directory
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kiro**

---

## Core Concepts & Technical Mechanisms

Kiro structures AI coding around explicit file-backed specifications, scoped steering rules, and deterministic lifecycle hooks stored inside the repository.

* **Spec-Driven Development (`.kiro/specs/`):** Generates three linked Markdown files—`requirements.md` (often using **EARS** notation: *When/While/If/Where... the system shall...*), `design.md`, and `tasks.md`—and executes tasks through a **dependency-graph wave scheduler**.
* **Scoped Steering Files (`.kiro/steering/` + `AGENTS.md`):** Uses YAML frontmatter inclusion modes (`always`, `fileMatch`, `auto`, `manual`) to inject repository conventions selectively instead of dumping every rule into every prompt.
* **Event-Driven JSON Hooks (`.kiro/hooks/`):** Binds lifecycle events (`PostFileSave`, `PreToolUse`, `PostToolUse`, `Stop`) to shell commands or prompt injections for automated lints, tests, and guardrails.

### Surfaces and Unofficial / Power-User Variations

* **Desktop IDE:** `Kiro IDE` offers spec views, rule files, and JSON hook panels.
* **CLI Parity:** `Kiro CLI` matches `Kiro IDE` for EARS requirements, `steering` files, and agent hooks.
* **Other Surfaces:** AWS also distributes a VS Code extension and Kiro Crew web and mobile clients.

---

## Architectural Trade-offs & Limitations

* **Proprietary AWS licensing:** Governed by AWS Customer Agreement / AWS IP License terms rather than an OSI-permissive license.
* **Bedrock ecosystem alignment:** Primary cloud inference targets Amazon Bedrock (Claude / Nova), limiting turnkey local-first offline workflows.
* **Electron fork overhead:** Carries `Code - OSS` / Chromium RAM and startup costs.
* **Hook safety boundary:** Shell commands triggered by JSON lifecycle hooks execute without Sharbh's `Cedar` deny-wins policy engine, OS `Landlock`/microVM sandboxing, or non-rewindable audit ledger.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* EARS-structured `requirements.md` -> `design.md` -> `tasks.md` files turn vague prompts into inspectable, Git-versioned specifications and DAG execution waves.
* YAML inclusion modes (`always`, `fileMatch`, `auto`, `manual`) curb context bloat and keep rule loading deterministic.
* Lifecycle hooks (`PreToolUse`, `PostToolUse`, `PostFileSave`, `Stop`) automate deterministic checks around agent actions.

### How Sharbh Outperforms or Uses It
* **Canonical `.srx/` + one-way `.kiro/specs/` importer:** Sharbh compiles `.kiro/specs/` (alongside `.planning/`, `.specify/`, OpenSpec, BMAD, and `.omx/`) into a single native Task DAG IR executed by `srx-kernel` with CoW worktree waves, single-lease claiming, and transactional `idempotency_key` fencing.
* **Deterministic steering & lazy `SKILL.md`:** Replaces `.kiro/steering/` with `AGENTS.md`, `.srx/` settings, and lazy `SKILL.md` directories (50–100 token binary-queried stubs) plus `sigstore`-verified immutable CAS FD execution so loaded playbooks cannot suffer mutable-path TOCTOU edits.
* **Policy-enforced Rust hooks:** Lifecycle hooks run inside `srx-sandbox` (`Landlock`/`seccompiler` or Tier 1 microVM) behind a single `AgentPolicyGate` hop enforcing Z3-analyzable `Cedar` policies and logging outcomes into non-rewindable `srx-audit.db`—with zero Bedrock or Electron dependency.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary AWS licensing terms and Bedrock-centered cloud coupling.
* Unsandboxed JSON shell hooks running with ambient developer credentials.
* Maintaining a competing `Code - OSS` Electron fork and fragmented spec schemas outside one canonical Task DAG IR.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
