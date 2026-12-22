# Command Code (`cmd` / `taste-1`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Command Code](https://commandcode.ai) | [Command Code Docs](https://commandcode.ai/docs)
* **Access & License:** **Proprietary** commercial CLI and desktop studio (`npm i -g`; closed-source Node.js package)
* **Language / Stack:** **Node.js / TypeScript** (`~40 MB` single `cmd` binary) plus macOS/Windows/Linux Desktop App/Studio with bundled runtime and cloud sandboxes
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Command Code**
<!-- srx:research:start -->
* **Verified Snapshot:** source `commandcode.ai` (`cmd` CLI + Desktop Studio + `.commandcode/taste/taste.md`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cmd` (`~40 MB` single binary) ships `/loop`, `/compact`, `/fork`, `/btw`, `--add-dir`, `--yolo`, and `cmd update`. |
| **TUI** | Full | Interactive terminal sessions; `Shift+Tab` cycles permission modes; `/plan` opens read-only plan review. |
| **Desktop GUI** | Full | Command Code Desktop App / Studio (macOS, Windows, Linux) with file browser, diff viewer, terminal drawer, and Git actions. |
| **IDE** | Partial | Connects to local browser preview (`/design`) and repository convention profiles. |
| **Web** | Partial | Cloud sandbox execution and team profile sync (`npx taste push` / `npx taste pull`). |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet client ships. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Plan Mode (`/plan`, `cmd --plan`):** Writes read-only Markdown plans to `~/.commandcode/plans/<name>.md` with inline comments (`Ctrl+R` revise, `Ctrl+A` approve).
* **Design Mode (`/design`):** Opens a localhost live browser preview where DOM element clicks attach straight to the chat prompt.
* **`taste-1` audit reality:** Marketed as a *"meta neuro-symbolic AI model with continuous reinforcement learning"*; independent CLI audits showed a prompt-based extraction pipeline that writes `.commandcode/taste/taste.md`.
* **Profile sharing (`npx taste push` / `pull`):** Syncs extracted style preference files across teams and repositories via npm wrappers.
* **Headless bypass (`--yolo`):** Disables interactive confirmation prompts inside the Node.js CLI loop.

---

## Core Concepts & Technical Mechanisms

* **Repo-local preference compilation (`.commandcode/taste/taste.md`):** Scans Git history, user corrections, and session transcripts to compile coding conventions into human-readable Markdown profiles.
* **Model-agnostic prompt injection:** Appends `taste.md` rules into the active system context so style preferences persist when operators switch LLM providers.
* **Inline-commented Plan Mode (`/plan`):** Stores draft plans at `~/.commandcode/plans/<name>.md` and exposes `Ctrl+A` approval and `Ctrl+R` revision gates before edits run.
* **Point-and-click `/design` loop:** Connects a localhost browser DOM picker back to coding prompts so UI tweaks reference exact elements.
* **Unified CLI + Studio shell:** Bundles file browsing, diff viewing, terminal drawers, Git actions, and parallel chats in one cross-OS desktop app.
* **Permission cycling (`Shift+Tab`):** Steps between interactive approval levels inside the TUI without restarting the active agent session.
* **Session ergonomics (`/loop`, `/compact`, `/fork`, `/btw`):** Provides inline slash commands for context compaction, branch forks, side questions, and repeated tasks.
* **Multi-directory workspace flag (`--add-dir`):** Attaches external source folders into one `cmd` session context for cross-repo changes.
* **Cloud sandbox delegation:** Runs remote edits inside vendor-hosted cloud sandboxes with exact provisioning details kept `Undisclosed`.
* **Team profile registry (`npx taste push` / `pull`):** Publishes and fetches shared `taste.md` artifacts across engineering teams without cryptographic signing.

```mermaid
flowchart LR
    Repo["Git History + Corrections + Transcripts"] --> Pipe["taste-1 Extraction Pipeline (Prompt-Based)"]
    Pipe --> Md[".commandcode/taste/taste.md"]
    Md --> Agent["cmd CLI / Desktop Studio (Proprietary)"]
    Agent --> Plan["/plan (~/.commandcode/plans, Ctrl+A/R)"]
    Agent --> Des["/design (Localhost DOM Picker)"]
```

---

## Release Notes and Feature Evolution

| Milestone / Release | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **CLI launch (`cmd`)** | Shipped `~40 MB` packaged binary via `npm i -g` with `/loop`, `/compact`, `/fork`, `/btw`. | Established terminal-first coding loop with session management commands. |
| **`taste-1` introduction** | Added `.commandcode/taste/taste.md` extraction and `npx taste push` / `pull`. | Enabled editable repo style memory, though marketing overstated prompt extraction as RL. |
| **Plan & Design Modes** | Added `/plan` (`Ctrl+A`/`Ctrl+R`) and `/design` localhost DOM picker. | Connected visual inspection and structured Markdown review to multi-file edits. |
| **Desktop Studio expansion** | Added macOS, Windows, and Linux GUI plus cloud sandboxes. | Unified terminal and GUI workflows behind a closed-source Node.js stack. |

* **Release cadence:** Public changelog dates and versioned release tags remain `Undisclosed`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact / Key | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `.commandcode/taste/taste.md` | Repo-local | Human-editable Markdown profile holding extracted coding conventions. |
| `~/.commandcode/plans/<name>.md` | User-local | Read-only draft plans written by `/plan` or `cmd --plan`. |
| `Shift+Tab` | TUI keybind | Cycles interactive permission modes during a live session. |
| `Ctrl+A` / `Ctrl+R` | Plan Mode | Approves or requests revisions on annotated Markdown plan files. |
| `--add-dir` / `--yolo` | CLI flags | Mounts extra directories or skips confirmation prompts. |
| **Full config schema** | Global / Repo | Exact JSON/YAML schema keys and telemetry opt-out flags remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Install and launch:** Operator installs `cmd` globally via `npm i -g` and opens the repo in CLI or Desktop Studio.
2. **Extract conventions:** Extraction pipeline reads Git history and corrections to generate `.commandcode/taste/taste.md`.
3. **Draft and review plan:** Developer invokes `/plan` (`cmd --plan`), inspects the Markdown file, adds inline comments, and presses `Ctrl+R` or `Ctrl+A`.
4. **Apply visual edits:** Developer opens `/design`, clicks a localhost DOM element, and sends the element context into the active prompt.
5. **Sync team rules:** Team shares preferences via `npx taste push` and `npx taste pull`, accepting unauthenticated Markdown payloads.

---

## Empirical Metrics and Benchmarks

* **CLI binary size:** Ships as a `~40 MB` packaged binary alongside global `npm`/`npx` tooling (`Unmeasured` idle RSS vs. pure-Rust `srx-agent` `<40 MB` target).
* **Preference extraction fidelity:** Independent accuracy metrics on `.commandcode/taste/taste.md` versus deterministic linter configs remain `Unmeasured`.
* **Cloud sandbox latency:** Provisioning latency, CPU/RAM quotas, and outbound telemetry payload sizes remain `Undisclosed`.
* **Benchmark suites:** No verified `SWE-bench` or multi-agent throughput score is published (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Closed binary & opaque telemetry:** Proprietary Node.js package hides extraction prompts, network endpoints, and cloud egress payloads from security audits.
* **Unauthenticated preference poisoning:** Syncing shared `taste.md` files (`npx taste push` / `pull`) lacks `TrustRank` taint protection against indirect prompt injection.
* **Soft permission gates:** `Shift+Tab` permission cycling and `--yolo` execute inside CLI hooks rather than `Landlock`, `seccomp`, or microVM boundaries.
* **Global `npm`/`npx` supply-chain surface:** Unpinned global packages widen local execution exposure outside curated Rust lockfiles.
* **CVE record:** No public CVE advisory was confirmed in this snapshot (`Undisclosed` due to closed-source packaging).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Human-readable `.commandcode/taste/taste.md` survives model switches; `/plan` inline comments and `/design` DOM picking reduce prompt friction; ships CLI and Desktop Studio together. |
| **Weaknesses** | Closed-source proprietary Node.js stack; misleading `taste-1` neuro-symbolic branding; unauthenticated `npx taste` sync; no kernel sandbox or `ChangeId` provenance. |
| **Opportunities** | Demand for persistent repo style memory and visual DOM-to-prompt workflows continues to grow across ADE teams. |
| **Threats** | Open-source pure-Rust ADEs and transparent MCP/ACP harnesses erode trust in opaque proprietary CLIs that market prompt templates as trained models. |

### Strategic Takeaways

* Replicate editable Markdown preference compilation and `/plan`/`/design` UX cleanly inside pure-Rust `MIT` crates.
* Reject opaque Node.js packaging, over-claimed model branding, and untrusted preference sync.

---

## Competitive Positioning and TCO

| Option | License & Distribution | Idle Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Command Code (`cmd`)** | Proprietary Node.js binary (`npm i -g`) | `~40 MB` binary; `Unmeasured` RSS; cloud sandboxes weaken air-gap posture | Commercial pricing `Undisclosed`; closed preference/prompt lock-in |
| **OpenCode (`opencode`)** | Open-source reference (see dossier) | Lighter transparency than closed CLI; still requires separate sandbox hardening | Zero license fee; community maintenance |
| **Sharbh (`srx-agent` + `srx-ui`)** | Pure-Rust **`MIT`** workspace | `<40 MB` `srx-agent` target; full offline `Airgap-Local` support | Zero license cost; open `srx-memory` Markdown + `ADR` formats |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Solo full-stack developer** | Capture repo style rules once and keep UI tweaks fast via live DOM picking. | Low switching friction: export `taste.md` rules into `srx-memory` under user-verified trust rank. |
| **Staff engineer / team lead** | Share repeatable coding conventions and plan gates across developers. | Moderate lock-in around `npx taste push` / `pull` and closed Desktop Studio habits; migrate to signed Git-tracked rules. |
| **Regulated enterprise team** | Audit outbound telemetry, prompts, and sandbox isolation for every coding agent. | High churn away from proprietary closed binaries to auditable `MIT` Rust with `Cedar` policies and offline air-gap modes. |

---

## STRIDE Threat Model

| Threat | Mechanism in Command Code | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Shared `taste.md` profiles fetched via `npx taste pull` lack publisher signatures. | Tag repo-imported preferences below user `TrustRank` in `srx-memory`. |
| **Tampering** | Malicious repo edits `.commandcode/taste/taste.md` to inject hidden tool directives. | Enforce taint separation and read-only policy checks in `srx-sandbox`. |
| **Repudiation** | Closed Node.js package omits `ChangeId` attestations for plan approvals. | Record signed `HolisticCheckpoint` and `ChangeId` receipts per task. |
| **Information Disclosure** | Undisclosed telemetry and cloud sandbox uploads expose private repo context. | Run local-first `Airgap-Local` mode with host credential-injecting egress proxy. |
| **Denial of Service** | Unbounded `/loop` iterations or Node.js memory spikes stall local sessions. | Apply Task DAG step caps, SQLite spend circuit breakers, and cgroup limits. |
| **Elevation of Privilege** | `--yolo` disables CLI prompts without kernel confinement. | Keep OS confinement (`Landlock`/`seccomp`/Seatbelt/microVM) active behind `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Poisoned `taste.md` steers agent edits** | High | Medium | Diff review / taint alert | Isolate imported rules below user `TrustRank` before prompt assembly. |
| **Unpinned `npx taste` executes malicious code** | High | Medium | Lockfile / hash check | Remove global `npm`/`npx` dependency in pure-Rust `srx` builds. |
| **`/plan` approval drifts from executed diff** | Medium | Medium | Post-edit check | Bind Task DAG approvals to `ChangeId` worktrees and blind holdouts. |
| **Opaque cloud sandbox drops offline work** | Medium | High | Local fallback check | Run edits locally inside `srx-sandbox` with optional remote runners. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Full-stack solo developers and small engineering teams seeking persistent cross-model style memory (`taste.md`) and point-and-click UI editing. |
| **Positioning & Messaging** | Markets `Command Code` (`cmd` CLI plus Desktop Studio) and `taste-1` as a *"meta neuro-symbolic AI model with continuous RL"*, though audits show prompt extraction. |
| **Distribution & Acquisition Channels** | Distributes via global `npm i -g` (`~40 MB` `cmd` binary), `npx taste push`/`pull` profile wrappers, `commandcode.ai`, and macOS/Windows/Linux Desktop Studio downloads. |
| **Pricing, Packaging & Monetization** | Closed-source proprietary commercial CLI, Desktop Studio, and cloud sandboxes; exact tier pricing and self-serve rates remain `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers install `cmd`, generate `.commandcode/taste/taste.md`, use `/plan` and `/design` DOM picking, and share team profiles via `npx taste`. |
| **Ecosystem, Partnerships & Moats** | Creates workflow lock-in around model-agnostic `taste.md` portability, `~/.commandcode/plans/` reviews, and closed team profile syncing. |
| **Retention, Expansion & Risks** | Risks developer backlash over overstated `taste-1` RL claims, opaque Node.js telemetry, unauthenticated `npx taste` poisoning, and soft `--yolo` permissions. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams distrusting opaque Node.js `npm i -g` binaries, overstated `taste-1` model branding, or unauthenticated `npx taste pull` preference poisoning.
* **Migration & proof-of-value:** Import `.commandcode/taste/taste.md` rules into pure-Rust `srx-memory` under user-verified `TrustRank` (`FF-MEM-001`, `ADR-0005`), pairing `srx-ui` DOM-to-AST picking with kernel `srx-sandbox` (`ADR-0007`).
* **Counter-messaging:** Why trust closed Node.js prompt extraction and soft `--yolo` flags when `MIT` pure-Rust Sharbh ships transparent `srx-memory`, `ChangeId` plan proofs, and `Airgap-Local` safety?

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Transparent, human-editable Markdown preference files (`taste.md`) that survive model switches without fine-tuning.
* Clean inline-commented Plan Mode (`Ctrl+R` / `Ctrl+A`) and point-and-click `/design` DOM attachment.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-memory` + `TrustRank`:** Extracts editable repo conventions locally with zero misleading model branding, tagging repo-imported preferences below user trust rank (`ADR-0001`, `ADR-0005`, `ADR-0007`, `FF-MEM-001`).
* **Unified `srx-ui` Design Mode + Plan Mode:** Delivers DOM-to-AST visual batching (`tree-sitter` / `ast-grep-core`) and Task DAG plan approval inside one native GPU/TUI app (`ADR-0002`, `ADR-0003`).
* **Kernel-backed permissions (`srx-sandbox`):** Replaces soft CLI permission toggles with `Cedar` policies and OS confinement (`Landlock`/`seccomp`/Seatbelt/microVM) (`ADR-0004`, `ADR-0006`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never market prompt-extraction pipelines as trained neuro-symbolic AI models.
* Never sync unauthenticated Markdown preference files without `TrustRank` injection checks.
* Never depend on closed-source global `npm`/`npx` installers for core ADE loops.

---

## Primary Sources

* [Command Code Official Site](https://commandcode.ai)
* [Command Code Documentation](https://commandcode.ai/docs)
* [OpenCode Core Dossier](../opencode/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 18.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
