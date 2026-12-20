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
| **IDE** | Partial | Integrates with local browser preview (`/design`) and repo conventions. |
| **Web** | Partial | Cloud sandbox execution and team profile syncing (`npx taste push` / `npx taste pull`). |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Plan Mode (`/plan`, `cmd --plan`):** Writes read-only Markdown plans to `~/.commandcode/plans/<name>.md` supporting GitHub-style inline comments (`Ctrl+R` revise, `Ctrl+A` approve).
* **Design Mode (`/design`):** Opens a localhost live browser preview where clicking DOM elements attaches them directly to the chat prompt.
* **`taste-1` audit reality:** Originally marketed as a *"meta neuro-symbolic AI model with continuous reinforcement learning"*; independent CLI audits showed it is a prompt/context extraction pipeline writing human-readable Markdown profiles to `.commandcode/taste/taste.md` (not a separately trained neural model).
* **Profile sharing (`npx taste push` / `pull`):** Syncs extracted style preferences across teams and repositories.

---

## Core Concepts and Technical Mechanisms

* **Repo-local preference compilation (`taste.md`):** Scans Git history, user corrections, and transcripts to extract coding conventions into structured Markdown profiles injected into any active LLM.
* **Inline-commented Plan Mode:** Turns Markdown plans into structured review gates before multi-file edits run.
* **Point-and-click `/design` loop:** Connects live localhost DOM inspection directly back to coding prompts.
* **Unified CLI + Studio shell:** Bundles Git commit/push/pull, parallel chats, and cloud sandboxes inside one cross-OS desktop wrapper.

```mermaid
flowchart LR
    Repo["Git History + Corrections + Transcripts"] --> Pipe["taste-1 Extraction Pipeline (Prompt-Based)"]
    Pipe --> Md[".commandcode/taste/taste.md"]
    Md --> Agent["cmd CLI / Desktop Studio (Proprietary)"]
    Agent --> Plan["/plan (~/.commandcode/plans, Ctrl+A/R)"]
    Agent --> Des["/design (Localhost DOM Picker)"]
```

---

## Empirical Metrics and Benchmarks

* **CLI binary size:** Ships as a `~40 MB` packaged binary alongside global `npm`/`npx` tooling (`Unmeasured` idle RSS vs. pure-Rust `srx-agent` `<40 MB` target).
* **Preference extraction fidelity:** Independent accuracy metrics on `.commandcode/taste/taste.md` versus deterministic linter/formatter configs remain `Unmeasured`.
* **Cloud sandbox latency:** Exact provisioning timings and telemetry payload sizes remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed CLI & misleading branding:** Proprietary Node.js package obscures extraction prompts, outbound telemetry, and cloud egress behavior while over-marketing prompt extraction as a neural model.
* **Unauthenticated preference poisoning:** Syncing shared `taste.md` profiles (`npx taste push` / `pull`) lacks `TrustRank` taint protection against indirect prompt-injection rules planted by untrusted repos.
* **Unverified kernel sandboxing:** Permission cycling (`Shift+Tab`) and `--yolo` operate inside CLI hooks rather than `Landlock`/`seccomp`/microVM confinement.
* **Global `npm`/`npx` supply-chain surface:** Pulling unpinned npm packages widens local repo exposure outside curated Rust lockfiles.

---

## Architectural Trade-offs and Limitations

* **Closed-source proprietary distribution:** Cannot audit, fork, or redistribute inside `MIT` Sharbh.
* **Node.js runtime overhead:** Heavier memory and supply-chain footprint than native pure Rust.
* **No `ChangeId` provenance or blind holdouts:** Lacks immutable worktree attestations and sequential Refinery merge gates.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Transparent, human-editable Markdown preference files (`taste.md`) that survive across models without fine-tuning.
* Clean inline-commented Plan Mode (`Ctrl+R` / `Ctrl+A`) and point-and-click `/design` DOM attachment.

### How Sharbh Outperforms or Uses It

* **Pure-Rust `srx-memory` + `TrustRank`:** Clean-room extracts editable repo conventions locally with zero misleading model branding, tagging repo-imported preferences below user trust rank to stop prompt-injection poisoning (`ADR-0001`, `ADR-0005`, `ADR-0007`, `FF-MEM-001`).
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
