# Nimbalyst

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [nimbalyst/nimbalyst](https://github.com/nimbalyst/nimbalyst) (active successor to deprecated `stravu/crystal`)
* **Access & License:** Open-source, **MIT** *(optional cloud sync or enterprise terms unverified)*
* **Language / Stack:** **TypeScript** desktop workspace, **Monaco** editor, **WYSIWYG** Markdown/mockup/Mermaid/Excalidraw editors, **Git worktrees**, **iOS/Android** apps
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`nimbalyst`** (`nimbalyst/nimbalyst`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nimbalyst/nimbalyst` | SPDX `MIT` | release `v0.86.4` | stars `2,213` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Wraps external CLIs such as `Claude Code`, `Codex`, `OpenCode`, and `GitHub Copilot`. |
| **TUI** | None | No terminal-based multiplexer or SSH TUI exists. |
| **Desktop GUI** | Native (wrapped web) | macOS, Windows, and Linux desktop app featuring Session Kanban and visual editors. |
| **IDE** | Partial | Embeds Monaco code panes plus WYSIWYG Markdown, mockups, Mermaid, and Excalidraw editors. |
| **Web** | None | No standalone browser workspace client ships upstream. |
| **Mobile** | Companion | iOS and Android companion apps monitor sessions and review diffs remotely. |
| **Tablet** | Partial | Mobile companion runs on tablets without bespoke multi-pane tablet layouts. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Crystal lineage:** Succeeds deprecated `stravu/crystal` (maintenance ended February 2026) with expanded visual editors.
* **Session Kanban states:** Tracks cards across `active`, `wait`, and `complete` lanes linked to edited files and plans.
* **Local-first open files:** Saves plans, bug lists, and docs in plain local filesystem formats shared with agents.
* **Block-level diffs:** Presents red/green inline diffs supporting accept or reject block by block.

---

## Core Concepts & Technical Mechanisms

Nimbalyst (`nimbalyst/nimbalyst`, `2,209` stars) is an `MIT` visual multi-agent desktop workspace (`v0.86.4`) succeeding `stravu/crystal`. It organizes parallel `Claude Code`, `Codex`, `OpenCode`, and `GitHub Copilot` worktrees on a Session Kanban board paired with Monaco and WYSIWYG diagram/mockup editors.

* **Session Kanban board:** Groups parallel agent runs across `active`, `wait`, and `complete` cards tied to plans and edited files.
* **One-click Git worktrees:** Assigns every session a dedicated branch and worktree to avoid directory collisions.
* **Multi-modal visual editing:** Bundles Monaco code panes alongside WYSIWYG Markdown, UI mockups, Mermaid charts, Excalidraw sketches, and data models.
* **Red/green block diffs:** Lets reviewers accept or reject agent edits block by block inside the workspace.
* **Local-first open files:** Keeps plans, bug lists, and specs in plain local formats directly readable by coding agents.
* **Mobile companion apps:** Extends session monitoring and diff inspection to iOS and Android devices.
* **Crystal continuation:** Carries forward the visual worktree pattern after `stravu/crystal` ended maintenance in February 2026.
* **Heavy JS editor stack:** Bundling Monaco, rich-text WYSIWYG, Mermaid, and Excalidraw consumes high RAM and slows cold starts.
* **Thin external CLI wrapper:** Delegates execution to third-party CLIs without in-process sandboxes, token routers, or typed Task DAGs.
* **No TUI, Web, TV, or proofs:** Omits SSH TUI, standalone Web, TV wallboards, `ChangeId` stacked diffs, `Cedar`, and blind `srx-oracle` checks.

```mermaid
flowchart LR
    Board["Session Kanban (Active / Wait / Complete)"] --> WT["One-Click Git Worktrees (Claude / Codex / OpenCode / Copilot)"]
    Board --> Editors["Monaco + WYSIWYG Markdown / Mockups / Mermaid / Excalidraw"]
    WT --> Diff["Red/Green Block Diffs"]
    Board --> Mob["iOS / Android Companion Apps"]
    Sharbh["Sharbh srx-ui (Pure Rust ropey + CoW + ChangeId + srx-oracle)"] -.supersedes.-> Board
```

---

## Release Notes and Feature Evolution

* **`v0.86.4` (verified `2026-12-20`, `2,209` stars):** Rapidly iterated `MIT` release pushed `2026-12-19` with multi-editor visual workflows and mobile companions.
* **Lineage transition:** Active visual successor following `stravu/crystal` deprecation in February 2026.
* **Optional cloud note:** Core repo is `MIT`; optional cloud sync or enterprise terms remain unverified.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Session Kanban | Orchestration | `active`, `wait`, `complete` lanes | Typed `srx-kernel` DAG Kanban |
| One-click worktrees | VCS | Branch + Git worktree per session | Zero-copy CoW + `ChangeId` stacks |
| Monaco + WYSIWYG | Editing | JS code/Markdown/Mermaid/Excalidraw | Pure-Rust `srx-editor` (`ropey` + AST) |
| Block diffs | Review | Accept/reject red/green hunks | Stacked diffs + blind `srx-oracle` |
| Local-first open files | Storage | Plain Markdown/files on disk | `CAS` + `loro` CRDT Markdown |
| iOS/Android companion | Mobile | Remote monitoring & diff check | Native 6-surface `iroh` P2P clients |

---

## Developer Workflow Analysis

1. **Create card:** Developer adds a task card on the Session Kanban board and opens a local plan/mockup in WYSIWYG editors.
2. **Spawn worktree:** One click creates a Git worktree and launches `Claude Code`, `Codex`, `OpenCode`, or `GitHub Copilot`.
3. **Review and ship:** Developer accepts or rejects red/green diff blocks and monitors progress via iOS/Android companion apps.
4. **Sharbh upgrade:** Pure-Rust `srx-editor` (`ropey` + Tree-sitter) replaces Monaco/JS bloat, `srx-vcs` provides instant CoW worktrees with `ChangeId` stacked diffs, and `Cedar` + blind `srx-oracle` verify edits before merge across all six surfaces (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,209` GitHub stars on `nimbalyst/nimbalyst`, release `v0.86.4`, pushed `2026-12-19`, SPDX `MIT`.
* **Idle desktop RSS:** Exact memory footprint of wrapped web view, Monaco, and Excalidraw remains `Unmeasured`.
* **Worktree launch time:** Multi-card spawn latency across large repositories remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Local-first open format advantage:** Plain filesystem specs avoid vendor database lock-in.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `nimbalyst/nimbalyst` `v0.86.4` as of `2026-12-20`.
* **Heavy JS editor weight (pain point):** Combining Monaco, rich-text editors, and Excalidraw drives high RAM and slow startup.
* **Unsandboxed CLI wrappers (pain point):** Third-party agent CLIs run without `Cedar` capability policies or OS sandboxes.
* **Manual proof burden (pain point):** Block-level accept/reject helps readability but skips automated blind `srx-oracle` checks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong Crystal successor momentum (`2,209` stars, `v0.86.4`, `MIT`); clean Session Kanban board; multi-modal WYSIWYG editors; one-click Git worktrees; block diffs; iOS/Android companions. |
| **Weaknesses** | Heavy wrapped-web + Monaco/Excalidraw footprint; thin unsandboxed CLI wrappers; lacks TUI, standalone Web, TV, `Cedar` policies, `ChangeId` stacks, and blind `srx-oracle` proofs. |
| **Opportunities** | Combining Session Kanban ergonomics and Markdown/diagram editing directly atop pure-Rust `ropey`, `loro` CRDTs, and automated proof gates. |
| **Threats** | High maintenance burden across multiple JS editor plugins; native pure-Rust ADEs delivering equal visual ergonomics at a fraction of the RAM. |

### Strategic Takeaways

* **SO:** Expose `srx-kernel` task states directly as a live Kanban board linked to CoW worktrees and Markdown specs on all six surfaces.
* **WO:** Replace bundled Monaco/Excalidraw JS bloat with pure-Rust `srx-editor` (`ropey` + Tree-sitter) and native vector/Mermaid rendering.
* **ST:** Back visual diff review with `Cedar` sandboxes and blind `srx-oracle` tests so humans review verified edits only.
* **WT:** Never rely on optional unverified cloud sync terms for multi-device collaboration when `iroh` + `loro` P2P exists.

---

## Competitive Positioning and TCO

| Dimension | `Nimbalyst` (`v0.86.4`) | `Vibe Kanban` | `Sharbh` (`srx-ui` + `srx-editor`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (cloud terms unverified) | Mixed OSS | `MIT` core (`$0`) | Verified permissive |
| **Idle Footprint** | Wrapped web + Monaco + JS | Web + Node/Rust | `<15 MB` `srxd` + native UI | Low native RSS |
| **Offline / Air-Gap** | Local-first open files | Local server | Full `AirgapLocal` + `loro` CRDT | Zero cloud needed |
| **Verification** | Manual block accept/reject | Manual PR review | `Cedar` + blind `srx-oracle` | Automated proof gate |
| **Surfaces** | Desktop + Mobile companion | Web + CLI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Product-Minded Dev** | Sketch specs/diagrams next to agent code. | Heavy JS RAM and zero proof gates. | Low; plain Markdown/Mermaid files. | Pure-Rust `srx-editor` + `loro`. |
| **Parallel Operator** | Manage active/waiting agents via Kanban. | No SSH TUI, Web client, or `Cedar` rules. | Low; standard Git worktrees. | Six-surface `srx-kernel` Kanban. |
| **Mobile Reviewer** | Check diffs away from the desktop. | Unverified cloud sync terms. | Zero; peer-owned keys. | Direct `iroh` QUIC pairing. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Unauthorized mobile device views companion diffs. | Companion pairing flow. | Hardware passkey + pinned `iroh` peer IDs. |
| **Tampering** | Wrapped agent alters plan/spec silently. | Git worktree separation. | `Cedar` write scopes + `ChangeId` tracking. |
| **Repudiation** | Disputed block accept/reject decision. | Local session history. | Signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | External CLI reads secrets outside workspace. | Standard host permissions. | `srx-sandbox` + `srx-proxy --broker`. |
| **Denial of Service** | Multiple Monaco/Excalidraw panes spike RAM. | OS virtual memory. | Lightweight pure-Rust `srx-editor` (`ropey`). |
| **Elevation of Privilege** | Malicious Mermaid/HTML mockup triggers JS XSS. | Wrapped webview context. | Strict origin sandbox + native Rust rendering. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Heavy JS editor leaks memory across tabs** | Low | High | Sluggish desktop experience | Memory monitor | Native pure-Rust `ropey` editor engine. |
| **External CLI breaks wrapper integration** | Medium | Medium | Kanban card stalls | Exit error | First-party `srx-agent` + optional `ACP v2`. |
| **Human approves broken block diff** | High | Medium | Bug merged to branch | Post-merge fail | Blind `srx-oracle` gate ahead of merge. |
| **Unverified cloud sync alters privacy** | High | Low | Prompt/code exposure | Policy review | Default `AirgapLocal` + `iroh` P2P. |
| **No SSH TUI on headless server** | Low | High | Cannot inspect remotely | Surface gap | Full `Ratatui` `srx-tui` parity. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Product-minded developers and parallel agent operators who want visual Session Kanban boards, WYSIWYG spec editors, and mobile diff checks. |
| **Positioning & Messaging** | Positions Nimbalyst (`v0.86.4`, `2,213` stars) as the `MIT` visual successor to deprecated `stravu/crystal`, uniting Kanban worktrees, `Monaco`, diagrams, and block diffs. |
| **Distribution & Acquisition Channels** | Acquires users via `nimbalyst/nimbalyst` on GitHub, `nimbalyst.com`, macOS/Windows/Linux desktop installers, and iOS/Android companion app stores. |
| **Pricing, Packaging & Monetization** | Ships `MIT` open-source desktop software at zero license cost; optional cloud sync or enterprise pricing terms stay `Undisclosed` and unverified. |
| **Sales Motion & Adoption Loop** | Uses PLG desktop adoption: author local Markdown/Mermaid/Excalidraw plans, launch one-click `Claude`/`Codex`/`OpenCode`/`Copilot` worktrees, and accept block diffs. |
| **Ecosystem, Partnerships & Moats** | Builds stickiness via local-first open spec files, multi-modal `Monaco`/WYSIWYG/`Excalidraw` panes, and iOS/Android companion monitoring. |
| **Retention, Expansion & Risks** | Retains visual planners; wrapped-webview JS RAM footprint, unsandboxed external CLIs, manual diff review burden, and missing SSH TUI limit engineering rigor. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target teams hitting wrapped-webview/`Monaco`/`Excalidraw` memory bloat, remote SSH TUI gaps, and unverified manual block-diff approvals.
* **Migration & proof-of-value motion:** Keep local Markdown and Mermaid specs intact inside `CAS` plus `loro` CRDTs (`ADR-0001`, `ADR-0006`) on `<15 MB` `srxd` and `srx-editor` (`ropey`). Pair `srx-vcs` (`ChangeId`), `srx-sandbox`, `srx-proxy --broker`, and blind `srx-oracle` across 6 surfaces (`iroh` mobile).
* **Counter-messaging:** Visual wrappers over unsandboxed CLIs omit `Cedar` policies, `DSSE` receipts in `srx-audit.db`, and automated verification. Sharbh pairs native Kanban ergonomics with proof-gated merges and `AirgapLocal` privacy.

---

## How Sharbh Surpasses or Uses This

### What Makes Nimbalyst Effective Today

* Replaces messy terminal tabs with a crisp Session Kanban board (`2,209` stars, `v0.86.4`, `MIT`).
* Combines one-click Git worktrees with Monaco and WYSIWYG Markdown, mockup, Mermaid, and Excalidraw editors.
* Keeps specs in local-first files and extends session checks to iOS/Android companions.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native pure-Rust workspace:** `srx-editor` (`ropey` + Tree-sitter) and `srx-ui` replace Monaco and heavy JS editors with low-RSS native rendering (`ADR-0001`).
* **CoW worktrees + `srx-kernel` Kanban:** Pairs instant CoW workspaces and `ChangeId` stacked diffs with structured task boards synced over `iroh` P2P (`ADR-0006`).
* **Automated trust and six-surface parity:** Enforces `Cedar` policies, OS sandboxes, and blind `srx-oracle` checks across CLI, TUI, Desktop, Web (`wasm32`), Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy JS editor stacks (`Monaco` plus canvas plugins) for local visual editing.
* Unsandboxed wrappers around external CLI binaries lacking capability policy planes.
* Absence of SSH TUI, standalone Web, and structured proof gates.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Nimbalyst.

---

## Primary Sources

* [nimbalyst/nimbalyst GitHub repository](https://github.com/nimbalyst/nimbalyst)
* [Nimbalyst Releases (`v0.86.4`)](https://github.com/nimbalyst/nimbalyst/releases)
* [Nimbalyst Website](https://nimbalyst.com/)

---

## Cross-References

* [Crystal / Nimbalyst Dossier (Deprecated `stravu/crystal`)](../crystal-nimbalyst/README.md)
* [Vibe Kanban Dossier](../vibe-kanban/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
