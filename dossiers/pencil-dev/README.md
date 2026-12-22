# Pencil.dev (`pen.dev`)

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Pencil.dev](https://www.pencil.dev)
* **Access & License:** **Proprietary** core desktop app, IDE extensions, and CLI (free with BYOK models; exact EULA text unverified); `.pen` JSON file format is open and human-readable
* **Language / Stack:** Closed-source desktop/CLI runtime (implementation language unverified), local MCP server, Git-tracked `.pen` JSON design files
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pencil.dev (`pen.dev`)**
<!-- srx:research:start -->
* **Verified Snapshot:** source `pencil.dev` (`pen.dev`) | license `Proprietary` (`.pen` JSON format open) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Bundled CLI supports local MCP binding and headless design file operations. |
| **TUI** | None | Vector canvas workflow requires a graphical display. |
| **Desktop GUI** | Full | Primary `pen.dev` desktop app edits local `.pen` vector files beside source code. |
| **IDE** | Full | Connects to `Claude Code`, `Cursor`, `Codex`, and IDE workflows via **Settings > MCP**. |
| **Web** | None | Local-file-first desktop design model rather than cloud-blob canvas. |
| **Mobile** | None | No native mobile studio ships. |
| **Tablet** | None | No native tablet app ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Local MCP registration:** Enabling integration under **Settings > MCP** binds the Pencil MCP server into external agents (checked via `/mcp` or `claude mcp list`).
* **Bidirectional agentic `.pen` editing:** Agents draw frames, boxes, and text on canvas via MCP and emit `React`, `Next.js`, `Tailwind`, `Vue`, or `Svelte` code.
* **Git-native `.pen` JSON format:** Keeps design specs as structured text beside source code for Git diffs, branches, and PR reviews.
* **Open community counterpart:** Separate ecosystem efforts such as `openpencil.dev` explore open MCP canvases outside the proprietary binary.

---

## Core Concepts & Technical Mechanisms

* **Repo-local design artifacts (`.pen`):** Eliminates cloud-only `Figma` handoff silos by keeping `JSON` layout graphs inside Git history beside code.
* **Two-way `MCP` canvas protocol:** Lets coding agents create, inspect, and revise `UI` layouts programmatically while humans drag and polish on canvas.
* **Visual-to-code round-trip:** Exports adjusted `.pen` nodes into `React`, `Next.js`, `Tailwind`, `Vue`, or `Svelte` components.
* **BYOK local-first posture:** Avoids mandatory proprietary cloud AI subscriptions for basic desktop canvas work.
* **Local MCP discovery (`Settings > MCP`):** Registers tool endpoints directly inside `Claude Code`, `Cursor`, and `Codex` via `/mcp` checks.
* **Human-readable `JSON` diffing:** Stores layout hierarchies as structured text compatible with standard `Git` branches and code review.
* **Bundled CLI companion:** Assists headless `.pen` inspection and local `MCP` process binding outside the desktop window.
* **Closed runtime boundary:** Ships proprietary desktop and `CLI` binaries with implementation language kept `Undisclosed`.
* **Line-level merge fragility:** Raw `JSON` layout files lack `CRDT` or `AST`-aware structural merging under concurrent team edits.
* **Separate-window workflow:** Isolates canvas editing from live DOM previews, compiler diagnostics, and `srx-verify` checks.

```mermaid
flowchart LR
    Git["Git Repo (.pen JSON + Source)"] --> App["pen.dev Desktop Canvas (Proprietary)"]
    App --> Mcp["Local MCP Server"]
    Mcp --> Agent["Claude Code / Cursor / Codex"]
    Agent -- "Draw / update frames" --> Mcp
    Agent -- "Generate UI code" --> Git
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **`.pen` open format launch** | Stored vector UI layouts as Git-tracked `.pen` JSON files alongside code. | Allowed branch/diff review of designs without cloud blobs. |
| **Local MCP integration** | Added **Settings > MCP** binding for `Claude Code`, `Cursor`, and `Codex`. | Enabled two-way canvas drawing and framework code export. |
| **Public changelog** | Dated version tags and full EULA text remain `Undisclosed` in this snapshot. | Blocks long-term license certainty for commercial ADE embedding. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `.pen` files | Repo-local | Open, human-readable JSON design graphs versioned in Git. |
| **Settings > MCP** | App-global | Exposes local MCP server to external coding agents (`/mcp`, `claude mcp list`). |
| BYOK model settings | App-global | Supplies external model keys without mandatory vendor AI subscriptions. |
| **Full config / keymap schema** | Desktop app | Complete internal schema and keymaps remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Create `.pen` spec:** Designer or developer initializes a repo-local `.pen` JSON file next to UI source code.
2. **Bind MCP server:** Operator enables **Settings > MCP** and verifies registration via `/mcp` or `claude mcp list`.
3. **Iterate with agent:** Human adjusts frames visually while agent updates nodes via MCP tool calls.
4. **Export UI code:** Agent translates refined `.pen` nodes into `React`, `Next.js`, `Tailwind`, `Vue`, or `Svelte`.
5. **Review in Git:** Team inspects text diffs of both `.pen` JSON and generated components during PR review.

---

## Empirical Metrics and Benchmarks

* **Adoption and canvas frame rate:** Active user counts, large-file JSON diff sizes, and canvas FPS remain `Undisclosed`.
* **JSON merge conflict rate:** Concurrent team `.pen` edit conflict frequency remains `Unmeasured`.
* **Design-to-code fidelity:** Component reuse scores versus raw visual inspection remain `Unmeasured`.
* **Idle RSS:** Desktop app RAM footprint vs. native `srx-ui` remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed binary prevents auditing:** Proprietary desktop and CLI code blocks independent security review or clean forks.
* **Unverified EULA terms:** Free BYOK access does not guarantee open redistribution or permanent offline continuity.
* **Unconstrained MCP writes:** Unrestricted agent write tools risk clobbering manual canvas work without atomic checkpoints.
* **Raw JSON merge conflicts:** Concurrent edits trigger noisy line-level Git conflicts without `CRDT` or structural merge.
* **Split window focus:** Switching between `pen.dev` and the editor breaks tight DOM-preview and compiler feedback loops.
* **CVE record:** No published CVE advisory was confirmed in this snapshot (`Undisclosed`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Open Git-native `.pen` JSON format; two-way local MCP canvas workflow; BYOK posture avoids forced AI subscriptions. |
| **Weaknesses** | Proprietary closed core binary; unverified EULA; noisy raw JSON merge conflicts; separate window disconnected from compiler and live DOM previews. |
| **Opportunities** | Growing demand for repo-local, agent-editable UI specs versioned beside source code. |
| **Threats** | Open-source native canvases (`OpenPencil` `MIT`, Sharbh `srx-ui` Design Mode) remove proprietary lock-in and add `CRDT` merging. |

### Strategic Takeaways

* Build repo-local design spec editing and bidirectional agent tools directly inside `srx-ui` Design Mode.
* Use `loro` CRDT merging and `HolisticCheckpoint` rollbacks to eliminate noisy JSON conflicts and clobbered edits.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Pencil.dev (`pen.dev`)** | Proprietary app; open `.pen` JSON | Closed desktop binary (`Unmeasured` RSS); local-first files | Free with BYOK; unverified EULA & binary lock-in |
| **OpenPencil (`v0.18.0`)** | `MIT` Tauri + `CanvasKit` + `Taffy` WASM | Heavy webview + dual WASM heap | Zero license fee; open `.fig` codec |
| **Sharbh (`srx-ui` Design Mode)** | Pure-Rust **`MIT`** native GPU pane | Native `taffy` + `loro` CRDT; full `Airgap-Local` | Zero license cost; unified code + preview + DAG window |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Frontend / product engineer** | Keep UI specs next to code and iterate with agents visually. | Low switching cost: open `.pen` JSON is readable and portable to `srx-ui`. |
| **Design systems lead** | Avoid noisy merge conflicts across concurrent team layout edits. | Moderate churn away from raw JSON files toward `loro` CRDT-backed specs. |
| **Enterprise security team** | Audit every local binary and MCP tool mutating source repos. | Hard barrier with closed `pen.dev`; satisfied by auditable `MIT` `srx-ui`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Pencil.dev | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Local MCP registration lacks formal cryptographic caller binding. | Authenticate local MCP tools via `SO_PEERCRED` sockets in `srxd`. |
| **Tampering** | Agent MCP writes can overwrite manual visual canvas edits. | Wrap every design mutation in `HolisticCheckpoint` + `ChangeId`. |
| **Repudiation** | Separate app edits lack unified commit-level task provenance. | Attribute code and design mutations together via `srx-vcs` `ChangeId`. |
| **Information Disclosure** | Closed binary telemetry/egress behavior cannot be audited. | Run `srx-ui` Design Mode locally inside `Airgap-Local` defaults. |
| **Denial of Service** | Massive `.pen` JSON diffs stall Git reviews and editors. | Use compact structural specs + `loro` CRDT deltas in `srx-collab`. |
| **Elevation of Privilege** | Unchecked MCP servers execute broad file writes outside scope. | Gate MCP tool scopes behind default-deny `Cedar` policies. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Agent overwrites manual layout edits** | High | Medium | Visual diff mismatch | Snapshot state atomically via `HolisticCheckpoint` before edits. |
| **Concurrent `.pen` JSON merge conflict** | Medium | High | Git conflict marker | Store collaborative design deltas with `loro` CRDT merging. |
| **Closed app changes terms or discontinues** | High | Low | License notice | Own native pure-Rust `MIT` viewer/editor inside `srx-ui`. |
| **Generated code drifts from repo tokens** | Medium | Medium | Build / visual check | Validate exported components inside `srx-verify` against `brand/tokens.toml`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Frontend engineers, design-system leads, and product teams who version UI layouts beside `React`, `Next.js`, `Tailwind`, `Vue`, or `Svelte` code. Security buyers hesitate because the desktop binary is closed-source. |
| **Positioning & Messaging** | Positions as a local-first, Git-native visual canvas that replaces cloud `Figma` handoffs with `.pen` JSON specs editable by humans and `MCP` agents. Messages zero mandatory cloud AI subscriptions via `BYOK`. |
| **Distribution & Acquisition Channels** | Acquires developers through `pencil.dev`, `docs.pencil.dev`, and word-of-mouth inside `Claude Code`, `Cursor`, and `Codex` `MCP` communities. Readable `.pen` JSON files inside Git repos act as organic artifacts. |
| **Pricing, Packaging & Monetization** | Ships free desktop, IDE, and CLI tooling with `BYOK` model access, while exact EULA terms remain `Undisclosed`. Commercial team tiers, monetization plans, and revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Self-serve desktop download: enable **Settings > MCP**, verify via `/mcp` or `claude mcp list`, and iterate on `.pen` files. Teams adopt per repo as engineers review `.pen` diffs in pull requests. |
| **Ecosystem, Partnerships & Moats** | Integrates into `Claude Code`, `Cursor`, and `Codex` over standard local `MCP` instead of walled-off cloud files. Open `.pen` readability lowers entry friction, while `OpenPencil` (`MIT`) challenges closed binaries. |
| **Retention, Expansion & Risks** | Open `.pen` JSON keeps switch friction low, so retention relies on canvas UX alone. Risks include raw JSON Git merge conflicts, clobbered manual edits, and unverified closed-binary EULA terms. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target teams that hit raw `.pen` JSON merge conflicts, un-checkpointed MCP overwrites, separate-window DOM previews, or proprietary EULA audit blocks.
* **Migration & proof-of-value motion:** Import readable `.pen` JSON specs into pure-Rust `MIT` `srx-ui` Design Mode (`FF-UI-003`, `ADR-0001`) with `loro` CRDT merges (`ADR-0002`, `ADR-0003`). Enforce `HolisticCheckpoint`, `ChangeId`, `SO_PEERCRED` MCP auth in `srxd`, `Cedar`, and `srx-verify` checks against `brand/tokens.toml` (`ADR-0004`–`ADR-0008`).
* **Counter-messaging:** Keep Git-native visual-to-code iteration without cloud blobs. Run everything in one auditable `MIT` Rust GPU window with CRDT merges, live DOM previews, and atomic rollbacks.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Keeps UI design specs versioned right beside source code inside Git instead of isolated cloud blobs.
* Enables bidirectional agent-and-human visual layout iteration over local MCP.

### How Sharbh Outperforms or Uses It

* **First-party `srx-ui` Design Mode:** Embeds a repo-local vector/layout spec viewer and live preview inspector inside the same Rust GPU window alongside code and agent threads (`ADR-0001`, `ADR-0002`, `FF-UI-003`).
* **Semantic CRDT + `ChangeId` provenance:** Stores collaborative design-node edits cleanly with `loro` CRDT support and `srx-vcs` `ChangeId` attribution to cut raw JSON merge conflicts (`ADR-0003`, `ADR-0006`).
* **Capability-bounded local edits:** Confines agent design mutations inside `srx-sandbox` and `HolisticCheckpoint` manifests so every visual edit stays revertible atomically alongside code (`ADR-0004`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never rely on a closed-source proprietary canvas binary for repo-local design specifications.
* Never require switching to a separate desktop app disconnected from live DOM previews and compiler diagnostics.
* Never store collaborative layout edits without semantic merge or checkpoint safety.

---

## Primary Sources

* [Pencil.dev (`pen.dev`) Official Site](https://www.pencil.dev)
* [Pencil.dev Documentation & MCP Setup](https://docs.pencil.dev)
* [OpenPencil Site (Ecosystem Reference)](https://openpencil.dev)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Builder.io Dossier](../builder-io/README.md)
* [Figma MCP Dossier](../figma-mcp/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
