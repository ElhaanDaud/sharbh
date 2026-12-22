# Conductor (Melty Labs)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [conductor.build](https://conductor.build) (Melty Inc.; acquired by Meta November 2026)
* **Access & License:** **Proprietary / Closed-Source** *(Cloud shut down mid-November 2026; local macOS app scheduled to sunset early 2027)*
* **Language / Stack:** Native **macOS** desktop client (Swift/web stack undisclosed) orchestrating external CLIs (`Claude Code`, `Codex`) over Git worktrees
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `undisclosed (proprietary)` | license `Proprietary` | status `ACQUIRED (Meta Nov 2026, sunsetting)` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wraps external agent CLIs (`Claude Code`, `Codex`) inside managed worktree terminals. |
| **TUI** | None | GUI-first orchestration workspace; no standalone SSH TUI. |
| **Desktop GUI** | Native (macOS only) | Local macOS app receiving critical fixes only through early 2027 before phase-out. |
| **IDE** | Partial | Unified diff viewer and PR review surface; not a full LSP code editor. |
| **Web** | Retired | Conductor Cloud moved read-only mid-November 2026 and shut down shortly after Meta acquisition. |
| **Mobile** | None | No first-party iOS or Android client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Setup script hooks:** Projects configure per-worktree bootstrap commands (installing dependencies, copying `.env` files) that run automatically on workspace creation.
* **BYO-subscription wrapping:** Launches user-authenticated local `Claude Code` and `Codex` binaries inside isolated branches instead of proxying LLM traffic.
* **No public open protocol or SDK:** Orchestration state and cloud coordination schemas remain proprietary and closed.

---

## Core Concepts and Technical Mechanisms

* **Git worktree-per-agent abstraction:** Creates a separate Git worktree and branch for every parallel agent task, preventing file overwrites and branch-switch lock collisions when 3–10 agents run at once.
* **Agent-agnostic local supervision:** Before acquisition, Conductor differentiated itself by running competing vendor CLIs (`Claude Code` and `Codex`) side by side inside one review dashboard.
* **Unified diff and PR dashboard:** Aggregates live terminal streams, changed-file trees, line-level diffs, and one-click GitHub pull request creation across all active worktrees.
* **Lifecycle milestone (Nov 2026 Meta acquisition):** Meta acquired Melty Inc. (Charlie Holtz and Jackson de Campos) into *Meta Superintelligence Labs*. Conductor Cloud shut down mid-November 2026; the local macOS app enters maintenance-only mode through early 2027.
* **Worktree lifecycle cleanup:** Pairs branch creation, workspace archiving, and worktree pruning into a single-click UI action to hide manual `git worktree` commands.
* **Structured workspace layout:** Stores linked Git worktrees at `~/conductor/workspaces/<repo-name>/<workspace-name>` to separate parallel branches from the primary checkout.
* **Declarative `conductor.json` hooks:** Runs project setup commands inside each fresh worktree to install dependencies, copy `.env` files, or configure `MCP` servers.
* **On-device Voice Mode (`Option + V`):** Uses Apple Silicon local speech-to-text by default so operators dictate prompts without leaving the review dashboard.
* **Automated `Ship it` loop:** Chains GitHub PR creation, CI-fix iterations, merge steps, and worktree archiving into one operator action.
* **iOS Remote Control pairing:** Links an iOS companion app via QR code (`Settings -> Remote control`) to prompt and inspect active local macOS sessions.

```mermaid
flowchart LR
    User["Developer (macOS)"] --> Hub["Conductor Workspace Dashboard"]
    Hub --> W1["Worktree A (Claude Code)"]
    Hub --> W2["Worktree B (Codex)"]
    Hub --> W3["Worktree C (Setup Script)"]
    W1 --> Diff["Unified Diff and PR View"]
    W2 --> Diff
    W3 --> Diff
```

---

## Release Notes and Feature Evolution

* **2026 Local & Voice Updates:** Promoted **Remote Control** out of experimental status with iOS QR pairing, enabled **Voice Mode** (`Option + V`) by default on Apple Silicon using on-device speech-to-text, and shipped **Ship it** automated PR creation/CI-fix/merge loops.
* **Meta Acquisition (Nov 2026):** Meta acquired Melty Inc.; Conductor Cloud shut down mid-November 2026 while local macOS Conductor remains in maintenance-only mode ahead of its early 2027 sunset.

---

## Application Settings, Keybindings, and Configuration Schema

* **Workspace storage:** Creates linked worktrees at `~/conductor/workspaces/<repo-name>/<workspace-name>`.
* **`conductor.json` automation:** Defines per-project setup scripts (for example installing dependencies, provisioning isolated backends, copying `.env` files, or configuring MCP servers) executed inside each new worktree.
* **Remote Control (`Settings -> Remote control`):** Enables QR-code linking to the Conductor iOS companion app to prompt and monitor local macOS workspaces remotely.
* **Keybindings:** `Option + V` activates on-device Voice Mode on Apple Silicon Macs.

---

## Developer Workflow Analysis

1. **Workspace creation:** Developer opens a repo and spawns a new task workspace; Conductor creates a linked Git worktree and executes `conductor.json` setup scripts.
2. **Parallel agent runs:** Developer runs `3–10` concurrent `Claude Code` or `Codex` sessions side by side, steering with `Option + V` voice dictation when needed.
3. **Unified review:** Developer inspects changed-file trees, line diffs, and terminal output from one dashboard.
4. **Ship it & archive:** Developer triggers `Ship it` to open the PR, handle CI/review loops, merge back, and archive the worktree cleanly.
5. **Mobile check-in:** Developer scans the Remote Control QR code to supervise active local macOS runs from iOS.

---

## Empirical Metrics and Benchmarks

* **Concurrency target:** Commonly used for `3` to `10` concurrent worktree agent runs on Apple Silicon Macs.
* **Memory and startup latency:** Exact idle RSS and worktree clone timings are `Unmeasured` (proprietary closed binary; no published benchmark suite).
* **Pricing shift:** Operated on BYO-subscription plus Pro/Cloud orchestration fees before the November 2026 wind-down.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Relies on whatever permissions the wrapped external CLIs (`Claude Code`, `Codex`) grant; does not enforce an independent `Cedar` policy engine, credential-injecting proxy, or microVM isolation layer around setup scripts and worktrees.
* **CVEs and advisories:** No public NVD CVE records disclosed for Conductor as of `2026-12-20`.
* **Vendor buyout and cloud shutdown (pain point):** Rapid shutdown of Conductor Cloud in November 2026 forced teams onto local-only workflows and exposed the fragility of closed hosted orchestration planes.
* **Vendor lock-in uncertainty (pain point):** Integration into Meta Superintelligence Labs raised unresolved questions over whether future Meta tools will stay neutral across competing model vendors.
* **macOS-only footprint (pain point):** Linux and Windows developers lacked native desktop parity.

---

## Architectural Trade-offs and Limitations

* **Closed-source acquisition risk:** Sunsetting cloud and desktop apps leave zero OSS codebase for community maintenance or self-hosting.
* **No local merge queue or blind verification:** Merges rely on GitHub PR review rather than a local sequential verify-before-merge `Refinery` queue or blind `srx-oracle` tests.
* **macOS lock-in:** Excludes Linux, Windows, SSH TUI, Web, Mobile, Tablet, and TV.
* **No full editor or indexing:** Diff-centric workspace requires dropping back to an external IDE for complex manual edits, LSP navigation, or debugging.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Low-friction macOS worktree-per-agent UX popularized side-by-side `Claude Code` and `Codex` supervision. | Closed-source proprietary codebase prevents community forks, security audits, or self-hosted maintenance. |
| Automates setup (`conductor.json`), on-device Voice Mode (`Option + V`), `Ship it` PR loops, and QR Remote Control. | Acquired by Meta (November 2026); Conductor Cloud shut down and local macOS app sunsets in early 2027. |
| Unified dashboard merges live terminals, changed-file trees, line diffs, and one-click PR actions. | macOS-only client excludes Linux, Windows, SSH TUI, Web, Tablet, and TV engineers. |
| BYO-subscription execution launches local CLIs directly instead of proxying vendor API keys. | No `Cedar` policy engine, credential proxy, OS sandbox, `Refinery` merge queue, or blind `srx-oracle` gate. |

| Opportunities | Threats |
| :--- | :--- |
| Capture displaced Conductor teams seeking an open-source, cross-platform worktree orchestrator before early 2027. | Rapid post-acquisition shutdowns erode customer trust in closed SaaS orchestration control planes. |
| Preserve proven UX patterns (`conductor.json` hooks, unified diff dashboard, Voice Mode) inside `MIT` Rust tools. | Meta Superintelligence Labs may steer future product direction toward single-vendor model lock-in. |
| Extend mobile supervision via peer-to-peer `iroh` relays instead of centralized cloud coordination. | Open-source rivals (`paradev`, `vibe-kanban`, `orca`, `emdash`) compete directly for displaced users. |
| Pair worktree-per-agent workflows with CoW snapshots and local sequential verify-before-merge queues. | Unsandboxed `conductor.json` setup scripts expose ambient host credentials to supply-chain attacks. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Replicate Conductor's clean worktree-per-agent dashboard and `Option + V` voice ergonomics inside `MIT` pure-Rust `srx-ui` to onboard displaced macOS teams.
* **WO (Weaknesses + Opportunities):** Replace proprietary closed state and Meta-sunsetted cloud sync with open local-first `srxd` + `iroh` P2P remote control across all platforms.
* **ST (Strengths + Threats):** Keep vendor-neutral multi-agent execution (native `srx-agent` plus optional `ACP` CLIs) immune to corporate acquisitions.
* **WT (Weaknesses + Threats):** Do not depend on closed cloud orchestrators or unsandboxed setup hooks; enforce `Tier2OsSandbox` and `Cedar` policies from day one.

## Competitive Positioning and TCO

| Dimension | Conductor (Melty / Meta) | Direct Rivals (`superset-paradev` / `vibe-kanban`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Former BYO-sub + Pro/Cloud fees (`Undisclosed` sunset terms); migrating off before early 2027 adds switching cost. | `superset-paradev`: `MIT` core + commercial team cloud. `vibe-kanban`: `Apache-2.0` community OSS. | `MIT` pure-Rust core; \$0 license with zero sunset or forced SaaS risk. |
| **Idle Footprint** | `Unmeasured` (closed macOS binary; no published benchmark suite). | `superset-paradev`: Electron + Chromium RAM. `vibe-kanban`: Rust `Axum` + browser tab. | `<50 MB` idle `srxd` daemon with native `gpui` desktop and `Ratatui` TUI. |
| **Offline / Air-Gap** | Cloud shut down Nov 2026; local app wraps cloud-dependent CLIs (`Claude Code`, `Codex`). | Local orchestration works offline; wrapped vendor CLIs still need cloud endpoints. | Full air-gapped operation via `srx-llm` local models and zero-SaaS `iroh` P2P sync. |
| **Extensibility** | `conductor.json` setup scripts and iOS QR pairing; no public open SDK or protocol. | `paradev`: `MCP` + `@superset_sh/sdk`. `vibe-kanban`: `MCP` + `VK_SHARED_API_BASE`. | Open `MCP`, `ACP` v2, `.agents/` rules, Task DAG IR, and `WASI 0.3` extensions. |
| **Governance / License** | Proprietary, acquired by Meta Nov 2026; maintenance-only until early 2027 sunset. | `superset-paradev`: `MIT` core. `vibe-kanban`: `Apache-2.0` (company closed Apr 2026). | `MIT` core owned openly with no single-vendor cloud kill-switch. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Displaced macOS Conductor User** | Keep running `3–10` parallel coding agents per repo after the early 2027 sunset. | Forced migration off a closed app whose cloud shut down overnight in Nov 2026. | Low: `~/conductor/workspaces/` are standard Git worktrees and `conductor.json` scripts port cleanly. | Open `MIT` `srx-ui` + `srx-vcs` with instant CoW worktrees and zero sunset risk. |
| **Cross-Platform Engineering Team** | Standardize multi-agent worktree supervision across macOS, Linux, and Windows laptops. | Conductor supports macOS only and lacks an SSH TUI for remote Linux devboxes. | Low: no proprietary server state to export once Conductor Cloud retired. | Six-surface parity across macOS, Linux, Windows, TUI, Web, Mobile, Tablet, and TV. |
| **Security-Conscious Staff Engineer** | Run parallel setup scripts and third-party CLIs without exposing SSH keys or cloud tokens. | `conductor.json` hooks and wrapped CLIs run unsandboxed with inherited host privileges. | Medium: must rewrite ad-hoc `.env` copy hooks into declared secret bindings. | `Cedar`-governed `srx-sandbox` (`Tier1MicroVm` / `Tier2OsSandbox`) with host proxy credential injection. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Conductor | Current Mitigation | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue QR pairing or spoofed local CLI binary hijacks Remote Control or task dispatch. | Built-in iOS QR pairing (`Settings -> Remote control`); internals `Undisclosed`. | Mutual Ed25519 device pairing over `iroh` QUIC plus signed agent binary digests. |
| **Tampering** | Malicious repo supplies a `conductor.json` setup script that modifies host tools or `.git/config`. | Relies on user trust and wrapped CLI prompts; no independent policy engine. | Fail-closed repo trust gate before setup hooks run; execute inside isolated CoW worktrees. |
| **Repudiation** | Closed orchestration state hides which agent or `Ship it` step pushed a bad commit. | Git history and GitHub PR logs only; no open audit schema. | Tamper-evident hash-chained `srx-audit` WAL linking task leases, diffs, and oracle receipts. |
| **Information Disclosure** | Setup scripts copy `.env` secrets into `~/conductor/workspaces/` readable by every agent CLI. | None beyond host macOS user permissions. | Quarantine `.env` secrets outside sandbox; inject short-lived tokens at host egress proxy. |
| **Denial of Service** | Cloud shutdown (Nov 2026) or `3–10` concurrent installs exhaust disk, CPU, and workflow availability. | Local maintenance-only fallback until early 2027 sunset. | Local-first `srxd` with zero mandatory cloud plus `ResourceLeaseBroker` CPU/disk/VRAM quotas. |
| **Elevation of Privilege** | Wrapped `Claude Code`, `Codex`, or setup scripts execute arbitrary commands with host privileges. | Inherits whatever permissions the wrapped external CLI grants. | Mandatory `Tier2OsSandbox` (`Seatbelt`/`Landlock`) or `Tier1MicroVm` jail with `Cedar` capability bounds. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Sudden cloud shutdown or app sunset (realized)** | Critical | High | Entire team loses remote control, hosted sync, and desktop updates. | Vendor EOL notice and read-only cloud transition (Nov 2026). | Migrate `conductor.json` hooks to open `MIT` `srx` with local-first `srxd` + `iroh`. |
| **Unsandboxed `conductor.json` setup script executes malware** | Critical | Medium | Host SSH keys, `.env` secrets, and user files compromised. | Unexpected outbound traffic or file writes outside workspace. | Re-run untrusted setup hooks strictly inside ephemeral `srx-sandbox` microVMs. |
| **Parallel worktrees exhaust SSD space on monorepos** | Medium | High | `3–10` full Git checkouts plus `node_modules` fill developer disk. | Low disk warning during workspace bootstrap. | Replace full checkouts with `APFS clonefile` / `FICLONE` CoW snapshots (`srx-vcs`). |
| **`Ship it` auto-merge breaks `main` across concurrent tasks** | High | Medium | Regressions land from conflicting parallel PRs. | Failed post-merge CI on target branch. | Enforce sequential verify-before-merge `Refinery` queue and blind `srx-oracle` gates. |
| **Linux/Windows contributors blocked from team workflow** | Medium | High | Fragmented tooling between macOS and non-macOS engineers. | Onboarding tickets and OS compatibility reports. | Ship cross-platform native `srx-ui` and SSH-ready `srx-tui`. |
| **Closed binary blocks urgent security patch after EOL** | High | High | Unpatched local bugs remain open once early 2027 maintenance ends. | Vendor sunset announcement and stalled release log. | Move critical orchestration to auditable `MIT` Rust code with full build reproducibility. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Apple Silicon macOS engineers running `3-10` concurrent `Claude Code` or `Codex` agents per repository. Post-acquisition (Nov 2026 Meta buyout), buyers are mainly displaced teams planning exits before early 2027 sunset. |
| **Positioning & Messaging** | Previously marketed as a low-friction, vendor-neutral macOS worktree dashboard featuring `conductor.json` hooks, `Option + V` Voice Mode, `Ship it` PR loops, and iOS QR Remote Control. Current posture is maintenance-only wind-down inside Meta Superintelligence Labs. |
| **Distribution & Acquisition Channels** | Distributed via `conductor.build` as a proprietary macOS binary and iOS companion app. Organic buzz came from side-by-side multi-agent UX, now eclipsed by acquisition and Cloud shutdown coverage (`TechTarget`, `MLQ.ai`, `DEV Community`). |
| **Pricing, Packaging & Monetization** | Operated on BYO-subscription CLI execution plus Pro/Cloud orchestration fees before November 2026. Exact historical revenue and sunset refund/enterprise terms remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve macOS onboarding wrapped existing local `Claude Code` and `Codex` logins in `~/conductor/workspaces/`. Teams expanded to Conductor Cloud sync and iOS QR control until the mid-November 2026 Cloud shutdown forced local-only fallback. |
| **Ecosystem, Partnerships & Moats** | Vendor-neutral CLI supervision and `conductor.json` setup automation created early category mindshare. Zero open SDK, zero OSS license, and Meta buyout dissolved hosted moats and pushed users toward open alternatives. |
| **Retention, Expansion & Risks** | Active local macOS habits retain users temporarily until early 2027 EOL. Realized cloud shutdown, missing Linux/Windows/TUI/Web support, unsandboxed `.env` copy hooks, and single-vendor lock-in fears drive urgent churn. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target every displaced macOS Conductor team facing the realized November 2026 Cloud shutdown and early 2027 desktop sunset, plus mixed-OS teams excluded by macOS-only builds. Lead with zero acquisition kill-switch risk.
* **Migration & proof-of-value:** Convert standard `~/conductor/workspaces/` Git worktrees and `conductor.json` scripts directly into `srx-vcs` CoW snapshots (`APFS clonefile`/`FICLONE`), `srxd`, and `srx-ui` (`ADR-0002`, `ADR-0006`, `FF-001` through `FF-010`). Replace `Ship it` auto-merges with `Refinery` and `srx-oracle` gates.
* **Counter-messaging:** Keep Conductor's worktree dashboard, voice dictation, and vendor-neutral multi-agent UX across six native surfaces (`srx-ui`, `srx-tui`, `iroh` remote control). Replace closed SaaS and unsandboxed `.env` hooks with `MIT` pure Rust, `srx-sandbox`, and `Cedar` policies.

---

## How Sharbh Surpasses or Uses This

### What Makes Conductor Effective Today

* Popularized the clean, low-friction Git worktree-per-agent desktop UX paired with unified diffs and automatic workspace setup hooks.
* Validated operator demand for vendor-neutral multi-agent supervision (running `Claude Code`, `Codex`, and others side by side).

### How Sharbh Outperforms or Uses It

* **Open `MIT` pure-Rust ownership (`srx-vcs` + `srxd`):** Permanently removes vendor-acquisition and cloud-shutdown risk with zero mandatory SaaS control planes (`ADR-0002`, `ADR-0006`).
* **Instant CoW worktrees & `Refinery` merge queue:** Replaces plain `git worktree` checkouts with `APFS clonefile` / Linux `FICLONE` snapshots tied to `jj` `ChangeId` stacks and sequential verify-before-merge queues (`FF-001`..`FF-010`).
* **Uniform `Cedar` sandboxing:** Confines native `srx-agent` and optional BYO-subscription ACP CLIs inside `srx-sandbox` (`Tier1MicroVm` / `Tier2OsSandbox`) with host credential injection.
* **Six-surface parity:** Ships macOS, Linux, Windows, TUI, Web, Mobile, Tablet, and TV with P2P `iroh` remote control. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Proprietary hosted coordination layers that can shut down overnight after an acquisition.
* macOS-only client distribution excluding Linux and Windows engineers.
* Unsandboxed setup scripts and wrapped agent CLIs running with ambient host credentials.

---

## Primary Sources

* [Conductor Official Site](https://conductor.build)
* [TechTarget — Enterprise Impact of Conductor Acquisition](https://www.techtarget.com)
* [MLQ.ai — Meta Acquires Conductor Coverage](https://mlq.ai)
* [DEV Community — Conductor Cloud Sunset Summary](https://dev.to)

---

## Cross-References

* [Superset / Paradev Dossier](../superset-paradev/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [Orca Dossier](../orca/README.md)
* [Emdash Dossier](../emdash/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
