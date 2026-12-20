# Sharbh Design & Research Index

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Version:** `0.0.1`
* **Status:** Active Index (Pre-Code Freeze)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Canonical Verdict Taxonomy (`AGENTS.md`):** `Supersede` | `Foundation` | `Interop` | `Disqualified`
<!-- srx:sync:start:design_index_stats -->
* **Total Tool Dossiers:** 364 (7 manual source-level audits + 357 track dossiers)
* **Verdict Breakdown:** `Supersede`: 115 | `Foundation`: 59 | `Interop`: 145 | `Disqualified`: 45
* **Roadmap Partition:** `25 + 9 + 2 + 8 = 44` crates (`v0.1.0` through `v1.0.0`)
* **Core Artifacts:** 9 crate specs | 7 ADRs | 19 feature docs (15 subsystem) | 63 arXiv papers
<!-- srx:sync:end:design_index_stats -->

---

## Master Architecture & Brainstorm Artifacts

| Document | Role |
| :--- | :--- |
| [sharbh.md](./sharbh.md) | Full-Vision Concept Brief (EGM Brainstorm, Pass-1 + Pass-2 + Wave-2 audits, TRIZ resolutions, IFR) |
| [architecture.md](./architecture.md) | Finalized `/egm-draft` Master Design Document (CUJs, Architecture, Alternatives, NFRs, File Plan; ready for `/egm-review`) |
| [roadmap.md](./roadmap.md) | Approved `v0.1.0`–`v1.0.0` Release Roadmap (`25 + 9 + 2 + 8 = 44` crates, 3-OS Desktop + Mobile + Relay `v0.1.0`, exit gates, and pre-kickoff freeze) |
| [gui.md](./gui.md) | Rust GUI Stack Brainstorm RFC (29-Library Audit, 7-Goldfish Review, TRIZ `srx-gui` Architecture, `W1`–`W5` Benchmark Spec) |
| [landscape.md](./landscape.md) | 16-Track Landscape Matrix, Crate Audit, Non-Cargo SBOM, Threat Model, Mermaid Topology Diagram & STE-100 Glossary |
| [adr/README.md](../adr/README.md) | Seven Frozen Architecture Decision Records (ADR-0001 through ADR-0007, Accepted) |
| [../specs/README.md](../specs/README.md) | Nine Reconciled Normative Rust Crate Specifications (`/egm-draft`), DAG, Glossary, and 7-Goldfish Audit Ledger |
| [ICONOGRAPHY.md](./ICONOGRAPHY.md) | Standardized Sharabheshwara brand rules, color tokens, Lucide UI icons, TUI fallbacks, and status glyphs |
| [../features/README.md](../features/README.md) | Sharbh Feature Specifications Index (`19` feature docs including `freeze.md`, `unified.md`, `voice.md`, and internet wishlist) |
| [../features/freeze.md](../features/freeze.md) | Full Pre-Code Feature Freeze Ledger (`FF-001`–`FF-120` plus `26` cut anti-features across `ORCA`, `RSCode`, and `OpenCode v2.6.4`) |
| [../features/matrix.md](../features/matrix.md) | Extensive Cross-ADE Feature Matrix (106 rows), Token-Saving Matrix, and Auth-Rotation Matrix |
| [../research/README.md](../research/README.md) | Curated arXiv Literature Index, BibTeX, Metadata, Mermaid Map, and 8 ASD-STE100 Topic Briefs |
| [../AGENTS.md](../AGENTS.md) | Workspace rule enforcing clean-room reverse-engineering and pure-Rust `Supersede` posture |

---

## Checked-Out Workspace Repositories (3 Source-Inspected Audits)

| Repository | Dossier | License Status | Verdict | Key Note |
| :--- | :--- | :--- | :--- | :--- |
| `opencode/` | [opencode](./opencode/README.md) | **MIT** | **Supersede** | v2.6.4 TS/Bun + 4 Rust workspaces (`opencode-ai`, `opencode-pty`, `desktop`, `cli-rs`); no LSP runtime in v2.6.4 |
| `rscode/` | [rscode](./rscode/README.md) | **Apache-2.0** (VS Code MIT `NOTICE.txt`) | **Supersede** | **NOT an ADE** — removed all AI/agents/MCP/remote; proves Electron-free Rust GPU editor speed (`234 MiB`) |
| `orca/` | [orca](./orca/README.md) | **MIT** (`cloud/` private connectors) | **Supersede** | v1.4.214 Electron/34k TS + Rust `orca-terminal-host`/CoW clone; zero local merge queue, default Full Access |

---

## Anomaly (`anomalyco`) Open-Source Ecosystem Quick Index

| Project | Dossier | Track | License | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| OpenCode (`anomalyco/opencode`) | [opencode](./opencode/README.md) | Track 4 | MIT | **Supersede** |
| OpenCode Desktop | [opencode-desktop](./opencode-desktop/README.md) | Track 3 | MIT | **Supersede** |
| Rune (`anomalyco/rune`) | [opencode-rune](./opencode-rune/README.md) | Track 3 | MIT | **Foundation** |
| OpenCode Mobile (`anomalyco/opencode-mobile`) | [opencode-mobile](./opencode-mobile/README.md) | Track 11 | MIT | **Supersede** |
| `opencode-pty` (`packages/process-daemon/`) | [opencode-pty](./opencode-pty/README.md) | Track 1 | MIT | **Supersede** |
| OpenTUI (`anomalyco/opentui`) | [opentui](./opentui/README.md) | Track 1 | MIT | **Supersede** |
| `opencode-ai` (`packages/ai-rs/`) | [opencode-ai](./opencode-ai/README.md) | Track 8B | MIT | **Foundation** |
| `psychoscript` (`anomalyco/psychoscript`) | [psychoscript](./psychoscript/README.md) | Track 8B | MIT | **Foundation** |
| `anomalyco/browse` | [browse](./browse/README.md) | Track 8C | MIT | **Interop** |
| Blood (`anomalyco/blood`) | [blood](./blood/README.md) | Track 8D | MIT | **Interop** |
| `models.dev` (`anomalyco/models.dev`) | [models-dev](./models-dev/README.md) | Track 9 | MIT | **Foundation** |
| Darkline (`anomalyco/darkline`) | [darkline](./darkline/README.md) | Track 11 | Apache-2.0 | **Interop** |
| Isocast (`anomalyco/isocast`) | [isocast](./isocast/README.md) | Track 11 | Apache-2.0 | **Interop** |
| Fiend (`anomalyco/fiend`) | [fiend](./fiend/README.md) | Track 11 | Open-source (verify) | **Interop** |
| Baku (`anomalyco/baku`) | [baku](./baku/README.md) | Track 11 | GPL-3.0-or-later | **Interop** |
| Strobe (`anomalyco/strobe`) | [strobe](./strobe/README.md) | Track 12 | MIT | **Interop** |
| SST (`anomalyco/sst`) | [sst](./sst/README.md) | Track 12 | MIT | **Interop** |
| Hex (`anomalyco/hex`) | [hex](./hex/README.md) | Track 13 | MIT | **Supersede** |
| Tear (`anomalyco/tear`) | [tear](./tear/README.md) | Track 14 | MIT | **Foundation** |
| Nightmail (`anomalyco/nightmail`) | [nightmail](./nightmail/README.md) | Track 16A | MIT | **Disqualified** |
| OpenAuth (`anomalyco/openauth`) | [openauth](./openauth/README.md) | Track 16B | MIT | **Interop** |
| Wrath (`anomalyco/wrath`) | [wrath](./wrath/README.md) | Track 16B | Apache-2.0 | **Supersede** |
| OpenTunnel (`anomalyco/opentunnel`) | [opentunnel](./opentunnel/README.md) | Track 16A | MIT | **Supersede** |

---

## All 16 Research Tracks

### 1. Agentic Terminals, Multiplexers & Persistent Session Daemons

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| Warp | [warp](./warp/README.md) | Split (Apr 2026): `warpui`/`warpui_core` **MIT**; rest of client **AGPL-3.0**; backend **Proprietary** | **Supersede** |
| Rex (Superlogical) | [rex](./rex/README.md) | **Proprietary** (free binary, embeds MIT `libghostty`; wire protocol undisclosed) | **Supersede** |
| VelaTerm | [velaterm](./velaterm/README.md) | Open-source, **MIT** | **Supersede** |
| WaveTerm | [waveterm](./waveterm/README.md) | Open-source, **Apache-2.0** | **Supersede** |
| ZenTerm | [zenterm](./zenterm/README.md) | Open-source, **MIT** | **Supersede** |
| Zellij | [zellij](./zellij/README.md) | Open-source, **MIT** | **Supersede** |
| Rio | [rio](./rio/README.md) | Open-source, **MIT** | **Supersede** |
| opencode-pty | [opencode-pty](./opencode-pty/README.md) | Open-source, **MIT** | **Supersede** |
| Contour | [contour](./contour/README.md) | Open-source, **Apache-2.0** | **Supersede** |
| mprocs | [mprocs](./mprocs/README.md) | Open-source, **MIT** | **Supersede** |
| OpenTUI | [opentui](./opentui/README.md) | Open-source, **MIT** | **Supersede** |
| WezTerm | [wezterm](./wezterm/README.md) | Open-source, **MIT** | **Foundation** |
| Alacritty | [alacritty](./alacritty/README.md) | Open-source, **Apache-2.0 OR MIT** | **Foundation** |
| Ghostty | [ghostty](./ghostty/README.md) | Open-source, **MIT** | **Foundation** |
| Kitty | [kitty](./kitty/README.md) | Open-source, **GPL-3.0** | **Interop** |
| dmux | [dmux](./dmux/README.md) | Open-source, **MIT** | **Interop** |
| cmux | [cmux](./cmux/README.md) | Open-source, **GPL-3.0-or-later** | **Supersede** |
| Claude Squad | [claude-squad](./claude-squad/README.md) | Open-source, **AGPL-3.0** | **Supersede** |
| Tabby | [tabby](./tabby/README.md) | Open-source, **MIT** | **Disqualified** |
| Extraterm | [extraterm](./extraterm/README.md) | Open-source, **MIT** | **Disqualified** |

### 2. Multi-Agent Orchestrators & Worktree Control Planes

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| agtx | [agtx](./agtx/README.md) | Open-source, **Apache-2.0** | **Foundation** |
| Vibe Kanban | [vibe-kanban](./vibe-kanban/README.md) | Open-source, **Apache-2.0** | **Supersede** |
| OpenKodo | [openkodo](./openkodo/README.md) | Desktop **MIT**; gateway **Commercial** (`api.openkodo.dev`) | **Supersede** |
| Kodo | [kodo](./kodo/README.md) | Open-source, **MIT** | **Supersede** |
| Orca | [orca](./orca/README.md) | Open-source, **MIT** *(distinct from `VirtusLab/orca` & GNOME Orca; `stablyai/orca-cloud` private)* | **Supersede** |
| Superset / Paradev | [superset-paradev](./superset-paradev/README.md) | Open-source, **MIT** *(relicensed Nov 2026)* | **Supersede** |
| Gas Town / Beads | [gas-town-beads](./gas-town-beads/README.md) | Open-source, **MIT** (embedded Dolt **Apache-2.0**) | **Supersede** |
| NanoClaw | [nanoclaw](./nanoclaw/README.md) | Open-source, **MIT** | **Supersede** |
| SWE-agent / mini-swe-agent | [mini-swe-agent](./mini-swe-agent/README.md) | Open-source, **MIT** *(monolithic SWE-agent maintenance mode)* | **Supersede** |
| OpenHands | [openhands](./openhands/README.md) | Dual: **MIT** core; **PolyForm Free Trial** enterprise | **Interop** |
| GitHub Agent HQ / Mission Control | [github-agent-hq](./github-agent-hq/README.md) | **Proprietary** SaaS | **Interop** |
| OpenClaw | [openclaw](./openclaw/README.md) | Open-source, **MIT** | **Interop** |
| OpenAI Codex App | [openai-codex-app](./openai-codex-app/README.md) | **Proprietary** Electron app | **Supersede** |
| Crystal / Nimbalyst | [crystal-nimbalyst](./crystal-nimbalyst/README.md) | **MIT** *(deprecated Feb 2026)* | **Disqualified** |
| Conductor | [conductor](./conductor/README.md) | **Proprietary** *(Meta acq. Nov 2026)* | **Supersede** |
| Claude Desktop / Cowork | [claude-desktop-cowork](./claude-desktop-cowork/README.md) | **Proprietary** *(Dispatch retired Dec 2026)* | **Supersede** |
| Kodu AI | [kodu-ai](./kodu-ai/README.md) | **MIT** *(VS Code extension)* | **Disqualified** |
| Kodo IDE | [kodo-ide](./kodo-ide/README.md) | **Proprietary** / .NET | **Disqualified** |

### 3. Code Editors & Full IDEs

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| Zed | [zed](./zed/README.md) | Split: **`gpui` Apache-2.0** (`0.2.x–0.3.x`); editor/rope/`sum_tree` **GPL-3.0-or-later**; collab **AGPL-3.0-or-later** | **Foundation** |
| Rune | [opencode-rune](./opencode-rune/README.md) | Open-source, **MIT** | **Foundation** |
| OpenCode Desktop | [opencode-desktop](./opencode-desktop/README.md) | Open-source, **MIT** | **Supersede** |
| Zed Delta & DeltaDB | [zed-delta](./zed-delta/README.md) | **Proprietary** desktop/CLI; `delta-claude` **AGPL-3.0**; DeltaDB closed | **Supersede** |
| RSCode | [rscode](./rscode/README.md) | Open-source, **Apache-2.0** *(VS Code `MIT` preserved in `NOTICE.txt`)* | **Supersede** |
| Helix | [helix](./helix/README.md) | Open-source, **MPL-2.0** | **Supersede** |
| Lapce & Floem | [lapce-floem](./lapce-floem/README.md) | `lapce` **Apache-2.0** (maint. mode); `floem` **MIT** | **Supersede** |
| Cline | [cline](./cline/README.md) | Open-source, **Apache-2.0** | **Supersede** |
| Roo Code | [roo-code](./roo-code/README.md) | Open-source, **Apache-2.0** *(archived May 15, 2026)* | **Supersede** |
| Kilo Code | [kilo-code](./kilo-code/README.md) | Client **MIT**; Gateway/Cloud **Proprietary** | **Supersede** |
| Neovim AI | [neovim-ai](./neovim-ai/README.md) | Open-source, **Apache-2.0** | **Supersede** |
| VS Code Copilot Agent Mode | [vscode-copilot-agent](./vscode-copilot-agent/README.md) | Extension **MIT**; VS Code binary & cloud **Proprietary** | **Supersede** |
| Theia IDE / Theia AI | [theia-ide](./theia-ide/README.md) | Open-source, **EPL-2.0** | **Interop** |
| JetBrains Junie / AI Assistant | [jetbrains-junie](./jetbrains-junie/README.md) | **Proprietary** *(Mellum MoE weights **Apache-2.0**)* | **Interop** |
| Void | [void](./void/README.md) | **Apache-2.0** *(archived 2025–2026)* | **Disqualified** |
| Continue | [continue](./continue/README.md) | **Apache-2.0** *(archived / Cursor acq. 2026)* | **Disqualified** |
| PearAI | [pearai](./pearai/README.md) | Mixed OSS + commercial | **Disqualified** |
| Cursor | [cursor](./cursor/README.md) | **Proprietary** (Anysphere; acq. Continue & Graphite) | **Supersede** |
| Windsurf | [windsurf](./windsurf/README.md) | **Proprietary** *(Cognition acq. late 2025)* | **Supersede** |
| Google Antigravity | [google-antigravity](./google-antigravity/README.md) | **Proprietary** | **Supersede** |
| Kiro | [kiro](./kiro/README.md) | **Proprietary** (AWS) | **Supersede** |
| Trae | [trae](./trae/README.md) | **Proprietary** | **Supersede** |
| Sublime Text | [sublime-text](./sublime-text/README.md) | **Proprietary** *(Sublime HQ; Sublime Merge companion)* | **Supersede** |
| Neovim | [neovim](./neovim/README.md) | Open-source, **Apache-2.0** *(plus legacy Vim charityware)* | **Supersede** |
| LazyVim | [lazyvim](./lazyvim/README.md) | Open-source, **Apache-2.0** *(Lua distro on `lazy.nvim`)* | **Supersede** |
| Doom Emacs | [doom-emacs](./doom-emacs/README.md) | **MIT** framework atop GNU Emacs (**GPL-3.0-or-later**, clean-room only) | **Supersede** |

### 4. Terminal & Headless Coding Agents & Model-Vendor CLIs

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| Goose | [goose](./goose/README.md) | Open-source, **Apache-2.0** (AAIF) | **Foundation** |
| Codex CLI | [codex-cli](./codex-cli/README.md) | Open-source, **Apache-2.0** | **Supersede** |
| ForgeCode | [forgecode](./forgecode/README.md) | Open-source, **Apache-2.0** | **Supersede** |
| OMP / Oh-My-Pi | [omp](./omp/README.md) | Open-source, **MIT** (`cargo-deny` enforced) | **Supersede** |
| DeepSeek Harness | [deepseek-harness](./deepseek-harness/README.md) | Open-source, **MIT** | **Supersede** |
| Aider | [aider](./aider/README.md) | Open-source, **Apache-2.0** *(slowed cadence)* | **Supersede** |
| Plandex | [plandex](./plandex/README.md) | Open-source, **MIT** *(Cloud wound down Oct 2025)* | **Supersede** |
| Command Code | [command-code](./command-code/README.md) | **Proprietary / commercial** | **Supersede** |
| OpenCode | [opencode](./opencode/README.md) | Open-source, **MIT** (`v2.6.4`) | **Supersede** |
| Pi | [pi](./pi/README.md) | Open-source, **MIT** | **Supersede** |
| senpi | [senpi](./senpi/README.md) | Open-source, **MIT** | **Interop** |
| Gemini CLI | [gemini-cli](./gemini-cli/README.md) | **Apache-2.0** | **Interop** |
| Qwen Code | [qwen-code](./qwen-code/README.md) | **Apache-2.0** | **Interop** |
| Mistral Vibe | [mistral-vibe](./mistral-vibe/README.md) | **Apache-2.0** | **Interop** |
| Kimi Code CLI | [kimi-code-cli](./kimi-code-cli/README.md) | **MIT** | **Interop** |
| Claude Code | [claude-code](./claude-code/README.md) | **Proprietary** *(`claude-agent-acp` wrapper **Apache-2.0**)* | **Interop** |
| Kiro CLI | [kiro-cli](./kiro-cli/README.md) | **Proprietary** (AWS) | **Interop** |
| GitHub Copilot CLI | [github-copilot-cli](./github-copilot-cli/README.md) | **Proprietary** | **Interop** |
| Amp | [amp](./amp/README.md) | **Proprietary** | **Interop** |
| Augment CLI | [augment-cli](./augment-cli/README.md) | **Proprietary** | **Interop** |
| Factory Droid | [factory-droid](./factory-droid/README.md) | **Proprietary** CLI *(distinct from Factory SaaS)* | **Interop** |
| Zhipu GLM-5 Harnesses | [glm-5](./glm-5/README.md) | Weights mostly **MIT** *(verify per release)*; API **Commercial** | **Interop** |
| Crush | [crush](./crush/README.md) | Source-available **FSL-1.1-MIT** (2-yr non-compete) | **Disqualified** |
| RA.Aid | [ra-aid](./ra-aid/README.md) | Open-source, **Apache-2.0** *(stagnant mid-2025)* | **Disqualified** |

### 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| Linux Landlock + seccompiler | [linux-landlock-seccompiler](./linux-landlock-seccompiler/README.md) | `landlock` **MIT OR Apache-2.0**; `seccompiler` **Apache-2.0 OR BSD-3-Clause** | **Foundation** |
| Bubblewrap | [bubblewrap](./bubblewrap/README.md) | Open-source, **LGPL-2.1+** | **Interop** |
| Firecracker | [firecracker](./firecracker/README.md) | Open-source, **Apache-2.0** | **Interop** |
| Apple Containerization | [apple-containerization](./apple-containerization/README.md) | Open-source, **Apache-2.0** | **Interop** |
| macOS Seatbelt | [macos-seatbelt](./macos-seatbelt/README.md) | **Proprietary** deprecated macOS facility | **Interop** |
| E2B | [e2b](./e2b/README.md) | Open-source, **Apache-2.0** | **Interop** |
| Coder | [coder](./coder/README.md) | Core **AGPL-3.0**; enterprise **Commercial** | **Interop** |
| DevPod | [devpod](./devpod/README.md) | Open-source, **MPL-2.0** *(stalled mid-2025)* | **Supersede** |
| Daytona | [daytona](./daytona/README.md) | Archived **Apache-2.0**; v2 server **Proprietary** (Jun 2026); SDKs **Apache-2.0** | **Interop** |
| Claude Code Web | [claude-code-web](./claude-code-web/README.md) | **Proprietary** cloud service | **Interop** |
| Codex Cloud | [codex-cloud](./codex-cloud/README.md) | **Proprietary** cloud service | **Interop** |
| GitHub Copilot Coding Agent | [github-copilot-coding-agent](./github-copilot-coding-agent/README.md) | **Proprietary** cloud service | **Interop** |
| Bolt.diy | [bolt-diy](./bolt-diy/README.md) | App **MIT**; `@webcontainer/api` **Proprietary** commercially | **Disqualified** |
| Devin | [devin](./devin/README.md) | **Proprietary** SaaS | **Supersede** |
| Replit Agent | [replit-agent](./replit-agent/README.md) | **Proprietary** SaaS | **Supersede** |
| Factory SaaS | [factory-saas](./factory-saas/README.md) | **Proprietary** SaaS *(distinct from Factory Droid CLI)* | **Supersede** |
| v0 / Bolt.new / Lovable | [v0-bolt-lovable](./v0-bolt-lovable/README.md) | **Proprietary** SaaS | **Supersede** |
| Google Jules | [google-jules](./google-jules/README.md) | **Proprietary** *(shutdown Dec 31, 2026)* | **Disqualified** |
| Firebase Studio | [firebase-studio](./firebase-studio/README.md) | **Proprietary** *(shutdown Mar 22, 2027)* | **Disqualified** |

### 6. Security, Vulnerability & Code-Review Agentic Harnesses

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| ast-grep-core | [ast-grep-core](./ast-grep-core/README.md) | Open-source, **MIT** (`0.51.x` workspace) | **Foundation** |
| CodeRabbit | [coderabbit](./coderabbit/README.md) | **Proprietary** SaaS/CLI/IDE/MCP *(config templates MIT)* | **Supersede** |
| PR-Agent / Qodo | [pr-agent-qodo](./pr-agent-qodo/README.md) | Community **MIT** *(history: Apache->AGPL->MIT)*; Qodo **Proprietary** | **Supersede** |
| Shellphish Artiphishell | [artiphishell](./artiphishell/README.md) | Open-source, **MIT** | **Supersede** |
| Visa VVAH | [visa-vvah](./visa-vvah/README.md) | Open-source, **Apache-2.0** | **Interop** |
| Strix | [strix](./strix/README.md) | Core **Apache-2.0** + managed cloud | **Interop** |
| OSS-Fuzz-Gen | [oss-fuzz-gen](./oss-fuzz-gen/README.md) | Open-source, **Apache-2.0** | **Interop** |
| Claude Code Security | [claude-code-security](./claude-code-security/README.md) | **Proprietary** cloud + CLI/plugins | **Interop** |
| Snyk Agentic Security | [snyk-agentic-security](./snyk-agentic-security/README.md) | **Proprietary** cloud + CLI/MCP | **Interop** |
| Semgrep CE / Pro | [semgrep](./semgrep/README.md) | CE **LGPL-2.1**; Pro **Proprietary**; **Semgrep Rules License v1.0** | **Interop** |
| Shannon | [shannon](./shannon/README.md) | Core **AGPL-3.0** + Pro | **Interop** |
| Buttercup | [buttercup](./buttercup/README.md) | **AGPL-3.0** | **Disqualified** |
| Atlantis | [atlantis](./atlantis/README.md) | Unspecified / mixed research | **Disqualified** |
| CAI | [cai](./cai/README.md) | Split research / commercial | **Disqualified** |
| Big Sleep / XBOW | [big-sleep-xbow](./big-sleep-xbow/README.md) | **Proprietary** | **Disqualified** |
| Greptile / Cursor BugBot / Sourcery / Cubic / Ellipsis / Bito | [closed-pr-review-bots](./closed-pr-review-bots/README.md) | **Proprietary** SaaS | **Supersede** |
| SonarQube | [sonarqube](./sonarqube/README.md) | Community **`LGPL-3.0`**; Dev/Ent/DC **`Proprietary`** | **Supersede** |
| Corgea | [corgea](./corgea/README.md) | **Proprietary** SaaS + CLI + MCP | **Supersede** |
| Aikido Security | [aikido-security](./aikido-security/README.md) | **Proprietary** SaaS + CLI + IDE + MCP | **Supersede** |
| Socket (`socket.dev`) | [socket-dev](./socket-dev/README.md) | **Proprietary** SaaS + Firewall + MCP (`socket-cli` **MIT**) | **Supersede** |
| Endor Labs | [endor-labs](./endor-labs/README.md) | **Proprietary** SaaS + `endorctl` + AURI MCP | **Supersede** |
| RustSec / `cargo-audit` | [rustsec-cargo-audit](./rustsec-cargo-audit/README.md) | **`Apache-2.0 OR MIT`** (`advisory-db`: `CC0-1.0` + `CC-BY-4.0`) | **Foundation** |
| OSV-Scanner / OSV 1.x | [osv-scanner](./osv-scanner/README.md) | **`Apache-2.0`** (data: `CC0-1.0`/`CC-BY-4.0`) | **Foundation** |
| Wiz | [wiz](./wiz/README.md) | **Proprietary** SaaS *(Google Cloud acq. Mar 11, 2026)* | **Interop** |
| Opengrep | [opengrep](./opengrep/README.md) | **`LGPL-2.1`** *(excludes `Semgrep Rules License v1.0`)* | **Interop** |
| Trivy | [trivy](./trivy/README.md) | **`Apache-2.0`** *(separate DB terms)* | **Interop** |
| Syft / Grype | [syft-grype](./syft-grype/README.md) | **`Apache-2.0`** *(separate Grype DB terms)* | **Interop** |
| Gitleaks | [gitleaks](./gitleaks/README.md) | **`MIT`** *(v2+ Action commercial; `p/gitleaks` excluded)* | **Interop** |
| Checkov | [checkov](./checkov/README.md) | **`Apache-2.0`** | **Interop** |
| Falco | [falco](./falco/README.md) | **`Apache-2.0`** (CNCF Graduated) | **Interop** |
| Enterprise AppSec & CNAPP | [enterprise-appsec-cnapp](./enterprise-appsec-cnapp/README.md) | **Proprietary** commercial suites | **Interop** |
| TruffleHog | [trufflehog](./trufflehog/README.md) | **`AGPL-3.0`** *(pre-v3 `GPL-2.0`; Ent. commercial)* | **Disqualified** |

### 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| Agent Skills (AAIF) | [agent-skills](./agent-skills/README.md) | Open standard, **Apache-2.0 / Open Spec** | **Foundation** |
| AGENTS.md | [agents-md](./agents-md/README.md) | Open convention (AAIF) | **Foundation** |
| EGM (Elephant-Goldfish Model) | [egm](./egm/README.md) | Open-source, **Apache-2.0** | **Foundation** |
| OmO / Oh My OpenAgent | [omo](./omo/README.md) | Source-available **`SUL-1.0`** *(non-OSI commercial redistribution ban; `senpi` runtime is **MIT**)* | **Supersede** |
| Get Shit Done | [get-shit-done](./get-shit-done/README.md) | Open-source, **MIT** | **Supersede** |
| Superpowers | [superpowers](./superpowers/README.md) | Open-source, **MIT** | **Supersede** |
| OMC | [omc](./omc/README.md) | Open-source, **MIT** | **Supersede** |
| OMX | [omx](./omx/README.md) | Open-source, **MIT** | **Supersede** |
| BMAD-Method | [bmad-method](./bmad-method/README.md) | Open-source, **MIT** *(trademark note)* | **Supersede** |
| GitHub Spec Kit | [github-spec-kit](./github-spec-kit/README.md) | Open-source, **MIT** | **Supersede** |
| OpenSpec | [openspec](./openspec/README.md) | Open-source, **MIT** | **Supersede** |
| Compound Engineering | [compound-engineering](./compound-engineering/README.md) | Open-source, **MIT** | **Supersede** |
| Traycer | [traycer](./traycer/README.md) | Core desktop **MIT**; sync/inference **Proprietary** | **Supersede** |
| TabbyML | [tabbyml](./tabbyml/README.md) | Core **Apache-2.0**; `ee/` **Proprietary** | **Supersede** |
| Atuin Desktop | [atuin-desktop](./atuin-desktop/README.md) | **Apache-2.0** *(archived Sep 30, 2026)* | **Supersede** |
| Caveman | [caveman](./caveman/README.md) | **`Apache-2.0`** *(from `v3.0.0`; prior `MIT`/`BSL` split)* | **Supersede** |
| Headroom | [headroom](./headroom/README.md) | **`Apache-2.0`** | **Supersede** |
| RTK (Rust Token Killer) | [rtk](./rtk/README.md) | **`Apache-2.0`** core (+ `RTK Pro`) | **Supersede** |
| Context Mode | [context-mode](./context-mode/README.md) | **`ELv2`** *(clean-room only)* | **Supersede** |
| LLMLingua / LLMLingua-2 | [llmlingua](./llmlingua/README.md) | **`MIT`** | **Supersede** |
| Repomix | [repomix](./repomix/README.md) | **`MIT`** | **Supersede** |
| Code2Prompt | [code2prompt](./code2prompt/README.md) | **`MIT`** | **Supersede** |
| Taskmaster | [taskmaster](./taskmaster/README.md) | **Commons Clause** | **Disqualified** |
| Claude Flow | [claude-flow](./claude-flow/README.md) | **MIT** | **Disqualified** |
| MetaGPT / ChatDev | [metagpt-chatdev](./metagpt-chatdev/README.md) | **Apache-2.0** | **Disqualified** |
| Cosine | [cosine](./cosine/README.md) | **Proprietary** | **Disqualified** |

### 8A. Local LLM Inference Engines

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| mistral.rs | [mistral-rs](./mistral-rs/README.md) | Open-source, **MIT** | **Foundation** |
| Candle | [candle](./candle/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| llama.cpp | [llama-cpp](./llama-cpp/README.md) | Open-source, **MIT** | **Interop** |
| Ollama | [ollama](./ollama/README.md) | **MIT** | **Interop** |
| mlx-lm | [mlx-lm](./mlx-lm/README.md) | **MIT** | **Interop** |
| vLLM | [vllm](./vllm/README.md) | **Apache-2.0** | **Interop** |
| LM Studio | [lm-studio](./lm-studio/README.md) | **Proprietary** (free workplace) | **Interop** |

### 8B. Rust Agent SDKs & Cross-Language Frameworks

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| rmcp | [rmcp](./rmcp/README.md) | **Apache-2.0** | **Foundation** |
| genai | [genai](./genai/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| opencode-ai | [opencode-ai](./opencode-ai/README.md) | **MIT** | **Foundation** |
| psychoscript | [psychoscript](./psychoscript/README.md) | **MIT** | **Foundation** |
| Rig | [rig](./rig/README.md) | **MIT** | **Supersede** |
| Kalosm | [kalosm](./kalosm/README.md) | **MIT** | **Supersede** |
| adk-rust | [adk-rust](./adk-rust/README.md) | **Apache-2.0** *(optional vision codec uses SAM License)* | **Supersede** |
| LangGraph / DeepAgents / DBOS | [langgraph-deepagents-dbos](./langgraph-deepagents-dbos/README.md) | **MIT / Apache-2.0** *(LangGraph Platform **Proprietary**)* | **Supersede** |
| OpenAI Agents SDK / Google ADK / AWS Strands / PydanticAI / Smolagents | [cross-lang-agent-sdks](./cross-lang-agent-sdks/README.md) | **MIT / Apache-2.0** | **Supersede** |
| Temporal | [temporal](./temporal/README.md) | **MIT** (`sdk-core` Rust) | **Interop** |
| async-openai | [async-openai](./async-openai/README.md) | **MIT** | **Disqualified** |
| Restate | [restate](./restate/README.md) | **BSL-1.1** | **Disqualified** |
| Claude Agent SDK | [claude-agent-sdk](./claude-agent-sdk/README.md) | **Proprietary** bundled binary | **Disqualified** |
| MS Agent Framework / CrewAI / Mastra | [ms-crewai-mastra](./ms-crewai-mastra/README.md) | **MIT** *(commercial `ee/` tiers)* | **Disqualified** |

### 8C. Memory, QA/Browser, SRE & Evaluation Harnesses

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| Letta (fka MemGPT) | [letta](./letta/README.md) | **Apache-2.0** | **Supersede** |
| Mem0 | [mem0](./mem0/README.md) | **Apache-2.0** | **Interop** |
| Graphiti | [graphiti](./graphiti/README.md) | **Apache-2.0** | **Interop** |
| Cognee | [cognee](./cognee/README.md) | **Apache-2.0** | **Interop** |
| Context7 | [context7](./context7/README.md) | Client **MIT**; hosted backend **Proprietary** | **Interop** |
| anomalyco/browse | [browse](./browse/README.md) | **MIT** | **Interop** |
| Playwright MCP | [playwright-mcp](./playwright-mcp/README.md) | **Apache-2.0** | **Interop** |
| Chrome DevTools MCP | [chrome-devtools-mcp](./chrome-devtools-mcp/README.md) | **Apache-2.0** | **Interop** |
| Browser-Use | [browser-use](./browser-use/README.md) | **MIT** | **Interop** |
| Stagehand | [stagehand](./stagehand/README.md) | **MIT** | **Interop** |
| UI-TARS | [ui-tars](./ui-tars/README.md) | **Apache-2.0** | **Interop** |
| HolmesGPT | [holmesgpt](./holmesgpt/README.md) | **Apache-2.0** | **Interop** |
| k8sgpt | [k8sgpt](./k8sgpt/README.md) | **Apache-2.0** | **Interop** |
| Harbor / Terminal-Bench | [harbor-terminal-bench](./harbor-terminal-bench/README.md) | **Apache-2.0 / MIT** | **Interop** |
| SWE-smith | [swe-smith](./swe-smith/README.md) | **MIT** | **Interop** |
| ADEMark | [ademark](./ademark/README.md) | Code **`Apache-2.0`**; data **`CC-BY-4.0`** *(trademark excluded)* | **Interop** |
| ADE-bench (dbt Labs) | [ade-bench](./ade-bench/README.md) | **`Apache-2.0`** | **Interop** |
| adebench (Memory) | [adebench-memory](./adebench-memory/README.md) | **`MIT`** | **Interop** |
| getzep/zep CE | [zep-ce](./zep-ce/README.md) | **Apache-2.0** *(deprecated)* | **Disqualified** |
| Skyvern | [skyvern](./skyvern/README.md) | **AGPL-3.0** | **Supersede** |
| Anthropic Computer Use / OpenAI CUA | [vendor-cua](./vendor-cua/README.md) | **Proprietary** | **Supersede** |

### 8D. AI-Specific & LLM-Native Programming Languages

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| BAML | [baml](./baml/README.md) | Open-source, **Apache-2.0** | **Foundation** |
| Rattle | [rattle](./rattle/README.md) | Open-source, **Apache-2.0** *(folder-specific exceptions)* (Dec 2026 preview) | **Interop** |
| Blood | [blood](./blood/README.md) | Open-source, **MIT** | **Interop** |
| Fire | [fire](./fire/README.md) | Open-source, **MIT** | **Interop** |
| Jac | [jac](./jac/README.md) | Open-source, **MIT** | **Interop** |
| MoonBit | [moonbit](./moonbit/README.md) | **Apache-2.0** core libs; **Source-Available** compiler | **Interop** |
| LMQL | [lmql](./lmql/README.md) | Open-source, **Apache-2.0** | **Supersede** |

### 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| OpenTelemetry GenAI | [opentelemetry-genai](./opentelemetry-genai/README.md) | **Apache-2.0** (`semantic-conventions-genai`, v1.42.0 Jun 2026) | **Foundation** |
| models.dev | [models-dev](./models-dev/README.md) | Open-source, **MIT** | **Foundation** |
| Official MCP Registry | [official-mcp-registry](./official-mcp-registry/README.md) | **Apache-2.0** *(legacy MIT; docs CC-BY-4.0)* | **Supersede** |
| ToolHive | [toolhive](./toolhive/README.md) | **Apache-2.0** | **Interop** |
| Langfuse | [langfuse](./langfuse/README.md) | **MIT** core + commercial `ee/` *(ClickHouse acq. Jan 2026)* | **Interop** |
| Arize Phoenix | [arize-phoenix](./arize-phoenix/README.md) | **ELv2** server; clients & OpenInference **Apache-2.0** | **Interop** |
| Opik (Comet) | [opik](./opik/README.md) | **Apache-2.0** | **Interop** |
| Inspect AI (UK AISI) | [inspect-ai](./inspect-ai/README.md) | **MIT** | **Interop** |
| Promptfoo | [promptfoo](./promptfoo/README.md) | **MIT** *(OpenAI acq. Mar 2026)* | **Interop** |
| OpenRouter | [openrouter](./openrouter/README.md) | **Proprietary** SaaS | **Interop** |
| Portkey Gateway | [portkey-gateway](./portkey-gateway/README.md) | **MIT** core (+ commercial cloud plane) | **Interop** |
| OpenCode Auth Rotation Plugins | [opencode-auth-plugins](./opencode-auth-plugins/README.md) | **`MIT`** *(core `v2.6.4` + plugins)* | **Supersede** |
| Bifrost | [bifrost](./bifrost/README.md) | **`Apache-2.0`** | **Interop** |
| CLIProxyAPI | [cliproxyapi](./cliproxyapi/README.md) | **`MIT`** *(provider ToS risk)* | **Disqualified** |
| LiteLLM | [litellm](./litellm/README.md) | MIT core + proprietary `enterprise/` | **Disqualified** |
| Braintrust | [braintrust](./braintrust/README.md) | **Proprietary** SaaS | **Disqualified** |
| Smithery | [smithery](./smithery/README.md) | CLI **AGPL-3.0**; proxy shut down *(Arcade.dev acq. Aug 2026)* | **Disqualified** |
| Glama | [glama](./glama/README.md) | **Proprietary** SaaS | **Disqualified** |

### 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| DuckDB | [duckdb](./duckdb/README.md) | **MIT** | **Foundation** |
| SQLx | [sqlx](./sqlx/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| Diesel | [diesel](./diesel/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| SeaORM | [seaorm](./seaorm/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| Dolt / DoltgreSQL + dolt-mcp | [dolt-doltgresql](./dolt-doltgresql/README.md) | **Apache-2.0** | **Interop** |
| DBHub | [dbhub](./dbhub/README.md) | **MIT** | **Interop** |
| dbt OSS v2.0 + dbt-mcp | [dbt-oss](./dbt-oss/README.md) | `dbt OSS` **Apache-2.0**; `dbt-mcp` **Apache-2.0** *(verified)* | **Interop** |
| Supabase MCP | [supabase-mcp](./supabase-mcp/README.md) | **Apache-2.0** *(Cloud SaaS separate)* | **Interop** |
| Neon | [neon](./neon/README.md) | `neon` **Apache-2.0**; MCP **MIT** *(Databricks acq. May 2025; managed SaaS)* | **Interop** |
| Atlas Community | [atlas-community](./atlas-community/README.md) | Source/Community **Apache-2.0**; **default prebuilt binaries = Ariga EULA** | **Interop** |
| WrenAI | [wrenai](./wrenai/README.md) | `core/`/`sdk/`/`skills/` **Apache-2.0**; `docs/` `CC-BY-4.0`; root carries preemptive **`LICENSE-AGPL-3.0`** | **Interop** |
| Prisma | [prisma](./prisma/README.md) | Core ORM **Apache-2.0** *(`prisma/mcp` archived; `mcp.prisma.io` **Proprietary**)* | **Interop** |
| Drizzle | [drizzle](./drizzle/README.md) | Core ORM **Apache-2.0** *(Drizzle Studio **Proprietary**)* | **Interop** |
| Vanna | [vanna](./vanna/README.md) | **MIT** *(archived read-only Mar 29, 2026)* | **Disqualified** |

### 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| OpenPencil | [openpencil](./openpencil/README.md) | Core/MCP **MIT**; Cloud **Apache-2.0** | **Supersede** |
| OpenCode Mobile | [opencode-mobile](./opencode-mobile/README.md) | Open-source, **MIT** | **Supersede** |
| Pencil.dev | [pencil-dev](./pencil-dev/README.md) | **Proprietary** (open `.pen` JSON format) | **Supersede** |
| Builder.io Fusion / Visual Copilot | [builder-io](./builder-io/README.md) | **Proprietary** *(Mitosis compiler **MIT**)* | **Supersede** |
| Android Studio Gemini | [android-studio-gemini](./android-studio-gemini/README.md) | **Proprietary** | **Supersede** |
| Bevy BRP / bevy_brp_mcp | [bevy-brp](./bevy-brp/README.md) | **MIT OR Apache-2.0** | **Interop** |
| Figma MCP | [figma-mcp](./figma-mcp/README.md) | **Proprietary** | **Interop** |
| Figma Code Connect | [figma-code-connect](./figma-code-connect/README.md) | **MIT** | **Interop** |
| Penpot MCP | [penpot-mcp](./penpot-mcp/README.md) | **MPL-2.0** | **Interop** |
| Expo MCP | [expo-mcp](./expo-mcp/README.md) | **MIT** *(hosted service quota-limited)* | **Interop** |
| Xcode Intelligence / xcrun mcpbridge | [xcode-mcpbridge](./xcode-mcpbridge/README.md) | **Proprietary** (Apple EULA) | **Interop** |
| Unity AI / Unity MCP | [unity-mcp](./unity-mcp/README.md) | Official CLI **Proprietary**; `CoplayDev` **MIT**; `IvanMurzak` **Apache-2.0** | **Interop** |
| Godot MCP | [godot-mcp](./godot-mcp/README.md) | Godot **MIT** *(Jun 2026 policy: core PRs no AI)*; `Coding-Solo` **MIT**; `IvanMurzak` **Apache-2.0** | **Interop** |
| Storybook @storybook/addon-mcp | [storybook-mcp](./storybook-mcp/README.md) | **MIT** | **Interop** |
| Darkline | [darkline](./darkline/README.md) | Open-source, **Apache-2.0** | **Interop** |
| Isocast | [isocast](./isocast/README.md) | Open-source, **Apache-2.0** | **Interop** |
| Fiend | [fiend](./fiend/README.md) | Open-source *(verify repo license file)* | **Interop** |
| Baku | [baku](./baku/README.md) | Open-source, **`GPL-3.0-or-later`** | **Interop** |

### 12. CI/CD, Build, Monorepo & Release Automation (Domain D)

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| Mergify | [mergify](./mergify/README.md) | **Proprietary** core (closed since 2022) | **Supersede** |
| sccache | [sccache](./sccache/README.md) | **Apache-2.0** | **Interop** |
| cargo-nextest | [cargo-nextest](./cargo-nextest/README.md) | **MIT OR Apache-2.0** | **Interop** |
| Buck2 | [buck2](./buck2/README.md) | **MIT OR Apache-2.0** | **Interop** |
| Bazel | [bazel](./bazel/README.md) | **Apache-2.0** *(some installer/classpath items GPLv2+CE)* | **Interop** |
| Dagger | [dagger](./dagger/README.md) | **Apache-2.0** | **Interop** |
| Nx + nx-mcp | [nx-mcp](./nx-mcp/README.md) | **MIT** *(Nx Cloud optional SaaS)* | **Interop** |
| Turborepo | [turborepo](./turborepo/README.md) | **MIT** *(Vercel Remote Cache optional SaaS)* | **Interop** |
| Buildkite | [buildkite](./buildkite/README.md) | SaaS **Proprietary**; `agent` & `buildkite-mcp-server` **MIT** | **Interop** |
| Dependabot | [dependabot](./dependabot/README.md) | Core **MIT**; hosted GitHub **Proprietary** | **Interop** |
| Strobe | [strobe](./strobe/README.md) | Open-source, **MIT** | **Interop** |
| SST | [sst](./sst/README.md) | Open-source, **MIT** | **Interop** |
| dagger/container-use | [container-use](./container-use/README.md) | **Apache-2.0** *(archived Dec 3, 2026)* | **Disqualified** |
| Earthly | [earthly](./earthly/README.md) | **MPL-2.0** *(sunset Jul 16, 2025)* | **Disqualified** |
| Renovate | [renovate](./renovate/README.md) | **AGPL-3.0** | **Disqualified** |
| bacon | [bacon](./bacon/README.md) | **AGPL-3.0** | **Disqualified** |

### 13. Voice-First Coding, Dictation & Accessibility (Domain E)

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| AccessKit | [accesskit](./accesskit/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| Silero VAD | [silero-vad](./silero-vad/README.md) | **MIT** | **Foundation** |
| sherpa-onnx | [sherpa-onnx](./sherpa-onnx/README.md) | **Apache-2.0** *(verify `espeak-ng` GPL-3.0 flags if TTS enabled)* | **Foundation** |
| Parakeet TDT 0.6B ONNX | [parakeet-tdt-0-6b-onnx](./parakeet-tdt-0-6b-onnx/README.md) | Weights **`CC-BY-4.0`** (external download); crate **MIT OR Apache-2.0** | **Foundation** |
| whisper-rs / whisper.cpp | [whisper-rs](./whisper-rs/README.md) | `whisper.cpp`/weights **MIT**; `whisper-rs` **`Unlicense`** | **Foundation** |
| Kokoro-82M TTS | [kokoro-82m-tts](./kokoro-82m-tts/README.md) | Weights **Apache-2.0** *(default G2P uses `espeak-ng` **GPL-3.0-or-later**)* | **Foundation** |
| Hex | [hex](./hex/README.md) | Open-source, **MIT** | **Supersede** |
| Pipecat (Daily) | [pipecat](./pipecat/README.md) | **BSD-2-Clause** | **Supersede** |
| Wispr Flow / Talon Voice / Superwhisper | [wispr-flow-talon-superwhisper](./wispr-flow-talon-superwhisper/README.md) | **Proprietary** SaaS / EULA | **Supersede** |
| LiveKit Agents | [livekit-agents](./livekit-agents/README.md) | Core **Apache-2.0**; **turn-detection weights restricted** (LiveKit Model License: LiveKit Agents framework only) | **Interop** |
| Piper TTS | [piper-tts](./piper-tts/README.md) | **`GPL-3.0-or-later`** (`espeak-ng` GPL-3.0; individual voice models carry dataset-dependent licenses; legacy MIT `rhasspy/piper` archived) | **Disqualified** |

### 14. Formal Verification, Proof Assistants & Static Analysis (Domain F)

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| proptest / cargo-fuzz | [proptest-cargo-fuzz](./proptest-cargo-fuzz/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| bolero / turmoil | [bolero-turmoil](./bolero-turmoil/README.md) | **MIT** | **Foundation** |
| Tear | [tear](./tear/README.md) | Open-source, **MIT** | **Foundation** |
| Z3 SMT Solver | [z3-smt-solver](./z3-smt-solver/README.md) | **MIT** | **Foundation** |
| harper-core | [harper-core](./harper-core/README.md) | **Apache-2.0** | **Foundation** |
| ASD-STE100 Linters (Vale / ste_checker / HyperSTE) | [asd-ste100-linters](./asd-ste100-linters/README.md) | ASD Copyright / MIT / BlueOak-1.0.0 / Proprietary | **Supersede** |
| Miri | [miri](./miri/README.md) | **MIT OR Apache-2.0** | **Interop** |
| Lean 4 (+ Pantograph / LeanDojo-v2) | [lean-4](./lean-4/README.md) | Lean 4 & Pantograph **Apache-2.0**; LeanDojo-v2 **MIT** | **Interop** |
| Verus | [verus](./verus/README.md) | **MIT** *(Z3 MIT; logos `CC-BY-4.0`)* | **Interop** |
| Kani | [kani](./kani/README.md) | Kani **MIT OR Apache-2.0** *(backend **CBMC = BSD-4-Clause**)* | **Interop** |
| Dafny | [dafny](./dafny/README.md) | **MIT** *(Boogie/Z3 MIT)* | **Interop** |
| Meta Infer | [meta-infer](./meta-infer/README.md) | **MIT** | **Interop** |
| Creusot / Rocq (ex-Coq) | [creusot-rocq](./creusot-rocq/README.md) | **`LGPL-2.1`** *(Creusot's Why3 = LGPL-2.1)* | **Disqualified** |
| CBMC | [cbmc](./cbmc/README.md) | **`BSD-4-Clause`** (advertising clause) | **Disqualified** |
| CodeQL | [codeql](./codeql/README.md) | Queries **MIT**; **CLI/engine Proprietary** | **Disqualified** |

### 15. Local Model Fine-Tuning, Distillation & On-Device Routing (Domain G)

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| llguidance | [llguidance](./llguidance/README.md) | **MIT** *(incl. `derivre`)* | **Foundation** |
| fastembed-rs | [fastembed-rs](./fastembed-rs/README.md) | **Apache-2.0** (`v4.0+`; `v3.x` **MIT**) | **Foundation** |
| ort | [ort](./ort/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| llama-swap | [llama-swap](./llama-swap/README.md) | **MIT** | **Supersede** |
| Jan | [jan](./jan/README.md) | **Apache-2.0** *(relicensed from AGPLv3 May 2025)* | **Supersede** |
| Exo | [exo](./exo/README.md) | v1.0+ **Apache-2.0** *(older `ex-exo` GPL-3.0)* | **Interop** |
| Unsloth | [unsloth](./unsloth/README.md) | Core (`unsloth/*`, `tests/*`, `scripts/*`) **Apache-2.0**; **Studio/UI/`unsloth_cli` `AGPL-3.0`** | **Interop** |
| Axolotl | [axolotl](./axolotl/README.md) | **Apache-2.0** | **Interop** |
| TRL | [trl](./trl/README.md) | **Apache-2.0** | **Interop** |
| Llamafile | [llamafile](./llamafile/README.md) | **Apache-2.0** (`llama.cpp`/`whisper.cpp` deltas **MIT**) | **Interop** |
| xgrammar | [xgrammar](./xgrammar/README.md) | **Apache-2.0** | **Interop** |
| GPT4All | [gpt4all](./gpt4all/README.md) | **MIT** *(slowed since Feb 2025)* | **Disqualified** |
| outlines | [outlines](./outlines/README.md) | **Apache-2.0** | **Disqualified** |

### 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| iroh | [iroh](./iroh/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| OpenTunnel | [opentunnel](./opentunnel/README.md) | Open-source, **MIT** | **Supersede** |
| webrtc-rs | [webrtc-rs](./webrtc-rs/README.md) | **MIT OR Apache-2.0** | **Foundation** |
| livekit-webrtc | [livekit-webrtc](./livekit-webrtc/README.md) | **Apache-2.0** | **Foundation** |
| LiveKit SFU Server | [livekit-sfu-server](./livekit-sfu-server/README.md) | **Apache-2.0** | **Interop** |
| loro / automerge / yrs | [loro-automerge-yrs](./loro-automerge-yrs/README.md) | `loro` **MIT OR Apache-2.0**; `automerge`/`yrs` **MIT** | **Foundation** |
| Radicle (`radicle-cob`) | [radicle](./radicle/README.md) | **`MIT OR Apache-2.0`** | **Foundation** |
| rqbit (`librqbit`) / mtorrent | [rqbit-mtorrent](./rqbit-mtorrent/README.md) | **`Apache-2.0`** | **Foundation** |
| git-bug | [git-bug](./git-bug/README.md) | **`GPL-3.0`** *(clean-room only)* | **Supersede** |
| git-appraise | [git-appraise](./git-appraise/README.md) | **`Apache-2.0`** | **Supersede** |
| Git 3.0 CLI & Spec | [git-3-0](./git-3-0/README.md) | Spec public; `git` CLI **`GPL-2.0`** | **Interop** |
| Jujutsu | [jujutsu](./jujutsu/README.md) | **Apache-2.0** (`jj-lib` `=0.48.x`, unstable API) | **Interop** |
| Tree-sitter | [tree-sitter](./tree-sitter/README.md) | **MIT** (`0.25–0.27.x`; audit each C grammar license) | **Foundation** |
| SCIP | [scip](./scip/README.md) | **Apache-2.0** (indep. gov. Mar 2026) | **Foundation** |
| LSIF / stack-graphs | [lsif-stack-graphs](./lsif-stack-graphs/README.md) | Archived upstream | **Disqualified** |
| Local Hybrid BM25 + Vector + RRF | [local-hybrid-bm25-vector-rrf](./local-hybrid-bm25-vector-rrf/README.md) | **MIT / Apache-2.0** | **Foundation** |
| Zoekt | [zoekt](./zoekt/README.md) | **Apache-2.0** | **Interop** |
| LSP & DAP | [lsp-dap](./lsp-dap/README.md) | Open specs (**MIT** / `CC-BY`) | **Foundation** |
| MCP (AAIF) | [mcp](./mcp/README.md) | **Apache-2.0** | **Foundation** |
| ACP (Zed/JetBrains) | [acp](./acp/README.md) | **Apache-2.0** | **Foundation** |
| A2A (Linux Foundation) | [a2a](./a2a/README.md) | **Apache-2.0** | **Interop** |
| OSC 7501 / 7577 / 133 | [osc-7501-7577-133](./osc-7501-7577-133/README.md) | Open terminal escape specs (7501 Oct 2026) | **Foundation** |
| WASM / WASI Component Model (0.2 & 0.3) | [wasm-wasi](./wasm-wasi/README.md) | `wasmtime` **Apache-2.0 WITH LLVM-exception** | **Foundation** |
| GitButler | [gitbutler](./gitbutler/README.md) | Source-available **`FSL-1.1-MIT`** | **Supersede** |
| Graphite | [graphite](./graphite/README.md) | **Proprietary** (Cursor acq.) | **Supersede** |
| Nightmail | [nightmail](./nightmail/README.md) | Open-source, **MIT** | **Disqualified** |

### 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum

| Tool / Surface | Dossier | License | Verdict |
| :--- | :--- | :--- | :--- |
| cedar-policy (Cedar) | [cedar-policy](./cedar-policy/README.md) | CNCF Sandbox (Oct 2025), **Apache-2.0** | **Foundation** |
| agentgateway | [agentgateway](./agentgateway/README.md) | Linux Foundation / AAIF, **Apache-2.0** | **Interop** |
| kube-rs | [kube-rs](./kube-rs/README.md) | CNCF Sandbox, **Apache-2.0** | **Foundation** |
| async-nats | [async-nats](./async-nats/README.md) | CNCF Graduated, **Apache-2.0** | **Foundation** |
| nats-server | [nats-server](./nats-server/README.md) | CNCF Graduated, **Apache-2.0** | **Interop** |
| sigstore | [sigstore](./sigstore/README.md) | **OpenSSF** (Linux Foundation), **mixed permissive** (`Apache-2.0`, `BSD-3-Clause` for `sigstore-sign`, `MIT`) | **Foundation** |
| cosign | [cosign](./cosign/README.md) | **OpenSSF** (Linux Foundation), **Apache-2.0** | **Interop** |
| Agent Substrate | [agent-substrate](./agent-substrate/README.md) | CNCF Sandbox, **Apache-2.0** (Google / gVisor) | **Interop** |
| kagent | [kagent](./kagent/README.md) | CNCF Sandbox, **Apache-2.0** | **Interop** |
| kgateway | [kgateway](./kgateway/README.md) | CNCF Sandbox, **Apache-2.0** | **Interop** |
| wasmCloud | [wasmcloud](./wasmcloud/README.md) | CNCF Incubating (Nov 2024), **Apache-2.0** | **Interop** |
| containerd / BuildKit / Kata Containers / gVisor | [containerd-buildkit-kata-gvisor](./containerd-buildkit-kata-gvisor/README.md) | CNCF Graduated / **Apache-2.0** | **Interop** |
| Argo Workflows / Tekton | [argo-workflows-tekton](./argo-workflows-tekton/README.md) | CNCF Graduated, **Apache-2.0** | **Interop** |
| SPIFFE / SPIRE | [spiffe-spire](./spiffe-spire/README.md) | CNCF Graduated, **Apache-2.0** | **Interop** |
| OPA | [opa](./opa/README.md) | CNCF Graduated, **Apache-2.0** | **Interop** |
| k3s / kind / Cilium / Tetragon / Prometheus | [k3s-kind-cilium-tetragon-prometheus](./k3s-kind-cilium-tetragon-prometheus/README.md) | CNCF / **Apache-2.0** | **Interop** |
| OpenAuth | [openauth](./openauth/README.md) | Open-source, **MIT** | **Interop** |
| Wrath | [wrath](./wrath/README.md) | Open-source, **Apache-2.0** | **Supersede** |
