# Kode CLI

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [shareAI-lab/Kode-CLI](https://github.com/shareAI-lab/Kode-CLI)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript / Bun** monorepo (`apps/`, `packages/`, `bun.lock`, `Dockerfile`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Kode CLI** (`shareAI-lab/Kode-CLI`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `shareAI-lab/Kode-CLI` | SPDX `Apache-2.0` | release `v2.2.0` | stars `5,239` | pushed `2026-11-02` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships cross-platform terminal agent CLI built with Bun (`apps/`, `packages/`). |
| **TUI** | Full | Interactive coding loop supporting subagent delegation and `20+` model providers. |
| **Desktop GUI** | None | Terminal-first monorepo with no standalone desktop shell. |
| **IDE** | None | No built-in editor buffer or IDE extension documented in the root README. |
| **Web** | None | No browser workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Override instruction file:** Uses Codex-compatible directory discovery that prefers `AGENTS.override.md` over `AGENTS.md` (at most one instruction file per directory).
* **Doc generation shortcut:** Typing `# <request>` automatically generates and updates `AGENTS.md` while keeping `.claude` workflow compatibility.
* **Container build:** Ships root `Dockerfile` and `.dockerignore` alongside `.env.example`.

---

## Core Concepts and Technical Mechanisms

* **Hierarchical `AGENTS.md` discovery:** Walks repository directories and prefers `AGENTS.override.md` over `AGENTS.md` to match `Codex` precedence with one active file per directory.
* **Multi-standard compatibility:** Preserves `.claude` workflow compatibility alongside open `AGENTS.md` instruction files and `AGENTS.override.md` overrides.
* **Subagent delegation system:** Splits complex tasks across delegated subagents inside one `TypeScript`/`Bun` terminal harness (`apps/`, `packages/`).
* **Multi-provider routing:** Connects `20+` AI model providers through one unified CLI configuration and `.env.example` (copied to `.env`).
* **Auto-generated repo context:** Maintains project instructions via the `# request` shorthand command and `docs/` examples.
* **Bun toolchain config:** Locks packages with `bun.lock` and configures runtime behavior inside `bunfig.toml`.
* **Formatting and Git hooks:** Configures code style in `.prettierrc` and local hook checks in `.husky/`.
* **Containerized run setup:** Ships `Dockerfile` and `.dockerignore` for isolated CLI execution.
* **Sample projects and docs:** Includes `examples/`, `test/`, and `tsconfig.json` to show workspace layout and TypeScript settings on `main`.
* **Rolling branch distribution:** Ships `shareAI-lab/Kode-CLI` from `main` under `Apache-2.0` with `.env` provider keys rather than signed SemVer tags.
* **Sharbh parity boundary:** Targets `<15 MB` native Rust footprint inside `srxd` with `ADR-0006` trust gates plus `Cedar`, `Landlock`, and `Seatbelt` isolation (`.srx/`).

```mermaid
flowchart LR
    Cli["Kode CLI (Bun / TS)"] --> Disc["Directory Discovery (AGENTS.override.md over AGENTS.md)"]
    Disc --> Compat[".claude Workflow Compatibility"]
    Cli --> Sub["Subagent Task Delegation"]
    Cli --> Prov["20+ Model Providers"]
    Cli --> Doc["# request Auto-AGENTS.md Update"]
```

---

## Release Notes and Feature Evolution

* **Main branch (`pushed 2026-11-02`, no GitHub release tag, `5,239` stars, `776` forks, `Apache-2.0`):** Active Bun/TypeScript monorepo implementing Codex-compatible `AGENTS.override.md` / `AGENTS.md` discovery, `.claude` compatibility, `# <request>` doc generation, subagent orchestration, and `20+` provider adapters.

---

## Application Settings, Keybindings, and Configuration Schema

* **Instruction files:** Reads `AGENTS.override.md` first, then `AGENTS.md`, enforcing at most one active instruction file per directory.
* **Environment config:** Ships `.env.example` for provider credentials and runtime variables.
* **Monorepo layout:** Organizes code under `apps/`, `packages/`, `docs/`, `examples/`, and `test/` with `bun.lock` and `bunfig.toml`.
* **Formatting checks:** Uses `.prettierrc`, `.husky/`, and `tsconfig.json`.

---

## Developer Workflow Analysis

1. **Install runtime:** Operator installs Kode CLI from source with Bun or runs via `Dockerfile`.
2. **Author instructions:** Developer creates `AGENTS.md` (or local `AGENTS.override.md`) or triggers `# <request>` to generate rules.
3. **Select provider:** Developer configures one of `20+` supported model providers via environment settings.
4. **Delegate tasks:** Agent executes coding work and dispatches subagents inside the terminal loop.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (TypeScript/Bun runtime).
* **GitHub traction:** `5,239` stars and `776` forks on `shareAI-lab/Kode-CLI` (`Apache-2.0`), zero tagged GitHub releases.

---

## Security Posture, CVEs, and User Pain Points

* **Untrusted `AGENTS.override.md` hazard:** Automatically honoring repository-supplied instruction overrides inside cloned directories exposes users to prompt injection unless gated by trust tiers.
* **No tagged releases:** Installing from rolling `main` weakens reproducible CI pinning and signature verification.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** Bun dependency overhead, `.claude`/`.env` secret exposure risks, and no GUI diff review or CoW worktree isolation.

---

## Architectural Trade-offs and Limitations

* **JS/Bun runtime tax:** Higher baseline memory and packaging friction than a single pure-Rust binary (`srx`).
* **Single terminal surface:** Lacks native GPU editor, CoW worktrees, `Refinery` merge queue, Web dashboard, and Mobile approvals.
* **Release hygiene gap:** Zero GitHub SemVer release tags despite `5,239` stars.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` Bun monorepo, clear Codex-compatible `AGENTS.override.md > AGENTS.md` rule, `.claude` compatibility, subagents, `20+` providers, and `5,239` stars.
* **Weaknesses:** Zero tagged SemVer releases, Bun runtime footprint, plaintext `.env` pattern, and no built-in OS sandbox or CoW worktree merge queue.
* **Opportunities:** Validates deterministic single-file-per-directory instruction precedence (`AGENTS.override.md > AGENTS.md`) inside Sharbh (`ADR-0006`).
* **Threats:** Unverified repo-supplied instruction overrides risk prompt injection across multi-tenant or open-source checkouts.

---

## Competitive Positioning and TCO

| Dimension | Kode CLI (`main`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | TypeScript / Bun | Pure Rust (`srxd` target `<15 MB` RSS) |
| Instruction discovery | `AGENTS.override.md > AGENTS.md` | Trust-gated `.srx/` + `AGENTS.md` |
| Release discipline | Zero tagged releases | SSH-signed SemVer tags (`VERSION`) |
| Credential storage | `.env` / shell env vars | OS keyring + `ByoProxyInjected` |
| Sandbox & isolation | Optional `Dockerfile` | Native `Landlock`/`Seatbelt`/`Cedar` |

* **Operational TCO:** Signed pure-Rust binaries and OS sandboxing cut install friction and eliminate untrusted-repo prompt-override risk.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-provider CLI user:** Wants one harness speaking `AGENTS.md` across `20+` model APIs.
* **Team maintainer:** Wants predictable per-directory instruction precedence without conflicting markdown rule files.
* **Security-focused engineer:** Wants trust-gated overrides, signed releases, and OS-keyring secret handling.
* **Switching costs:** Low; `AGENTS.md` and `AGENTS.override.md` rules port directly into Sharbh.

---

## STRIDE Threat Model

| Category | Risk in Kode CLI (`main`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Rolling `main` lacks signed release tags | SSH-signed SemVer tags + checksums |
| **Tampering** | Malicious repo `AGENTS.override.md` alters policy | Untrusted repos cannot weaken security policy |
| **Repudiation** | Subagent runs lack signed receipts | Append-only `srx-audit.db` wave lineage |
| **Information Disclosure** | `.env` API keys visible to child processes | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Unbounded subagent delegation loops | Hard step/token budgets inside `srxd` |
| **Elevation of Privilege** | Direct host execution without default sandbox | Fail-closed `Landlock` / `Seatbelt` / `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Untrusted `AGENTS.override.md` relaxes rules | Prompt-injected command run | High | Trust-tier policy check | Ignore security weakening from repo files |
| Rolling `main` commit introduces regression | Broken team CLI workflows | Medium | Unpinned install check | Pin signed SemVer releases |
| `.env` file committed to repository | Multi-provider API key leak | High | Pre-commit secret scanner | Reject plaintext keys in workspace config |
| Bun version mismatch on host | CLI startup failure | Low | Runtime check | Ship static pure-Rust binaries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first developers and small teams who run coding agents across `20+` model providers with `AGENTS.md` instruction trees. |
| **Positioning & Messaging** | Markets an open `Apache-2.0` Bun/TypeScript CLI alternative to proprietary terminal agents with Codex-compatible `AGENTS.override.md` and `.claude` support. |
| **Distribution & Acquisition Channels** | GitHub open-source discovery (`shareAI-lab/Kode-CLI`, `5,239` stars, `776` forks, `v2.2.0`), container builds via root `Dockerfile`, and `docs/` examples. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` source distribution with BYO API keys in `.env`; hosted monetization or enterprise tier details remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer self-serve loop: clone or build via Bun, copy `.env.example`, run `# <request>` to generate `AGENTS.md`, and delegate subagents. |
| **Ecosystem, Partnerships & Moats** | Bridges both `Codex` (`AGENTS.override.md > AGENTS.md`) and `.claude` conventions across `20+` model providers inside one monorepo (`apps/`, `packages/`). |
| **Retention, Expansion & Risks** | Multi-provider portability sustains usage; untrusted repo `AGENTS.override.md` prompt injection, Bun overhead (`Unmeasured` RSS), and plaintext `.env` secrets threaten trust. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and target trigger:** Target teams hit by untrusted `AGENTS.override.md` prompt-injection risk, plaintext `.env` secret exposure, or Bun/Node dependency friction across developer laptops.
* **Migration and proof-of-value motion:** Import current `AGENTS.md` and `.claude` rules into `.srx/` under `ADR-0006` trust gates and `ADR-0007` sandboxes. Prove value via `Landlock`/`Seatbelt`/`Cedar`, `ByoProxyInjected` keyring secrets, `srxd` (`<15 MB` RSS), and `Refinery` CoW worktrees.
* **Counter-messaging:** Ship signed pure-Rust `MIT` binaries with OS-enforced isolation and multi-surface diff review instead of un-sandboxed Bun terminal loops.

---

## How Sharbh Surpasses or Uses This

### What Makes Kode CLI Effective Today

* Implements clean Codex-compatible `AGENTS.override.md > AGENTS.md` per-directory precedence while bridging `.claude` workflows.
* Bundles subagent delegation and `20+` provider adapters under permissive `Apache-2.0` (`5,239` stars).

### How Sharbh Outperforms or Uses It

* **Trust-gated instruction precedence:** Honors `AGENTS.md` cleanly inside Sharbh while blocking untrusted repo overrides from relaxing `Cedar` or sandbox policy (`ADR-0006`, `ADR-0007`).
* **Static pure-Rust binary with signed releases:** Removes Bun runtime dependencies and rolling `main` drift with SSH-signed SemVer builds.
* **CoW worktrees and six-surface parity:** Upgrades single-terminal subagents into isolated parallel worktrees, `Refinery` merge queues, and cross-OS GUI/Mobile surfaces under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Un-tagged rolling `main` distribution without signed releases.
* Accepting repository instruction files with no trust-tier boundary.
* Bun/Node.js runtime coupling and `.env` plaintext key workflows.

---

## Primary Sources

* [shareAI-lab/Kode-CLI Repository (Apache-2.0)](https://github.com/shareAI-lab/Kode-CLI)
* [shareAI-lab/Kode-CLI Releases](https://github.com/shareAI-lab/Kode-CLI/releases)
* [shareAI-lab/Kode-CLI Issues](https://github.com/shareAI-lab/Kode-CLI/issues)
* [shareAI-lab/Kode-CLI README](https://github.com/shareAI-lab/Kode-CLI/blob/main/README.md)

---

## Cross-References

* [AGENTS.md Dossier](../agents-md/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [MiMo Code Dossier](../mimo-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
