# Multica

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/multica-ai/multica` (`61,004` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Source-available / modified license (**Apache-2.0** text plus custom `# Multica License` addendum; verified via GitHub `/license` API)
* **Language / Stack:** **Go** managed agents platform with task assignment, progress tracking, and compounding skills
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `multica-ai/multica` | SPDX `NOASSERTION` | release `v0.17.0` | stars `61,007` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Manages platform configuration and worker registration. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | None | No native GPU desktop client. |
| **IDE** | None | No IDE plugin. |
| **Web** | Full | Primary control plane for assigning tasks and monitoring managed agent runs. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Setup modes:** `multica setup` connects to Multica Cloud, `multica setup self-host --server-url <url> --app-url <url>` targets private servers, and `multica setup --remote` prints a headless login URL.
* **Auth and workspace CLI:** `multica login --token <pat>`, `multica auth status`, `multica workspace list`, and `multica workspace switch <slug>` manage PAT sessions and active workspaces.
* **Daemon worker control:** `multica daemon start|status|restart` manages local worker polling and writes diagnostics to `~/.multica/daemon.log`.

---

## Core Concepts and Technical Mechanisms

* **Managed task assignment:** Treats agents as assignable workers on a shared progress board across `multica workspace` contexts.
* **Compounding skill loop:** Saves reusable skills generated during completed runs so later tasks start with earlier procedural context.
* **Run progress tracking:** Exposes task lifecycle states from queued work through completion in a web dashboard and `multica daemon status` checks.
* **Go server backend:** Centralizes coordination logic inside a compiled Go service (`--server-url`, `--app-url`) rather than shell wrappers.
* **Daemon CLI discovery:** `multica daemon start` auto-detects installed local coding CLIs, authenticates with `multica login --token`, claims remote task runs, and streams logs to `~/.multica/daemon.log`.
* **Headless SSH onboarding:** `multica setup --remote` prints a one-time approval URL so headless servers and containers attach without a local browser.

```mermaid
flowchart LR
    Board["Web Task Board"] --> Server["Go Control Plane (v0.17.0)"]
    Server --> Daemon["multica daemon Worker (~/.multica/daemon.log)"]
    Daemon --> Clis["Discovered Local Agent CLIs"]
    Clis --> Skills["Compounding Skills Store"]
```

---

## Release Notes and Feature Evolution

* **`v0.17.0` (`pushed 2026-12-20`, `61,007` stars, `Apache-2.0` plus `# Multica License`):** Combines a Go task-board server, `multica daemon` local worker discovery, self-hosted and `--remote` headless setup flows, and compounding reusable skills.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Path | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Cloud / self-host setup** | `multica setup`, `multica setup self-host --server-url --app-url` | Saves server profile and starts daemon | Local-first `srxd` (zero SaaS needed) |
| **Headless remote auth** | `multica setup --remote`, `multica login --token <pat>` | Prints login URL or uses PAT token | `srx-net` passkey / `iroh` pairing |
| **Auth inspection** | `multica auth status` | Reports active login and profile | `srx doctor` |
| **Worker daemon** | `multica daemon start|status|restart` | Polls server and claims runs | Single-writer `srxd` Task DAG |
| **Workspace switching** | `multica workspace list|switch <slug>` | Changes active default workspace | `srx` worktree context switcher |
| **Daemon log path** | `~/.multica/daemon.log` | Local troubleshooting output | Structured `srx-audit.db` |

---

## Developer Workflow Analysis

1. **Authenticate host:** Developer runs `multica setup` (or `multica setup --remote` over SSH) and verifies session state with `multica auth status`.
2. **Start local worker:** Developer launches `multica daemon start` so the worker discovers local coding CLIs and polls assigned jobs.
3. **Assign and switch:** Developer assigns issues on the web task board and switches contexts using `multica workspace switch <slug>`.
4. **Reuse skills:** Completed runs populate reusable skills so later tasks start with prior procedural context.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `61,007` GitHub stars (`multica-ai/multica`, release `v0.17.0`, pushed `2026-12-20`).
* **Runtime footprint:** Compiled Go control plane plus local polling daemon; exact idle RSS versus `<15 MB` `srxd` remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **License addendum risk:** Custom `# Multica License` terms atop `Apache-2.0` violate Sharbh's clean-room `MIT` allowlist.
* **Skill poisoning hazard:** Compounding skills reused across tasks lack signed `TrustRank` provenance or deterministic verification gates.
* **Installer supply chain:** Upstream docs promote `curl | bash` installation scripts outside verified SBOM checksums.
* **No local sandbox:** Local daemon executes discovered agent CLIs without OS sandbox or `Cedar` capability isolation.

---

## Architectural Trade-offs and Limitations

* **Custom license addendum:** Adds `# Multica License` restrictions on top of `Apache-2.0`. Sharbh forbids copying code, prompts, or schemas from this repository.
* **Web-centric control plane:** Requires a central service instead of local-first Git/CRDT storage and offline resilience.
* **No local CoW or `Cedar` core:** Lacks built-in `clonefile`/`FICLONE` worktrees, `Cedar` per-tool gating, and blind holdout testing.
* **Compounding skill trust risk:** Reuses learned skills across tasks without signed `TrustRank` provenance boundaries.

---

## How Sharbh Surpasses or Uses This

### What Makes Multica Effective Today

* Popular (`61,004` stars) task-board abstraction for assigning work to managed agents.
* Built-in workflow for turning completed runs into reusable skills.
* Compiled Go backend provides straightforward server deployment.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **MIT clean-room runtime:** Delivers full task assignment, dispatch, and skill curation under pure `MIT` licensing with zero custom addenda.
* **Local-first Git + `loro` sync:** Stores boards, specs, and docs in local `srx-kernel.db` and signed Git COBs without requiring SaaS servers.
* **Verified skill promotion:** Gates learned heuristics through `srx-dream`, `TrustRank`, and `VerifyLane::Lane0` checks before reuse.
* **Six-surface reach:** Ships native CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV clients.

### Structural Weaknesses Sharbh Refuses to Inherit

* Custom `Apache-2.0` license restrictions incompatible with Sharbh's clean-room `MIT` allowlist.
* Server-first architecture that breaks airgapped and offline engineering workflows.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Multica.

---

## Primary Sources

* [multica-ai/multica GitHub Repository](https://github.com/multica-ai/multica)
* [Multica Releases (`v0.17.0`)](https://github.com/multica-ai/multica/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
