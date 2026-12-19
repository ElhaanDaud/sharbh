# Sharbh Extensive Feature Matrix

* **Author:** Sarvex
* **Date:** 2026-12-19
* **Phase:** Full Vision Induction (release slicing deferred)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Features Index](./README.md) | [README](../README.md) | [Design Matrix](../design/landscape.md) | [Design Index](../design/INDEX.md) | [ADR Index](../adr/README.md)

Status markers: `Native` (built-in pure Rust), `Plugin` (requires third-party add-on), `Partial` (limited scope), `Cloud` (hosted service required), `External` (separate runtime or CLI), and `None` (absent).

---

## 1. Master Cross-ADE Feature Matrix (15 Domains, 78 Features)

### 1.1 GPU Terminal and Persistent Multiplexer

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Persistent workspace-group PTY mux | `Native` | `None` | `None` | `Partial` (`opencode-pty`) | `Native` (`orca-terminal-host`) | `None` | `Partial` (session restore) | `ade-pty-shim` ([spec](./terminal.md)) |
| Survives daemon restart (`N-1` skew) | `Native` | `None` | `None` | `Partial` | `Native` | `None` | `Partial` | `ade-pty-shim` ([spec](./terminal.md)) |
| Live binary swap (`prepareHandover`) | `Native` | `None` | `None` | `None` | `Native` (4 MiB swap) | `None` | `None` | `ade-pty-shim` ([spec](./terminal.md)) |
| `OSC 133` / `7501` / `7577` agent blocks | `Native` | `Partial` | `None` | `Partial` | `Native` (`OSC 7501`) | `Partial` | `Native` (proprietary blocks) | `ade-pty-shim` ([spec](./terminal.md)) |
| Pure-Rust VT + opt `libghostty-vt` | `Native` | `Native` (`alacritty`) | `External` (`xterm.js`) | `External` (`xterm.js`/host) | `External` (split JS-VT) | `External` (host TTY) | `Native` / `External` | `VtBackend` (`ADR-0005`) |
| Under `15 MB` base mux RSS | `Native` | `None` | `None` | `Partial` | `None` (Electron host) | `None` | `None` | `ade-pty-shim` ([spec](./terminal.md)) |

### 1.2 Code Editor, AST, and Morphing UI

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Electron-free GPU desktop client | `Native` (`gpui`; macOS, Windows, Linux) | `Native` (`gpui`) | `None` (Electron) | `Partial` (`opencode-desktop`) | `None` (Electron) | `None` (CLI / app) | `Native` (Warp) / `None` (Wave) | `ade-ui` (`ADR-0001`) |
| First-class SSH/CLI `Ratatui` TUI | `Native` (macOS, Windows, Linux) | `None` | `None` | `Native` (OpenTUI) | `None` | `Native` (TUI) | `None` | `ade-tui` ([spec](./editor.md)) |
| Morphing workspace layouts | `Native` | `Partial` | `Partial` | `Partial` | `Partial` | `None` | `Partial` (widgets) | `ade-ui` ([spec](./editor.md)) |
| Rope text buffer (`ropey` + typed offsets) | `Native` | `Native` (`SumTree`) | `External` (Monaco) | `Partial` | `External` (Monaco) | `None` | `Partial` | `ade-editor-core` (`ADR-0004`) |
| Live `Tree-sitter` + `SCIP` + LRU `LSP` | `Native` | `Native` | `Native` (VS Code) | `None` (`v2.6.4` no LSP) | `External` | `External` (MCP/shell) | `None` | `ade-index-worker` ([spec](./editor.md)) |
| Throttled `AccessKit` (`10–15 Hz`) | `Native` | `Partial` | `Partial` (Electron) | `None` | `Partial` | `Partial` | `Partial` | `ade-ui` (`ADR-0001`) |

### 1.3 Multi-Agent Orchestration and Task DAG

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Durable SQLite-WAL Task DAG IR | `Native` | `None` | `None` | `Partial` (SQLite inbox) | `Native` (Run/Task/Gate) | `Partial` | `Partial` | `ade-kernel` ([spec](./orchestration.md)) |
| Single-active-lease claiming | `Native` | `None` | `None` | `None` | `Partial` | `None` | `None` | `ade-kernel` ([spec](./orchestration.md)) |
| `ultrawork` / `mass ulw` fan-out | `Native` | `None` | `Partial` (bg agents) | `Native` (OmO `SUL-1.0`) | `Native` | `Partial` (subagents) | `Partial` | `ade-kernel` ([spec](./orchestration.md)) |
| Live visual DAG (`Herdr`-style) | `Native` | `None` | `None` | `Native` (`Herdr DAG`) | `Partial` (sidecar list) | `None` | `None` | `ade-ui` ([spec](./orchestration.md)) |
| Cold-context EGM adversarial review | `Native` (`Apache-2.0`) | `None` | `None` | `Partial` (`/hyperplan`) | `None` | `Plugin` | `None` | `ade-agent-worker` ([spec](./orchestration.md)) |
| Read-only advisory sidecar (`TrustRank`) | `Native` | `None` | `None` | `Native` (`Kibitzer`) | `Partial` (50 ms watcher) | `None` | `None` | `ade-agent-worker` ([spec](./orchestration.md)) |

### 1.4 Token Saving and Context Optimization

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Prefix KV-cache stabilization | `Native` | `Partial` | `Cloud` | `Partial` | `None` | `Partial` | `None` | `ade-agent-worker` ([spec](./tokens.md)) |
| Native PTY shell noise filter (`RTK`-class) | `Native` | `None` | `Plugin` | `Plugin` | `None` | `Plugin` (`rtk`) | `None` | `ade-pty-shim` ([spec](./tokens.md)) |
| JSON array collapse (`SmartCrusher`-class) | `Native` | `None` | `Plugin` | `Plugin` | `None` | `Plugin` (`headroom`) | `None` | `ade-agent-worker` ([spec](./tokens.md)) |
| Lossless `CAS` + `read_cas_span` recovery | `Native` | `None` | `Plugin` | `Plugin` | `None` | `Plugin` (`headroom`/`caveman`) | `None` | `ade-agent-worker` ([spec](./tokens.md)) |
| SQLite FTS5/BM25 payload virtualization | `Native` | `None` | `Plugin` | `Plugin` | `None` | `Plugin` (`context-mode`) | `None` | `ade-index-worker` ([spec](./tokens.md)) |
| Under `1k`-token prompt + `SKILL.md` stubs | `Native` | `None` | `Partial` | `Partial` | `Native` (hybrid stubs) | `Partial` (`19.5K+` tax) | `None` | `ade-agent-worker` ([spec](./tokens.md)) |
| Human-facing ASD-STE100 separation | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sf-worker` ([spec](./tokens.md)) |

### 1.5 Auth Rotation, Multi-Account, and Provider Routing

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| OS-keyring vault (zero plaintext SQLite) | `Native` | `Native` | `Native` | `None` (`sql.ts` plaintext) | `Partial` (`0600` files) | `Partial` | `Cloud` | `ade-sandbox` ([spec](./auth.md)) |
| Multi-key and multi-org pooling | `Native` | `None` | `Cloud` | `Plugin` (`balancer`) | `None` | `None` | `Cloud` | `ade-llm-worker` ([spec](./auth.md)) |
| Cache-affinity `sticky-cache` pinning | `Native` | `None` | `Cloud` | `Partial` (`antigravity`) | `None` | `None` | `None` | `ade-llm-worker` ([spec](./auth.md)) |
| `429`/`529`/`5xx` cooldown quarantine | `Native` | `None` | `Cloud` | `Plugin` (`failover`) | `None` | `Partial` (same-model backoff) | `Cloud` | `ade-llm-worker` ([spec](./auth.md)) |
| Single-flight OAuth PKCE/DPoP refresh | `Native` | `Partial` | `Cloud` | `Partial` (race risk) | `None` | `Partial` | `Cloud` | `ade-sandbox` ([spec](./auth.md)) |
| Intent fallback ladder + local spillback | `Native` | `None` | `Cloud` | `Native` (OmO chains) | `None` | `None` | `Cloud` | `ade-llm-worker` ([spec](./auth.md)) |

### 1.6 Security, Sandboxing, and Policy Gate

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Three orthogonal control axes | `Native` | `None` | `None` | `None` | `None` (Full Access default) | `Partial` | `None` | `ade-sandbox` ([spec](./security.md)) |
| Z3-checked `Cedar` + deny-wins `OPA` | `Native` | `None` | `None` | `None` | `None` (fail-open hooks) | `None` | `None` | `ade-sandbox` ([spec](./security.md)) |
| Local-CA credential-injecting proxy | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sandbox` ([spec](./security.md)) |
| SSRF CIDR block + DNS rebinding pin | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sandbox` ([spec](./security.md)) |
| Untrusted-read taint egress forbid | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sandbox` ([spec](./security.md)) |
| `WASI 0.3` + confined `psychoscript` PTC | `Native` | `Partial` (`WASM`) | `None` | `Partial` (`psychoscript`) | `None` | `None` | `None` | `ade-wasm-worker` (`ADR-0007`) |

### 1.7 Verification, Blind Holdouts, and Formal Proofs

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Separate-namespace `ade-oracle` holdout | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-oracle` ([spec](./verification.md)) |
| `Bucket D` / `Bucket N` separation | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-oracle` ([spec](./verification.md)) |
| Three risk-tiered verification lanes | `Native` | `None` | `None` | `Partial` | `None` | `None` | `None` | `ade-sf-worker` ([spec](./verification.md)) |
| Eight `VerificationEnvelope` statuses | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sf-worker` ([spec](./verification.md)) |
| `Verus` / `Lean 4` / `Kani` / `Z3` bridge | `External` (`Interop`) | `None` | `None` | `None` | `None` | `External` | `None` | `ade-sf-worker` ([spec](./verification.md)) |
| Append-only hash-chained `ade-audit.db` | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-daemon` ([spec](./verification.md)) |

### 1.8 Native VCS, Git 3.0, Worktrees, and Refinery

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Git 3.0 (`SHA-1` and `SHA-256`) | `Native` (`gix` + `git`/`jj`) | `Partial` | `Partial` | `Partial` | `Partial` | `External` (`git`) | `External` | `ade-vcs` ([spec](./vcs.md)) |
| CoW worktrees (`clonefile` / `FICLONE`) | `Native` | `Partial` | `Partial` | `Partial` | `Native` | `Partial` | `None` | `ade-vcs` ([spec](./vcs.md)) |
| Local Refinery merge queue | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-vcs` ([spec](./vcs.md)) |
| Two-phase `HolisticCheckpoint` | `Native` | `None` | `Partial` | `Partial` (shadow-Git) | `Partial` | `Partial` | `None` | `ade-kernel` ([spec](./vcs.md)) |
| First-class `ChangeId` history graph | `Native` | `Partial` | `None` | `None` | `None` | `None` | `None` | `ade-vcs` ([spec](./vcs.md)) |

### 1.9 Local LLM Inference, Constrained Decoding, and Distillation

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Pure-Rust `opencode-ai` (38 providers) | `Native` | `Partial` | `Cloud` | `Native` | `Partial` | `None` (vendor lock) | `Cloud` | `ade-llm-worker` (`ADR-0006`) |
| `mistral.rs` / `llama-server` / `mlx-lm` | `Native` / `External` | `Partial` (Ollama) | `None` | `Partial` (Ollama) | `None` | `None` | `None` | `ade-llm-worker` ([spec](./compute.md)) |
| `llguidance` constrained decoding | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-llm-worker` ([spec](./compute.md)) |
| Host VRAM lease + 5 s unload ack | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-kernel` ([spec](./compute.md)) |
| Local distillation and router tuning | `Native` / `External` | `None` | `Cloud` | `None` | `None` | `None` | `None` | `ade-llm-worker` ([spec](./compute.md)) |

### 1.10 Collaboration, CRDT, and Built-in Audio/Video

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `loro` CRDT (Eg-walker [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1)) | `Native` | `Native` (custom CRDT) | `None` | `None` | `None` | `None` | `None` | `ade-collab-worker` (`ADR-0002`) |
| `iroh` QUIC P2P mesh (no SaaS required) | `Native` | `Cloud` (Zed server) | `Cloud` | `None` | `Cloud` (`orca-cloud`) | `None` | `Cloud` | `ade-collab-worker` ([spec](./collaboration.md)) |
| Built-in text, audio, and video rooms | `Native` (`webrtc-rs`) | `Native` (audio/screen) | `None` | `None` | `None` | `None` | `None` | `ade-collab-worker` ([spec](./collaboration.md)) |
| Offline-queued `iroh` mailboxes | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-collab-worker` ([spec](./collaboration.md)) |
| Optional `livekit-webrtc` team rooms | `External` | `Native` (LiveKit) | `None` | `None` | `None` | `None` | `None` | `ade-collab-worker` ([spec](./collaboration.md)) |

### 1.11 Voice Coding, Dictation, and Accessibility

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Always-ready `10–15 MB` `Silero VAD` | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-voice-worker` ([spec](./collaboration.md)) |
| On-demand local `Parakeet INT8` STT | `Native` | `None` | `Cloud` | `Partial` (`hex`) | `None` | `Cloud` / `Plugin` | `Cloud` | `ade-voice-worker` ([spec](./collaboration.md)) |
| Voice `Non-Reversible` confirm gate | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-voice-worker` ([spec](./collaboration.md)) |
| Live mic and VAD `ICONOGRAPHY` badges | `Native` | `Partial` | `Partial` | `None` | `None` | `None` | `None` | `ade-ui` ([ICONOGRAPHY](../design/ICONOGRAPHY.md)) |

### 1.12 Skills, Specs, ASD-STE100, and Benchmarks

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Built-in `SKILL.md` progressive loader | `Native` | `Partial` | `Partial` | `Native` | `Native` | `Native` | `Partial` | `ade-agent-worker` ([spec](./tokens.md)) |
| `ade-ste-lint` (`harper-core`, STE-100) | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sf-worker` ([spec](./verification.md)) |
| SHA-256 `instruction_blob` delta sync | `Native` | `None` | `None` | `Native` | `None` | `None` | `None` | `ade-agent-worker` ([spec](./tokens.md)) |
| `ADEMark`, `ADE-bench`, `adebench` CI | `External` (`Interop`) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sf-worker` ([spec](./tokens.md)) |
| `models.dev` offline cost catalog | `Native` (`Foundation`) | `Partial` | `Cloud` | `Native` | `Partial` | `None` | `Cloud` | `ade-llm-worker` ([spec](./auth.md)) |

### 1.13 Database Branching and Data Agents

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Four single-writer SQLite DBs | `Native` | `Partial` | `Partial` | `Partial` (single DB) | `Partial` | `None` | `Partial` | `ade-daemon` ([spec](./vcs.md)) |
| `DbBranchProvider` (`Dolt` / `Neon`) | `External` (`Interop`) | `None` | `None` | `None` | `None` | `External` (MCP) | `None` | `ade-vcs` ([spec](./vcs.md)) |
| Embedded `duckdb` local telemetry | `Native` (`Foundation`) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-telemetry` ([spec](./compute.md)) |

### 1.14 Cluster Burst, CNCF, and Zero-K8s-Tax Continuum

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Zero K8s/Docker local requirement | `Native` | `Native` | `Native` | `Native` | `Native` | `Native` | `Native` | `ade-daemon` ([spec](./compute.md)) |
| Nine local-default burst traits | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | `ade-cluster-bridge` ([spec](./compute.md)) |
| `cargo tree` compile-time K8s wall | `Native` | `None` | `None` | `None` | `None` | `None` | `None` | CI gate ([spec](./compute.md)) |
| One-way `.ade/` to `kagent` CRD export | `External` (`Interop`) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-cluster-bridge` ([spec](./compute.md)) |

### 1.15 Brand Iconography, TUI Parity, and Resource Budgets

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `Lucide` (`ISC`) + monochrome mark | `Native` | `Native` | `Native` | `Partial` | `Partial` | `None` | `Native` | `ade-icons` ([ICONOGRAPHY](../design/ICONOGRAPHY.md)) |
| BMP Unicode + ASCII TUI fallbacks | `Native` | `None` | `None` | `Partial` | `None` | `Partial` | `None` | `ade-tui` ([ICONOGRAPHY](../design/ICONOGRAPHY.md)) |
| Never color-only status glyphs | `Native` | `Partial` | `Partial` | `None` | `None` | `None` | `Partial` | `ade-ui` ([ICONOGRAPHY](../design/ICONOGRAPHY.md)) |
| Under `50 MB` daemon / `<250 MB` UI | `Native` | `Native` (`234 MiB`) | `None` (`741–2,397 MiB`) | `Partial` | `None` (Electron) | `Partial` | `Partial` | Resource Lease Broker ([spec](./orchestration.md)) |

### 1.16 Five Interfaces and Zero-Subscription Git + BitTorrent v2 Suite

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Web thin client (`wasm32` + WebGPU) | `Native` | `None` | `Cloud` | `Partial` | `None` | `Cloud` | `Cloud` | `ade-web` ([spec](./surfaces.md)) |
| Mobile phone app (iOS / Android) | `Native` (`iroh` E2EE) | `None` | `None` | `Partial` (`mobile`) | `None` | `None` | `None` | `ade-mobile-core` ([spec](./surfaces.md)) |
| Tablet split-pane + stylus ink | `Native` (`>= 768 px`) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-mobile-core` ([spec](./surfaces.md)) |
| Git-backed Notion docs and tables | `Native` (`refs/sharbh/docs`) | `None` | `None` | `None` | `None` | `None` | `Partial` (Drive) | `ade-collab-worker` ([spec](./collaboration.md)) |
| Git-backed Linear issues and boards | `Native` (`refs/sharbh/issues`) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-collab-worker` ([spec](./collaboration.md)) |
| BitTorrent v2 (`BEP 52`) blob swarm | `Native` (`BlobSwarm`) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-collab-worker` ([spec](./collaboration.md)) |
| `BEP 27` `private=1` swarm isolation | `Native` (no public DHT) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sandbox` ([spec](./collaboration.md)) |

### 1.17 Hosting Mega-Workspaces and Software Factories

| Feature | Sharbh (Pure Rust) | Zed / RSCode | Cursor / Windsurf | OpenCode + OmO | Orca | Claude Code / Codex | Warp / Wave | Sharbh Owner and Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `1M+ LOC` polyglot monorepos and submodules | `Native` (CoW + LRU LSP) | `Partial` | `Partial` | `None` | `Partial` | `None` | `None` | `ade-index-worker`, `ade-vcs` ([spec](./workloads.md)) |
| `10–14 h` resumable factory supervision | `Native` (`HolisticCheckpoint`) | `None` | `None` | `None` | `Partial` | `None` | `None` | `ade-daemon`, `ade-pty-shim` ([spec](./workloads.md)) |
| Governed `trinity` / `mycelium` / `yantra` host | `Native` (`Cedar` + oracle) | `None` | `None` | `None` | `None` | `None` | `None` | `ade-sandbox`, `ade-oracle` ([spec](./workloads.md)) |
| Supervised cgroup v2 / `kqueue` / job-object trees | `Native` (zero orphans) | `None` | `None` | `None` | `Partial` | `None` | `None` | `ade-daemon` ([spec](./workloads.md)) |

---

## 2. Token-Saving and Context-Optimization Comparison Matrix

| Capability | Sharbh Native Pipeline | Headroom | RTK | Context Mode | Caveman | LLMLingua-2 | Repomix / Code2Prompt |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **License** | `MIT OR Apache-2.0` | `Apache-2.0` | `Apache-2.0` (+ Pro) | **`ELv2`** (non-OSI) | `Apache-2.0` (`v3+`) | `MIT` | `MIT` |
| **Verdict** | First-party core | `Supersede` | `Supersede` | `Supersede` | `Supersede` | `Supersede` | `Supersede` |
| **Shell stdout filter** | `Native` (`OSC 133`) | `Partial` | `Native` (`60–90%`) | `Native` (`ctx_execute`) | `Partial` (proxy) | `None` | `None` |
| **Structured JSON collapse** | `Native` (Rust) | `Native` (`SmartCrusher`) | `Partial` | `Native` (FTS5) | `Partial` | `None` | `None` |
| **AST code skeletons** | `Native` (`Tree-sitter`) | `Native` (`CodeAware`) | `None` | `None` | `None` | `None` | `Native` (`Repomix`) / `None` |
| **Lossless `CAS`/`CCR` recovery** | `Native` (`read_cas_span`) | `Native` (`CCR`) | `None` (lossy) | `Native` (SQLite) | `Native` (`ccr`) | `None` (lossy) | `None` |
| **SQLite FTS5/BM25 slicing** | `Native` (`ade-index.db`) | `None` | `None` | `Native` | `None` | `None` | `None` |
| **KV-cache prefix stabilizer** | `Native` | `Native` (`CacheAligner`) | `None` | `None` | `None` | `None` | `None` |
| **Minimal prompt + `SKILL.md` stubs** | `Native` (`<1k` tax) | `None` | `None` | `Partial` | `Native` (skills) | `None` | `None` |
| **STE-100 human boundary** | `Native` (`ade-ste-lint`) | `None` | `None` | `None` | `None` (terse prose) | `None` | `None` |
| **Neural prose compression** | `Optional` (leased) | `Optional` (`Kompress`) | `None` | `None` | `None` | `Native` (`XLM-R`) | `None` |
| **Secret scrubbing** | `Native` (proxy) | `None` | `None` | `None` | `None` | `None` | `Native` (Secretlint) |
| **Runtime overhead** | Zero extra proxy | Python/TS proxy + 500 MB opt | `<10–25 ms` CLI | Node MCP + SQLite | Node proxy | Python/PyTorch | CLI batch run |
| **`AgentPolicyGate` aware** | `Native` | `None` | `None` | `None` | `None` | `None` | `None` |

---

## 3. Auth Rotation, Credential Security, and Routing Comparison Matrix

| Capability | Sharbh Proxy + LLM Worker | OpenCode `v2.6.4` Core | OmO (`SUL-1.0`) | `balancer` / `failover` Plugins | `antigravity-auth` Plugin | CLIProxyAPI | Bifrost / Portkey |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **License** | `MIT OR Apache-2.0` | `MIT` | `SUL-1.0` | `MIT` | `MIT` | `MIT` (ToS risk) | `Apache-2.0` / `MIT` |
| **Verdict** | First-party core | `Supersede` | `Supersede` | `Supersede` | `Supersede` | **`Disqualified`** | `Interop` |
| **Multi-key / multi-org pool** | `Native` | `None` (single active) | `External` (plugin) | `Plugin` | `Plugin` | `Native` | `Native` |
| **OAuth PKCE/DPoP refresh** | `Native` (single-flight) | `Partial` (race risk) | `External` | `Partial` | `Plugin` | `Native` | `Partial` |
| **Cache-affinity `sticky-cache`** | `Native` (default) | `None` | `None` | `None` (round-robin risk) | `Native` (sticky) | `None` (RR/fill) | `Partial` |
| **`429`/`529`/`5xx` quarantine** | `Native` (`Retry-After`) | `None` (`MissingCredential` only) | `Partial` | `Native` | `Native` | `Native` | `Native` |
| **Dead-key vs rate-limit split** | `Native` | `None` | `None` | `Native` (`failover`) | `Partial` | `Partial` | `Partial` |
| **Intent-to-model fallback ladder** | `Native` | `None` | `Native` (`Capable`/`Deep`) | `Partial` (`key-rotator`) | `None` | `Partial` | `Native` |
| **Local-LLM airgap spillback** | `Native` | `None` | `Partial` | `None` | `None` | `None` | `Partial` |
| **OS keyring (no plaintext DB)** | `Native` | `None` (`sql.ts` plaintext) | `External` | `External` | `External` | `None` | `Partial` (vault ext) |
| **Local-CA proxy + SSRF guard** | `Native` | `None` | `None` | `None` | `None` | `None` | `Partial` |
| **`Cedar` per-agent quota policy** | `Native` | `None` | `None` | `None` | `None` | `None` | `None` |
| **5 SQLite circuit breakers** | `Native` | `None` | `None` | `None` | `None` | `None` | `Partial` (memory) |
| **Official ToS compliance** | `Yes` (strict) | `Yes` | `Yes` | `Yes` | **`Risk`** (IDE OAuth) | **`No`** (scraping) | `Yes` |
| **Zero external proxy hop** | `Yes` | `Yes` | `No` (plugin/proxy) | `Yes` (in-process TS) | `Yes` (in-process TS) | `No` (Go daemon) | `No` (Go/JS daemon) |

---

## 4. Power-Editor and Modal Ergonomics Comparison Matrix

This matrix compares keyboard-first ergonomics across Sharbh and seven reference editors. Sharbh copies zero `GPL-3.0` Emacs/Elisp code and zero proprietary source.

Dossiers: [Sublime Text](../design/sublime-text/README.md) | [Neovim](../design/neovim/README.md) | [LazyVim](../design/lazyvim/README.md) | [Doom Emacs](../design/doom-emacs/README.md)

| Capability | Sharbh (Pure Rust) | Sublime Text | Neovim | LazyVim | Doom Emacs | Helix | Zed / RSCode | Cursor / Windsurf |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Modal grammar (operators, motions, marks, macros) | `Native` (Vim + Helix presets) | `Partial` (Vintage mode) | `Native` (Vim grammar) | `Native` (Neovim core) | `Native` (`Evil` mode) | `Native` (selection-first) | `Partial` (Vim mode) | `Plugin` (Vim extension) |
| Multi-cursor and multi-selection | `Native` (GUI, TUI, tablet) | `Native` (benchmark) | `Plugin` | `Plugin` | `Plugin` (`evil-mc`) | `Native` (core model) | `Native` | `Native` (VS Code) |
| Mnemonic leader-key HUD (`which-key` / `SPC`) | `Native` (`ade-ui` + `ade-tui`) | `None` | `Plugin` | `Native` (`which-key`) | `Native` (`SPC` taxonomy) | `Native` (`SPC` popup) | `Partial` | `Plugin` |
| Fuzzy `Goto Anything` and incremental narrowing | `Native` (files, `@`, `:`, cmds) | `Native` (`Goto Anything`) | `Plugin` (Telescope/fzf) | `Native` (snacks/fzf) | `Native` (Vertico/Consult) | `Native` (pickers) | `Native` (command/file) | `Native` (Quick Open) |
| Two-keystroke screen-jump labels | `Native` (`ade-ui` + `ade-tui`) | `Plugin` | `Plugin` | `Native` (`flash.nvim`) | `Native` (`Avy`) | `Native` (`gw` jump) | `None` | `Plugin` |
| `100 MB+` large-file fluency | `Native` (`ropey` + viewport) | `Native` (benchmark) | `Partial` (plugin tuned) | `Partial` (bigfile extra) | `Partial` (so-long mode) | `Native` (`ropey`) | `Native` (`SumTree`) | `Partial` (Electron RAM) |
| Cold start and idle RAM | `<50 ms` TUI / `<250 MB` GUI | `<100 ms` / `30–80 MB` | `<20 ms` / low RAM | `<50 ms` / moderate | `~1 s` / Elisp GC | `<20 ms` / low RAM | Fast / `~234 MiB` | Slow / `741–2,397 MiB` |
| Magit-class hunk/line staging and rebase | `Native` (`ade-vcs`) | `External` (Sublime Merge) | `Plugin` (Neogit/Fugitive) | `Partial` (gitsigns/lazygit) | `Native` (`Magit`) | `None` | `Partial` (git panel) | `Partial` (SCM panel) |
| Org-mode/Notion plain-text outliner and runbooks | `Native` (`refs/sharbh/docs`) | `None` | `Plugin` (neorg/orgmode) | `Plugin` | `Native` (`Org-mode` / `roam`) | `None` | `None` | `None` |
| Declarative module flags and `ade doctor` | `Native` (`ade sync`/`doctor`) | `None` | `None` (manual Lua) | `Partial` (Extras/checkhealth) | `Native` (`doom sync`/`doctor`) | `Partial` (`hx --health`) | `None` | `None` |
| `WASI 0.3` sandboxed plugin boundary | `Native` (`wasmtime`) | `None` (Python 3.8 GIL) | `None` (LuaJIT full host) | `None` (LuaJIT full host) | `None` (Elisp full host) | `None` (no plugins yet) | `Partial` (`WASM` ext) | `None` (Node ext host) |
| Headless RPC across all 5 surfaces | `Native` (`ade-proto`) | `None` | `Partial` (MessagePack-RPC) | `Partial` (Neovim RPC) | `Partial` (emacsclient) | `None` | `Partial` (desktop/collab) | `Partial` (remote tunnel) |
| `Tree-sitter` + `SCIP` + `LSP` (+ opt `syntect`) | `Native` (opt `syntect` `MIT`) | `Partial` (`.sublime-syntax`) | `Partial` (`Tree-sitter` + `LSP`) | `Partial` (`Tree-sitter` + `LSP`) | `Partial` (`Tree-sitter` + `LSP`) | `Partial` (`Tree-sitter` + `LSP`) | `Partial` (`Tree-sitter` + `LSP`) | `Partial` (`LSP` + TextMate) |
| Native agent, `Cedar`, and `ade-oracle` | `Native` (all three) | `None` | `Plugin` (agent only) | `Plugin` (agent only) | `Plugin` (agent only) | `None` | `Partial` (agent only) | `Partial` (agent only) |

---

## 5. Sharbh Binary-to-Feature Ownership and Exit Budget Matrix

`ade-ui` and `ade-tui` support macOS, Windows, and Linux. See [scripts/README.md](../scripts/README.md) for all desktop, CLI, web, mobile, and tablet release targets.

| Binary | Idle RSS Budget (16 GB Host) | Primary Owned Feature Specs | Verification Lane |
| :--- | :--- | :--- | :--- |
| `ade-daemon` | `<50 MB` (`<150 ms` start) | Orchestration DAG, `ade-vcs`, `ade-sandbox` proxy, 4 DB outbox, 5 breakers | `Tier 0` + `Tier 1` (`turmoil`, `Miri`, `Z3`) |
| `ade-pty-shim` | `<15 MB` base (`<50 ms` start) | Terminal mux, `OSC 133`/`7501`/`7577`, PTY noise filter (`RTK`-class) | `Tier 0` + `Tier 1` (`proptest`) |
| `ade-oracle` | `<30 MB` idle | Blind holdouts, `Bucket D`/`N`, `ade-oracle.db`, `AuthorView`/`AuditorView` | Isolated mount/K8s NS |
| `ade-agent-worker` | `<40 MB` idle | Token compaction, `CAS`, `read_cas_span`, `SKILL.md`, EGM, advisory sidecar | `Tier 0` + `ADEMark` |
| `ade-index-worker` | `<30 MB` idle (`400 MB–2 GB` LSP) | SQLite FTS5/`sqlite-vec`, `Tree-sitter`, `SCIP`, payload virtualization | `Tier 0` + `Tier 1` |
| `ade-llm-worker` | `<50 MB` manager + VRAM lease | `opencode-ai` (38 providers), `sticky-cache` auth pool, local LLMs, `llguidance` | `Tier 0` + `tear-pbt` |
| `ade-sf-worker` | `<40 MB` idle | `ade-ste-lint`, `ast-grep-core`, `Z3`, DST, `sigstore`, proof bridges | `Tier 0`–`Tier 2` |
| `ade-voice-worker` | `10–15 MB` VAD (`1.5–2 GB` active) | `Silero VAD`, on-demand `Parakeet INT8`, `Non-Reversible` confirm gate | `Tier 0` + latency bench |
| `ade-collab-worker` | `<40 MB` idle | `iroh` QUIC, `loro` docs/issues/boards, `BlobSwarm` (`librqbit`/`mtorrent`), `webrtc-rs` | `Tier 1` (`turmoil`) |
| `ade-wasm-worker` | `<25 MB` idle | `WASI 0.3` (`wasmtime 48.0.x`), confined `psychoscript` PTC | `Tier 1` + sandbox test |
| `ade-cluster-bridge` | `<50 MB` idle (not spawned offline) | 9 local-default traits, `kube-rs`, `async-nats`, `SPIFFE`, `kagent` CRDs | CI `cargo tree` wall |
| `ade-ui` / `ade-tui` | `<250 MB` GPU / `<30 MB` TUI | Morphing desktop UI (macOS, Windows, Linux), CLI/SSH TUI, `ade-editor-core`, `AccessKit`, `ICONOGRAPHY` | `Tier 0` + render tests |
| `ade-web` / `ade-mobile` | Browser `wasm32` / FFI app | WebGPU thin client, iOS/Android phone and tablet split-pane + stylus | `390`/`768`/`1440 px` tests |
