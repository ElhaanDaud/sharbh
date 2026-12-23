# Multica

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/multica-ai/multica` (`61,004` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Source-available / modified license (**Apache-2.0** text plus custom `# Multica License` addendum; verified via GitHub `/license` API)
* **Language / Stack:** **Go** managed agents platform with task assignment, progress tracking, and compounding skills
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `multica-ai/multica` | SPDX `NOASSERTION` | release `v0.17.1` | stars `61,150` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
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

* **Managed task-board assignment:** Models agents as assignable workers on a shared board scoped by `multica workspace` contexts.
* **Workspace context switcher:** Lists and selects active team boundaries via `multica workspace list` and `multica workspace switch`.
* **Reusable skill loop:** Stores reusable procedures produced during completed runs so subsequent tasks start with prior execution context.
* **Go server control plane:** Centralizes run state, queue dispatch, and board synchronization inside a compiled Go service (`v0.17.1`).
* **Cloud and self-host setup:** Configures SaaS or private server endpoints via `multica setup` and `multica setup self-host` with `--server-url` and `--app-url`.
* **Headless `--remote` SSH flow:** Prints a one-time browser approval link via `multica setup --remote` so headless hosts attach without a local display.
* **PAT token authentication:** Authenticates CLI workers and checks active session profiles with `multica login --token` (`PAT`) and `multica auth status`.
* **Daemon worker lifecycle:** Controls local polling workers through `multica daemon start`, `multica daemon status`, and `multica daemon restart`.
* **Local CLI discovery and logs:** Auto-detects installed agent binaries on host machines, claims remote jobs, and writes diagnostics to `~/.multica/daemon.log`.
* **Source-available license addendum:** Pairs `Apache-2.0` text with a custom `# Multica License` addendum reported as `SPDX` `NOASSERTION` on `/license`.
* **Unverified host execution:** Installs via `curl | bash` scripts without `SBOM` attestation and runs local CLIs without OS sandbox gates.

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

## SWOT Analysis

* **Strengths:** Clean managed task-board abstraction, Go control-plane backend, headless `--remote` SSH onboarding, compounding skills loop, and `61,007` stars (`v0.17.0`).
* **Weaknesses:** **SPDX `NOASSERTION` watch-item** (custom `# Multica License` addendum on `Apache-2.0`); server-first web model; `curl | bash` install docs; no local OS sandbox or CoW worktrees.
* **Opportunities:** Clean-room `MIT` task assignment and verified skill promotion (`TrustRank` + `VerifyLane::Lane0`) deliver local-first reliability ([ADR-0006](../../adr/0006-transport.md), [specs/kernel.md](../../specs/kernel.md)).
* **Threats:** Compounding unverified skills reused across tasks risk spreading poisoned heuristics or stale instructions fleet-wide.

---

## Competitive Positioning and TCO

| Dimension | Multica (`v0.17.0`) | Sharbh `srxd` + `srx-kernel` |
| --- | --- | --- |
| Primary license | `Apache-2.0` + `# Multica License` (`NOASSERTION`) | Clean-room `MIT` core |
| Idle footprint | Go server + polling `multica daemon` (`unmeasured`) | Single `srxd` (`<15 MB` base RSS) |
| Sync & offline | Central web control plane | Local-first SQLite + signed Git COBs |
| Skill promotion | Unverified compounding skills | `srx-dream` + `TrustRank` + `Lane0` |
| Local sandbox | None (host CLI execution) | `Cedar` + OS sandbox (`ADR-0007`) |
| Surface reach | Web + partial CLI | All 6 surfaces incl. TUI & Desktop |

* **Compliance and ops TCO:** Clean `MIT` licensing avoids custom-addendum legal review while local-first storage eliminates central server ops for solo/air-gapped teams.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Engineering manager / team:** Wants a shared board assigning work to local agents across machines with progress visibility.
* **Headless SSH operator:** Wants one-command remote pairing (`--remote`) without opening a local desktop browser.
* **Compliance engineer:** Wants clean `MIT` tooling free of custom `# Multica License` addenda and `curl | bash` installs.
* **Switching costs:** Low; Sharbh delivers board-based dispatch and passkey pairing with zero SaaS lock-in or custom license migration hurdles.

---

## STRIDE Threat Model

| Category | Risk in Multica (`v0.17.0`) | Mitigation in Sharbh (`srx-kernel` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Stolen PAT token claims remote daemon jobs | Passkey-bound `iroh` QUIC peer identity |
| **Tampering** | Poisoned compounding skill alters future runs | Gate skills with `TrustRank` + `Lane0` checks |
| **Repudiation** | Flat `~/.multica/daemon.log` lacks integrity | Append-only `blake3` `srx-audit.db` (`specs/kernel.md`) |
| **Information Disclosure** | Server-first board stores task data remotely | Local-first encrypted Git/CRDT storage |
| **Denial of Service** | Unbounded polling daemon or CLI loop | Single-writer `srxd` DAG + circuit breakers |
| **Elevation of Privilege** | Discovered CLIs run unsandboxed on host | `Cedar` + OS confinement (`ADR-0007`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Custom addendum contaminates core | `MIT` license allowlist breach | High | SPDX `NOASSERTION` audit | Strict clean-room study; zero copy |
| Poisoned skill spreads across tasks | Repeated flawed agent actions | High | `TrustRank` / `Lane0` gate fail | Require verification before promotion |
| `curl | bash` installer compromised | Supply-chain host breach | High | Missing SBOM/checksum | Ship signed reproducible binaries |
| Central server unreachable offline | Worker polling stalls | Medium | Network timeout | Local-first `srx-kernel.db` (`specs/kernel.md`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering teams and managers who coordinate local coding CLIs across machines through a shared web task board. |
| **Positioning & Messaging** | Markets a managed agents platform (`v0.17.1`, `61,150` stars) that turns local CLIs into assignable teammates with compounding skills. |
| **Distribution & Acquisition Channels** | Acquires users via `multica-ai/multica` on GitHub, `multica setup` for cloud or self-host, `--remote` SSH URLs, and `curl | bash` scripts. |
| **Pricing, Packaging & Monetization** | Pairs a source-available Go stack (`Apache-2.0` + `# Multica License` addendum, SPDX `NOASSERTION`) with Multica Cloud; cloud pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Uses PLG onboarding: run `multica setup`, start `multica daemon` to discover local CLIs, assign board tasks, and save skills. |
| **Ecosystem, Partnerships & Moats** | Builds workflow lock-in around workspace boards, auto-discovered local agent CLIs, and compounding skill stores across completed runs. |
| **Retention, Expansion & Risks** | Retains teams via shared web progress tracking; custom `# Multica License` terms, offline server stalls, and unsandboxed CLI execution risk enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target compliance teams blocked by the `# Multica License` addendum (`NOASSERTION`) and engineers stalled when central task-board servers go offline.
* **Migration & proof-of-value motion:** Move task boards to `MIT` `srxd` (`<15 MB` RSS) and `srx-kernel.db` with `iroh` and `loro` local-first sync (`ADR-0006`). Gate learned skills via `srx-dream`, `TrustRank`, and `VerifyLane::Lane0` with `Cedar` (`ADR-0007`).
* **Counter-messaging:** Source-available addenda and `curl | bash` installers create legal and supply-chain friction; Sharbh delivers signed `MIT` binaries, local-first Git/CRDT sync, and all 6 native surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes Multica Effective Today

* Popular (`61,004` stars) task-board abstraction for assigning work to managed agents.
* Built-in workflow for turning completed runs into reusable skills.
* Compiled Go backend provides straightforward server deployment.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **MIT clean-room runtime:** Delivers full task assignment, dispatch, and skill curation under pure `MIT` licensing with zero custom addenda ([ADR-0006](../../adr/0006-transport.md)).
* **Local-first Git + `loro` sync:** Stores boards, specs, and docs in local `srx-kernel.db` and signed Git COBs without requiring SaaS servers ([specs/kernel.md](../../specs/kernel.md)).
* **Verified skill promotion:** Gates learned heuristics through `srx-dream`, `TrustRank`, and `VerifyLane::Lane0` checks before reuse ([ADR-0007](../../adr/0007-sandbox.md)).
* **Six-surface reach:** Ships native CLI, TUI, `gpui` Desktop, Web, Mobile, Tablet, and TV clients.

### Structural Weaknesses Sharbh Refuses to Inherit

* Custom `Apache-2.0` license restrictions incompatible with Sharbh's clean-room `MIT` allowlist.
* Server-first architecture that breaks airgapped and offline engineering workflows.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Multica.

---

## Primary Sources

* [multica-ai/multica GitHub Repository](https://github.com/multica-ai/multica)
* [Multica Releases (`v0.17.0`)](https://github.com/multica-ai/multica/releases)
* [multica-ai/multica Issues](https://github.com/multica-ai/multica/issues)
* [multica-ai/multica README](https://github.com/multica-ai/multica/blob/main/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
