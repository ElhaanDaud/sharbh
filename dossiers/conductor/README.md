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
