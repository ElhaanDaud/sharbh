# Codex CLI (`openai/codex`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`codex-rs`), compiled as a standalone native binary across macOS, Linux, and Windows
* **Sharbh Verdict:** **Supersede** *(clean-room implement sandbox/approval separation and `apply_patch` natively inside `srx-sandbox` and `srx-agent`; optional BYO-subscription `codex-acp` interop)*
* **Source Entry:** **Codex CLI** (`openai/codex`)

---

## Core Concepts & Technical Mechanisms

### Orthogonal Sandbox Modes & Approval Policies
* Separates **OS-level sandbox modes** (`read-only`, `workspace-write`, `danger-full-access`) from **approval policies** (`on-request`, allowlists), ensuring permission UX never substitutes for kernel confinement.
* Enforces OS isolation via **Seatbelt** on macOS and **bubblewrap (`bwrap`) + `seccomp` (`no_new_privs`)** on Linux (shifted off an earlier Landlock design after hitting Unix domain socket mediation limitations for `app-server` channels).

### `apply_patch`, `app-server`, Subagents & MCP
* Uses a structured **`apply_patch`** primitive for deterministic multi-hunk file mutations instead of ad-hoc regex replacements.
* Decouples the agent core from CLI, IDE extensions, macOS app, and web clients via **`codex-rs/app-server`**, a bidirectional JSON-RPC server.
* Includes native context `compact` support, subagents inheriting parent configuration/permission profiles, and an **MCP** client (`config.toml`, OAuth). Built-in ACP server mode is supplied via the ecosystem wrapper `agentclientprotocol/codex-acp`.

### Surfaces and Unofficial / Power-User Variations
* **Desktop, Web, IDE, and mobile surfaces:** The Codex Desktop App runs on macOS and Windows as a multi-agent command center. It shares `~/.codex/config.toml` precedence with the CLI. Companion surfaces include ChatGPT Web/Cloud, IDE extensions (VS Code, Cursor, Windsurf), and mobile continuity.
* **Desktop and app parity:** The desktop app shares `~/.codex/config.toml`, sandbox modes, and approval rules with CLI and CI.
* **Headless CI runner:** `openai/codex-action` runs Codex tasks inside CI workflows. See [CI Agent Runners](../ci-agent-runners/README.md).
* **Verified `[features]` flags (`config.toml`):** `multi_agent` enables parallel threads with `max_threads` and `max_depth` limits. `ghost_commit` records shadow checkpoints and keeps Git history clean.
* **Memory and steer flags:** `memories` enables persistent memory across sessions. `steer` activates mid-turn Enter steer input by default.
* **Deprecated `js_repl` removal:** Upstream deprecated and removed `js_repl` for security reasons. This decision confirms ADR-0007 for `WASI 0.3` sandboxed execution.

---

## Architectural Trade-offs & Limitations

* **OpenAI-centric wire & tool conventions:** Internal prompting, schema assumptions, and default routing lean toward OpenAI APIs and Responses endpoints.
* **Linux `bwrap` / AppArmor friction:** Depending on `bubblewrap` user namespaces fails out of the box on Ubuntu 23.10+/24.04+ systems enforcing `kernel.apparmor_restrict_unprivileged_userns=1` without a root AppArmor profile.
* **Landlock socket limitation:** Earlier Landlock-only confinement struggled with Unix domain socket mediation for IPC control channels.
* **External ACP shim & single-agent scope:** Lacks first-party built-in ACP server mode (requiring `codex-acp`) and does not include a multi-worktree Task DAG, sequential Refinery merge queue, or blind holdout oracle.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Pure-Rust (`codex-rs`, Apache-2.0) design cleanly separating OS-level sandbox modes from human approval policies.
* Concrete kernel confinement using Seatbelt / `bwrap` + `seccomp`, structured `apply_patch` diffs, and bidirectional JSON-RPC `app-server` framing.

### How Sharbh Outperforms or Uses It
* **Three orthogonal `Cedar`-compiled axes:** Expands Codex's two-axis split into **`Autonomy Mode`** (`Manual | Pair/XP | Supervised Wave | Dark Factory`) × **`Sandbox Tier`** (`Tier 1 microVM | Tier 2 NS/LSM or Seatbelt | Tier 3 worktree-only`) × **`Egress Tier`** (`Airgap-Local | LAN/VPN-Mesh | Internet-Relay`), compiled to Z3-analyzable `Cedar` policies with hard guards against unsafe cells (`Dark Factory × Tier 3`, tainted egress).
* **Kernel-level `srx-sandbox-sys` + preflight `srx doctor`:** Uses audited `landlock` (probing Linux `5.13+` FS / `6.7+` TCP ABI) + `seccompiler`, out-of-process `bwrap` (probing Ubuntu `userns` restrictions and failing closed), optional Tier 1 `Firecracker`/`apple/containerization` microVMs, and visible capability badging for Seatbelt — avoiding unmediated control sockets by separating `client`/`worker`/`admin` Unix sockets with `SO_PEERCRED`/`LOCAL_PEERCRED` + per-launch capability tokens.
* **Multi-format patch layer + native ACP:** Implements structured `apply_patch` alongside **hash-anchored edits** and `udiff`/`diff-fenced` parsers inside `srx-agent`, backed by a vendor-neutral `AgentRuntime` (supporting local `srx-llm` models and any BYOK endpoint) plus native `srxd` IPC instead of single-vendor `app-server` assumptions.
* **Optional BYO-subscription escape hatch:** Users can invoke external `codex` CLI through `codex-acp` behind `srx-sandbox` and `AgentPolicyGate` without embedding Codex's OpenAI-coupled runtime.

### Structural Weaknesses Sharbh Refuses to Inherit
* OpenAI-coupled prompting/wire assumptions inside the primary execution core.
* Silent sandbox failures on Ubuntu 24.04 AppArmor `userns` defaults or unbadged macOS Seatbelt limitations.
* Single-agent CLI scope missing Task DAG IR orchestration, Refinery merge queues, `ChangeId` provenance, and `srx-oracle` blind holdouts.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 5, 18.1, 18.2, 19)
* [OpenAI Codex App Dossier](../openai-codex-app/README.md)
* [CI Agent Runners (`openai/codex-action`)](../ci-agent-runners/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
