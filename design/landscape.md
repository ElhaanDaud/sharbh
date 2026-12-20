# ADE & Agentic Developer Surface Landscape Matrix and Full-Vision Rust Architecture

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (end-state catalog and architecture; release slicing is deferred to a later phase).
* **Product Posture (`AGENTS.md`):** Clean-room reverse-engineer and supersede competing ADEs, terminals, multiplexers, editors, orchestrators, CLI coding agents, review bots, and local voice tools with first-party pure-Rust implementations inside Sharbh (`MIT OR Apache-2.0` core). Reuse commodity permissive Rust crates, open wire specifications, Git repository format and wire protocol, OCI, and CNCF/Kubernetes infrastructure where they are not product differentiators. Never copy code, prompts, templates, or verbatim schemas from proprietary, copyleft, source-available, `BSD-4-Clause`, or all-rights-reserved repositories. All Sharbh prose follows ASD-STE100 Issue 9 rules (with zero bundled copyrighted ASD dictionary files).
* **Scope:** 16 research tracks covering open-source and closed-source ADEs, agentic terminals, multiplexers, multi-agent orchestrators, code editors/IDEs, CLI coding agents, cloud/OS sandboxes, security/vulnerability and code-review harnesses, agent skill/spec/planning methodologies (including `OMP`, `OmO`/`oh-my-openagent`/`senpi`, `OMC`/`OMX`, and 7-skill `EGM`), local LLM engines, AI-specific programming languages (`Rattle`, `Blood`, `Fire`, `BAML`, `Jac`, `MoonBit`, `LMQL`), agent SDKs/memory/QA/SRE/evals, observability and MCP/LLM gateways, database/schema/data agents, design/mobile/game-engine surfaces, CI/CD/build/monorepo automation, voice-first/dictation/accessibility, formal verification/proof assistants/static analysis (including `harper-core` and ASD-STE100 linters), local ML fine-tuning/distillation/routing, real-time collaboration, native VCS/Git 3.0, CNCF/Kubernetes infrastructure, protocols, permissive Rust crates, 3 checked-out workspace repositories (`opencode`, `rscode`, `orca`), and the `anomalyco` open-source ecosystem verified through December 2026.
* **Cargo License Allowlist:** `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, or `Apache-2.0 WITH LLVM-exception` (plus `CC-BY-4.0` for specification documents and externally downloaded model weights with attribution). Copyleft (`GPL`, `AGPL`, `LGPL`, `MPL`, `EPL`), `BSD-4-Clause` (advertising clause), all-rights-reserved repositories, and source-available (`FSL`, `BSL`, `ELv2`, `SUL-1.0`, `Commons Clause`, `Semgrep Rules License v1.0`) codebases are excluded from core Cargo linking.
* **Canonical Verdict Taxonomy (one verdict token per row):**
  * **Supersede:** Differentiating ADE product surface or agentic workflow where Sharbh reverse-engineers observable designs/specs clean-room and builds a lower idle-RSS, lower-latency, memory-safe first-party pure-Rust replacement.
  * **Foundation:** Commodity building block reused directly — permissive Rust crates linked in Sharbh workspace binaries (including FFI wrapper crates such as `duckdb`, `whisper-rs`, `sherpa-onnx`, `z3`/`z3-sys`, `libghostty-vt`, and `harper-core`) or open wire/data standards (`MCP`, `ACP`, `LSP`, `DAP`, `SCIP`, `OTel GenAI`, `SKILL.md`, `AGENTS.md`, `WASI`, `SLSA`/`in-toto`).
  * **Interop:** Optional external target Sharbh does not replace (Xcode, Unity, Godot, Figma, Postgres/Dolt/Neon, `git` CLI `GPL-2.0`, Lean 4/Verus/Kani, remote cluster runners, standalone proxies/CLIs, non-Rust runtimes) plus optional BYO-subscription `ACP` escape hatches — never Sharbh's primary runtime.
  * **Disqualified:** Excluded from integration or bundling due to incompatible license, repeated critical supply-chain compromise, archive/shutdown status, or architectural mismatch (note in Justification when Sharbh independently supersedes the underlying UX concept clean-room).

---

## Table of Contents
1. [Agentic Terminals, Multiplexers & Persistent Session Daemons](#1-agentic-terminals-multiplexers--persistent-session-daemons)
2. [Multi-Agent Orchestrators & Worktree Control Planes](#2-multi-agent-orchestrators--worktree-control-planes)
3. [Code Editors & Full IDEs](#3-code-editors--full-ides)
4. [Terminal & Headless Coding Agents & Model-Vendor CLIs](#4-terminal--headless-coding-agents--model-vendor-clis)
5. [Cloud ADEs, Sandboxes & Local OS Isolation Primitives](#5-cloud-ades-sandboxes--local-os-isolation-primitives)
6. [Security, Vulnerability & Code-Review Agentic Harnesses](#6-security-vulnerability--code-review-agentic-harnesses)
7. [Agent Skills, Spec-Driven Methodologies & Planning Harnesses](#7-agent-skills-spec-driven-methodologies--planning-harnesses)
8. [Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages](#8-local-llms-rust-agent-sdks-memoryqasreeval--ai-languages)
   * [8A. Local LLM Inference Engines](#8a-local-llm-inference-engines)
   * [8B. Rust Agent SDKs & Cross-Language Frameworks](#8b-rust-agent-sdks--cross-language-frameworks)
   * [8C. Memory, QA/Browser, SRE & Evaluation Harnesses](#8c-memory-qabrowser-sre--evaluation-harnesses)
   * [8D. AI-Specific & LLM-Native Programming Languages](#8d-ai-specific--llm-native-programming-languages)
9. [Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)](#9-observability-tracing-evals--mcpllm-gateways-domain-a)
10. [Database, Schema, Migration & Data-Engineering Agents (Domain B)](#10-database-schema-migration--data-engineering-agents-domain-b)
11. [Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)](#11-design-to-code-frontend-mobile--game-engine-surfaces-domain-c)
12. [CI/CD, Build, Monorepo & Release Automation (Domain D)](#12-cicd-build-monorepo--release-automation-domain-d)
13. [Voice-First Coding, Dictation & Accessibility (Domain E)](#13-voice-first-coding-dictation--accessibility-domain-e)
14. [Formal Verification, Proof Assistants & Static Analysis (Domain F)](#14-formal-verification-proof-assistants--static-analysis-domain-f)
15. [Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)](#15-local-model-fine-tuning-distillation--on-device-routing-domain-g)
16. [Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes](#16-collaboration-native-vcsgit-30-indexing-protocols--cncfkubernetes)
    * [16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols](#16a-collaboration-native-vcsgit-30-indexing--open-protocols)
    * [16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum](#16b-cncf-kubernetes--open-source-cloud-native-infrastructure-continuum)
17. [Permissive Rust Crate Audit & Non-Cargo License Appendix](#17-permissive-rust-crate-audit--non-cargo-license-appendix)
    * [17.1 Verified Permissive Rust Crates](#171-verified-permissive-rust-crates)
    * [17.2 Non-Cargo & Out-of-Process License Supply-Chain Gate](#172-non-cargo--out-of-process-license-supply-chain-gate)
18. [Cross-Cutting Conflict Map & Threat Model](#18-cross-cutting-conflict-map--threat-model)
    * [18.1 Cross-Cutting Architectural Tensions](#181-cross-cutting-architectural-tensions)
    * [18.2 Core Threat Model Table](#182-core-threat-model-table)
19. [Hardened Full-Vision Rust Architecture (Disposable Worker Topology)](#19-hardened-full-vision-rust-architecture-disposable-worker-topology)
    * [Unified User-Facing Models (Solving Multi-Tool Overlap)](#unified-user-facing-models-solving-multi-tool-overlap)
20. [Plain-English Glossary](#20-plain-english-glossary)

---

## 1. Agentic Terminals, Multiplexers & Persistent Session Daemons

| Tool | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Warp** (`warpdotdev/warp`) | Split (Apr 2026): `warpui`/`warpui_core` **MIT**; rest of client **AGPL-3.0**; backend **Proprietary** | Rust GPU GUI, `warp` any-terminal CLI, `oz` Cloud/CI CLI | Block-structured output, `warp` CLI in Ghostty/iTerm2/VS Code, headless `oz` (`WARP_API_KEY`). | **Supersede** | Clean-room reverse-engineer block-height indexing (prefix-sum/B-tree), agent terminal UX, and workflow backends natively in `srx-ui` + `srx-pty` (zero AGPL-3.0 or proprietary source copied). |
| **Rex** (Superlogical) | **Proprietary** (free binary, embeds MIT `libghostty`; wire protocol undisclosed) | Go daemon/CLI, Zig (`libghostty`), Swift, Odin | Persistent client-server multiplexer surviving disconnects/sleep; SSH/Tailscale handoff; **OSC 7501** (program status) and **OSC 7577** (resume). | **Supersede** | Build crash-isolated Rust `srx-pty` implementing public OSC 7501/7577 and native disconnect survival without Go or closed wire protocols. |
| **VelaTerm** (`vlinx-io/VelaTerm`) | Open-source, **MIT** | Tauri 2 + Rust (`portable-pty`, `rusqlite`) + React/TS (`@xterm/xterm`) | Hierarchical project/group/session tree; cross-session IPC commands (`vspawn`, `vtell`, `vsearch`, `vkb`). | **Supersede** | Replace Tauri webview/`xterm.js` with native GPU/TUI panes and Unix-socket cross-session IPC inside `srxd`. |
| **WaveTerm** (`wavetermdev/waveterm`) | Open-source, **Apache-2.0** | Go backend (`wavesrv`, `wsh`), Electron + React/TS, SQLite | Typed modular block workspace (PTY, previews, editor, browser, AI chat); `wsh` ephemeral remote SSH agent. | **Supersede** | Build typed workspace blocks, SQLite layout persistence, and Rust SSH helper natively without Electron or Go. |
| **ZenTerm** (`praxis-labs-io/zen-term`) | Open-source, **MIT** | Swift/AppKit (macOS-only) + Zig `libghostty-vt` C ABI | Directory-bound workspace layouts with directional tiling; slide-out shell drawers; floating command overlays; Ghostty theme import. | **Supersede** | Implement cross-platform macOS/Linux directory-bound tiling, drawers, and floating command overlays in native Rust. |
| **Zellij** (`zellij-org/zellij`) | Open-source, **MIT** | Rust TUI, Web Client PWA, Wasmtime (WASI), Protobuf IPC | Session persistence, WebSocket PWA with remote cursors, Coding Agent Inbox, WASI plugin ABI. | **Supersede** | Deliver session persistence and `WASI 0.3` panes inside `srx-pty` + `srx-wasm` without nested terminal-inside-terminal keybind conflicts. |
| **Rio** (`raphamorim/rio`) | Open-source, **MIT** | Rust, `sugarloaf` (`wgpu`), `rio-vt` | Cross-platform `wgpu`/WebGPU text renderer targeting Metal, Vulkan, and WASM browsers; native splits. | **Supersede** | Evaluate MIT `sugarloaf` glyph patterns while unifying terminal, editor, and mux inside one Sharbh GPU surface. |
| **`opencode-pty`** (`anomalyco/opencode`, `packages/process-daemon/`) | Open-source, **MIT** | Rust Edition 2024 (`0.6.1`, MSRV `1.90`, `portable-pty` + `ghostty-vt`) | Standalone persistent PTY daemon surviving client disconnects and restarts. | **Supersede** | Reference architecture for Sharbh's crash-isolated `srx-pty` daemon (adding N-1 protocol skew and capability-token auth). |
| **Contour** (`contour-terminal/contour`) | Open-source, **Apache-2.0** | C++ (OpenGL/Qt) | Semantic command blocks with foldable output and gutter exit-status marks; persistent detach/reattach sessions. | **Supersede** | Implement foldable semantic command blocks and gutter status marks in pure Rust without C++/Qt. |
| **mprocs** (`pvolok/mprocs`) | Open-source, **MIT** | Rust TUI, YAML, TCP JSON control API | Parallel interactive process supervisor with per-process scrollback and restart controls (no detach persistence). | **Supersede** | Fold parallel process supervision into `srx-pty` over authenticated Unix-socket RPC (dropping the parallel TCP server). |
| **OpenTUI** (`anomalyco/opentui`) | Open-source, **MIT** | Zig core + Rust, TypeScript, React, Solid bindings | Terminal UI rendering primitives powering OpenCode's TUI. | **Supersede** | Keep `Ratatui` pure-Rust as Sharbh's SSH/CLI baseline (evaluating OpenTUI layout concepts without adding a mandatory Zig core build dependency). |
| **WezTerm (`portable-pty`)** (`wezterm/wezterm`) | Open-source, **MIT** | Rust (`portable-pty`, `wezterm-term`) | Reusable cross-platform PTY spawning and resize abstractions. | **Foundation** | Link MIT `portable-pty` inside `srx-pty`; exclude Lua GUI and `wezterm-mux-server`. |
| **Alacritty (`alacritty_terminal`)** (`alacritty/alacritty`) | Open-source, **Apache-2.0 OR MIT** | Rust (`alacritty_terminal`, `vte`) | VT parser and grid state machine decoupled from windowing. | **Foundation** | Default pure-Rust VT parser/grid core inside `srx-pty`; never hold `FairMutex<Term>` across Tokio `.await`. |
| **Ghostty (`libghostty-vt`)** (`ghostty-org/ghostty`) | Open-source, **MIT** | Zig (`0.17+` pinned toolchain) + C ABI; bundles `simdutf`, Highway, Wuffs | VT parsing/reflow engine (`vt-1.0.2`) with semver C ABI; Kitty graphics and Kitty keyboard protocols. | **Foundation** | Optional C-ABI FFI crate behind a `VtBackend` trait ADR gate inside `srx-pty`; audit bundled C++ helpers in Section 17.2. |
| **Kitty** (`kovidgoyal/kitty`) | Open-source, **GPL-3.0** | C, Python, Go | Public Kitty graphics protocol, Kitty keyboard protocol, and `kitty @` Unix-socket automation API. | **Interop** | Implement wire compatibility with Kitty's public graphics/keyboard specs clean-room with zero GPL-3.0 code. |
| **dmux** (`standardagents/dmux`) | Open-source, **MIT** | TypeScript/Node.js wrapping `tmux` + `git` | Per-pane git worktree/branch naming, read-only file browser, durable chat resume. | **Interop** | Optional external helper only; Sharbh owns native Rust worktree orchestration. |
| **cmux** (`manaflow-ai/cmux`) | Open-source, **GPL-3.0-or-later** | Swift/AppKit (macOS-only) + `libghostty` + WebKit | Vertical sidebar showing git branch, PR status, cwd, and listening ports; notification rings for blocked agents; scriptable Unix JSON-RPC. | **Supersede** | Clean-room reverse-engineer vertical branch/PR/port telemetry sidebar and blocked-agent attention rings cross-platform in pure Rust (zero GPL-3.0 source copied). |
| **Claude Squad** (`smtg-ai/claude-squad`) | Open-source, **AGPL-3.0** | Go TUI wrapping `tmux` + `git` | Multi-agent dashboard isolating each CLI agent in a `tmux` session and `git worktree`. | **Supersede** | Clean-room reverse-engineer multi-agent worktree dashboard natively atop `srx-pty` and `srx-kernel` (zero AGPL-3.0 source or `tmux` dependency). |
| **Tabby** | Open-source, **MIT** | TypeScript, Electron, Angular | SSH/serial connection manager and terminal tabs. | **Disqualified** | Electron memory overhead conflicts with idle RSS budgets. |
| **Extraterm** | Open-source, **MIT** | TypeScript, Electron, Qt | Early command-frame terminal outputs and inline viewers. | **Disqualified** | Electron/Qt overhead; semantic blocks superseded natively in Rust. |

---

## 2. Multi-Agent Orchestrators & Worktree Control Planes

| Tool | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **agtx** (`fynnfluegge/agtx`) | Open-source, **Apache-2.0** | Rust TUI (~94%), SQLite, `tmux`, stdio MCP server | SQLite Kanban blackboard (*Backlog -> Planning -> Running -> Review -> Done*); per-task git worktree isolation; per-phase agent handovers; `agtx mcp-serve`. | **Foundation** | Reuse Apache-2.0 Rust Kanban schema and phase-handover logic inside `srx-agent`, swapping `tmux` for `srx-pty`. |
| **Vibe Kanban** (`BloopAI/vibe-kanban`) | Open-source, **Apache-2.0** | Rust (Tokio, Axum, `git2`, SQLite + filesystem logs) + React/TS | Kanban dispatch across 10+ CLI agents in worktrees; offloads append-only agent logs to flat disk files; live diff comments. | **Supersede** | Unify worktree Kanban, checksummed flat-disk log spilling, and inline diff comments natively without hardcoded executors or React web UI. |
| **OpenKodo** (`OpenKodo/openkodo`, `openkodo.ai`) | Desktop **MIT**; gateway **Commercial** (`api.openkodo.dev`) | Forked desktop agent IDE + multi-model gateway | Parallel agents in isolated Git worktrees alongside editor, terminal mux, and live diffs. | **Supersede** | Build unified worktree-IDE layout and local-first multi-model routing natively without commercial gateway lock-in. |
| **Kodo** (`ikamensh/kodo`) | Open-source, **MIT** | Python CLI orchestrator wrapping external coding agents | Overnight orchestration splitting goals into sequential/parallel Git-worktree stages with low-cost orchestrator + worker CLIs + independent Architect/Tester agents. | **Supersede** | Implement staged overnight worktree DAGs and independent verifier agents natively inside `srx-kernel` without Python. |
| **Orca** (`stablyai/orca`) | Open-source, **MIT** *(distinct from `VirtusLab/orca` & GNOME Orca; `stablyai/orca-cloud` private)* | Electron `45.6.1`, Node `24`, Bun `1.5`, React, Monaco, `34k` TS files + Rust `orca-terminal-host` / `orca-sidecar` + C CoW clone + Expo `mobile/` + `cloud/` | APFS `clonefile`/Linux `FICLONE` CoW worktrees; `prepareHandover` 4 MiB PTY swap + `CMD_FENCED_WRITE`; lockless `link->probe->rename` socket; Run/Task/Dispatch/Gate orchestration (`Settled`/`Ended`/`Destroyed`, depth 4); dual hooks + `OSC 7501`; hybrid `skills get` stubs; E2EE v2 QR pairing. *(Zero local merge queue; default Full Access; 32 npm patches.)* | **Supersede** | Clean-room reverse-engineer Orca's CoW clone, PTY handover, orchestration states, and hybrid skill stubs inside one pure-Rust daemon + local Refinery merge queue + fail-closed `Cedar` policy (see [orca](./orca/README.md)). |
| **Superset / Paradev** (`ParadevAI/Paradev`) | Open-source, **MIT** *(relicensed Nov 2026)* | TypeScript, Bun, Electron, tRPC, Postgres/Neon + Redis | Parallel CLI agent worktrees; decoupled terminal daemon over Unix sockets surviving UI crashes; diff review and port forwarding. | **Supersede** | Build crash-isolated `srx-pty` and worktree port forwarding natively in Rust/SQLite without Electron, Bun, Postgres, or Redis. |
| **Gas Town / Beads** (`gastownhall/gastown`, `beads`) | Open-source, **MIT** (embedded Dolt **Apache-2.0**) | Go, Embedded Dolt, `tmux` | **Beads (`bd`)**: dependency-graph issue/memory plane. **Gas Town (`gt`)**: *Mayor* coordinator, *Witness* watchdog, *Polecats* workers, *Refinery* sequential merge queue. | **Supersede** | Build dependency-graph store, lifecycle watchdog, and sequential Refinery merge queue in Rust/SQLite without Go, Dolt, or `tmux`. |
| **NanoClaw** (`qwibitai/nanoclaw`) | Open-source, **MIT** | TypeScript (~3k LOC), Docker, SQLite | Container-per-agent isolation coordinating asynchronously via SQLite mailboxes (`inbound.db`/`outbound.db`). | **Supersede** | Consolidate mailbox IPC into Sharbh's single local `EventBus` SQLite table inside `srx-kernel`. |
| **SWE-agent / `mini-swe-agent`** | Open-source, **MIT** *(monolithic SWE-agent maintenance mode)* | Python, LiteLLM, bash/Docker/`bwrap` | `mini-swe-agent`: ~100 LOC stateless bash loop with flat linear history (>74% SWE-bench Verified). | **Supersede** | Ship a minimal linear-history bash worker mode natively in Rust for benchmarking and low-overhead runs. |
| **OpenHands** | Dual: **MIT** core; **PolyForm Free Trial** enterprise | Python V1 SDK, `Agent Canvas` Web GUI, native CLI | Zero-Docker CLI plus REST/WebSocket Web GUI and opt-in sandboxing. | **Interop** | Optional external REST/WebSocket or MCP bridge for remote container tasks; keep Python/PolyForm out of core. |
| **GitHub Agent HQ / Mission Control** | **Proprietary** SaaS | GitHub.com, Actions, VS Code, CLI, Mobile | Multi-agent aggregator outputting PRs with pause/refine/restart and CodeQL/RBAC gates. | **Interop** | Optional GitHub issue/PR/check-run API sync only. |
| **OpenClaw** (`openclaw/openclaw`) | Open-source, **MIT** | TS/Node CLI, `ClawX` Desktop, Vite+Solid Web, iOS/Android | Messaging gateway plus desktop apps, Tailscale/Teleport Control UI, and mobile companions. | **Interop** | Optional external WebSocket/MCP trigger only; keep messaging attack surface outside the kernel. |
| **OpenAI Codex App** | **Proprietary** Electron app | Electron desktop wrapping `openai/codex` CLI (`codex-rs`) | Parallel worktree threads, diff/test/PR review, OS sandbox policies, cloud handoff. | **Supersede** | Clean-room reverse-engineer parallel worktree thread UI, review workflows, and cloud handoff natively in pure Rust (zero proprietary Electron shell; `codex` CLI tracked in Section 4). |
| **Crystal / Nimbalyst** | **MIT** *(deprecated Feb 2026)* | Electron | Parallel worktree GUI. | **Disqualified** | Deprecated repository. |
| **Conductor** | **Proprietary** *(Meta acq. Nov 2026)* | Swift / AVF VM | `VirtioFS` VM isolation with egress allowlists. | **Supersede** | Clean-room reverse-engineer VM-per-workspace isolation and egress allowlists cross-platform in pure Rust over `SandboxProvider` (zero proprietary Swift code). |
| **Claude Desktop / Cowork** | **Proprietary** *(Dispatch retired Dec 2026)* | Electron / macOS VM | Desktop agent shell, scheduled dispatch, artifact panes. | **Supersede** | Clean-room reverse-engineer desktop agent shell, scheduled task automation, and artifact review panes natively in pure Rust (zero proprietary code). |
| **Kodu AI** | **MIT** *(VS Code extension)* | TypeScript / VS Code | VS Code autonomous coding extension. | **Disqualified** | Coupled to VS Code extension runtime. |
| **Kodo IDE** | **Proprietary** / .NET | .NET | Desktop coding client. | **Disqualified** | Proprietary and incompatible runtime. |

---

## 3. Code Editors & Full IDEs

| Tool | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Zed (`gpui`)** (`zed-industries/zed`) | Split: **`gpui` Apache-2.0** (`0.2.x–0.3.x`); editor/rope/`sum_tree` **GPL-3.0-or-later**; collab **AGPL-3.0-or-later** | Rust, GPUI (Metal/Vulkan/WASM), CRDT, DAP, ACP v2 | 120 fps GPU UI, Agent Panel, DAP debugger, `Zeta2` next-edit prediction, native `ACP v2` host. | **Foundation** | Standalone Apache-2.0 `gpui` is an ADR-gated UI framework candidate (vs `rune`/`iced`/`floem`); exclude GPL/AGPL editor/collab crates. |
| **Rune** (`anomalyco/rune`) | Open-source, **MIT** | Rust Edition 2024; native Metal + `wgpu` + `cpu-boot` CPU fallback | 128-byte SDF uber-quad, R8 glyph atlas, `partial-damage`, `retained-paint`, `rune-taffy`, `rune-justify`, `rune-motion`, `rune-highlights` (80+ langs), `a11y-tree`, `virtual-list`, `rune-drive` headless testing + MP4 capture. | **Foundation** | ADR-gated UI framework candidate competing with `gpui`/`iced`/`floem` (pin commit + track fat-LTO compile cost; see [opencode-rune](./opencode-rune/README.md)). |
| **OpenCode Desktop** (`anomalyco/opencode`, `packages/desktop/`) | Open-source, **MIT** | Rust Edition 2024 (76 workspace members on `anomalyco/rune`), Psychoscript plugins, CEF/BetterOffice sidecars | 3-lane progressive disclosure (`plugins/` -> 39 `#![forbid(unsafe_code)]` `features/*` -> 33 `crates/*`), `opencode-kernel` `StateSlots`/Kahn `LifecycleScheduler`, `.runecap`, `cold-pack`, `mcp-apps`, `tar-zst`, `update-delta`, `leveldb-ro`. | **Supersede** | Build a fully tested pure-Rust ADE shell with native editor, LSP/DAP, Git 3.0, collab, OS sandboxes, and zero TS server dependency (rejecting its no-automated-tests ban; see [opencode-desktop](./opencode-desktop/README.md)). |
| **Zed Delta & DeltaDB** (`delta.dev`) | **Proprietary** desktop/CLI; `delta-claude` **AGPL-3.0**; DeltaDB closed | Rust/GPUI (+ WASM), SQLite CRDT log | Thread-first multiplayer agent workspace; **DeltaDB** operation-level log linking micro-edits between Git commits to generating prompts/threads. | **Supersede** | Independently build a `ChangeId`-keyed edit-to-prompt provenance store over SQLite/CRDT without Delta binaries or AGPL plugins. |
| **RSCode** (`rokartur/rscode`) | Open-source, **Apache-2.0** *(VS Code `MIT` preserved in `NOTICE.txt`)* | Rust Edition 2024 (11 crates, 9/11 `#![forbid(unsafe_code)]`), `gpui-fast`, `libghostty-vt 1.0.2`, `wasmtime 48.0.12`, Bun `1.4.5` exthost | **Not an ADE** (removed all AI/chat/agent/MCP/remote features). Proves Electron-free Rust editing beats VS Code (M1 Max 90 s footprint `234 MiB` vs `741 MiB`). | **Supersede** | Pair Electron-free Rust editor speed with a rope buffer, native Git 3.0/LSP, and full 16-track ADE (selectively studying pure Apache-2.0 crates `diff`/`config`/`files`/`storage`/`treesitter`/`textmate`/`ghostty_vt`; see [rscode](./rscode/README.md)). |
| **Helix** (`helix-editor/helix`) | Open-source, **MPL-2.0** | Rust TUI (`helix-core`, `helix-view`, `helix-lsp`), Tree-sitter, Steel branch | Rope buffer + multi-selection modal editing; integrated Tree-sitter and LSP. | **Supersede** | Exclude MPL-2.0 `helix-core`; build multi-selection transactions natively atop MIT `ropey`. |
| **Lapce & Floem** (`lapce/lapce`, `floem`) | `lapce` **Apache-2.0** (maint. mode); `floem` **MIT** | Rust, Floem (`wgpu` + `Taffy`), `lapce-proxy`, WASI | Sandboxed WASI plugin model; decoupled local/remote proxy process for FS/LSP. | **Supersede** | `Lapce` editor shell is `Supersede`; MIT `floem` is evaluated separately as an ADR-gated UI crate candidate alongside `gpui`/`rune`/`iced`. Build WASI sandbox boundary natively. |
| **Cline** (`cline/cline`) | Open-source, **Apache-2.0** *(Replit acq.)* | TS `@cline/sdk`, `@cline/cli`, VS Code/JetBrains, Kanban | Decoupled loop, Plan/Act, headless `--json` CI CLI, Kanban workflows, dynamic MCP host. | **Supersede** | Replace TS loop with native Rust `srx-agent` and orthogonal Autonomy×Sandbox×Egress control axes. |
| **Roo Code** (`RooCodeInc/Roo-Code`) | Open-source, **Apache-2.0** *(archived May 15, 2026)* | TypeScript VS Code extension | Scoped `.roomodes` roles (`Architect`/`Code`/`Ask`/`Debug`); shadow Git repo checkpoints before mutations. | **Supersede** | Replace `.roomodes` with Z3-verifiable `Cedar` role policies and `HolisticCheckpoint` snapshots. |
| **Kilo Code** (`Kilo-Org/kilocode`) | Client **MIT**; Gateway/Cloud **Proprietary** | TS SDK, `@kilocode/cli`, `kilo serve`, VS Code/JetBrains | Local daemon plus cloud agent orchestration, mid-task model switching, CI auto mode. | **Supersede** | Build single Unix-socket `srxd` session handoff and mid-task model switching natively without hosted gateways. |
| **Neovim AI (`avante.nvim`, `codecompanion.nvim`)** | Open-source, **Apache-2.0** | Lua (+ Rust/Python helpers), Tree-sitter, LSP | Hunk-level unified diff apply/reject; ACP/MCP adapter boundary. | **Supersede** | Deliver hunk-level diff UX and clean ACP/MCP ports natively in Rust. |
| **VS Code Copilot Agent Mode** (`microsoft/vscode-copilot-chat`) | Extension **MIT**; VS Code binary & cloud **Proprietary** | TypeScript/Electron + MCP | Unified Ask/Edit/Agent tool loop with lint/build self-correction and MCP discovery. | **Supersede** | Build native Ask/Edit/Agent loop directly tied to LSP diagnostics, `ast-grep-core`, and Tier 0 verification. |
| **Theia IDE / Theia AI** | Open-source, **EPL-2.0** | TypeScript, Monaco, Electron/Browser | Vendor-neutral IDE platform with Open VSX, BYOK/Ollama, MCP host, `AGENTS.md`. | **Interop** | EPL-2.0 and Electron prevent embedding; optional MCP/Open VSX interop only. |
| **JetBrains Junie / AI Assistant** | **Proprietary** *(Mellum MoE weights **Apache-2.0**)* | JVM/Kotlin IDE, `JetBrains Air`, `Junie CLI` (`--acp true`) | Live IDE-to-CLI semantic bridge, `Junie Lite`, `JetBrains Air` ACP/MCP orchestration, `Mellum` 12B MoE. | **Interop** | Optional ACP escape hatch (`junie --acp true`); Apache-2.0 Mellum weights downloadable for local inference. |
| **Void** | **Apache-2.0** *(archived 2025–2026)* | Electron VS Code fork | Direct-to-provider local routing. | **Disqualified** | Archived Electron fork. |
| **Continue** | **Apache-2.0** *(archived / Cursor acq. 2026)* | TypeScript VS Code extension | YAML model config and autocomplete hooks. | **Disqualified** | Archived/acquired TS extension. |
| **PearAI** | Mixed OSS + commercial | Electron VS Code fork | Bundled AI coding editor wrapper. | **Disqualified** | Derivative Electron fork with commercial wrapper. |
| **Cursor** | **Proprietary** (Anysphere; acq. Continue & Graphite) | Electron IDE, `cursor-agent` Ink CLI, Cloud Agents | Debug Mode, Browser Visual Editor, subagents, hooks, Cursor Blame, `Priompt`, Merkle indexing. | **Supersede** | Clean-room reverse-engineer tiered-latency Tab/inline/Agent UX, priority context packing, and Merkle SHA-256 indexing natively in pure Rust (zero proprietary code or Electron). |
| **Windsurf** | **Proprietary** *(Cognition acq. late 2025)* | `Devin Desktop` (rebrand), Rust `Devin Local` (ACP) | Replaces Cascade with ACP `Devin Local`; Codemaps (`SWE-1.5`), Arena/Fusion, `windsurf-unlocked`. | **Supersede** | Clean-room reverse-engineer Cascade-style continuous multi-step agent UX natively in Rust without Electron or cloud lock-in. |
| **Google Antigravity** | **Proprietary** | Electron `Code - OSS` fork + cloud | Agent Manager, browser actuation, artifact review. | **Supersede** | Clean-room reverse-engineer Agent Manager, browser QA loop, and structured artifact review natively in pure Rust over open MCP/WASI standards. |
| **Kiro** | **Proprietary** (AWS) | Electron `Code - OSS` fork + cloud | EARS spec DAGs, steering docs, hooks. | **Supersede** | Clean-room reverse-engineer EARS spec DAGs, steering files, and lifecycle hooks natively inside `.srx/` + Task DAG IR. |
| **Trae** | **Proprietary** | Electron `Code - OSS` fork + cloud | Builder/SOLO modes. | **Supersede** | Clean-room reverse-engineer Builder/SOLO morphing layout modes natively in `srx-ui`. |
| **Sublime Text** (`Sublime HQ`) | **Proprietary** (paid license; Sublime Merge companion) | C++, OpenGL/Metal, `.sublime-syntax`, Python 3.8 | Sub-`100 ms` start, low RAM, multi-cursor edits, `Goto Anything`, DFA grammars, and instant session restore. | **Supersede** | Match native GPU speed, multi-cursor edits, and fuzzy overlays in Rust with `WASI 0.3` plugins (see [sublime-text](./sublime-text/README.md)). |
| **Neovim** (`neovim/neovim`) | Open-source, **Apache-2.0** (plus legacy Vim charityware) | C, `libuv`, `LuaJIT`, MessagePack-RPC, `Tree-sitter`, `LSP` | Composable modal grammar, headless MessagePack-RPC, built-in `Tree-sitter`/`LSP`, and sub-`20 ms` SSH start. | **Supersede** | Rebuild modal editing on `ropey`, five-surface RPC, and `WASI 0.3` plugins with zero C core (see [neovim](./neovim/README.md)). |
| **LazyVim** (`LazyVim/LazyVim`) | Open-source, **Apache-2.0** | Lua distro on `Neovim` and `lazy.nvim` | Lazy plugin load, `which-key` leader HUD, fuzzy pickers, 2-keystroke jumps, and modular Extras. | **Supersede** | Replace 50 Git plugins with 8 lazy Rust workers, native `which-key` HUD, and SBOM-checked Extras (see [lazyvim](./lazyvim/README.md)). |
| **Doom Emacs** (`doomemacs/doomemacs`) | **MIT** framework atop GNU Emacs (**GPL-3.0-or-later**) | Emacs Lisp, `Evil`, `Magit`, `Org-mode`, `Vertico`/`Consult` | Mnemonic `SPC` menus, `Evil` modal ergonomics, `Magit` hunk/line staging, `Org-mode` docs, and `doom doctor`. | **Supersede** | Clean-room rebuild `SPC` menus, `Magit`-class Git UI, `Org`-style docs, and `srx doctor` in Rust (zero GPL code; see [doom-emacs](./doom-emacs/README.md)). |

---

## 4. Terminal & Headless Coding Agents & Model-Vendor CLIs

| Tool | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Goose** (`block/goose` / `aaif-goose/goose`) | Open-source, **Apache-2.0** (AAIF) | **Rust** (`oi-kit`), `goosed`, Electron `Goose Desktop` | 85+ providers + local models, `MCP-UI` / `MCP Apps`, visual recipes, `GOOSE_LEAD_MODEL`, **ACP**. | **Foundation** | Candidate single `AgentRuntime` crate (evaluated via ADR against `genai` + `opencode-ai` to ship one HTTP/prompt stack). |
| **Codex CLI** (`openai/codex`) | Open-source, **Apache-2.0** | **Rust** (`codex-rs`), Desktop App, IDE, Cloud, Mobile | Sandbox/approval split, `multi_agent`, `ghost_commit`, `memories`, `steer`, removed `js_repl`. | **Supersede** | Implement sandbox/approval separation and `apply_patch` natively inside `srx-sandbox` and `srx-agent` (optional BYO-subscription `codex` CLI ACP interop). |
| **ForgeCode** (`tailcallhq/forgecode`) | Open-source, **Apache-2.0** | **Rust** workspace (`forge_domain`/`services`/`infra`) | Layered Rust workspace; `task` subagent resume; compaction + doom-loop detection; worktree sandbox; `forge_snaps` undo. | **Supersede** | Deliver layered Rust architecture, doom-loop detection, and snapshots behind `Cedar` policies and `HolisticCheckpoint`. |
| **OMP / Oh-My-Pi** (`can1357/oh-my-pi`) | Open-source, **MIT** (`cargo-deny` enforced) | ~80k LOC **Rust** core + TS/Bun (Stencil Labs) | Wires **LSP** ops into edits (symbol renames propagate references), **DAP** hooks, **hash-anchored edits**, subagents, persistent kernels, 60+ providers. | **Supersede** | Implement hash-anchored edits and LSP/DAP tool wrappers natively in pure Rust with zero TS/Bun dependency. |
| **DeepSeek Harness (`dsh`)** (`deepseek-ai/deepseek-harness`) | Open-source, **MIT** | TypeScript (Node.js) on **Cordis** plugin kernel | Swappable plugin kernel; **Programmatic Tool Calling (PTC)** executing typed scripts instead of turn-by-turn JSON calls; Creator Mode hot-mounting plugins. | **Supersede** | Deliver sandboxed PTC (`psychoscript` / `WASI 0.3`) and open extension planes while keeping security/sandbox/holdouts immutable. |
| **Aider** (`Aider-AI/aider`) | Open-source, **Apache-2.0** *(slowed cadence)* | Python CLI, `--browser`, `AiderDesk` Electron GUI | PageRank repo-map, diff formats, `AiderDesk` side-by-side diffs, MCP, JetBrains/VS Code connectors. | **Supersede** | Implement PageRank repo-map, patch parsers, and cache-ordered prompt layout natively in Rust (`srx-index`). |
| **Plandex** (`plandex-ai/plandex`) | Open-source, **MIT** *(Cloud wound down Oct 2025)* | Go + Docker/PostgreSQL | Tree-sitter maps (30+ langs); cumulative diff review sandbox quarantining multi-file edits for branching/selective apply. | **Supersede** | Build cumulative diff staging sandbox natively in Rust without Go or Postgres. |
| **Command Code** (`commandcode.ai`) | **Proprietary / commercial** | `cmd` CLI (`~40 MB`), Desktop App / Studio (3 OSes) | Plan Mode inline review, `/design` DOM picker, `.commandcode/taste/taste.md`, `/loop`, `/fork`, `/btw`. | **Supersede** | Build transparent local `.srx/taste.md` extraction from accepted/rejected diff hunks natively in Rust (`srx-vcs`). |
| **OpenCode** (`anomalyco/opencode`) | Open-source, **MIT** (`v2.6.4`) | TypeScript on Bun (`Effect 4`, Drizzle SQLite) + 4 Rust workspaces | Durable `session_inbox` (`steer`/`queue`), history-reloaded steps, single-encode SSE fan-out (`553.9 ms -> 12.4 ms`), 3-value tool contract, shadow-Git two-phase revert, `instruction_blob` deltas, `opencode acp`. | **Supersede** | Replace TS/Bun runtime with single pure-Rust `srxd` + native LSP/DAP/Git 3.0/OS sandboxes; optional `opencode acp` escape hatch (see [opencode](./opencode/README.md)). |
| **Pi** (`earendil-works/pi`) | Open-source, **MIT** | TS/Node CLI, `pi-gui` desktop, `pi-web`, `pi-acp` | `<1k`-token prompt, `/tree` sessions, `pi install` ecosystem, `pi-gui` worktree app, cache-safe compaction. | **Supersede** | Deliver `<1k`-token minimal mode, branchable session trees, and cache-safe compaction natively in Rust (optional `pi-acp` escape hatch). |
| **`senpi`** (`code-yeongyu/senpi`) | Open-source, **MIT** | TypeScript / Bun (fork of `badlogic/pi-mono`) | Extension-friendly standalone runtime powering `OmO` (`omo` v5.x CLI). | **Interop** | External TS runtime only; Sharbh runs its own pure-Rust `srx-agent`. |
| **Gemini CLI** | **Apache-2.0** | Node.js / TS | ACP stdio entrypoint, MCP, Seatbelt/Docker sandboxes, subagents, `/compress`. | **Interop** | Optional BYO-subscription ACP escape hatch only; zero Node in core. |
| **Qwen Code** | **Apache-2.0** | Node/TS CLI, Desktop App, Web UI, IDE plugins | Subagents, agent teams, auto-memory, LSP, Git worktrees, ACP/MCP across 3 IDE extensions. | **Interop** | Optional BYO-subscription ACP escape hatch only. |
| **Mistral Vibe** | **Apache-2.0** | Python + `vibe-rs` TUI, Desktop, Web, VS Code | Rust `Ratatui` TUI, Vibe Desktop (macOS/Win), Vibe Code Web, approval gates, ACP. | **Interop** | Optional BYO-subscription ACP escape hatch only. |
| **Kimi Code CLI** | **MIT** | Node/TS CLI, Desktop App, Web, VS Code / ACP | `1M+` token context workflows, ACP, MCP, and subagents across desktop/web/IDE. | **Interop** | Optional BYO-subscription ACP escape hatch only. |
| **Claude Code** | **Proprietary** *(`claude-agent-acp` wrapper **Apache-2.0**)* | Bun CLI, Desktop `Code`, Web, Mobile, IDE | `/teleport`, `--rc`, leaked flags `KAIROS`, `AUTO_DREAM`, `ULTRAPLAN`, `VOICE_MODE`, `BUDDY`. | **Interop** | Optional BYO-subscription ACP/MCP escape hatch only; never Sharbh's primary engine. |
| **Kiro CLI** | **Proprietary** (AWS) | Rust / Node.js | ACP + AWS MCP integrations. | **Interop** | Optional BYO-subscription ACP escape hatch only. |
| **GitHub Copilot CLI** | **Proprietary** | Node.js / binary | Worktree-aware CLI agent. | **Interop** | Optional BYO-subscription CLI escape hatch only. |
| **Amp** | **Proprietary** | Node.js / cloud | Read-only Oracle/Librarian subagents. | **Interop** | Optional BYO-subscription escape hatch only. |
| **Augment CLI** | **Proprietary** | `auggie` CLI, VS Code/JetBrains, cloud | 500k-file sub-100ms Context Engine and MCP integration. | **Interop** | Optional BYO-subscription escape hatch only. |
| **Factory Droid** | **Proprietary** CLI *(distinct from Factory SaaS)* | Binary CLI | `--auto` autonomy tiers and `--only-tools` scoping. | **Interop** | Optional external CLI escape hatch only; SaaS platform classified as `Supersede` in Section 5. |
| **Zhipu GLM-5 Harnesses** | Weights mostly **MIT** *(verify per release)*; API **Commercial** | OpenAI/Anthropic-compatible endpoints + community ACP adapters | Long-horizon tool-calling/skill-tuned open weights runnable locally or remotely. | **Interop** | Consumed via OpenAI-compatible local/remote router or optional ACP adapters. |
| **Crush** (`charmbracelet/crush`) | Source-available **FSL-1.1-MIT** (2-yr non-compete) | Go (Bubble Tea) | TUI, LSP context, MCP + push Channels, `SKILL.md`; no native ACP. | **Disqualified** | Non-OSI FSL-1.1-MIT conflicts with permissive distribution. |
| **RA.Aid** (`ai-christianson/RA.Aid`) | Open-source, **Apache-2.0** *(stagnant mid-2025)* | Python (LangGraph/LangChain) | Research -> Plan -> Implement graph; no ACP or OS sandbox. | **Disqualified** | Stagnant Python/LangGraph stack superseded by pure Rust. |

---

## 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives

| Tool / Primitive | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Linux Landlock + `seccompiler`** | `landlock` **MIT OR Apache-2.0**; `seccompiler` **Apache-2.0 OR BSD-3-Clause** | **Rust** crates calling Linux LSM/BPF syscalls | Unprivileged, daemonless process confinement. Landlock FS requires Linux `5.13+`; TCP rules require Linux `6.7+`; post-fork requires `unsafe CommandExt::pre_exec` leaf trampoline. | **Foundation** | Core Tier 2 Linux confinement inside audited `srx-sandbox-sys` with ABI probing. |
| **Bubblewrap (`bwrap`)** | Open-source, **LGPL-2.1+** | C CLI binary (Linux namespaces) | Unprivileged mount/user/PID/net/IPC namespaces. Blocked out of the box on Ubuntu 23.10+/24.04+ default `kernel.apparmor_restrict_unprivileged_userns=1` without a root AppArmor profile. | **Interop** | Out-of-process CLI (zero LGPL linking); probe `userns` in `srx doctor` and fail closed. |
| **Firecracker** (`firecracker-microvm/firecracker`) | Open-source, **Apache-2.0** | **Rust** VMM + `jailer` (Linux `/dev/kvm`) | Hardware-virtualized microVMs with dedicated guest kernel and memory/disk snapshots. Requires `/dev/kvm` and guest-kernel CVE patching. | **Interop** | Optional Tier 1 Linux microVM backend via `SandboxProvider` (never linked in `srxd`). |
| **Apple Containerization (`apple/containerization`)** | Open-source, **Apache-2.0** | Swift + `Virtualization.framework` (`vminitd`, `virtiofs`, `virtio-blk`) | MicroVM-per-container hardware isolation for **OCI Linux** guests. Requires **macOS 26+ on Apple Silicon**; cannot run native macOS builds (Xcode, `codesign`, Metal). | **Interop** | Optional Tier 1 macOS Linux-guest sandbox via CLI/helper; probe OS version/arch in `srx doctor`. |
| **macOS Seatbelt (`sandbox-exec`)** | **Proprietary** deprecated macOS facility | SBPL profiles via `/usr/bin/sandbox-exec` | Subprocess file/network restriction for native macOS builds. Allows indirect Mach/XPC egress; deprecation risk. | **Interop** | Best-effort Tier 2 guardrail for native macOS builds and Intel/<=macOS 15; cannot enforce `Airgap-Local` alone. |
| **E2B** (`e2b-dev/runtime`) | Open-source, **Apache-2.0** | Go, Firecracker, `userfaultfd` lazy paging, `nftables` | ~150 ms snapshot restore, pause/resume, live sandbox forking, SNI/Host egress firewall. | **Interop** | Optional remote Linux cloud microVM backend; SNI/Host egress concept implemented locally. |
| **Coder** (`coder/coder`) | Core **AGPL-3.0**; enterprise **Commercial** | Go (`coderd`), Postgres, Terraform, WireGuard | Remote devboxes; control-plane keeps LLM keys outside workspaces with Agent Firewall. | **Interop** | Optional enterprise remote SSH/API provider; never embed AGPL-3.0 `coderd`. |
| **DevPod** (`loft-sh/devpod`) | Open-source, **MPL-2.0** *(stalled mid-2025)* | Go CLI | Client-only DevContainer orchestration over Docker/SSH/K8s. | **Supersede** | Implement `devcontainer.json` provider traits natively in Rust without MPL-2.0 Go code (or invoke standard `devcontainer` CLI). |
| **Daytona** | Archived **Apache-2.0**; v2 server **Proprietary** (Jun 2026); SDKs **Apache-2.0** | Closed microVM server + SDKs | Managed remote AI sandboxes via CLI/SDK. | **Interop** | Optional remote SDK only; archived server excluded. |
| **Claude Code Web** | **Proprietary** cloud service | Managed Linux containers | Scoped Git credential proxy keeping SSH/signing keys outside sandboxes. | **Interop** | Optional remote PR bridge; hookless refspec-allowlisted Git/egress credential proxy built natively in `srx-sandbox`. |
| **Codex Cloud** | **Proprietary** cloud service | Managed Linux containers | Default-off outbound network and vault secret injection. | **Interop** | Optional remote PR bridge. |
| **GitHub Copilot Coding Agent** | **Proprietary** cloud service | GitHub Actions runners | Ephemeral CI-hosted PR task execution. | **Interop** | Optional remote PR bridge. |
| **Bolt.diy** (`stackblitz-labs/bolt.diy`) | App **MIT**; `@webcontainer/api` **Proprietary** commercially | TS, Remix, WebContainers | In-browser Node.js WASM sandbox + live preview. | **Disqualified** | Commercial WebContainer restriction and inability to run native toolchains. |
| **Devin** | **Proprietary** SaaS | `Devin Desktop`, `Devin CLI`, Cloud microVMs | Rust/ACP `Devin Local`, `/handoff`, `DeepWiki`, Codemaps, block-diff snapshots. | **Supersede** | Clean-room reverse-engineer block-diff review snapshots and autonomous session UX natively over Rust `srx-kernel` + Tier 1/2 sandboxes. |
| **Replit Agent** | **Proprietary** SaaS | Cloud Web, Desktop app, iOS/Android Mobile | Microsoft Execution Containers, holistic checkpoints, mobile previews and chat. | **Supersede** | Clean-room reverse-engineer holistic file+chat+memory+DB rollback natively via Sharbh's two-phase `HolisticCheckpoint` manifest. |
| **Factory SaaS** | **Proprietary** SaaS *(distinct from Factory Droid CLI)* | Cloud platform | Managed multi-agent droid platform. | **Supersede** | Clean-room reverse-engineer multi-agent droid workflows natively in `srx-agent` + optional `srx-cluster`. |
| **v0 / Bolt.new / Lovable** | **Proprietary** SaaS | WebContainers / Supabase Cloud | Visual AST DOM editing and web app scaffolding. | **Supersede** | Clean-room reverse-engineer visual DOM selection, live preview, and component scaffolding natively over open MCP/local preview tools. |
| **Google Jules** | **Proprietary** *(shutdown Dec 31, 2026)* | Google Cloud VMs | Background PR tasks. | **Disqualified** | Shutting down Dec 31, 2026. |
| **Firebase Studio** | **Proprietary** *(shutdown Mar 22, 2027)* | Google Cloud Code OSS / Nix | Cloud Nix workspaces. | **Disqualified** | Shutting down Mar 22, 2027. |

---

## 6. Security, Vulnerability & Code-Review Agentic Harnesses

| Tool | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`ast-grep-core`** (`ast-grep/ast-grep`) | Open-source, **MIT** (`0.51.x` workspace) | **Rust** library + Tree-sitter | Structural AST pattern search, lint, and rewrite rules across languages. | **Foundation** | Link MIT `ast-grep-core` inside `srx-verify` for deterministic Tier 0 structural checks. |
| **CodeRabbit** | **Proprietary** SaaS/CLI/IDE/MCP *(config templates MIT)* | Cloud + `ast-grep` + `CodeGraph` + MCP | Pre-push CLI (`--uncommitted`/`--agent`), VS Code/Cursor/Windsurf/JetBrains, bi-directional MCP (`mcp.coderabbit.ai` 150+ ops), `CodeGraph` MCP, `Learnings`, `Issue Planner`, CI auto-fix. | **Supersede** | Local `srx-verify` + `srx-index` `CodeGraph` slices behind `SKILL.md` stub, defect-to-rule promotion, and `ChangeId` provenance (optional CLI interop). |
| **PR-Agent / Qodo** (`The-PR-Agent/pr-agent`) | Community **MIT** *(history: Apache->AGPL->MIT)*; Qodo **Proprietary** | Python CLI, `Qodo Command` (`--ui` web), SaaS | `qodo review`, Agentic Toolbox retiring legacy IDE plugins, webhook server, MCP. | **Supersede** | Native `srx-verify` + `ChangeId` provenance generates diffs/summaries/reviews locally with zero Python or SaaS. |
| **Shellphish Artiphishell** | Open-source, **MIT** | Python/C/Kubernetes (AIxCC) | Modular CRS chaining fuzzers, static analysis, and PoV-to-patch pipelines. | **Supersede** | Build local PoV-to-patch verification lanes over `cargo-fuzz`/`bolero`/`srx-oracle` without K8s overhead. |
| **Visa VVAH** (`visa/visa-vulnerability-agentic-harness`) | Open-source, **Apache-2.0** | Python 3.11+ CLI (`vvaharness`), 17+ lang symbols | 12-stage / 4-phase pipeline (`S0–S11`) emitting **SARIF 2.1.0**; independent adversarial verifier + patch validation panel. *(Mutates files unless `--stop-after s9` / `--mode report-only`.)* | **Interop** | Run out-of-process in read-only mode inside Tier 1/2 sandboxes with pre/post worktree hash checks. |
| **Strix** (`usestrix/strix`) | Core **Apache-2.0** + managed cloud | Python + dynamic containers | Autonomous pentest agents gating findings on working PoC exploits. | **Interop** | Optional external subprocess inside isolated Tier 1/2 sandboxes emitting SARIF 2.1.0. |
| **OSS-Fuzz-Gen** (`google/oss-fuzz-gen`) | Open-source, **Apache-2.0** | Python + Docker / OSS-Fuzz | Coverage-feedback LLM fuzz-harness synthesis. | **Interop** | External batch CI/worker tool generating fuzz targets. |
| **Claude Code Security** | **Proprietary** cloud + CLI/plugins | Cloud + hooks | Cross-file semantic vulnerability reasoning. | **Interop** | Optional user-invoked external hook only. |
| **Snyk Agentic Security** | **Proprietary** cloud + CLI/MCP | Cloud + CLI/MCP | MCP/skill supply-chain audits and Agent Fix. | **Interop** | Optional enterprise/user-invoked external hook only. |
| **Semgrep CE / Pro** | CE **LGPL-2.1**; Pro **Proprietary**; **Semgrep Rules License v1.0** | OCaml/Python CLI + cloud | Interprocedural taint analysis + OWASP Agentic Top 10 rules. | **Interop** | User-installed CLI emitting SARIF only; never bundle binaries or Rules License v1.0 packs. |
| **Shannon** (`KeygraphHQ/shannon`) | Core **AGPL-3.0** + Pro | TypeScript | White-box web/API multi-agent pentest emitting SARIF/Markdown. | **Interop** | External subprocess emitting SARIF only (zero AGPL-3.0 code reuse). |
| **Buttercup** | **AGPL-3.0** | Python/C (AIxCC CRS) | Automated vulnerability finding and patching CRS. | **Disqualified** | AGPL-3.0 copyleft and cluster footprint. |
| **Atlantis** | Unspecified / mixed research | Python/C/C++ (AIxCC CRS) | Multi-agent CRS architecture. | **Disqualified** | Unclear licensing and cluster footprint. |
| **CAI** | Split research / commercial | Python | Offensive security agent framework. | **Disqualified** | Commercial split and scope mismatch. |
| **Big Sleep / XBOW** | **Proprietary** | Cloud offensive swarms | Closed vulnerability discovery systems. | **Disqualified** | Closed SaaS systems. |
| **Greptile / Cursor BugBot / Sourcery / Cubic / Ellipsis / Bito** | **Proprietary** SaaS | Cloud code-graph/AST/PR bots | Cross-file PR impact, concurrency bug detection, IDE fix hand-off. | **Supersede** | Clean-room reverse-engineer cross-file graph PR impact analysis, concurrency checks, and one-click finding-to-fix UX natively in `srx-verify` + `srx-index`. |
| **SonarQube** | Community **`LGPL-3.0`**; Dev/Ent/DC **`Proprietary`** | Java/TS/IDE/CLI/MCP | Clean as You Code, New-Code Quality Gates, AI Code Assurance, AI CodeFix, taint analysis, SonarQube MCP Server. | **Supersede** | Native `NewCodeQualityGate` + `ai_blame_spans` + `DSSE`/`SARIF 2.1.0` CI promotion (`srx-verify`); optional corporate CLI/MCP `Interop`. |
| **Corgea** | **Proprietary** SaaS + CLI + MCP | Cloud agents + CLI + MCP | Agentic SAST false-positive triage, verified AutoFix PRs, MCP server. | **Supersede** | Native `Bucket D` > `Bucket N` triage with isolated worktree fix handoff and `SARIF 2.1.0`. |
| **Aikido Security** | **Proprietary** SaaS + CLI + IDE + MCP | Cloud + CLI + SafeChain | Consolidated SAST/SCA/secrets/IaC/cloud posture, AutoFix, SafeChain, MCP. | **Supersede** | Native local `New-Code` gating, shared secret matcher, `srx-verify`, and single-hop `AgentPolicyGate`. |
| **Socket (`socket.dev`)** | **Proprietary** SaaS + Firewall + MCP (`socket-cli` **MIT**) | Proxy + behavioral AST + MCP | Behavioral package firewall detecting install scripts, typosquatting, env/network abuse. | **Supersede** | Capability-starved `OUT_DIR`-only, zero-net, zero-secret sandbox covering install hooks and `build.rs`/proc-macros under `AgentPolicyGate`. |
| **Endor Labs** | **Proprietary** SaaS + `endorctl` + AURI MCP | Call-graph engine + CLI + MCP | Function-level reachability SCA (~95% CVE noise cut), package firewall, AURI MCP. | **Supersede** | Local `SCIP` reverse-reachability cones (`srx-index`) with honest 3-state verdict (`Reachable \| ProvenUnreachable \| DynamicUnknown`). |
| **`RustSec` / `cargo-audit`** | **`Apache-2.0 OR MIT`** (`advisory-db`: `CC0-1.0` + `CC-BY-4.0`) | **Rust** (`gix` backend) | Offline `Cargo.lock` advisory matching (`default-features = false` avoids `git2`/`openssl-sys`). | **Foundation** | Pin pure-Rust `rustsec` inside `srx-verify` over signed offline `srx-advisory.db` (`NOTICE` attribution). |
| **`OSV-Scanner` / OSV 1.x** | **`Apache-2.0`** (data: `CC0-1.0`/`CC-BY-4.0`) | Go CLI + open JSON schema | Multi-ecosystem open advisory schema and lockfile scanning. | **Foundation** | Clean-room minimal OSV 1.x `serde` structs in `srx-verify` with signed offline ecosystem delta packs. |
| **Wiz** | **Proprietary** SaaS *(Google Cloud acq. Mar 11, 2026)* | Multi-cloud CNAPP + CLI + IDE + MCP | Wiz Code, Wiz CLI, Wiz MCP Server, Security Graph, AI-SPM, Wiz Sensor eBPF runtime. | **Interop** | Optional enterprise CNAPP linked via `SARIF 2.1.0` and `IncidentAlert` (`W-11`, `UntrustedExternal`). |
| **Opengrep** | **`LGPL-2.1`** *(excludes `Semgrep Rules License v1.0`)* | OCaml/Python CLI | Community SAST fork of Semgrep CE with drop-in YAML rules and `SARIF 2.1.0`. | **Interop** | Out-of-process `VerifyLane 2` CLI discovered by `srx doctor`; never bundle or pull excluded rules. |
| **Trivy** | **`Apache-2.0`** *(separate DB terms)* | Go CLI + `trivy-mcp` | All-in-one container, filesystem, Git, IaC, SBOM, and secret scanner emitting `SARIF 2.1.0`. | **Interop** | Optional out-of-process `VerifyLane 2` scanner discovered by `srx doctor`. |
| **Syft / Grype** | **`Apache-2.0`** *(separate Grype DB terms)* | Go CLIs | CycloneDX/SPDX SBOM generation (`Syft`) and vulnerability matching (`Grype`) with `SARIF 2.1.0`. | **Interop** | Optional `VerifyLane 2` complement to Sharbh's native `cargo-about`/CycloneDX `1.6` Gate 2 pipeline. |
| **Gitleaks** | **`MIT`** *(v2+ Action commercial; `p/gitleaks` excluded)* | Go CLI (`RE2`) | Git history and pre-commit secret scanning with native TOML rules and `SARIF 2.1.0`. | **Interop** | Optional CLI `Interop` complementing Sharbh's shared linear-time secret matcher. |
| **Checkov** | **`Apache-2.0`** | Python CLI | Terraform/OpenTofu/K8s/Dockerfile/CloudFormation IaC policy scanner emitting `SARIF 2.1.0`. | **Interop** | Optional external `VerifyLane 2` CLI complementing Sharbh's small `ast-grep-core` IaC pack. |
| **Falco** | **`Apache-2.0`** (CNCF Graduated) | C++/eBPF daemon + `Falcosidekick` | Kernel syscall and Kubernetes runtime threat detection emitting webhook alerts. | **Interop** | Optional cluster runtime feeding `IncidentAlert` (`W-11`, `UntrustedExternal`) with HMAC/mTLS limits. |
| **Enterprise AppSec & CNAPP** | **Proprietary** commercial suites | Checkmarx One, Veracode, Datadog Code Security, Cortex Cloud | Enterprise compliance SAST/SCA, IDE plugins, MCP bridges, runtime-to-code alerts. | **Interop** | Optional `SARIF 2.1.0` and `IncidentAlert` (`W-11`) connectors without SaaS core lock-in. |
| **TruffleHog** | **`AGPL-3.0`** *(pre-v3 `GPL-2.0`; Ent. commercial)* | Go CLI | Git/SaaS/S3 secret scanner with live credential verification calls. | **Disqualified** | `AGPL-3.0` core bundling ban and live egress conflicts with `AirgapLocal`; zero code/regex reuse. |

---

## 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses

| Tool / Standard | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Agent Skills (`SKILL.md`)** (AAIF) | Open standard, **Apache-2.0 / Open Spec** | Portable dir (`SKILL.md` + `scripts/`, `references/`, `assets/`) | Three-tier progressive disclosure (~50–100 token startup stub -> body -> lazy scripts/refs). | **Foundation** | Default procedural playbook format inside `srx-agent` with CAS-pinned scripts and Sigstore verification. |
| **`AGENTS.md`** | Open convention (AAIF) | Hierarchical Markdown | Persistent repo/subdir instructions, conventions, and verification commands. | **Foundation** | Default hierarchical workspace context loader. |
| **EGM (Elephant-Goldfish Model)** (`google/elephant-goldfish-model`) | Open-source, **Apache-2.0** | 7 Markdown skills + fresh-context personas | `egm-brainstorm`, `egm-draft`, `egm-review`, `egm-resolve`, `egm-review-loop`, `egm-bootstrap`, **`egm-drift-report`** (docs vs live code). Hard fresh-context Goldfish invariant. | **Foundation** | Native multi-lens brainstorm, spec review, and doc-vs-code drift detector inside `srx-verify`. |
| **OmO / Oh My OpenAgent** (`code-yeongyu/oh-my-openagent`) | Source-available **`SUL-1.0`** *(non-OSI commercial redistribution ban; `senpi` runtime is **MIT**)* | TS/Bun (`omo` v5.x standalone CLI on `senpi` + OpenCode/Codex editions) | `ultrawork` (`ulw`) & `mass ulw` parallel graph execution; `/hyperplan` adversarial cross-critique (`deep`/`ultrabrain`/`artistry`); multi-model fallback chains; persona workers (`Sisyphus`/`Hephaestus`/`Prometheus`/`Explore`/`Librarian`); **`Kibitzer`** read-only sidecar memory nudging; **`OmO Herdr DAG`**. | **Supersede** | Clean-room build `Kibitzer`-style read-only advisory sidecar, `Herdr`-style live DAG monitor, rate-limit fallback chains, and `EGM`-backed adversarial critique natively in pure Rust — zero `SUL-1.0` code/prompts bundled (see [omo](./omo/README.md)). |
| **Get Shit Done (`get-shit-done` / `gsd-2`)** | Open-source, **MIT** | Markdown + `.planning/` disk state + subagents | Prevents >30–50% context rot via Thin Orchestrator + Fresh Subagent Waves (`STATE.md`, `{phase}-PLAN.md` YAML `wave`/`depends_on` DAGs, goal-backward checks). | **Supersede** | Compile wave DAGs and fresh-subagent isolation deterministically inside Sharbh's Rust Task DAG IR. |
| **Superpowers (`obra/superpowers`)** | Open-source, **MIT** | Markdown skills + hook scripts | Socratic clarification, isolated worktrees, **Red-Green-Refactor TDD**, multi-stage review gates. | **Supersede** | Back TDD/worktree gates deterministically in `srx-kernel` and Refinery merge queues. |
| **OMC (`oh-my-claudecode`)** | Open-source, **MIT** | TS/CLI wrapper | `team-plan -> team-exec -> team-verify` staged multi-agent loop. | **Supersede** | Compile staged team-verify state machine into Rust Task DAG IR. |
| **OMX (`oh-my-codex`)** | Open-source, **MIT** | TS/CLI wrapper + `.omx/` state dir | Live HUD telemetry, `.omx/` persistent project memory, parallel worktree workers. | **Supersede** | Native HUD telemetry + `.omx/` importer into `.srx/` repo layout. |
| **BMAD-Method** | Open-source, **MIT** *(trademark note)* | Markdown/YAML persona packs | Agile role/persona workflow templates. | **Supersede** | Opt-in template importer behind `.srx/` layout. |
| **GitHub Spec Kit** | Open-source, **MIT** | Markdown/YAML + CLI installer | `.specify/` spec-driven development pipeline. | **Supersede** | Opt-in template importer into Task DAG IR. |
| **OpenSpec** | Open-source, **MIT** | Markdown/YAML | Delta specification tracking across changes. | **Supersede** | Opt-in template importer into Task DAG IR. |
| **Compound Engineering** | Open-source, **MIT** | Markdown workflow | Post-merge `plan -> work -> review -> compound` rule updates. | **Supersede** | Native post-merge rule-proposal hook feeding `.srx/taste.md`. |
| **Traycer** (`traycerai/traycer`) | Core desktop **MIT**; sync/inference **Proprietary** | TS / Electron | BYOA parallel worktree desktop with spec/plan/verify loops. | **Supersede** | Native Rust spec-verify worktree UX without Electron. |
| **TabbyML** (`TabbyML/tabby`) | Core **Apache-2.0**; `ee/` **Proprietary** | **Rust** (Tokio, SQLite, Tree-sitter, Tantivy) + TS UI | Local FIM completion + Rust repo indexing. | **Supersede** | Native Rust FIM + `srx-index` without separate server or `ee/`. |
| **Atuin Desktop** (`atuinsh/desktop`) | **Apache-2.0** *(archived Sep 30, 2026)* | **Rust** execution core (Tauri) + TS | Local-first executable Markdown runbooks (shell, SQL, HTTP, metrics). | **Supersede** | Native typed executable runbook blocks inside Sharbh workspace. |
| **Caveman** (`JuliusBrussee/caveman`) | **`Apache-2.0`** *(from `v3.0.0`; prior `MIT`/`BSL` split in `LICENSING.md`)* | `SKILL.md` tiers (`Lite`/`Full`/`Ultra`), `caveman-compress`, Node.js `@caveman-ai/cli` proxy (`ccr`) | Cuts conversational filler while keeping code/paths/errors exact; Content-Addressed Recovery (`ccr`) stores raw tool outputs for on-demand lookup. | **Supersede** | Native Rust CAS output compaction (`read_cas_span`) + `<1k`-token minimal mode inside `srx-agent`; keep human-facing prose in ASD-STE100 Issue 9 (see [caveman](./caveman/README.md)). |
| **Headroom** (`headroomlabs-ai/headroom`) | **`Apache-2.0`** | Local proxy, CLI wrappers, SDKs, MCP, Rust JSON module, ~500 MB `Kompress` | `ContentRouter`, `SmartCrusher` (60–95% JSON cut), `CodeAwareCompressor`, `CCR`, and `CacheAligner` prompt-cache stabilizer. | **Supersede** | Pure-Rust 6-stage pipeline inside `srx-agent` with zero Python proxy hop, safety-comment retention, and leased prose compression (see [headroom](./headroom/README.md)). |
| **RTK** (`rtk-ai/rtk`) | **`Apache-2.0`** core (+ `RTK Pro`) | Zero-dependency Rust CLI proxy | Filters `git status`, `cargo test`, `pytest`, `npm test`, and `docker logs` stdout (60–90% raw cut, `<10–25 ms`). | **Supersede** | Native `OSC 133` PTY-block filtering inside `srx-pty` paired with lossless `CAS` recovery (see [rtk](./rtk/README.md)). |
| **Context Mode** (`mksglu/context-mode`) | **`ELv2`** (source-available) | Node.js MCP server, `ctx_execute`, SQLite FTS5/BM25 | Virtualizes large MCP and shell payloads into BM25-queried slices (95–99% payload cut) with session continuity. | **Supersede** | Clean-room FTS5 payload virtualization inside `srx-index.db` (`ADR-0003`) and `WASI 0.3` / `psychoscript` isolation (see [context-mode](./context-mode/README.md)). |
| **LLMLingua / LLMLingua-2** (`microsoft/LLMLingua`) | **`MIT`** | Python / PyTorch (`XLM-RoBERTa-large`) | Perplexity (`LLMLingua`) and bidirectional encoder (`LLMLingua-2`, 3–6x faster) prose/RAG prompt compression. | **Supersede** | Restrict optional neural compression to non-code prose inside `srx-llm` under VRAM leases (see [llmlingua](./llmlingua/README.md)). |
| **Repomix** (`yamadashy/repomix`) | **`MIT`** | Node.js/TS CLI (`repomix-rs`), Tree-sitter, Secretlint | Packs `.gitignore`-filtered repo into XML/MD/JSON with token counts, `--compress` skeletons, and secret scans. | **Supersede** | Incremental `srx-index` AST/`SCIP` retrieval and cache-safe packing instead of monolithic snapshots (see [repomix](./repomix/README.md)). |
| **Code2Prompt** (`mufeedvh/code2prompt`) | **`MIT`** | Rust CLI, Handlebars templates, Git diff | Fast glob-filtered repo prompts with directory trees, diffs, and token counts. | **Supersede** | Live budget-aware prompt assembly inside `srx-agent` with AST skeleton fallback (see [code2prompt](./code2prompt/README.md)). |
| **Taskmaster** | **Commons Clause** | Node.js | PRD subtask JSON breakdown. | **Disqualified** | Non-OSI Commons Clause restriction. |
| **Claude Flow (`ruflo`)** | **MIT** | Node.js / TS | Swarm meta-orchestration wrapper. | **Disqualified** | Duplicate orchestration layer and token overhead. |
| **MetaGPT / ChatDev** | **Apache-2.0** | Python | Batch waterfall multi-agent company simulations. | **Disqualified** | Rigid waterfall simulation unsuitable for interactive editing. |
| **Cosine** | **Proprietary** | Closed cloud SWE agent | Managed autonomous coding agent. | **Disqualified** | Closed runtime. |

---

## 8. Local LLMs, Rust Agent SDKs, Memory/QA/SRE/Eval & AI Languages

### 8A. Local LLM Inference Engines

| Engine | Access & License | Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`mistral.rs`** (`EricLBuehler/mistral.rs`) | Open-source, **MIT** | **Rust** (Candle, Metal/CUDA/CPU) | GGUF, ISQ, PagedAttention, LoRA, tool calling, OpenAI/Anthropic HTTP serving. | **Foundation** | Linked inside disposable `srx-llm` only (never linked into `<50 MB` idle `srxd`). |
| **Candle** (`huggingface/candle`) | **MIT OR Apache-2.0** | **Rust** (Metal/CUDA/CPU/WASM) | Rust tensor runtime for quantized embeddings, rerankers, small classifiers. | **Foundation** | Linked inside `srx-index` or `srx-llm` only. |
| **`llama.cpp` (`llama-server`)** | Open-source, **MIT** | C/C++ (Metal, Vulkan, CUDA, CPU) | Baseline GGUF runtime, day-zero new architectures, GBNF/`llguidance` grammars. | **Interop** | Auto-discovered/supervised localhost OpenAI-compatible HTTP server behind the Resource Lease Broker. |
| **Ollama** | **MIT** | Go daemon + `llama.cpp` | Model registry/pull and HTTP serving. | **Interop** | Auto-discovered optional localhost OpenAI-compatible HTTP endpoint. |
| **`mlx-lm`** | **MIT** | Python + Apple MLX | Apple Silicon unified-memory inference using Apple Silicon unified-memory bandwidth. | **Interop** | Auto-discovered optional localhost OpenAI-compatible HTTP endpoint on Apple Silicon. |
| **vLLM** | **Apache-2.0** | Python + CUDA | Multi-GPU LAN PagedAttention serving. | **Interop** | Optional LAN/cluster OpenAI-compatible HTTP endpoint. |
| **LM Studio** | **Proprietary** (free workplace) | Closed GUI + `llama.cpp`/MLX | Desktop model manager and local HTTP server. | **Interop** | Auto-discovered optional localhost OpenAI-compatible HTTP endpoint. |

### 8B. Rust Agent SDKs & Cross-Language Frameworks

| Tool / Crate | Access & License | Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`rmcp`** (`modelcontextprotocol/rust-sdk`) | **Apache-2.0** | **Rust** (`3.x` / `3.15.x`, **MSRV `1.88.0`**, Tokio, `rmcp-macros`) | Official Rust MCP client/server SDK (stdio + streamable HTTP). | **Foundation** | Wire-protocol codec behind `srx-mcp` trait inside `srx-agent` (not a duplicate proxy). |
| **`genai`** (`jeremychone/rust-genai`) | **MIT OR Apache-2.0** | **Rust** (Tokio, `reqwest`) | Single Rust HTTP client covering OpenAI, Anthropic, Gemini, Ollama, Groq, and OpenAI-compatible servers. | **Foundation** | Candidate single `LlmTransport` backend **owned exclusively by `srx-llm`** (ADR vs `opencode-ai` and `Goose` `oi-kit`). |
| **`opencode-ai`** (`anomalyco/opencode`, `packages/ai-rs/`) | **MIT** | **Rust** Edition 2024 (**MSRV `1.88.0`**, `#![deny(unsafe_code)]`, `reqwest` + `rustls` + `tokio`) | 38 provider definitions (`all-providers` in `Cargo.toml`), bundled `models.dev` catalogs, zero-copy SSE/AWS-event-stream/WS decoding, `tear-pbt` property tests, cassette replay fixtures. | **Foundation** | Candidate single `LlmTransport` backend inside `srx-llm` (ADR vs `genai` and `Goose` `oi-kit`). |
| **`psychoscript`** (`anomalyco/psychoscript`) | **MIT** | Confined resumable JS/bytecode runtime (Rust `rune-psychoscript` + JS) | Sandboxed execution of model-generated code against schema-described tools with zero ambient OS access. | **Foundation** | Candidate sandboxed PTC / Code Mode runtime alongside `WASI 0.3` (never sole security boundary). |
| **Rig** | **MIT** | **Rust** | Provider and vector-store trait abstractions. | **Supersede** | Reference trait signatures inside single `LlmTransport` without duplicate SDK layers. |
| **Kalosm** | **MIT** | **Rust** | Grammar-constrained local generation patterns. | **Supersede** | Decoding built directly over `llguidance` inside `srx-llm`. |
| **`adk-rust`** | **Apache-2.0** *(optional vision codec uses SAM License)* | **Rust** | Typed workflow graph patterns. | **Supersede** | Typed Task DAG IR built natively in `srx-kernel` excluding non-Apache codecs. |
| **LangGraph / DeepAgents / DBOS** | **MIT / Apache-2.0** *(LangGraph Platform **Proprietary**)* | Python / TS | Checkpoint graphs, virtual FS offloading, DB-transactional step checkpointing. | **Supersede** | Transactional SQLite checkpoints built natively in Rust `srx-kernel`. |
| **OpenAI Agents SDK / Google ADK / AWS Strands / PydanticAI / Smolagents** | **MIT / Apache-2.0** | Python / TS / Go | Typed handoffs/guardrails, OTel spans, sandboxed CodeAgent/PTC. | **Supersede** | Typed DI (`serde`/`schemars`), `Cedar` guardrails, and PTC implemented natively in Rust. |
| **Temporal** | **MIT** (`sdk-core` Rust) | Go server + Rust SDK | Distributed deterministic replay for long-running enterprise workflows. | **Interop** | Optional external team backend only; local mode uses SQLite checkpoints. |
| **`async-openai`** | **MIT** | **Rust** | OpenAI-only HTTP client bindings. | **Disqualified** | Redundant with `genai` / `opencode-ai` inside `srx-llm`. |
| **Restate** | **BSL-1.1** | Rust server | Durable execution server. | **Disqualified** | Non-OSI BSL-1.1 license. |
| **Claude Agent SDK** | **Proprietary** bundled binary | TS / Python wrapping closed CLI | Managed Claude agent harness. | **Disqualified** | Proprietary runtime; optional ACP escape hatch in Section 4. |
| **MS Agent Framework / CrewAI / Mastra** | **MIT** *(commercial `ee/` tiers)* | .NET / Python / TS | Enterprise .NET/Python/TS agent frameworks. | **Disqualified** | Incompatible runtimes for pure-Rust core. |

### 8C. Memory, QA/Browser, SRE & Evaluation Harnesses

| Tool / Harness | Access & License | Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Letta** (fka MemGPT) | **Apache-2.0** | Python | OS-inspired tiered memory (core/recall/archival) self-edited via tools. | **Supersede** | Self-editable core/archival memory tools built natively over SQLite + `TrustRank` lattice. |
| **Mem0** | **Apache-2.0** | Python / TS | Fact extraction and user-memory indexing. | **Interop** | Opt-in external MCP server only. |
| **Graphiti** | **Apache-2.0** | Python + Graph DB | Bi-temporal graphs invalidating stale facts. | **Interop** | Opt-in external MCP server only. |
| **Cognee** | **Apache-2.0** | Python | Graph/vector knowledge memory pipeline. | **Interop** | Opt-in external MCP server only. |
| **Context7** | Client **MIT**; hosted backend **Proprietary** | TS MCP + SaaS | Versioned library documentation MCP. | **Interop** | Opt-in external MCP server only. |
| **`anomalyco/browse`** | **MIT** | MCP server + Chromium extension | Lets agents drive a real user Chromium browser with explicit extension mediation. | **Interop** | Optional external browser MCP runner (ephemeral profile default). |
| **Playwright MCP** | **Apache-2.0** | Node.js / Chromium MCP | Accessibility-tree DOM automation without vision token overhead. | **Interop** | Default external browser verification runner (ephemeral profile, Resource Lease Broker tracked). |
| **Chrome DevTools MCP** | **Apache-2.0** | Node.js / Chromium MCP | Console/network/perf/source-map debugging. | **Interop** | External browser debugging runner (ephemeral profile). |
| **Browser-Use** | **MIT** | Python | Visual bounding-box browser QA. | **Interop** | Optional external MCP/sidecar QA runner. |
| **Stagehand** | **MIT** | TypeScript | `act`/`extract`/`observe` browser action caching. | **Interop** | Optional external MCP/sidecar QA runner. |
| **UI-TARS** | **Apache-2.0** | Local VLM | Local GUI grounding model. | **Interop** | Optional external sidecar QA runner. |
| **HolmesGPT** | **Apache-2.0** | Python | Read-only SRE root-cause correlation. | **Interop** | External CLI/MCP SRE tool. |
| **k8sgpt** | **Apache-2.0** | Go | Deterministic analyzers before LLM explanation. | **Interop** | External CLI/MCP SRE tool; deterministic-first pattern applied across ADE diagnostics. |
| **Harbor / Terminal-Bench** | **Apache-2.0 / MIT** | Python + Docker/sandboxes | Containerized end-to-end coding-agent evaluation suites. | **Interop** | External CI/regression evaluation harness. |
| **SWE-smith** | **MIT** | Python + Docker | Synthetic bug-fix evaluation task generator (52k+ tasks). | **Interop** | External CI evaluation generator. |
| **ADEMark** (`zqkra/ademark`) | Code **`Apache-2.0`**; data **`CC-BY-4.0`** *(trademark excluded)* | macOS benchmark suite vs Bare CLI control (Claude Code in Ghostty) | Measures cold start, typing lag under load, idle/active RAM (`~119 MB`–`2,397 MB`), "hello tax" (`~19.5K`–`120K+` tokens), orchestration, and 30 s network-cut/kill recovery. | **Interop** | Out-of-process CI benchmark target validating `<50 MB` daemon, `<1k`-token mode, and crash survival (see [ademark](./ademark/README.md)). |
| **ADE-bench** (`dbt-labs/ade-bench`) | **`Apache-2.0`** | Python (`ade run`) + Docker + `dbt` + `DuckDB`/`Snowflake` | Containerized analytics-engineering tickets graded deterministically by passing all `dbt` tests. | **Interop** | External Domain B evaluation suite for `duckdb`, `dbt-mcp`, and `DbBranchProvider` (see [ade-bench](./ade-bench/README.md)). |
| **`adebench` (Memory)** (`adecubed/adebench`) | **`MIT`** | Zero-dependency Python `3.11+` | Deterministic 55-point memory recall benchmark (`Door` 25, `Updates` 10, `Time` 10, `Abstention` 10) without LLM judges. | **Interop** | External CI regression suite for SQLite FTS5/`sqlite-vec` memory and abstention (see [adebench-memory](./adebench-memory/README.md)). |
| **`getzep/zep` CE** | **Apache-2.0** *(deprecated)* | Go | Legacy Zep community server. | **Disqualified** | Deprecated upstream (superseded by Graphiti). |
| **Skyvern** | **AGPL-3.0** | Python | Vision-based browser automation. | **Supersede** | Clean-room reverse-engineer vision-guided browser QA workflows natively over Playwright/CDP MCP + local VLM sidecar (zero AGPL-3.0 source copied). |
| **Anthropic Computer Use / OpenAI CUA** | **Proprietary** | Cloud APIs | Vendor-locked computer-use loops. | **Supersede** | Clean-room reverse-engineer desktop/GUI actuation using local `AccessKit`/accessibility-tree diffs and OS-sandboxed runners (zero vendor lock-in). |

### 8D. AI-Specific & LLM-Native Programming Languages

| Language / Toolchain | Access & License | Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **BAML (`baml-bridge` / `baml-macros`)** (`BoundaryML/baml`) | Open-source, **Apache-2.0** | Statically-typed prompt/schema DSL -> Rust bridge crate | Typed LLM function contracts, schema-aligned extraction. **Offline hazard:** `baml-bridge` downloads a platform shared library into `$BAML_HOME/bridges` on first run unless pre-warmed (`baml_bridge::loader::ensure_library_cached()?`) with `BAML_BRIDGE_DISABLE_DOWNLOAD=1`. | **Foundation** | Schema/prompt parser inside `srx-agent` only (not a second HTTP transport); CI pre-warms `$BAML_HOME`. |
| **Rattle** (`anthropics/rattle` + **AnTT**) | Open-source, **Apache-2.0** *(folder-specific exceptions)* (Dec 2026 preview) | Rust-like dependently-typed compiler + AnTT prover (x86-64) | Formal `requires`/`ensures` contracts checked down to raw x86-64 bytes; sub-100 ms incremental checks. | **Interop** | Target language and Tier 0/2 verifier oracle via LSP/CLI (ADE stays in stable Rust). |
| **Blood** (`anomalyco/blood`) | Open-source, **MIT** | Systems language compiling to native + WASM | Zero `unsafe`, typed algebraic effects, value semantics, content-addressed hashed definitions (Unison-style). | **Interop** | Target language / WASM guest; content-addressed AST definition hashing informs proof-cache keys. |
| **Fire** (`justrach/firelang`) | Open-source, **MIT** | AI-agent-native language (native + WASM) | Checkable contracts and composable optimization structures for chained agent outputs. | **Interop** | Optional target/WASM guest language via CLI/LSP. |
| **Jac** (`jaseci-labs/jac`) | Open-source, **MIT** | OSP language (Python/JS/native targets) | Native constructs for LLM calls, object-spatial graphs, persistence, and APIs. | **Interop** | Optional external LSP/CLI/MCP target. |
| **MoonBit** (`moonbitlang/*`) | **Apache-2.0** core libs; **Source-Available** compiler | Typed WASM/JS/native toolchain | Strict types and WASM output tuned for sandboxed LLM execution. | **Interop** | External WASI guest compiler; never link source-available compiler code into core. |
| **LMQL** (`eth-sri/lmql`) | Open-source, **Apache-2.0** | Python/SQL-superset query lang | Token-level constraint-guided decoding combining control flow and logit masks. | **Supersede** | Constraint-guided decoding implemented natively via MIT Rust `llguidance` (Section 15) with zero Python. |

---

## 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)

| Tool / Spec | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **OpenTelemetry GenAI (`gen_ai.*`)** | **Apache-2.0** (`semantic-conventions-genai`, v1.42.0 Jun 2026) | Schema/YAML; Rust `opentelemetry` + `tracing-opentelemetry` | Standard attributes (`gen_ai.operation.name`, tokens, model, agent/tool/MCP spans). Mostly **Development** stability; **`opentelemetry-semantic-conventions 0.33.x` stripped inline `gen_ai.*` constants**. | **Foundation** | Map typed internal `AdeSpanEvent` records to custom `KeyValue` string keys inside `srx-telemetry` pinned to `semconv-genai-dev`. |
| **`models.dev`** (`anomalyco/models.dev`) | Open-source, **MIT** | JSON / TypeScript open database | Live catalog of AI models, capabilities, context windows, and pricing. | **Foundation** | Offline-cacheable catalog powering Sharbh's context budgets and 5 SQLite cost circuit breakers. |
| **Official MCP Registry** (`modelcontextprotocol/registry`) | **Apache-2.0** *(legacy MIT; docs CC-BY-4.0)* | OpenAPI spec v0.1; Go + Postgres ref server | Canonical federated catalog (`registry.modelcontextprotocol.io`) separating discovery from execution/auth. | **Supersede** | Build Rust client and offline private sub-registry cache against OpenAPI v0.1 with Sigstore verification and zero Go/Postgres. |
| **ToolHive** (`stacklok/toolhive`) | **Apache-2.0** | Go (`thv` CLI, desktop, K8s operator, `toolhive-core`) | Runs each MCP server inside an isolated container; OS-keyring master key + Argon2id key derivation (never place plaintext secrets in child `/proc/<pid>/environ`). | **Interop** | Optional out-of-process container MCP host; Sharbh uses a short-lived Argon2id helper + host credential-injecting egress proxy locally. |
| **Langfuse** | **MIT** core + commercial `ee/` *(ClickHouse acq. Jan 2026)* | TS/Next.js, Node, Postgres, ClickHouse, Redis, S3 | Trace/span analytics, prompt versioning, datasets, LLM-as-a-judge; OTLP `/api/public/otel`. | **Interop** | Optional external self-hosted OTLP sink only. |
| **Arize Phoenix** | **ELv2** server; clients & OpenInference **Apache-2.0** | Python (FastAPI/GraphQL), React, SQLite/Postgres | Single-container OTLP collector (`~/.phoenix/` SQLite), evals, `/mcp`. | **Interop** | Never bundle ELv2 server; emit Apache-2.0 OpenInference/OTLP spans optionally to a user-started instance. |
| **Opik** (Comet) | **Apache-2.0** | Java (Dropwizard), Python (Flask), React, ClickHouse, MySQL, Redis, MinIO | Apache-2.0 tracing and online/offline LLM evals with OTel. | **Interop** | Optional external OTLP sink (multi-service stack excluded locally). |
| **Inspect AI** (UK AISI) | **MIT** | Python 3.11+ (`uv`), CLI (`inspect eval`/`view`) | Multi-turn sandboxed agent eval harness with MCP tools and 200+ tasks. | **Interop** | Optional external Python CI eval runner targeting local zero-egress endpoints. |
| **Promptfoo** | **MIT** *(OpenAI acq. Mar 2026)* | TS / Node.js CLI (YAML) | Comparative eval matrices, regressions, prompt-injection red-teaming. | **Interop** | Optional external Node.js CLI (post-acquisition neutrality watch item). |
| **OpenRouter** | **Proprietary** SaaS | Hosted OpenAI-compatible HTTP API | Single-endpoint cloud aggregator with Auto Routers and default zero-data-retention. | **Interop** | Optional user-configured external endpoint (user-global trust-root config only). |
| **Portkey Gateway** (`Portkey-AI/gateway`) | **MIT** core (+ commercial cloud plane) | TS (Node/Bun/Workers, ~120 KB) | Retries, fallbacks, weighted load balancing, circuit breaking, semantic caching, guardrails. | **Interop** | Optional external MIT proxy; core routing/circuit-breaking lives natively in Rust `srx-llm`. |
| **OpenCode Auth Rotation Plugins** (`balancer`, `failover`, `antigravity-auth`, `key-rotator`, core audit) | **`MIT`** | TS/Bun plugins + `opencode-ai` Rust auth | Multi-account aliases, `429`/`529`/`5xx` quarantine, sticky dual-quota pools, and fallback ladders; core `v2.6.4` `sql.ts` stores plaintext tokens and lacks runtime `429` rotation. | **Supersede** | OS-keyring vault, `sticky-cache` pinning, single-flight PKCE/DPoP refresh, and intent fallback ladders inside `srx-llm` (see [opencode-auth-plugins](./opencode-auth-plugins/README.md)). |
| **Bifrost** (`maximhq/bifrost`) | **`Apache-2.0`** | Go HTTP gateway | Unifies 20+ LLM providers with semantic caching, multi-key pooling, and automatic failover. | **Interop** | Optional external `Apache-2.0` team gateway; local routing runs natively in Rust `srx-llm` (see [bifrost](./bifrost/README.md)). |
| **CLIProxyAPI** (`router-for-me/CLIProxyAPI`) | **`MIT`** *(ToS risk)* | Go HTTP proxy | Wraps consumer CLI/IDE OAuth sessions (Antigravity, Claude Code, Codex, Grok) as unified REST endpoints with round-robin/fill-first pooling. | **Disqualified** | Provider ToS / account-ban risk from unofficial OAuth scraping; use official BYO keys, OIDC/STS/`SPIRE`, or `ACP` escape hatches (see [cliproxyapi](./cliproxyapi/README.md)). |
| **LiteLLM** (`BerriAI/litellm`) | MIT core + proprietary `enterprise/` | Python SDK & FastAPI proxy | **2026 compromises & CVEs:** Mar 24, 2026 `v1.82.7` (`proxy_server.py`) & `v1.82.8` (`litellm_init.pth`); Oct 21, 2026 `v1.107.0` (+ Docker `latest`/`main-latest`/`main-stable`); **`CVE-2026-42271`** (`1.74.2–1.83.6`, CISA KEV Starlette Host bypass / `POST /mcp-rest/` cmd injection); **`CVE-2026-42208`** (`1.81.16–1.83.6`, pre-auth SQLi via `Authorization`, patched `1.83.7`). | **Disqualified** | Excluded from bundling and auto-install due to repeated 2026 supply-chain compromises and critical CVEs. |
| **Braintrust** | **Proprietary** SaaS | Closed platform | Hosted trace DB and evals. | **Disqualified** | Closed control plane. |
| **Smithery** | CLI **AGPL-3.0**; proxy shut down *(Arcade.dev acq. Aug 2026)* | AGPL CLI / defunct proxy | Legacy MCP directory and proxy. | **Disqualified** | Shut-down proxy and AGPL-3.0 copyleft; replaced by Official MCP Registry. |
| **Glama** | **Proprietary** SaaS | Closed platform | Hosted MCP grader and proxy. | **Disqualified** | Closed SaaS control plane. |

---

## 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)

| Tool / Crate | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **DuckDB (`duckdb`)** | **MIT** | C++ core + crates.io package **`duckdb`** (`libduckdb-sys`) | In-process zero-daemon OLAP SQL engine querying Parquet/CSV/JSONL/SQLite. `features = ["bundled"]` compiles C++ (1–5 min cold build; 5–10 min with `parquet`/`httpfs`/`icu`); `httpfs` risks OpenSSL collision with `rustls`. | **Foundation** | Linked inside `srx-index` for read-only analytical/trace queries; prefer system/prebuilt libs by default and feature-gate `bundled`. |
| **SQLx** (`launchbadge/sqlx`) | **MIT OR Apache-2.0** | **Rust** async + `sqlx-cli` | Raw SQL migrations + compile-time query checking backed by offline `.sqlx/` JSON cache. | **Foundation** | Supported workspace crate for Rust storage migrations and offline-checked SQL. |
| **Diesel** | **MIT OR Apache-2.0** | **Rust** | Compile-time SQL DSL and generated `schema.rs`. | **Foundation** | Workspace-target Rust ORM/migration crate. |
| **SeaORM** | **MIT OR Apache-2.0** | **Rust** | Async cross-DB ORM and migration runner. | **Foundation** | Workspace-target Rust ORM/migration crate. |
| **Dolt / DoltgreSQL + `dolt-mcp`** | **Apache-2.0** | Go (MySQL-wire Dolt, Postgres-wire DoltgreSQL, MCP) | Offline Git-like relational DB branching, commits, diffs, merges. **Limit:** DoltgreSQL 1.0 (Aug 2026) is a Go rewrite over prolly trees; cannot load C `.so` Postgres extensions (`PostGIS`, `pgcrypto`, `pgvector`) — use logical replication when native extensions are needed. | **Interop** | Optional out-of-process DB-per-worktree backend behind `DbBranchProvider` with dynamic sockets and lease GC. |
| **DBHub** (`bytebase/dbhub`) | **MIT** | TypeScript MCP server | Universal DB MCP enforcing `readonly=true` via SQL AST parser (`libpg-query`) + DB-level read-only transactions + `max_rows` + `explain_sql`. | **Interop** | External MIT MCP gateway; AST + engine read-only backstop pattern implemented natively in Rust. |
| **dbt OSS v2.0 + `dbt-mcp`** | `dbt OSS` **Apache-2.0** *(mid-2026 merge of `dbt-fusion`; proprietary Fusion binary excluded)*; `dbt-mcp` **`Apache-2.0`** *(verified)* | **Rust** (v2.0 engine) + MCP server | Compiled SQL DAGs, lineage graphs, semantic-layer inspection. | **Interop** | Opaque leaf DAG node via CLI/MCP (Apache-2.0 verified; keep external). |
| **Supabase MCP** (`supabase/mcp`) | **Apache-2.0** *(Cloud SaaS separate)* | TS MCP + Docker local stack | `read_only=true` enforcement, feature scoping, branching tools (offline branching without cloud unverified). | **Interop** | External MCP bridge for Supabase repos. |
| **Neon** (`neon`, `mcp-server-neon`) | `neon` **Apache-2.0**; MCP **MIT** *(Databricks acq. May 2025; managed SaaS)* | Rust/C storage + TS MCP + `neon_local` Docker proxy | Copy-on-write Postgres branching (`<500 ms`); requires cloud control plane. | **Interop** | Optional `DbBranchProvider` backend for Neon accounts (marked `Degraded` offline). |
| **Atlas Community** (`ariga/atlas`) | Source/Community **Apache-2.0**; **default prebuilt binaries = Ariga EULA** | Go CLI | Declarative `schema diff` / `migrate` (Community source omits several drivers/features present in EULA binary). | **Interop** | Invoke source-built Apache-2.0 Community binary only; never bundle EULA installers. |
| **WrenAI** (`Canner/WrenAI`) | `core/`/`sdk/`/`skills/` **Apache-2.0**; `docs/` `CC-BY-4.0`; root carries preemptive **`LICENSE-AGPL-3.0`** | Rust (`wren-core` DataFusion) + Python + TS/Next.js | Git-friendly MDL YAML semantic layer over 22+ DBs + MCP. | **Interop** | External MCP only; per-package manifests authoritative, AGPL-3.0 paths excluded. |
| **Prisma** | Core ORM **Apache-2.0** *(`prisma/mcp` archived; `mcp.prisma.io` **Proprietary**)* | TS / Node.js | Deterministic migrations (Prisma 7 Rust-free client). | **Interop** | CLI interop only; `mcp.prisma.io` disqualified. |
| **Drizzle** | Core ORM **Apache-2.0** *(Drizzle Studio **Proprietary**)* | TS / Node.js | `drizzle-kit` TS-to-SQL deterministic migrations. | **Interop** | CLI interop only; closed Drizzle Studio disqualified. |
| **Vanna** (`vanna-ai/vanna`) | **MIT** *(archived read-only Mar 29, 2026)* | Python | RAG Text-to-SQL (moved to commercial Vanna Cloud). | **Disqualified** | Archived/unmaintained repository. |

---

## 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)

| Surface / Tool | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **OpenPencil** (`open-pencil/open-pencil`) | Core/MCP **MIT**; Cloud **Apache-2.0** | TS/Vue 3, Rust/Tauri v2, CanvasKit WASM, `Taffy` WASM, `.fig` Kiwi+Zstd codec, Yjs | Local-first vector canvas with `.fig` read/write, Rust/`Taffy` layout engine, CRDT collab, and MIT MCP server. | **Supersede** | Clean-room build local-first `.fig`/layout/canvas preview panes natively in Rust (`Taffy` + GPU renderer) without Vue/Tauri webviews. |
| **OpenCode Mobile** (`anomalyco/opencode-mobile`) | **`MIT`** | SwiftUI (TCA) iOS + Kotlin Jetpack Compose (Material 3) Android; Cloudflare/Bun `relay/`; `opentunnel` | Thin remote supervision clients; 5-min expiring `opencode pair --remote` (`opentunnel`); diff review, remote approvals, and voice call mode. | **Supersede** | Build first-party companion protocol/apps over `iroh` QUIC P2P + blind-TLS port-443 fallback + OS-keyring keys + scope-attenuated `Cedar` delegation (see [opencode-mobile](./opencode-mobile/README.md)). |
| **Pencil.dev (`pen.dev`)** | **Proprietary** (open `.pen` JSON format) | Local `.pen` JSON MCP | Git-tracked `.pen` vector JSON with bidirectional agent MCP. | **Supersede** | Support open `.pen` JSON diff/preview/editing natively in Rust while allowing optional external MCP interop. |
| **Builder.io Fusion / Visual Copilot** | **Proprietary** *(Mitosis compiler **MIT**)* | Cloud SaaS / compiler | Visual-to-code canvas and multi-framework component compilation. | **Supersede** | Clean-room reverse-engineer visual component inspection and multi-framework export natively over open AST/MIT Mitosis concepts. |
| **Android Studio Gemini** | **Proprietary** | IntelliJ plugin + cloud Gemini | Android agent mode and Gradle/emulator workflows (free tier permits training on context). | **Supersede** | Build local zero-egress Android Gradle/ADB/emulator agent workflows natively in pure Rust without cloud training exposure. |
| **Bevy BRP / `bevy_brp_mcp`** | **MIT OR Apache-2.0** | **Rust** (`bevy_remote` JSON-RPC HTTP `:15702`) | Live ECS entity/component/resource query and mutation, app launch/discovery, logs, input/screenshot hooks (`bevy_brp_extras`). | **Interop** | Out-of-process HTTP/JSON-RPC MCP target for live Bevy game/graphics debugging. |
| **Figma MCP** | **Proprietary** | HTTP JSON-RPC MCP | Design tokens, layout trees, component context (no native Linux desktop app). | **Interop** | Optional HTTP MCP interop for Figma seat holders. |
| **Figma Code Connect** (`@figma/code-connect`) | **MIT** | TypeScript CLI (`.figma.ts` templates) | Maps design components to React/SwiftUI/Compose/HTML code. | **Interop** | Optional external CLI interop for Figma design systems. |
| **Penpot MCP** | **MPL-2.0** | TS MCP + WebSocket | Self-hosted browser vector canvas mutation. | **Interop** | Optional external local MCP endpoint (zero MPL-2.0 code in core). |
| **Expo MCP** (`expo/expo-mcp`) | **MIT** *(hosted service quota-limited)* | TS/Bun, `@expo/mcp-tunnel` | Docs, deps, simulator control (iOS macOS-only), EAS logs, RN DevTools over MCP. | **Interop** | Optional external MCP target without bundling Bun. |
| **Xcode Intelligence / `xcrun mcpbridge`** | **Proprietary** (Apple EULA) | Swift/Obj-C, XPC, `xcrun mcpbridge` stdio MCP | Xcode 26+ MCP exposing schemes, builds, tests, diagnostics, SwiftUI Previews (Apple Silicon macOS only). | **Interop** | Optional macOS-only stdio MCP target when Xcode is installed. |
| **Unity AI / Unity MCP** | Official CLI **Proprietary**; `CoplayDev` **MIT**; `IvanMurzak` **Apache-2.0** | C# / Python `FastMCP` / ASP.NET SignalR | Live scene hierarchy, asset mutation, console logs, test runs inside Unity Editor (Linux supported). | **Interop** | External MCP target for running Unity Editors. |
| **Godot MCP** | Godot **MIT** *(Jun 2026 policy: core PRs no AI)*; `Coding-Solo` **MIT**; `IvanMurzak` **Apache-2.0** | Node/TS CLI + GDScript or C#/.NET | Scene/node creation, headless runs, debug capture, RQL queries on macOS/Linux. | **Interop** | Optional external stdio MCP target (zero Node/.NET bundled). |
| **Storybook `@storybook/addon-mcp`** | **MIT** | TS/Vite HTTP MCP (`localhost:6006/mcp`) | Component docs/props, Vite module-graph lookup, preview URLs, Vitest/a11y `test-run`. | **Interop** | Local HTTP MCP target for frontend workspaces. |
| **Darkline** (`anomalyco/darkline`) | Open-source, **Apache-2.0** | **Rust** (Rune UI) + CLI + MCP | Native cross-platform PDF reader/editor with programmatic agent CLI and MCP server. | **Interop** | Optional external PDF CLI/MCP tool (zero coupling to core). |
| **Isocast** (`anomalyco/isocast`) | Open-source, **Apache-2.0** | macOS Apple Silicon + CLI + MCP | Open-source OBS alternative recording ISO tracks with MCP control. | **Interop** | Optional macOS-only recording/demo CLI/MCP target. |
| **Fiend** (`anomalyco/fiend`) | Open-source *(verify repo license file)* | TypeScript / Three.js / Cloudflare / MCP | Live 3D asset workshop with constrained modeling tools and GLB export for agents. | **Interop** | Optional external 3D asset MCP target. |
| **Baku** (`anomalyco/baku`) | Open-source, **`GPL-3.0-or-later`** | **Rust** headless Blender daemon + Psychoscript JS + CLI + MCP | Agent-controlled 3D scene manipulation with atomic rollbacks via Psychoscript instead of Python. | **Interop** | Out-of-process CLI/MCP target only — never link `GPL-3.0-or-later` code into Sharbh. |

---

## 12. CI/CD, Build, Monorepo & Release Automation (Domain D)

| Tool | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Mergify** | **Proprietary** core (closed since 2022) | Cloud SaaS | Speculative parallel merge queues and batch bisection. | **Supersede** | Clean-room build speculative/sequential verification queues natively inside Sharbh's Refinery (`srx-vcs` + `srx-kernel`). |
| **`sccache`** (`mozilla/sccache`) | **Apache-2.0** | **Rust** (`RUSTC_WRAPPER` + daemon) | Shares compiled crate/C/C++ artifacts across parallel worktrees (`SCCACHE_BASEDIRS`). **Trap:** fails on Cargo's default `CARGO_INCREMENTAL=1` unless `CARGO_INCREMENTAL=0` or `SCCACHE_ALLOW_INCREMENTAL=cache` is set. | **Interop** | Default external `RUSTC_WRAPPER` invoked by `srx-verify` and Refinery. |
| **`cargo-nextest`** (`nextest-rs/nextest`) | **MIT OR Apache-2.0** | **Rust** Cargo subcommand | Process-per-test isolated runner, retries, timeouts, **JUnit XML**, `archive` (doctests still need `cargo test --doc`). | **Interop** | Default external parallel test runner in Tier 0/1 lanes and Refinery. |
| **Buck2** (`meta/buck2`) | **MIT OR Apache-2.0** | **Rust** + `starlark-rust` | Hermetic monorepo builds with **REAPI** + **BwoB** cutting local disk I/O across parallel worktrees. | **Interop** | Out-of-process build daemon bridge for polyglot/REAPI workspaces. |
| **Bazel** (`bazelbuild/bazel`) | **Apache-2.0** *(some installer/classpath items GPLv2+CE)* | Java (Skyframe) + Starlark | Hermetic action graphs and canonical REAPI/CAS/AC protocol across BuildBuddy/NativeLink/Buildbarn. | **Interop** | External CLI/REAPI bridge for existing Bazel repos without JVM overhead in core. |
| **Dagger** (`dagger/dagger`) | **Apache-2.0** | Go engine (BuildKit) + GraphQL + Rust SDK | Programmable container DAG CI with content-addressed caching. | **Interop** | Optional opaque leaf DAG node via CLI (requires container runtime). |
| **Nx + `nx-mcp`** | **MIT** *(Nx Cloud optional SaaS)* | TS + Rust core | Affected-only DAG execution, local/self-hosted HTTP cache, `nx-mcp`. | **Interop** | Opaque external CLI/MCP for JS/TS and hybrid Cargo workspaces. |
| **Turborepo** | **MIT** *(Vercel Remote Cache optional SaaS)* | Rust core | Content-addressed JS/TS monorepo task cache. | **Interop** | Opaque external CLI for JS/TS monorepos. |
| **Buildkite** | SaaS **Proprietary**; `agent` & `buildkite-mcp-server` **MIT** | SaaS + Go binaries | Token-bounded CI failure inspection (`get_build_failure_summary`, log search). | **Interop** | Optional external MCP CI integration. |
| **Dependabot (`dependabot-core`)** | Core **MIT**; hosted GitHub **Proprietary** | Ruby (container per ecosystem) | Dependency/security update PR generation across 30+ ecosystems. | **Interop** | Optional containerized CLI / GitHub PR sync only. |
| **Strobe** (`anomalyco/strobe`) | Open-source, **MIT** | CLI + MCP | Performance referee comparing old vs new implementations across web/Electron/native processes with statistical confidence intervals. | **Interop** | Optional external CLI/MCP benchmark verifier inside `srx-verify`. |
| **SST** (`anomalyco/sst`) | Open-source, **MIT** | TypeScript / Go | Full-stack cloud infrastructure-as-code deployment framework. | **Interop** | Optional external IaC CLI target for cloud deployments. |
| **`dagger/container-use`** | **Apache-2.0** *(archived Dec 3, 2026)* | Go | Legacy worktree-container wrapper. | **Disqualified** | Archived upstream Dec 3, 2026. |
| **Earthly** | **MPL-2.0** *(sunset Jul 16, 2025)* | Go | Legacy containerized build runner. | **Disqualified** | Sunset upstream Jul 16, 2025 and MPL-2.0 copyleft. |
| **Renovate** | **AGPL-3.0** | TypeScript | Automated dependency update bot. | **Disqualified** | AGPL-3.0 copyleft prevents core bundling. |
| **`bacon`** (`Canop/bacon`) | **AGPL-3.0** | Rust TUI | Continuous `cargo check` watcher. | **Disqualified** | AGPL-3.0 copyleft; replaced by native `cargo check --message-format=json` watcher. |

---

## 13. Voice-First Coding, Dictation & Accessibility (Domain E)

| Tool / Crate | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`AccessKit`** | **MIT OR Apache-2.0** | **Rust** (`accesskit`, `accesskit_macos` `NSAccessibility`, `accesskit_unix` `AT-SPI`/D-Bus) | Retained OS accessibility tree for custom GPU UIs (VoiceOver/Orca/OS voice). Requires coalesced 10–15 Hz `OSC 133`/`7501`-driven updates to avoid D-Bus saturation. | **Foundation** | Mandatory accessibility layer in Sharbh's GPU desktop client. |
| **Silero VAD** | **MIT** | ~1–2 MB ONNX (`ort` or `sherpa-onnx`, 1-thread CPU) | 32 ms frames, ~0.2–1 ms latency, ~10–15 MB RAM; always-on local dictation gate and barge-in trigger. | **Foundation** | Always-on CPU speech gate inside `srx-voice`. |
| **`sherpa-onnx`** | **Apache-2.0** *(verify `espeak-ng` GPL-3.0 linkage; no single CMake off switch)* | C++ ONNX Runtime + safe RAII Rust crate (`2.0.4`) | Streaming offline ASR + **Aho-Corasick hotword boosting** (`modified_beam_search`) for repo code identifiers + bundled VAD. | **Foundation** | Primary offline streaming ASR/hotword engine inside `srx-voice` (build STT/VAD-only without `espeak-ng`; audit prebuilt archive symbols). |
| **Parakeet TDT `0.6B` ONNX (`parakeet-rs`)** | Weights **`CC-BY-4.0`** (external download); crate **MIT OR Apache-2.0** | FastConformer + TDT ONNX (`ort` or `burn`) | ~2.16% LibriSpeech WER; INT8 ~1.5–2 GB RAM, throughput **~18–29x RT** (faster-than-real-time; inverse of `RTF < 1.0`) on CPU and ~128x RT on CUDA. | **Foundation** | Default downloadable local ASR model with `CC-BY-4.0` attribution outside source license. |
| **`whisper-rs` / `whisper.cpp`** | `whisper.cpp`/weights **MIT**; `whisper-rs` **`Unlicense`** | C/C++ GGML + Rust FFI (Metal/CoreML/CUDA/Vulkan) | Multilingual offline ASR (`large-v3-turbo` Q5_K_M ~620 MB); `initial_prompt` / GBNF biasing. | **Foundation** | Optional fallback local ASR backend inside `srx-voice`. |
| **Kokoro-82M TTS** | Weights **Apache-2.0** *(default G2P uses `espeak-ng` **GPL-3.0-or-later**)* | 82M ONNX (`kokoro-rs`/`sherpa-onnx`) | Local neural TTS (`<2 GB` VRAM). | **Foundation** | Use Apache-2.0 weights with permissive dictionary/rule G2P only (never link GPL-3.0 `espeak-ng`). |
| **Hex** (`anomalyco/hex`) | Open-source, **MIT** | **Rust** (macOS, Windows, Linux) | Local cross-platform voice dictation tool (invoked by OpenCode Desktop via `hex-client`). | **Supersede** | Embed equivalent local dictation workflow directly inside Sharbh's `srx-voice` sharing the host Resource Lease Broker (optional Hex HTTP interop). |
| **Pipecat** (Daily) | **BSD-2-Clause** | Python async pipeline | Out-of-band system control frames canceling TTS playback and stale LLM tasks on barge-in. | **Supersede** | Implement out-of-band barge-in cancellation frames natively in Rust `tokio` channels without Python (gated by voice control classes). |
| **Wispr Flow / Talon Voice / Superwhisper** | **Proprietary** SaaS / EULA | Closed desktop apps (Talon X11-only on Linux) | Context-aware dictation (Wispr/Superwhisper); deterministic `.talon` voice grammars (Talon). | **Supersede** | Clean-room reverse-engineer context-aware dictation and declarative Wayland/macOS voice grammars natively in pure Rust with transcript preview and destructive-action gates (zero proprietary code). |
| **LiveKit Agents** | Core **Apache-2.0**; **turn-detection weights restricted** (LiveKit Model License: LiveKit Agents framework only) | Python/Node SDK + SFU | Full-duplex WebRTC voice pipeline with semantic turn detection. | **Interop** | Optional remote multi-device WebRTC voice session only; never run restricted turn-detection weights outside LiveKit Agents. |
| **Piper TTS (`piper1-gpl`)** | **`GPL-3.0-or-later`** (`espeak-ng` GPL-3.0; individual voice models carry dataset-dependent licenses; legacy MIT `rhasspy/piper` archived) | C++/Python ONNX | CPU edge TTS. | **Disqualified** | GPL-3.0-or-later copyleft incompatible with core embedding (superseded by Apache-2.0 Kokoro + permissive G2P). |

---

## 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)

| Tool / Crate | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`proptest` / `cargo-fuzz`** | **MIT OR Apache-2.0** | **Rust** (`proptest 1.12.0`; LLVM `libFuzzer`) | Property shrinking (`proptest`); ASan/TSan fuzzing (`cargo-fuzz`). | **Foundation** | Standard verification dev-dependencies for Sharbh state machines and OSC/wire parsers. |
| **`bolero` / `turmoil`** | **MIT** | **Rust** (`bolero 0.13.x`) | Unified fuzz/property/check harness (`bolero`); single-threaded Tokio network/FS fault-injection DST (`turmoil`, skips UDS by default). | **Foundation** | Standard DST and fuzzing harness inside `srx-verify` (keep optional `bolero-kani` external). |
| **Tear (`tear-pbt`)** (`anomalyco/tear`) | Open-source, **MIT** | **Rust** | Deterministic simulation and model-based property testing (used to verify `opencode-ai` SSE/provider streams). | **Foundation** | Companion DST/model-based verification crate alongside `turmoil`/`proptest`/`bolero`. |
| **Z3 SMT Solver (`z3` / `z3-sys`)** | **MIT** | C++ `libz3` + Rust FFI (`z3 0.25.x`, `z3-sys 0.14.x`) | SMT solver verifying `Cedar` authorization policies, invariants, and constraints. **Build trap:** feature renamed from `bundled` to **`vendored`** (`z3-src` CMake); `gh-release` downloads prebuilt binaries from GitHub (breaks offline builds). | **Foundation** | Optional feature-gated crate preferring system `libz3` (never enable `gh-release` in offline profiles). |
| **`harper-core`** (`automattic/harper`) | **Apache-2.0** | **Rust** | Pure-Rust grammar, POS tagging, and custom lint rule engine with Markdown code-span isolation. | **Foundation** | Powers `srx-lint` inside `srx-verify` Tier 0 and `srx-editor` with zero bundled ASD dictionary files (see [harper-core](./harper-core/README.md)). |
| **ASD-STE100 Linters (`Vale` / `ste_checker` / `HyperSTE`)** | `ASD-STE100 Issue 9` copyrighted by ASD; `Vale` **MIT**; `ste_checker` **`BlueOak-1.0.0`**; `HyperSTE` **Proprietary** | Go (`Vale`), Rust (`ste_checker`), closed (`HyperSTE`) | Controlled technical English rules (20/25-word limits, active voice, simple tenses, controlled glossaries). | **Supersede** | Build first-party pure-Rust `srx-lint` over `Apache-2.0` `harper-core` + `.srx/ste-glossary.toml` + optional local user-supplied ASD dictionary; zero copyrighted dictionary bundled (see [asd-ste100-linters](./asd-ste100-linters/README.md)). |
| **`Miri`** (`rust-lang/miri`) | **MIT OR Apache-2.0** | Rust nightly MIR interpreter (`rustup` component) | Detects UB, out-of-bounds, uninit reads, data races, and Stacked/Tree Borrows aliasing bugs in `unsafe` Rust leaf crates. | **Interop** | External CLI invoked via `cargo +nightly miri` in Tier 1 verification over `srx-sandbox-sys` and `unsafe` leaf crates. |
| **Lean 4 (+ Pantograph / LeanDojo-v2)** | Lean 4 & Pantograph **Apache-2.0**; LeanDojo-v2 **MIT** | Lean 4 + small C++ TCB kernel; LSP/REPL | Dependent-type proofs checked by small kernel rejecting hallucinated LLM proof steps; Pantograph exposes proof-state trees. | **Interop** | Out-of-process Tier 2 LSP/REPL oracle inside `srx-verify`. |
| **Verus** (`verus-lang/verus`) | **MIT** *(Z3 MIT; logos `CC-BY-4.0`)* | Rust (`rustc` fork driver) + Z3 | In-place deductive verification of safe/`unsafe` Rust (`requires`/`ensures`, ghost code). `async`/`Pin` unsupported; `dyn Trait` partial support; requires isolated pinned `rust-toolchain.toml`. | **Interop** | External Tier 2 CLI verifier for critical synchronous Rust leaf modules. |
| **Kani** (`model-checking/kani`) | Kani **MIT OR Apache-2.0** *(backend **CBMC = BSD-4-Clause**)* | Rust MIR driver + CBMC | Bit-precise bounded model checking (`cargo kani`) over symbolic inputs. | **Interop** | User-installed out-of-process CLI only; never distribute `BSD-4-Clause` CBMC inside Sharbh release artifacts. |
| **Dafny** (`dafny-lang/dafny`) | **MIT** *(Boogie/Z3 MIT)* | C#/.NET -> Boogie -> Z3 -> Rust (`-t:rs`) | Verification-aware language compiling specs to Rust (`dafny_runtime`). | **Interop** | Optional external spec-to-Rust compiler avoiding mandatory .NET runtime. |
| **Meta Infer** (`meta/infer`) | **MIT** | OCaml/OPAM (Pulse; experimental Charon Rust frontend v1.3.0) | Compositional separation-logic analysis for C/C++/Java/ObjC. | **Interop** | Optional external CLI for companion C/C++/Java/ObjC codebases. |
| **Creusot / Rocq (ex-Coq)** | **`LGPL-2.1`** *(Creusot's Why3 = LGPL-2.1)* | Rust + OCaml/Why3; OCaml (Rocq 9.x) | Deductive verification / interactive theorem proving. | **Disqualified** | LGPL-2.1 copyleft fails permissive allowlist (covered by MIT Verus and Apache-2.0 Lean 4). |
| **CBMC** (`diffblue/cbmc`) | **`BSD-4-Clause`** (advertising clause) | C++ (CPROVER) | Direct C/C++ bounded model checking. | **Disqualified** | BSD-4-Clause advertising clause fails strict allowlist (external only via user-installed Kani). |
| **CodeQL** (`github/codeql`) | Queries **MIT**; **CLI/engine Proprietary** | QL + closed engine | Free automated CI/CD applies only to OSI-approved OSS repos hosted on GitHub.com (commercial/private repos require GitHub Advanced Security). | **Disqualified** | Restricted license blocks unrestricted private local scans. |

---

## 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)

| Tool / Crate | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`llguidance`** (`guidance-ai/llguidance`) | **MIT** *(incl. `derivre`)* | **Rust** core (C/C++/Py FFI) | Earley CFG + derivative regex lexer computing token masks in ~50 us CPU for 128k vocab; used in `llama.cpp`, vLLM, SGLang. | **Foundation** | Default pure-Rust grammar-constrained decoder inside `srx-llm`. |
| **`fastembed-rs`** | **Apache-2.0** (`v4.0+`; `v3.x` **MIT**) | **Rust** | Python-free local dense/sparse embeddings and cross-encoder reranking. | **Foundation** | Linked inside `srx-index` via shared `srx-onnx`. |
| **`ort`** | **MIT OR Apache-2.0** | **Rust** (`2.0.0-rc.12+` supporting ORT `1.17–1.31` via `api-*` flags) | ONNX Runtime bindings (CPU/CUDA/TensorRT/CoreML) for embeddings, routing classifiers, and VAD. | **Foundation** | Pinned once inside `srx-onnx` shared by `srx-index`, `srx-llm`, and `srx-voice`. |
| **`llama-swap`** (`mostlygeek/llama-swap`) | **MIT** | Go standalone binary | OpenAI/Anthropic reverse proxy starting/evicting local `llama-server`/vLLM/`whisper.cpp` via TTL, queues, and swap matrices. | **Supersede** | Build host-wide GPU/VRAM/RSS/codec eviction and swap-matrix policies natively inside `srx-kernel`'s Resource Lease Broker. |
| **Jan** (`janhq/jan`) | **Apache-2.0** *(relicensed from AGPLv3 May 2025)* | Rust/Tauri + TS + `llama.cpp` | Local GGUF download manager, hardware/engine auto-updates, `llama.cpp` tuning. | **Supersede** | Build local GGUF download, integrity verification, and process lifecycle natively inside `srx-llm` without Jan's desktop UI. |
| **Exo** (`exo-explore/exo`) | v1.0+ **Apache-2.0** *(older `ex-exo` GPL-3.0)* | Python + Rust + Swift + Apple MLX | P2P LAN discovery & pipeline/tensor sharding across Apple Silicon Macs (RDMA over Thunderbolt; Linux CUDA experimental). | **Interop** | Optional Apple Silicon LAN backend behind a circuit-broken `LlmTransport` with explicit failover tier warning. |
| **Unsloth** (`unslothai/unsloth`) | Core (`unsloth/*`, `tests/*`, `scripts/*`) **Apache-2.0**; **Studio/UI/`unsloth_cli` `AGPL-3.0`** | Python / PyTorch / Triton / CUDA | Low-VRAM LoRA/QLoRA/SFT/GRPO trace-to-adapter fine-tuning & GGUF export. | **Interop** | Offline external Python subprocess invoking **Apache-2.0 core entrypoint allowlist only** — block Studio/UI/`unsloth_cli` at startup. |
| **Axolotl** | **Apache-2.0** | Python / PyTorch / YAML | Declarative SFT/DPO/KTO/ORPO/GRPO trainer ingesting sanitized JSONL traces. | **Interop** | Optional offline Linux GPU post-training worker. |
| **TRL** | **Apache-2.0** | Python / PyTorch | Transformer Reinforcement Learning trainer for SFT/DPO/GRPO. | **Interop** | Optional offline Linux GPU post-training worker. |
| **Llamafile** (`Mozilla-Ocho/llamafile`) | **Apache-2.0** (`llama.cpp`/`whisper.cpp` deltas **MIT**) | C/C++ / Cosmopolitan APE | Bundles engine + GGUF into one portable executable. | **Interop** | Optional export target for packaging fine-tuned models. |
| **`xgrammar`** (`mlc-ai/xgrammar`) | **Apache-2.0** | C++ (Py/JS/Swift FFI) | Cached pushdown CFG/JSON masking inside vLLM/SGLang. | **Interop** | Consumed indirectly when targeting vLLM/SGLang servers. |
| **GPT4All** | **MIT** *(slowed since Feb 2025)* | C++/Qt | LocalDocs desktop app. | **Disqualified** | Slowed Qt desktop app superseded by `llama.cpp`/`mistral.rs` + `fastembed-rs`. |
| **`outlines` (`outlines-core`)** | **Apache-2.0** | Python + Rust | Upfront FSM compilation before first token. | **Disqualified** | Superseded by lazy-compiling pure-Rust `llguidance`. |

---

## 16. Collaboration, Native VCS/Git 3.0, Indexing, Protocols & CNCF/Kubernetes

### 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols

| Surface / Protocol | Access & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`iroh`** (`n0-computer/iroh`) | **MIT OR Apache-2.0** | **Rust** | QUIC P2P transport, NAT traversal, content-addressed blobs, `iroh-webrtc-transport`. Needs self-hosted `iroh-relay` when symmetric NAT blocks hole-punching. | **Foundation** | Primary P2P transport for `srx-collab`, blind offline mailboxes, and desktop-mobile pairing. |
| **OpenTunnel** (`anomalyco/opentunnel`) | **`MIT`** | **Rust** (`opentunnel`, `opentunnel-server`) + TypeScript (`@opentunnel/client`) | Blind-TLS SNI relay (`<route>.<id>.opentunnel.xyz`), local TLS termination, wildcard anti-enumeration, WebSocket bridge. | **Supersede** | Clean-room pure-Rust blind-TLS port-443 fallback inside `srx-collab` paired with `iroh` QUIC P2P, OS-keyring keys, and zero CT-log leaks (see [opentunnel](./opentunnel/README.md)). |
| **`webrtc-rs`** | **MIT OR Apache-2.0** | **Rust** | Async WebRTC data channels without C++ `libwebrtc` build deps (lacks AEC/NS audio DSP and hardware video codecs). | **Foundation** | Data-channel foundation inside `srx-collab`; offload multi-party A/V media/codecs to optional `livekit-webrtc`. |
| **`livekit-webrtc`** | **Apache-2.0** | **Rust** bindings + static `libwebrtc` | SFU client SDK (simulcast, FlexFEC, multi-party video/screen share). `webrtc-sys-build` downloads 40–100+ MB static `libwebrtc` (breaks offline builds unless `LK_CUSTOM_WEBRTC` is set) and bundles BoringSSL (collides with `openssl-sys`). | **Foundation** | Default-off Cargo feature (`collab-livekit`) in `srx-collab` only; force `rustls` workspace-wide via CI `cargo tree` gate. |
| **LiveKit SFU Server** | **Apache-2.0** | Go binary | Multi-party WebRTC Selective Forwarding Unit server. | **Interop** | Out-of-process self-hosted or remote SFU binary for multi-party A/V rooms. |
| **`loro` / `automerge` / `yrs`** | `loro` **MIT OR Apache-2.0**; `automerge`/`yrs` **MIT** | **Rust** | CRDT engines for multiplayer buffers, chat, threads, and undo/time-travel (`iroh-automerge` is an example repo, not a crates.io crate). | **Foundation** | Select **one** engine via ADR before freezing `DeltaDB` provenance and collaboration sync schemas. |
| **Radicle (`radicle-cob`)** | **`MIT OR Apache-2.0`** | **Rust** | Signed CRDT Collaborative Objects (`COBs`) storing issues, patches, and discussions inside Git DAGs without central SaaS. | **Foundation** | Wrap behind `CobStore` or adapt on `loro` for zero-SaaS Git-native collaboration (see [radicle](./radicle/README.md)). |
| **`rqbit` (`librqbit`) / `mtorrent`** | **`Apache-2.0`** | **Rust** | Zero-`unsafe` async BitTorrent core (`librqbit`) and `BEP 52` BitTorrent v2 `SHA-256` Merkle-tree engine (`mtorrent`). | **Foundation** | Wrap behind `BlobSwarm` for `<2 KB` Git pointer swarming with strict `BEP 27` `private=1` lock (see [rqbit-mtorrent](./rqbit-mtorrent/README.md)). |
| **`git-bug`** (`git-bug/git-bug`) | **`GPL-3.0`** | Go | Distributed offline-first bug tracker embedded in Git refs across CLI, TUI, and web UI. | **Supersede** | Clean-room pure-Rust issues, epics, sprints, and Kanban boards in `refs/sharbh/issues/*` (see [git-bug](./git-bug/README.md)). |
| **`git-appraise`** (`google/git-appraise`) | **`Apache-2.0`** | Go | Distributed code review metadata stored inside Git notes (`refs/notes/devtools/*`). | **Supersede** | Pure-Rust `ChangeId`-anchored review threads in `refs/sharbh/reviews/*` across all 5 surfaces (see [git-appraise](./git-appraise/README.md)). |
| **Git 3.0 CLI & Spec** (`BreakingChanges.adoc`) | Spec public; `git` CLI **`GPL-2.0`** | C + Rust build components | SHA-256 default (64-char OID), `reftable` refs, `main` default, `safe.bareRepository=explicit`, legacy `grafts`/`git-pack-redundant` removed. SHA-1 and SHA-256 repos cannot push/pull directly. | **Interop** | Out-of-process `git` CLI is write authority (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path); initialize new repos as SHA-1 unless opted in. |
| **Jujutsu (`jj` / `jj-lib`)** | **Apache-2.0** (`jj-lib` `=0.48.x`, unstable API) | **Rust** | Git-compatible DVCS, working-copy-as-commit, structured conflicts, op-log + undo, format-independent `ChangeId`. | **Interop** | Out-of-process `jj` CLI is stable boundary (`jj-lib` pinned exact `=0.48.x` only if profiled). |
| **Tree-sitter** | **MIT** (`0.25–0.27.x`; audit each C grammar license) | C core (`build.rs`) + **Rust** bindings | Incremental CST parsing, queries, highlighting, AST chunking. | **Foundation** | Core syntactic parsing inside `srx-editor` and `srx-index`. |
| **SCIP** | **Apache-2.0** (indep. gov. Mar 2026) | Protobuf symbol graph | Cross-file symbol graph (~8x smaller than LSIF); pair with LSP for unsaved edits. | **Foundation** | Default cross-file symbol graph format inside `srx-index`. |
| **LSIF / `stack-graphs`** | Archived upstream | Legacy formats | Superseded symbol-indexing protocols. | **Disqualified** | Archived upstream and superseded by `SCIP`. |
| **Local Hybrid BM25 + Vector + RRF (`k=60`)** | **MIT / Apache-2.0** | SQLite FTS5 (or `tantivy 0.27.x`) + `sqlite-vec` / `fastembed-rs` | Exact identifier BM25 + dense semantic KNN fused by reciprocal rank. | **Foundation** | Default FTS5 inside `srx-index` (ADR vs `tantivy` `mmap` `SIGBUS` isolation); re-evaluate `sqlite-vec` past `0.1.10-alpha`. |
| **Zoekt** | **Apache-2.0** | Go daemon | Trigram regex search across large multi-repo mirrors. | **Interop** | Optional external daemon for very large multi-repo enterprise mirrors. |
| **LSP & DAP** | Open specs (**MIT** / `CC-BY`) | JSON-RPC stdio/pipe | Compiler-accurate intelligence (LSP) and debugging (DAP). 400 MB–2 GB RAM per LSP; bind per worktree with LRU eviction. | **Foundation** | Primary code-intelligence and debugger protocols managed by `srx-index`. |
| **MCP** (AAIF) | **Apache-2.0** | JSON-RPC stdio / Streamable HTTP | Tool/resource/prompt bus connecting agents inward. | **Foundation** | Default tool protocol with progressive schema disclosure (~50–100 token stubs). |
| **ACP** (Zed/JetBrains) | **Apache-2.0** | JSON-RPC 2.0 stdio/WS (v1 stable, v2 draft) | Connects agents outward to ADE UIs, diffs, and approvals. | **Foundation** | Standard ADE-to-agent contract (also powers optional BYO-subscription CLI escape hatches). |
| **A2A** (Linux Foundation) | **Apache-2.0** | HTTP/gRPC/SSE Agent Cards | Cross-org remote agent delegation. | **Interop** | Optional remote delegation protocol (not used for same-machine subagents). |
| **OSC 7501 / 7577 / 133** | Open terminal escape specs (7501 Oct 2026) | Terminal escape sequences | PTY-native agent status (`idle`/`working`/`blocked`/`done`/`error`), resume hooks, shell prompt marks. Cap parser at 4,096 bytes + fuzz test. | **Foundation** | Default PTY metadata protocol inside `srx-pty`. |
| **WASM / WASI Component Model (0.2 & 0.3)** | `wasmtime` **Apache-2.0 WITH LLVM-exception** | `wasmtime 48.0.x` LTS + `srx-wit` | Capability-sandboxed polyglot plugins; WASI 0.3 adds async `stream<T>`/`future<T>`. Pin LTS against monthly churn (`47`–`51`) and Cranelift CVEs. | **Foundation** | Default local plugin runtime inside `srx-wasm` with `fuel` and linear-memory caps. |
| **GitButler** | Source-available **`FSL-1.1-MIT`** | Rust / Tauri / Svelte | Virtual branch lanes inside one working directory. | **Supersede** | Clean-room reverse-engineer virtual branch lane UX natively atop `git`/`jj` CLI in `srx-vcs` (zero FSL-1.1-MIT source copied). |
| **Graphite** | **Proprietary** (Cursor acq.) | Cloud SaaS + CLI | Stacked branch and PR queue management. | **Supersede** | Clean-room reverse-engineer stacked branch workflows natively atop `jj` `ChangeId` and Refinery (zero proprietary lock-in). |
| **Nightmail** (`anomalyco/nightmail`) | Open-source, **MIT** | TypeScript | Email client project. | **Disqualified** | Outside ADE developer-workflow scope. |

### 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum

| Project / Crate | CNCF / LF / OpenSSF Status & License | Language / Stack | Core USPs / Unique Mechanisms | Verdict | Justification |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`cedar-policy` (Cedar)** | CNCF Sandbox (Oct 2025), **Apache-2.0** | **Rust** (policy language + evaluator) | Formally analyzable authorization (`forbid`-overrides-`permit`, Z3-verifiable) replacing ad-hoc approval enums. | **Foundation** | Linked in `srxd` (zero network/daemon overhead) for unified local and cluster policy evaluation. |
| **`agentgateway`** | Linux Foundation / AAIF, **Apache-2.0** | Standalone **Rust** proxy binary (NOT on `crates.io`) | Data-plane proxy for MCP and A2A traffic with PII masking, RBAC tool authz, and OTel emission (also embedded inside `kgateway` v2.1+). | **Interop** | Out-of-process Rust proxy sidecar for external/remote HTTP MCP & A2A egress (single `AgentPolicyGate` hop; never double-proxy with `rmcp`). |
| **`kube-rs`** | CNCF Sandbox, **Apache-2.0** | **Rust** (Tokio client + controller runtime) | Async Kubernetes client and CRD controller runtime. | **Foundation** | Compiled exclusively inside lazy `srx-cluster` binary (zero K8s deps in default `srxd`). |
| **`async-nats`** | CNCF Graduated, **Apache-2.0** | **Rust** client | JetStream, KV, and Object Store client scaling event bus to multi-node clusters. | **Foundation** | Compiled exclusively inside `srx-cluster` behind `ClusterEventBus` (separate from `LocalIpcTransport`). |
| **`nats-server`** | CNCF Graduated, **Apache-2.0** | Go server binary | Distributed messaging and JetStream server. | **Interop** | External team/cluster server only (not required on solo laptops). |
| **`sigstore` (`sigstore-rs`)** | **OpenSSF** (Linux Foundation), **mixed permissive** (`Apache-2.0`, `BSD-3-Clause` for `sigstore-sign`, `MIT`) | **Rust** pre-1.0 verification crates | Keyless/offline bundle verification and SLSA/in-toto attestations for `SKILL.md`, WASI plugins, and Factory artifacts. | **Foundation** | Feature-gated offline bundle verifier (online Fulcio/Rekor/TUF opt-in only outside `Airgap-Local`). |
| **`cosign`** | **OpenSSF** (Linux Foundation), **Apache-2.0** | Go CLI | OCI/artifact signing and attestation CLI. | **Interop** | Optional out-of-process signing/verification CLI for cluster CI pipelines. |
| **`Agent Substrate`** | CNCF Sandbox, **Apache-2.0** (Google / gVisor) | Cluster runtime (gVisor / microVMs) | High-density agent sandboxing suspending idle agents to storage and resuming in `<500 ms`. | **Interop** | Optional K8s-scale `SandboxProvider` target (`supports_suspend_resume = true`). |
| **`kagent`** | CNCF Sandbox, **Apache-2.0** | Go / Kubernetes CRDs | GitOps AgentOps CRDs for agents, prompts, and tools. | **Interop** | One-way export target compiled from `.srx/` + Git (never bidirectional authority). |
| **`kgateway`** | CNCF Sandbox, **Apache-2.0** | Envoy + Gateway API (embeds `agentgateway` v2.1+) | Cluster-boundary LLM/MCP routing, RBAC, and egress control. | **Interop** | Optional cluster-boundary proxy (marks `srx.policy_applied=true` to prevent double masking/counting). |
| **`wasmCloud`** | CNCF Incubating (Nov 2024), **Apache-2.0** | **Rust** (`wasmtime`) + NATS `wRPC` lattice | Distributed WASI 0.2/0.3 component mesh across edge and clusters. | **Interop** | Optional burst target for `async-distributable` `srx-wit` components gated on patched `wasmtime` CVE floor. |
| **`containerd` / `BuildKit` / `Kata Containers` / `gVisor`** | CNCF Graduated / **Apache-2.0** | Go / Rust / C | Standard OCI execution, DAG caching, hardware-VM (`Kata`), and user-space kernel (`gVisor`) sandboxes. | **Interop** | Standard OCI/sandbox runtime layer for Linux container and cluster backends. |
| **`Argo Workflows` / `Tekton`** | CNCF Graduated, **Apache-2.0** | Go / Kubernetes CRDs | K8s-native DAG engines bursting overnight Software Factory, Digital Twin, and fuzzing suites. | **Interop** | Optional `WorkflowRunner` burst targets via `srx-cluster` (dedicated `srx-oracle` namespace/bucket). |
| **`SPIFFE / SPIRE`** | CNCF Graduated, **Apache-2.0** | Go / standard specs | Cryptographic workload identity (short-lived SVIDs) paired with scope-attenuated delegation tokens. | **Interop** | Optional cluster workload identity at `srx-cluster` edge. |
| **`OPA`** | CNCF Graduated, **Apache-2.0** | Go / Rego | Enterprise policy engine composed with Cedar via monotonic deny-wins (`cedar_allow AND !cedar_forbid AND opa_allow`). | **Interop** | Optional enterprise cluster policy overlay with signed local bundle cache and fail-closed offline mode. |
| **`k3s` / `kind` / `Cilium` / `Tetragon` / `Prometheus`** | CNCF / **Apache-2.0** | Go / eBPF / metrics | Local/cluster K8s (`k3s`/`kind`), eBPF egress/runtime policy (`Cilium`/`Tetragon`), metrics scraping (`Prometheus`). | **Interop** | Optional local-cluster dev testing and production eBPF security/metrics plane. |
| **OpenAuth** (`anomalyco/openauth`) | Open-source, **MIT** | TypeScript / Hono | Self-hosted standards-based OAuth/OIDC provider. | **Interop** | Optional external self-hosted SSO provider for team/cluster deployments. |
| **Wrath** (`anomalyco/wrath`) | Open-source, **Apache-2.0** | **Rust** (`wrathd` daemon + CLI + `wrath-mcp`) | Plugin-based local automation hub exposing plugins over CLI and MCP. | **Supersede** | Study local Rust plugin-hub + MCP daemon layout (smart-home domain excluded). |

---

## 17. Permissive Rust Crate Audit & Non-Cargo License Appendix

### 17.1 Verified Permissive Rust Crates

**Workspace Rust Target:** Rust Edition `2024`, Cargo resolver `3`, latest stable **`1.100.x`**, rolling MSRV **`1.92.0+`** (comfortably above upstream crate floors `rmcp 3.15.x` `1.88.0`, `opencode-ai` `1.88.0`, `opencode-pty` `1.90.0`, and `alacritty_terminal` `1.85.0`).

| Crate | Exact License | Verified 2026 Line | Target Binary | Audit Notes & Traps |
| :--- | :--- | :--- | :--- | :--- |
| `alacritty_terminal` / `vte` | `Apache-2.0` / `Apache-2.0 OR MIT` | `0.26.x` / `0.15.x` | `srx-pty` / `srx-ui` | MSRV `1.85.0`; never hold `FairMutex<Term>` across Tokio `.await`. |
| `portable-pty` | `MIT` | `0.9.0` | `srx-pty` | Slow monorepo merge cadence; vendor fallback if custom termios/fd flags needed. |
| `ratatui` | `MIT` | `0.30.x` | SSH/CLI TUI client | Modular (`ratatui-core`/`widgets`/`crossterm`); no GPU rendering. |
| `gpui` (`zed-industries/gpui`) | `Apache-2.0` | `0.2.x–0.3.x` | GPU desktop client (ADR) | Lacks built-in editor/table/a11y widgets; pulls `parley`/`swash`/`naga`/`objc2`/`xkbcommon`; Linux needs Vulkan ICD (`lavapipe` VM fallback). |
| `rune` (`anomalyco/rune`) | `MIT` | Git `rev`-pinned (pre-1.0) | GPU desktop client (ADR) | Native Metal + `wgpu` + `cpu-boot`, `a11y-tree`, `virtual-list`, `rune-taffy`, `rune-drive`; 25–60 min fat-LTO builds and API churn. |
| `iced` / `wgpu` | `MIT` / `MIT OR Apache-2.0` | `iced 0.14.x` (`wgpu 27.x`); standalone `wgpu 31.x` | Alt GPU UI (ADR) | Version skew between `iced_wgpu 0.14` (`wgpu 27`) and standalone `wgpu 31`. |
| `taffy` | `MIT` | Active 2026 | `srx-ui` | Flexbox/Grid/Block layout engine (used by `floem`, `OpenPencil`, and `rune-taffy`). |
| `ropey` | `MIT` | `1.6.x` stable / `2.0.0-beta.1` | `srx-editor` | `1.6.x` = `char` indices (`tree-sitter` = bytes, LSP = UTF-16); `2.0.0-beta.1` = byte indices. Wrap in typed `ByteOffset`/`CharOffset`/`Utf16UnitOffset`. |
| `tree-sitter` | `MIT` | `0.25–0.27.x` | `srx-editor`, `srx-index` | Audit every `tree-sitter-*` C grammar license separately. |
| `ast-grep-core` | `MIT` | `0.51.x` | `srx-verify` | Link library crate directly (separate from CLI `ast-grep`). |
| `gix` | `MIT OR Apache-2.0` | `0.80.x` | `srx-vcs` (read path) | Ships `gix-transport` and `gix-reftable`, but lacks full high-level porcelain/protocol and `reftable`/LFS/submodule/sparse-checkout write parity; `git` CLI owns writes. |
| `jj-lib` | `Apache-2.0` | Pin exact `=0.48.x` | `srx-vcs` (optional) | Unstable API; `jj` CLI (`Interop`) is primary stable boundary (optional Cargo linkage distinct from CLI verdict). |
| `tokio` | `MIT` | `1.54.x` (`1.54.2`) | All binaries | Isolate blocking CPU/IO on dedicated thread pools. |
| `rustls` | `Apache-2.0 OR ISC OR MIT` | `0.23.x` | Workspace-wide TLS | Default `ring` crypto provider (optional `aws-lc-rs` audited in Section 17.2); CI `cargo tree` blocks `openssl-sys`. |
| `wasmtime` | `Apache-2.0 WITH LLVM-exception` | **`48.0.x` LTS** (latest `51.x`) | `srx-wasm` | Monthly majors + late-2026 Cranelift CVEs require LTS patch SLA, `fuel`, and linear-memory caps. |
| `rmcp` | `Apache-2.0` | `3.15.x` (**MSRV `1.88.0`**) | `srx-agent` (`srx-mcp`) | Wire-protocol codec wrapped behind internal trait to isolate `3.x` churn. |
| `genai` | `MIT OR Apache-2.0` | Active 2026 | `srx-llm` only | Candidate single `LlmTransport` backend (ADR vs `opencode-ai` and `Goose` `oi-kit`); no `async-openai`. |
| `opencode-ai` (`packages/ai-rs`) | `MIT` | Edition 2024 (**MSRV `1.88.0`**) | `srx-llm` only | Candidate single `LlmTransport` backend (`#![deny(unsafe_code)]`, 38 providers, `rustls`, `tear-pbt`). |
| `oi-kit` (`aaif-goose/goose`) | `Apache-2.0` | Active 2026 | `srx-agent` (ADR) | Candidate single `AgentRuntime` crate; evaluate against native loop + `genai`/`opencode-ai` to avoid triple LLM stacks. |
| `agtx` (`fynnfluegge/agtx`) | `Apache-2.0` | Active 2026 | `srx-agent` | SQLite Kanban schema, phase-handover logic, and MCP board interface (`tmux` replaced by `srx-pty`). |
| `psychoscript` (`anomalyco/psychoscript`) | `MIT` | Active 2026 | `srx-agent` (ADR) | Confined resumable JS runtime for sandboxed PTC / Code Mode alongside `WASI 0.3`. |
| `baml-bridge` / `baml-macros` | `Apache-2.0` | Active 2026 | `srx-agent` | Pre-warm `$BAML_HOME/bridges` via `ensure_library_cached()?` and set `BAML_BRIDGE_DISABLE_DOWNLOAD=1` for offline builds. |
| `rusqlite` | `MIT` | Active 2026 | Single-writer DB owners | Bundled SQLite includes FTS5; partition `srx-kernel.db`, `srx-audit.db`, `srx-index.db`, `srx-oracle.db`. |
| `tantivy` | `MIT` | `0.27.x` | `srx-index` (ADR) | Uses `unsafe mmap` (vulnerable to `SIGBUS` if deleted); default to FTS5 unless ADR proves need. |
| `sqlite-vec` | `MIT OR Apache-2.0` | `0.1.9` / `0.1.10-alpha` | `srx-index` | `0.1.10-alpha` warns of breaking storage-layout changes; keep index rebuildable. |
| `duckdb` | `MIT` | Active 2026 (`libduckdb-sys`) | `srx-index` | Actual crates.io name is `duckdb` (not `duckdb-rs`); isolate `bundled` feature behind flag (1–10 min C++ build; `httpfs`/OpenSSL collision). |
| `sqlx` | `MIT OR Apache-2.0` | Active 2026 (pin in `Cargo.lock`) | Workspace DB layer | Offline `.sqlx/` JSON query verification (`SQLX_OFFLINE=true`). |
| `diesel` / `sea-orm` | `MIT OR Apache-2.0` | Active 2026 (pin in `Cargo.lock`) | Workspace target ORMs | Supported target-project Rust ORM ecosystems. |
| `iroh` | `MIT OR Apache-2.0` | Active 2026 | `srx-collab` | QUIC P2P transport, NAT traversal, content-addressed blob transport. |
| `webrtc-rs` | `MIT OR Apache-2.0` | Active 2026 | `srx-collab` | Pure-Rust data channels; no AEC/NS DSP or HW video codecs. |
| `livekit-webrtc` | `Apache-2.0` | Active 2026 | `srx-collab` (`collab-livekit`) | Default-off feature; needs `LK_CUSTOM_WEBRTC` offline; forces `rustls` workspace-wide vs BoringSSL. |
| `loro` / `automerge` / `yrs` | `MIT OR Apache-2.0` (`loro`) / `MIT` (`automerge`, `yrs`) | Active 2026 | `srx-collab`, `srx-vcs` | Pick **one** CRDT engine via ADR before freezing provenance/sync schemas (`iroh-automerge` is example-only). |
| `llguidance` | `MIT` | Active 2026 | `srx-llm` | ~50 us per-step dynamic-schema token masking. |
| `fastembed-rs` | `Apache-2.0` (`v4+`; `v3.x` `MIT`) | `v4.x` | `srx-index` | Local dense/sparse embeddings and reranking without Python. |
| `ort` | `MIT OR Apache-2.0` | `2.0.0-rc.12+` | `srx-onnx` | Supports ORT `1.17–1.31` via `api-*` flags; pinned once across all workers. |
| `accesskit` | `MIT OR Apache-2.0` | `0.25.x` (`macos 0.27`, `unix 0.24`) | GPU desktop UI | Coalesce PTY/log tree diffs at 10–15 Hz via `OSC 133`/`7501`. |
| `sherpa-onnx` | `Apache-2.0` | `2.0.4` | `srx-voice` | No single `-DSHERPA_ONNX_ENABLE_ESPEAK=OFF` CMake switch; build STT/VAD-only and verify archive symbols for zero `GPL-3.0` `espeak-ng` linkage. |
| `whisper-rs` / `parakeet-rs` | `Unlicense` / `MIT OR Apache-2.0` | Active 2026 | `srx-voice` | `parakeet-rs` downloads `CC-BY-4.0` weights externally; `whisper-rs` wraps `whisper.cpp`/GGML. |
| `z3` / `z3-sys` | `MIT` | `0.25.x` / `0.14.x` | `srx-verify` | Use `vendored` (renamed from `bundled`) or system `libz3`; never enable `gh-release` offline. |
| `harper-core` | `Apache-2.0` | Active 2026 | `srx-verify` / `srx-editor` | Pure-Rust grammar/POS engine for `srx-lint`; zero copyrighted ASD dictionary files bundled. |
| `proptest` / `cargo-fuzz` | `MIT OR Apache-2.0` | `proptest 1.12.0` | Dev / `srx-verify` | Property shrinking and libFuzzer ASan/TSan fuzzing. |
| `bolero` / `turmoil` | `MIT` | `bolero 0.13.x` | Dev / `srx-verify` | Unified fuzz/check harness and single-threaded Tokio DST (`turmoil` skips UDS). |
| `tear` (`tear-pbt`) | `MIT` | Active 2026 | Dev / `srx-verify` | Deterministic simulation and model-based property testing. |
| `landlock` / `seccompiler` | `MIT OR Apache-2.0` / `Apache-2.0 OR BSD-3-Clause` | Active 2026 | `srx-sandbox-sys` | Isolate `unsafe pre_exec` trampoline into audited leaf crate. |
| `opentelemetry` / `tracing-opentelemetry` | `Apache-2.0` | `semconv 0.33.x` | `srx-telemetry` | Define custom `KeyValue` strings pinned to `semconv-genai-dev` (`0.33.x` stripped inline `gen_ai.*` constants). |
| `cedar-policy` | `Apache-2.0` | CNCF Sandbox (pin in `Cargo.lock`) | `srxd` | In-process policy engine (`forbid`-overrides-`permit`, Z3-analyzable). |
| `kube-rs` | `Apache-2.0` | CNCF Sandbox (pin in `Cargo.lock`) | `srx-cluster` | Never linked into default `srxd` (`cargo tree` gate). |
| `async-nats` | `Apache-2.0` | CNCF Graduated (pin in `Cargo.lock`) | `srx-cluster` | JetStream client behind `ClusterEventBus` (never in `srxd`). |
| `sigstore` (`sigstore-rs`) | Mixed permissive (`Apache-2.0`, `BSD-3-Clause` `sigstore-sign`, `MIT`) | Pre-1.0 (OpenSSF) | `srx-verify` / `srxd` | Offline bundle verifier; keyless Fulcio/Rekor/TUF opt-in only. |

### 17.2 Non-Cargo & Out-of-Process License Supply-Chain Gate
`cargo-deny` inspects `Cargo.lock` only. CI enforces three separate gates:
1. **`cargo-deny`** — enforces Cargo allowlist (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, `Apache-2.0 WITH LLVM-exception`).
2. **`cargo-about` + Non-Cargo SBOM** — generates Apache-2.0 `NOTICE` bundles and audits C/C++/Zig/prebuilt/downloaded artifacts: `tree-sitter-*` grammars, `sqlite-vec` C source, bundled SQLite C source (`libsqlite3-sys` via `rusqlite`), `ring` (default C/asm under `rustls`), `libduckdb-sys` (DuckDB C++), `whisper.cpp`/GGML C++, `baml-bridge` shared library (`$BAML_HOME/bridges`), optional `aws-lc-rs`, `libghostty-vt` (`simdutf`/Highway/Wuffs + Zig `0.17+`), `opentui` Zig core (if evaluated), `webrtc-sys-build` (`libwebrtc` + BoringSSL), `sherpa-onnx` (audit prebuilt TTS archives; upstream lacks single `-DSHERPA_ONNX_ENABLE_ESPEAK=OFF` CMake switch), `onnxruntime`, and `libz3`.
3. **External Runtime Binary & Weight Manifest Policy** — never bundle `GPL`, `LGPL`, `AGPL`, `MPL`, `EPL`, `ELv2`, `BSD-4-Clause`, `SUL-1.0`, `BlueOak-1.0.0`, EULA, or proprietary binaries inside Sharbh `MIT OR Apache-2.0` release archives (`git`, `bwrap`, `semgrep`, `shannon`, `cbmc`, `espeak-ng`, `codeql`, `atlas` default EULA binary, `unsloth` Studio/UI/`unsloth_cli`, `baku`, `theia-ide`, `coder`, `arize-phoenix`, `wrenai`, `penpot-mcp`, `livekit-server`, `jj`, `zoekt`, `firecracker`, `apple/containerization`, `llama-server`, `vvaharness`, `strix`, `lean`, `verus`, `kani`, `dafny`, `infer`, `sccache`, `cargo-nextest`, `buck2`, `bazel`, `dagger`, `dolt`, `dbt`, `cosign`, `nats-server`, `agentgateway`). Never bundle copyrighted ASD-STE100 dictionary files (user-supplied runtime path only). Discover user-installed tools via `srx doctor`. Track downloaded weights (`CC-BY-4.0` Parakeet, `Apache-2.0` Kokoro/Mellum, `MIT` Silero/GLM-5, restricted `LiveKit` turn-detection weights excluded from standalone Rust) in external attribution manifests.

---

## 18. Cross-Cutting Conflict Map & Threat Model

### 18.1 Cross-Cutting Architectural Tensions

| Tension | Root Cause | Hardened Full-Vision Resolution |
| :--- | :--- | :--- |
| **1. Sub-16 ms Editor vs. Persistent Daemon (`xi-editor` trap)** | Async RPC keystrokes drift cursors and stall 16 ms frames; uncoordinated disk writes split-brain `ropey` vs CRDT. | Run `srx-editor` in-process per client; disk is canonical for worktree files, agents mutate isolated worktrees only, and edits sync as `(client_id, lamport_ts)` batches with `BufferRev` CAS and explicit file leases. |
| **2. `<50 MB` Idle Daemon RSS vs. 16-Track Full Vision** | In-process `candle`, `mistral.rs`, `libwebrtc`, `wasmtime`, and `tantivy` `mmap` exceed RSS targets (`<50 MB` idle `srxd`; `<500 MB` active baseline excluding optional LSPs/Parakeet) and crash live PTYs on C/JIT/`SIGBUS` faults. | **TRIZ Extraction:** Keep `srxd` `<50 MB` idle RSS; run `srx-pty` as a separate peer surviving daemon restarts (`SessionManifest`, `CMD_FENCED_WRITE`, lockless `link -> probe -> rename` with APFS check, N-1 `proto_minor` skew, `prepareHandover`); run `AccessKit` at 10–15 Hz without holding `FairMutex<Term>` across `.await`; run high-memory, GPU-bound, or C/JIT-linked domains inside 8 lazy disposable worker binaries governed by a host-wide **Resource Lease Broker** tracking CPU RSS, GPU VRAM/unified memory, hardware video-codec slots, and compute priority (`Interactive > Foreground > Batch`) with parent-donated admission slots. |
| **3. Blind Holdouts vs. Debuggable Convergence** | Opaque pass/fail stalls retries; raw traces leak tests and invite reward hacking. | Isolate `srx-oracle` in its own trusted process/mount namespace (outside `srx-verify`) with `#[serde(deny_unknown_fields)]` `AuthorView` vs `AuditorView` structs, `Bucket D` (deterministic executable checks) / `Bucket N` (non-deterministic LLM checks subordinated to `Bucket D`) `EvidenceTier` subordination + `two-halves` liveness (planted-positive + clean-twin self-tests), and `VerificationEnvelope` returning only mapped requirement IDs and fault classes under probe caps. |
| **4. Zero-Egress Privacy vs. Collaboration & Gateways** | App toggles cannot stop child CLIs/`git`/`cargo`/DNS; pure P2P drops offline messages. | IPC-isolate `srx-sandbox` from `srx-collab`. Enforce 3-tier OS egress lattice (`Airgap-Local` -> `LAN/VPN-Mesh` -> `Internet-Relay`), noting Landlock `<6.7` and macOS Seatbelt cannot enforce `Airgap-Local` alone without OS netns/egress proxy or Tier 1 microVM. Use blind encrypted store-and-forward `iroh` mailboxes for offline peers. |
| **5. Git 3.0 (SHA-256 + `reftable`) vs. SHA-1 Ecosystem** | Direct SHA-1 <-> SHA-256 pushes fail; `.git/refs` scraping breaks `reftable`; rebases drop commit OIDs. | Key provenance on immutable `ChangeId` + patch/AST hash; store OIDs as tagged `(oid_algo: u8, oid_bytes: BLOB)`; initialize new repos as SHA-1 unless opted in; probe remote format; route all writes through `git`/`jj` CLI (`GIT_CONFIG_NOSYSTEM=1`, empty hooks path); accelerate worktree creation with APFS `clonefile`/Linux `FICLONE` CoW cloning (Orca clean-room). |
| **6. Small Local LLMs vs. Multi-File Engineering Accuracy** | Laptop models saturate memory bandwidth and lose coherence past ~30% context fill. | Substitute deterministic compute: minimal SCIP/LSP/PageRank symbol subgraphs, fresh-context GSD/EGM micro-waves, `Kibitzer`-style read-only sidecar memory warnings (OmO clean-room), `llguidance`/`baml-bridge` decoding, and 3 risk-tiered verification lanes (`Tier 0 <200 ms`, `Tier 1 sec`, `Tier 2 min+` / Argo burst) cached by `(ast_hash, spec_hash, solver_version, flags)`. |
| **7. Mac/Linux Sandbox Asymmetry** | `apple/containerization` needs macOS 26+ Apple Silicon (Linux guests only); Ubuntu 24.04 AppArmor blocks `bwrap` `userns`. | Fail-closed `SandboxProvider` carrying explicit capability descriptors (`target_os_arch`, `supports_suspend_resume`, `egress_enforcement`, `fs_mode`, `max_latency_class`); `srx doctor` preflight; Seatbelt labeled best-effort Tier 2 guardrail for native macOS builds. |
| **8. Immutable Kernel vs. Swappable Plugins** | Unprivileged-core plugin systems weaken sandbox/policy/holdout guarantees. | **Immutable Trusted Kernel** (sandbox enforcement, `Cedar` policy, holdout airlock, VCS invariants, egress proxy, 5 SQLite circuit breakers) + **Open Swappable Extension Planes** (`SKILL.md`, `MCP`, `ACP`, `WASI 0.3`, optional `psychoscript`). |
| **9. Zero-K8s-Tax Solo Laptop vs. CNCF Scale-Out** | Linking `kube-rs`, `async-nats`, and `SPIFFE` into `srxd` leaks cluster deps and eventual consistency locally. | Freeze 9 local-default traits (`Principal`, `SandboxProvider`, `LocalIpcTransport`, `ClusterEventBus`, `WorkflowRunner`, `PolicyEngine`, `ArtifactSigner`, `DbBranchProvider`, `TelemetrySink`); extract `kube-rs`, `async-nats`, and `SPIFFE` into lazily spawned `srx-cluster` (`cargo tree` enforced under `--no-default-features` and `--all-features`). `.srx/` + Git compiles one-way into read-only `kagent` CRDs. |
| **10. Trace Distillation & Multi-Store Rollback** | Unfiltered logs bake secrets/holdouts into LoRA weights; rolling back code/DB/audit together creates split-brain or resets breakers. | Sanitized JSONL distillation schema with hard taint drops (`holdout_derived`, `secret_detected`, `pii_detected`) + signed immutable adapter promotion; single-writer SQLite split (`srx-kernel.db`, `srx-audit.db` owned by `srxd` audit-writer task with `BEFORE UPDATE`/`DELETE` triggers + `prev_row_hash` chain and outbox reconciliation, `srx-index.db`, `srx-oracle.db` decrementing probe budgets pre-execution) + two-phase `HolisticCheckpoint` manifest (`Preparing \| Committed \| RollingBack \| Degraded`) with startup orphan GC that **never** rewinds append-only audit/breaker/oracle/sigstore ledgers; transactional `idempotency_key` + `request_sha256` (`IdempotencyConflict` on mismatch + TTL) and `UNIQUE WHERE released_at IS NULL` leasing. |

### 18.2 Core Threat Model Table

| Asset | Threat Vector | Controlling Component | Mitigation | Residual Risk |
| :--- | :--- | :--- | :--- | :--- |
| Control Plane IPC | Same-UID `Tier 3` child connects to `srxd` socket to raise autonomy or approve prompts | `srxd` socket router | Platform peer creds (`SO_PEERCRED` Linux, `LOCAL_PEERCRED` + `LOCAL_PEERPID`/`LOCAL_PEERTOKEN` macOS) **plus** ephemeral client/worker capability tokens on separate `client`/`worker`/`admin` Unix sockets (FD-only delivery, `PR_SET_DUMPABLE=0`, Yama `ptrace_scope`, macOS Hardened Runtime) and persisted OS-keyring-sealed daemon-to-shim reconnect secret for crash survival; `Tier 3` inherits none. | OS kernel or host root compromise; same-UID control-plane compromise accepted when unsandboxed `Tier 3` runs without OS `ptrace` isolation. |
| Host FS & Secrets | Agent escapes worktree or reads plaintext keys via `/proc/<pid>/environ` | `srx-sandbox` + host egress proxy | Tier 1 microVM / Tier 2 NS+Landlock; zero long-lived bearer secrets in child env; default `ScopedReverseProxy` routes `srx-llm`, `srx-mcp`, and `srx-agent` through host `srx-proxy` while child dev tools keep native OS TLS roots and cert pinning. Explicit `OptInLocalCaMitm` enables ephemeral per-session local CA (`SSL_CERT_FILE`, `NODE_EXTRA_CA_CERTS`, `rustls` roots; cert-pinned binaries fail closed). Attaches auth headers for pinned `(scheme, host, path_prefix)` allowlists, runs streaming sliding-window response scrubbing (defense-in-depth), and blocks SSRF (`169.254.169.254`, RFC1918, `127.0.0.0/8`, `100.64.0.0/10`, IPv6 `fe80::/10`, `fc00::/7`, `::1`, `::ffff:169.254.169.254`, connect-time IP pinning, `30x` redirect re-validation). | Native macOS builds use deprecated Seatbelt; shared-kernel Tier 2 exploits; under `OptInLocalCaMitm`, cert-pinned binaries reject session CA. |
| Blind Holdout Oracle | Agent reads/games hidden tests or mutates target during read-only scan | `srx-oracle` + `srx-sandbox` mount NS | Isolated outside `srx-verify` (separate K8s namespace/SA/bucket when bursting); `AuthorView`/`AuditorView` `deny_unknown_fields`; pre-execution probe-cap decrement in `srx-oracle.db`; pre/post worktree hash check (paired with OS RO mounts + egress controls + stat-cache hashing) marks `read_only_verified = false` on mutation. | Human pastes holdout logs back into agent context. |
| Agent Tool & Policy Boundary | Double-masking, confused deputy, or `Cedar` vs `OPA` drift | Single `AgentPolicyGate` hop (`rmcp` + `agentgateway`/`kgateway` + `cedar-policy`) | Strict hop ordering (`AgentPolicyGate` -> `Credential Injector` -> upstream so tokens never enter `agentgateway` logs/traces); monotonic deny-wins (`cedar_allow AND !cedar_forbid AND opa_allow`); fail-closed offline; strip-and-set `srx.policy_applied=true` and `srx.telemetry_role=egress_proxy` only at authenticated trust boundaries; URL endpoints restricted to user-global trust root. | Policy authoring mistakes outside Z3-checked `Cedar` slice. |
| Agent Memory & RAG | Untrusted prompt injection escalates privileges via stored memory | `srx-agent` + `srx-kernel` | `TrustRank × ActionRisk` non-amplification (`min(source_ranks)`) requiring domain-separated signed scoped declassification receipts; 4,096-byte fuzzed OSC cap; explicit human gate before peer chat enters prompts. | Novel prompt-injection phrasing requiring human judgment. |
| Supply Chain & Plugins | Compromised package (e.g., LiteLLM 2026), malicious WASI/SKILL, TOCTOU | `srx-wasm`, `sigstore`, CI SBOM | `wasmtime 48.0.x` LTS (`fuel`/mem caps); offline/online `sigstore` bundles pinning `(OIDC issuer, subject, repo)`; immutable CAS FD execution for verified `SKILL.md`/`.wasm` (no mutable-path TOCTOU); forbid unpinned `npx`/`uvx`. | Zero-day JIT/Cranelift bugs between patch releases. |
| Cluster Burst & Identity | Expired SVIDs or pod escalation across `kagent`/`NATS`/`Argo` | `srx-cluster` (`kube-rs`, `async-nats`, `SPIFFE`) | Short-lived `SPIFFE` mTLS SVIDs paired with monotonically attenuated delegation tokens (`sub`, `task_id`, `max_autonomy`, `egress_tier`, `allowed_tools`, `exp`); mandatory `idempotency_key` + lease fencing on `ClusterEventBus`. | Offline revocation delay for cached credentials. |
| Prompts, Logs & Distillation | Secret/PII leakage in telemetry, CRDT history, or fine-tuned LoRA weights | `srx-telemetry` + `srx-provenance` | Prompt capture OFF by default; deterministic regex + exact-secret-match scrubbing into `AdeSpanEvent`; hard taint drops (`holdout_derived`, `secret_detected`, `pii_detected`) on distillation JSONL; separate encrypted raw store from attestations. | Custom secret formats evading redaction. |
| Voice & Accessibility Input | Accidental voice barge-in or misheard destructive command | `srx-voice` + `Cedar` | Separate voice control classes (`Mute/Pause TTS`, `Cancel Queued Turn`, `Abort In-Flight Command`, `Confirm Destructive Action`); forbid voice-only confirmation of destructive/`Tier 3`/egress-expanding actions; visible transcript preview with confidence flags and PTY `Enter` focus-steal guard. | Friction for hands-free users on mutating commands. |
| P2P Collab Channel | Unauthorized peer join, replay, or compromised mobile device | `srx-collab` (`iroh` + MLS) | Authenticated keypairs, device linking, `Srx::Peer` `Cedar` attenuation, key rotation, revocation, airlocked away from `srx-sandbox`. | Metadata visible to self-hosted relays. |

---

## 19. Hardened Full-Vision Rust Architecture (Disposable Worker Topology)

```mermaid
flowchart TD
    subgraph Clients["Swappable Layout Clients (In-Process Editor)"]
        TuiClient["Ratatui TUI (SSH and CLI baseline)"]
        GpuClient["GPU Desktop (gpui, rune, iced, or floem + AccessKit 10-15 Hz)"]
        ClientViews["Views: Editor (ropey + Tree-sitter + typed offsets), GPU Term (OSC 133/7501), Collab Room, Git 3.0 Diff, Factory/Data/Sec/ML"]
    end

    subgraph Kernel["Immutable Trusted Control Kernel (srxd, under 50 MB idle RSS)"]
        AdeKernel["srx-kernel (Task DAG IR, 5 SQLite breakers, Resource Lease Broker, srx-kernel.db, srx-audit.db, HolisticCheckpoint)"]
        AdeVcs["srx-vcs (SHA-1 and SHA-256, gix 0.80 reads, git/jj CLI writes, CoW worktrees, Refinery, ChangeId, .srx/taste.md)"]
        AdeSandbox["srx-sandbox (Landlock/seccomp, in-process cedar-policy, scoped credential proxy, 3-tier egress lattice)"]
        AdeTelemetry["srx-telemetry / ade doctor / ade diag top (AdeSpanEvent to OTLP or rotating JSONL)"]
    end

    subgraph Peers["Separate OS Peers"]
        PtyShim["srx-pty (1-per-workspace-group, under 15 MB base, portable-pty, alacritty_terminal, opt libghostty-vt, prepareHandover, OSC 133/7501/7577)"]
        Oracle["srx-oracle (Separate mount/K8s NS, srx-oracle.db, AuthorView/AuditorView, pre-exec probe cap, VerificationEnvelope)"]
    end

    subgraph Workers["8 Lazy Disposable Workers (cgroup v2 / kqueue reaper)"]
        WIndex["srx-index (srx-index.db FTS5/vec, Tree-sitter, SCIP, fastembed, duckdb, LRU LSP/DAP)"]
        WAgent["srx-agent (Goose/rmcp, baml, SKILL.md, CAS compact; clean-room DAG, Kibitzer, OMC/OMX, OMP refs)"]
        WLlm["srx-llm (mistral.rs, Candle, genai or opencode-ai, llguidance)"]
        WSf["srx-verify (ast-grep-core, DST, tear, Z3, harper-core/srx-lint, two-halves liveness, sigstore)"]
        WVoice["srx-voice (SileroVAD, sherpa-onnx, Parakeet, whisper-rs, Kokoro)"]
        WCollab["srx-collab (iroh, 1 CRDT, webrtc-rs, opt livekit with rustls, offline mailboxes)"]
        WWasm["srx-wasm (wasmtime 48.0 LTS, srx-wit, fuel/mem caps, CAS FD exec)"]
        WCluster["srx-cluster (kube-rs, async-nats, SPIFFE, one-way kagent CRD export)"]
    end

    subgraph Interop["External Interop Bridges (Out-of-Process, Zero Core Bundling)"]
        ExtPolicy["Policy/Proxy: agentgateway, kgateway, ToolHive, OPA, cosign"]
        ExtBuild["Build/CI: sccache, cargo-nextest, Buck2/Bazel, Dagger, Nx/Turbo, Strobe"]
        ExtData["Data/DB: Dolt/DoltgreSQL, DBHub, dbt OSS v2, Supabase, Neon, Atlas, WrenAI"]
        ExtDesign["Design/Mobile/Game: Bevy BRP, Figma/Penpot/Expo/Xcode/Unity/Godot/Baku MCP"]
        ExtSec["Sec/Proof/QA: VVAH, Strix, Semgrep, Shannon, Miri, Lean4, Verus, Kani, Dafny"]
        ExtObs["Browser/Eval/Obs: Playwright/CDP/browse, Inspect AI, Promptfoo, Langfuse, ADEMark, ADE-bench, adebench"]
        ExtMl["Local ML/VCS: llama-server, Ollama, mlx-lm, vLLM, Exo, Unsloth core, Axolotl/TRL, git/jj"]
        ExtK8s["Optional K8s Burst: k3s/kind, Agent Substrate, Kata/gVisor, Argo/Tekton, kagent/kgateway, wasmCloud, Cilium/Tetragon, Prometheus, nats-server"]
    end

    ClientViews -->|"Framed UDS RPC (PeerCred + FD Cap Token + traceparent)"| Kernel
    Kernel -->|"OS-keyring reconnect secret (N-1 skew)"| PtyShim
    Kernel -->|"Typed AuditorView barrier"| Oracle
    Kernel -->|"Lease-bound RPC + SCM_RIGHTS"| Workers
    AdeSandbox -->|"AgentPolicyGate to Credential Injector to upstream"| ExtPolicy
    WLlm -->|"Localhost or LAN HTTP"| ExtMl
    WSf -->|"Sandboxed CLI or SARIF"| ExtSec
    WSf -->|"CLI or REAPI"| ExtBuild
    WAgent -->|"MCP or ACP"| ExtObs
    WAgent -->|"MCP"| ExtDesign
    AdeKernel -->|"DbBranchProvider"| ExtData
    WCluster -->|"SPIFFE mTLS, NATS, CRDs"| ExtK8s
```

* **Note on `ikamensh/kodo` vs `OpenKodo`:** `Kodo` inside `srx-agent` refers to overnight staged worktree DAG patterns inspired by `ikamensh/kodo` (distinct from `OpenKodo`'s desktop IDE layout).
* **Note on worker lifecycle:** `Stateless/short-lived` workers (`srx-wasm` tasks) exit quickly on idle; `Warm-Cached` workers (`srx-voice`, `srx-llm`, `srx-index`) retain caches up to TTL or Resource Lease Broker eviction.
* **Note on reference host exit budgets (16 GB RAM / unified memory):** `srxd <50 MB` idle RSS (`<150 ms` start, never evicted); `srx-pty <15 MB` base RSS (`<50 ms` start, 1-per-workspace-group mux surviving daemon restarts with N-1 `proto_minor` skew); `srx-oracle <30 MB` idle; `srx-agent <40 MB` idle; `srx-index <30 MB` idle (LSP children `400 MB–2 GB` LRU per worktree); `srx-verify <40 MB` idle; `srx-voice ~10–15 MB` VAD-only (`1.5–2 GB` Parakeet INT8 active); `srx-collab <40 MB` idle; `srx-wasm <25 MB` idle; `srx-llm <50 MB` manager + explicit VRAM lease (5 s soft unload ack before force-kill); `srx-cluster <50 MB` idle (not spawned offline); `Ratatui` TUI `<30 MB`; GPU desktop `<250 MB` base. Active `<500 MB` baseline excludes optional LSP children and active `Parakeet INT8`. Broker hooks Linux PSI / macOS `memorystatus`, tracks external GPU daemons (`Ollama`/external `vLLM`), ages `Batch` requests to prevent starvation, and reclaims parent-donated slots via TTL if a child crashes. `srx diag top` reports per-PID `{pid, worker_kind, bucket, rss_bytes, pss_bytes, swap_bytes, vram_bytes, cpu_pct, open_fds, active_rpcs, idle_secs, ttl_secs, restart_count, admission_state}` plus dropped-telemetry counters.
* **Supported OS target matrix:** Linux (kernel `>=5.13` FS / `>=6.7` TCP Landlock + `userns` probe; cgroup v2 + `PR_SET_PDEATHSIG` reaper; Vulkan ICD or `lavapipe`). macOS (Apple Silicon `>=macOS 26` for Tier 1 `apple/containerization` Linux guests; `<=macOS 15` / Intel / native macOS builds use best-effort Seatbelt Tier 2; `kqueue` `EVFILT_PROC` reaper).

### Unified User-Facing Models (Solving Multi-Tool Overlap)

1. **Three Orthogonal Control Axes (compiled to `Cedar`, single source of truth):**
   * **Autonomy Mode:** `Manual` (every write/shell requires approval) -> `Pair/XP` (auto-run Tier 0 checks/TDD edits in worktree; approve commits/egress) -> `Supervised Wave` (parallel subagents run DAG waves; human reviews Refinery queue) -> `Dark Factory` (autonomous goal-to-holdout-to-Refinery pipeline with 5 circuit breakers).
   * **Sandbox Tier:** `Tier 1 (microVM)` | `Tier 2 (OS NS/LSM or Seatbelt best-effort)` | `Tier 3 (worktree-only, explicit opt-in — zero control sockets inherited)`.
   * **Egress Tier:** `Airgap-Local` | `LAN/VPN-Mesh` | `Internet-Relay`.
   * *Unsafe-cell guards:* `Dark Factory × Tier 3` is hard-blocked unless explicitly overridden per session; `egress_tier != Airgap-Local && action_consumes_tainted_input && !(target_is_pinned_llm_provider && action_risk == NetworkRead) && !human_approved && !declassified` is hard-denied in `Cedar`. Landlock `<6.7` and macOS Seatbelt are visibly badged **incapable of strict `Airgap-Local` alone** (requiring OS netns + egress proxy or Tier 1 microVM).

2. **One Canonical Undo / Checkpoint Hierarchy:**
   * `Keystroke Undo` (`Cmd+Z`, per-client `ropey`) -> `File/Turn Snapshot` (shadow-Git pre-turn tree) -> `Holistic Checkpoint` (two-phase WAL manifest binding `{checkpoint_id, parent_checkpoint_id, change_id, repo_algo, worktree_oid, session_log_offset, sqlite_snapshot_id, db_branch: Option<DbBranchSnapshot>, phase: Preparing | Committed | RollingBack | Degraded}`) -> `VCS Commit / Op-Log` (`git` / `jj op undo`).
   * **Non-rewindable append-only ledgers:** `srx-audit.db`, 5 circuit-breaker counters, `srx-oracle` probe counts, and `sigstore` attestations are **never** deleted or rewound (rollbacks emit superseding tombstones). External side effects (`git push`, chat messages, `OpenClaw` messages, cloud triggers) and unreachable/non-branchable DBs are badged `Non-Reversible` before restore runs.

3. **One Default Repo Layout + Hybrid Skills:**
   * `AGENTS.md` + `.srx/` (settings, `.srx/taste.md`, `.srx/ste-glossary.toml`, specs, one-way `kagent` export source) + lazy `SKILL.md` directories (using binary-queried discovery stubs like `srx skills get <topic>` to prevent flag drift). Opt-in importers compile `.planning/` (GSD), `.kiro/specs/`, `.specify/` (Spec Kit), OpenSpec, BMAD, and `.omx/` into the single Task DAG IR.

4. **Progressive Preset Exposure (All 16 Tracks Mapped):**
   * **Core Views (always available):** *Code/Diff* (editor, Git 3.0, `ChangeId`), *Terminal/Agents* (`srx-pty`, parallel worktrees, `Kibitzer`/HUD, local models), *Review/Factory* (Refinery, `VerificationEnvelope`, evals, `srx-oracle`).
   * **Unlockable Presets (auto-suggested by repo markers or manual toggle):** *Collab Room* (text/A/V/screen share/mobile pairing), *Security/Proof* (VVAH/Strix/Miri/Z3/Lean/Verus/Kani), *Data/DB* (`duckdb`, Dolt/Neon/SQLx/dbt), *Design/Game* (OpenPencil/Figma/Bevy/Unity/Godot/Xcode), *CI/Obs/ML* (Domain A traces/evals, Domain D build/REAPI, Domain G fine-tuning, Domain E voice grammar tuning, K8s cluster bursts).
   * **Always-pinned status bar:** active `Sandbox × Egress` tier, blocked-agent attention badges, live mic/camera/screen-share indicator, running cluster burst jobs, and token-spend circuit-breaker warnings.

5. **Extensible Authoring Decision Matrix (6 Options):**

| Mechanism | Use When | Execution Boundary | Latency Class | Sandbox / Signing | Local vs. Cluster |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`SKILL.md`** | Procedural prompts, checklists, playbooks | Prompt + optional CAS-pinned script (promote long-running or high-memory scripts to MCP/WASI) | Prompt load (50–100 tok stub) | `sigstore` + immutable CAS FD | Identical (Git-synced) |
| **`MCP`** | External tools, DBs, browsers, scanners, SaaS | Out-of-process stdio/HTTP (`rmcp` + `agentgateway`) | 5–500 ms RPC | `Cedar` + host egress proxy | Local stdio / remote HTTP |
| **`ACP`** | Optional BYO-subscription external coding agent CLIs | Out-of-process stdio/WS JSON-RPC | Streaming turn | OS sandbox + `Cedar` | Local or remote SSH |
| **`WASI 0.3`** | Low-latency in-ADE UI/editor/analyzer extensions | `srx-wasm` (`wasmtime 48.0` LTS) | Sub-ms to ms | `fuel`/mem caps + default-deny WIT | Local single-process |
| **`wasmCloud`** | Distributed async `srx-wit` worker components | NATS `wRPC` lattice | 10–500 ms async | Cluster policy + CVE floor | Cluster burst only |
| **`psychoscript`** | Sandboxed PTC / Code Mode scripts chaining tools | Confined JS bytecode VM | Sub-ms to ms | Zero ambient OS access (not sole boundary) | Local or worker |

6. **Offline Degradation Contract (Local-First <-> Cluster Burst):**
   * **`Local-Full`:** Editor, `srx-pty`, Git/`jj`, `Dolt`/`DoltgreSQL`, `duckdb`, SQLite FTS5, `mistral.rs`/`llama-server`/`mlx-lm`, `Silero`/`sherpa-onnx`/`Parakeet`/`Kokoro`, `ast-grep-core`, `Miri`/`Z3`/`Verus`/`Lean 4`, `Cedar`, offline `sigstore` bundles, `WASI 0.3`.
   * **`Degraded-Queued`:** `iroh` offline peer messages (blind mailbox queue), `Langfuse`/`Phoenix`/`Opik` OTLP export (buffered rotating JSONL), cluster `Argo`/`Tekton` bursts (manual or threshold-confirmed opt-in with cost/egress preview).
   * **`Blocked-Requires-Network`:** Keyless `sigstore` Fulcio/Rekor verification (when offline bundle absent), `Neon` cloud branching, `Supabase` cloud features, `Figma`/`OpenRouter`/remote SaaS MCPs, un-cached `livekit-webrtc` build (without `LK_CUSTOM_WEBRTC`).

---

## 20. Plain-English Glossary

* **AAIF:** Agentic AI Foundation (Linux Foundation body hosting MCP, `SKILL.md`, Goose, `agentgateway`).
* **ACP:** Agent Client Protocol (JSON-RPC 2.0 connecting coding agents outward to editor/ADE UIs, diffs, and approvals).
* **ADE:** Agentic Development Environment unifying coding, persistent terminals, worktree orchestration, verification, collaboration, and local/remote model routing.
* **ADE-bench:** Open-source (`Apache-2.0`) analytics-engineering benchmark by dbt Labs grading containerized `dbt` + `DuckDB`/`Snowflake` tickets via `dbt test`.
* **adebench:** Open-source (`MIT`) zero-dependency deterministic memory recall benchmark scoring `Door` (25), `Updates` (10), `Time` (10), and `Abstention` (10) without LLM judges.
* **ADEMark:** Open macOS ADE benchmark (`Apache-2.0` code, `CC-BY-4.0` data) measuring cold start, typing lag, idle RAM, background token overhead ("hello tax"), orchestration, and 30 s network-cut recovery against a Bare CLI control.
* **ADR:** Architecture Decision Record capturing one bounded technical choice and its trade-offs.
* **AEC / NS (DSP):** Acoustic Echo Cancellation / Noise Suppression for voice and video calls *(distinct from Linux `NS` namespaces)*.
* **AnTT:** Automated Theorem-proving Toolchain paired with `Rattle` verifying contracts down to x86-64 bytes.
* **ASD-STE100:** Simplified Technical English standard (Issue 9, Jan 2025; copyrighted by ASD, EU Trademark `017966390`). Limits sentences to 20 words (procedural) or 25 words (descriptive), requires active voice, simple tenses, and controlled vocabulary.
* **APE:** Actually Portable Executable (Cosmopolitan single-binary format used by `Llamafile`).
* **ASR / STT:** Automatic Speech Recognition / Speech-to-Text (synonymous terms for converting audio to text).
* **AT-SPI / D-Bus:** Assistive Technology Service Provider Interface over Linux D-Bus (screen-reader bridge used by `accesskit_unix`).
* **BRP:** Bevy Remote Protocol (JSON-RPC HTTP `:15702` inspecting/mutating live Bevy ECS worlds).
* **Bucket D / Bucket N:** Deterministic checks (`Bucket D`: byte, AST, crypto, ledger, replay oracle) versus non-deterministic LLM checks (`Bucket N`), where `Bucket N` cannot override `Bucket D` failures.
* **BwoB / REAPI:** Build Without the Bytes / Remote Execution API (keeping build intermediates in remote cache instead of local disk).
* **BYOA / BYOK:** Bring Your Own Agent / Bring Your Own API Key.
* **CaMeL:** Capability-separated control/data execution pattern preventing untrusted data from steering control flow.
* **CAS (Build Cache) / CAS (Atomic):** Content-Addressable Storage (`REAPI`/`CAS`/`AC` Action Cache, digest-keyed) vs Compare-And-Swap (`BufferRev CAS` atomic edit check).
* **CCR:** Content-Addressed Recovery storing raw tool output bytes outside the prompt context so agents can fetch exact slices on demand.
* **Cedar:** Apache-2.0 Rust authorization policy language (`forbid`-overrides-`permit`, Z3-analyzable).
* **CFG / GBNF / FSM:** Context-Free Grammar / GGML Backus-Naur Form / Finite-State Machine used to constrain LLM token outputs.
* **ChangeId:** Format-independent immutable change identifier (pioneered by `jj`) surviving Git rebases and SHA-1 <-> SHA-256 transitions.
* **CNCF / CRD / eBPF:** Cloud Native Computing Foundation / Kubernetes Custom Resource Definition / extended Berkeley Packet Filter (kernel-level policy/observability).
* **CoW:** Copy-on-Write filesystem cloning (APFS `clonefile`, Linux `FICLONE` reflinks, or storage snapshots sharing unchanged blocks).
* **CRDT:** Conflict-free Replicated Data Type enabling offline/multiplayer edits that converge without central locking.
* **CRS / PoV / PoC:** Cyber Reasoning System / Proof-of-Vulnerability / Proof-of-Concept exploit confirming a defect is real.
* **CST / AST:** Concrete Syntax Tree (lossless, syntax-exact) / Abstract Syntax Tree.
* **DAP / LSP:** Debug Adapter Protocol / Language Server Protocol.
* **Dark Factory:** High-autonomy mode executing goal -> worktree DAG -> blind holdouts -> Refinery merge queue under persistent circuit breakers.
* **Digital Twin:** Local container or mock clone of external APIs/DBs so agents test offline without live rate limits or side effects.
* **DPO / GRPO / KTO / ORPO / SFT:** Post-training objectives — Direct Preference Optimization, Group Relative Policy Optimization, Kahneman-Tversky Optimization, Odds Ratio Preference Optimization, and Supervised Fine-Tuning.
* **DSO:** Dynamic Shared Object (`.so`/`.dylib` library compiled at runtime, e.g., `Llamafile` Metal shader lib).
* **DSSE:** Dead Simple Signing Envelope (signed payload wrapper retaining exact transmitted bytes to prevent parser differentials).
* **DST:** Deterministic Simulation Testing (virtual clocks, RNG, networks, and fault injection replaying crashes from a seed).
* **DVCS / OID:** Distributed Version Control System / Object Identifier (40-char SHA-1 or 64-char SHA-256 Git hash).
* **EARS:** Easy Approach to Requirements Syntax (structured requirement wording used in specs).
* **EAS:** Expo Application Services (mobile build/log infrastructure).
* **ECS:** Entity Component System architecture used by Bevy.
* **EGM:** Elephant-Goldfish Model (stateful builder + fresh-context adversarial Goldfish reviewers + `egm-drift-report`).
* **EULA / OSI / FSL / BSL / ELv2 / SUL:** End-User License Agreement / Open Source Initiative approved / Functional Source License / Business Source License / Elastic License v2 / Sustainable Use License (last four are non-OSI source-available restrictions).
* **EvidenceTier:** Ordered assurance lattice ranking deterministic exploits and proofs above unverified candidates, coverage gaps, and experimental telemetry.
* **FIM / ISQ / RRF (`k=60`):** Fill-in-the-Middle completion / In-Situ Quantization / Reciprocal Rank Fusion (`1 / (60 + rank)` combining keyword and vector rankings).
* **FTS5:** SQLite's built-in full-text BM25 search extension.
* **G2P / TTS / VAD / WER:** Grapheme-to-Phoneme / Text-to-Speech / Voice Activity Detection / Word Error Rate.
* **GGUF / ONNX:** Local quantized model file format (`llama.cpp`) / Open Neural Network Exchange runtime format.
* **Holdout (`hidden-checks`):** Acceptance tests kept outside coding-worker sandboxes so agents cannot read or game them.
* **ICD / `lavapipe`:** Vulkan Installable Client Driver / Mesa's CPU-based Vulkan software renderer.
* **IFR:** Ideal Final Result (TRIZ target state where a system delivers required functions with minimal overhead and zero harmful side effects).
* **in-toto / SLSA:** Supply-chain attestation envelope standard / Supply-chain Levels for Software Artifacts framework.
* **JCS (RFC 8785):** JSON Canonicalization Scheme producing deterministic byte output before hashing or signing.
* **KDF (`Argon2id`):** Key Derivation Function deriving symmetric encryption keys (for AEAD ciphers) from passwords/master secrets; Argon2id itself is a KDF, not an encryption cipher.
* **LoRA / QLoRA:** Low-Rank Adaptation / Quantized LoRA parameter-efficient fine-tuning adapters.
* **LSM / SBPL / `userns`:** Linux Security Module (Landlock) / macOS Seatbelt Profile Language / Linux user namespaces.
* **LTS / MSRV:** Long-Term Support release / Minimum Supported Rust Version (rolling `1.92.0+`, latest stable `1.100.x`, Edition `2024`).
* **MCP / A2A:** Model Context Protocol (connects agents inward to tools/data) / Agent-to-Agent (remote cross-org delegation).
* **MDL:** Modeling Definition Language (YAML semantic layer in `WrenAI`).
* **MIR / UB / TCB:** Rust Mid-level Intermediate Representation / Undefined Behavior / Trusted Computing Base.
* **MLS:** Messaging Layer Security (RFC 9420 encrypted group key rotation for P2P collaboration).
* **NS (Linux Namespace):** Kernel isolation boundary for mount, PID, network, user, and IPC *(distinct from `NS` Noise Suppression DSP)*.
* **OLAP:** Online Analytical Processing (columnar analytical SQL workloads such as `duckdb`).
* **OPA / Rego:** Open Policy Agent / its declarative policy language.
* **OSC 133 / 7501 / 7577:** Terminal escape sequences for shell prompt marks (133), structured agent status (7501), and resume state (7577).
* **OSP:** Object-Spatial Programming paradigm (`Jac`).
* **OTel / OTLP:** OpenTelemetry observability framework / OpenTelemetry Protocol wire format.
* **PII / RBAC:** Personally Identifiable Information / Role-Based Access Control.
* **PTC:** Programmatic Tool Calling (LLM emits sandboxed scripts invoking multiple tools in one pass).
* **RDMA:** Remote Direct Memory Access (e.g., Thunderbolt peer sharding in `Exo`).
* **Refinery / Witness:** Sequential verify-before-merge queue / background worker lifecycle watchdog.
* **RQL:** Resource/Scene Query Language (`Godot MCP`).
* **RSS:** Resident Set Size (OS physical RAM footprint occupied by a process).
* **RT vs. RTF:** `RT` (e.g., `18x RT`) measures **throughput** (18 seconds of audio processed per second); `RTF` (Real-Time Factor) is its **inverse** (`processing_time / audio_duration`, where `<1.0` is faster than real time).
* **SARIF 2.1.0:** Static Analysis Results Interchange Format (standard JSON schema for security/lint findings).
* **SBOM:** Software Bill of Materials listing all compiled Cargo and non-Cargo dependencies.
* **SCIP:** Sourcegraph Code Intelligence Protocol (compact Protobuf cross-file symbol graph).
* **SCM_RIGHTS:** Unix domain socket ancillary message passing live kernel file descriptors between processes.
* **SFU / WIT:** WebRTC Selective Forwarding Unit (routes multi-party video) / WebAssembly Interface Types.
* **SIGBUS:** Unix bus-error signal triggered when accessing unbacked/truncated `mmap` pages (risk with `tantivy`).
* **SMT:** Satisfiability Modulo Theories solver (e.g., `Z3`).
* **SO_PEERCRED / LOCAL_PEERCRED / LOCAL_PEERTOKEN:** Kernel socket options returning the authenticated peer UID/PID (Linux) or audit token (macOS).
* **SoD:** Separation of Duties preventing the same principal from signing both sides of a quorum or approval.
* **SPIFFE / SPIRE / SVID:** Secure Production Identity Framework for Everyone / its runtime emitting short-lived workload identity documents (SVIDs).
* **SSHSIG:** OpenSSH signature format invoked via `ssh-keygen -Y` for verifying signed blobs and commits.
* **TDT:** Token-and-Duration Transducer (ASR decoder architecture in `Parakeet TDT`).
* **TN / TV:** Technical Name / Technical Verb declared in `.srx/ste-glossary.toml` under ASD-STE100 Issue 9 rules.
* **TOCTOU:** Time-of-Check to Time-of-Use race condition where a file changes between verification and execution.
* **TRIZ:** Structured inventive problem-solving method eliminating engineering contradictions while documenting secondary trade-offs.
* **TrustRank / ActionRisk:** Monotonic memory-authority lattice computing effective rank as `min(source_ranks)` against action risk unless explicitly declassified.
* **TTFT:** Time To First Token (latency from prompt dispatch to first generated token).
* **two-halves liveness:** Runtime self-test requiring every deterministic detector to pass a clean control and catch a planted positive before judging targets.
* **UDS:** Unix Domain Socket (local IPC endpoint supporting kernel peer credentials and FD passing).
* **VAPT:** Vulnerability Assessment and Penetration Testing.
* **vkb / wsh:** Persistent local knowledge store (`VelaTerm`) / ephemeral remote SSH agent helper (`WaveTerm`).
* **WAL:** Write-Ahead Log (SQLite durability/concurrency journaling mode).
* **WASI / WASM:** WebAssembly System Interface / WebAssembly portable sandboxed bytecode.
* **XP:** Extreme Programming (Red-Green-Refactor TDD, short feedback loops, pair review, continuous integration).
