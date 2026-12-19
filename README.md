<div align="center">

<img src="./design/assets/hero.jpg" alt="Sharbh — Winged lion-headed Sharabheshwara wielding a Trishula with crescent moon and cobra under a cosmic mandala" width="100%" />

<p>
  <img src="./design/assets/icon.jpg" alt="Sharbh sculpted obsidian-titanium Trishula, crescent moon, and golden wing-blade app icon" width="112" />
</p>

<h1>SHARBH</h1>

<p>Inspired by Sharabha, Shiva's eight-legged avatar that stopped Narasimha's unchecked fury. One immutable Rust kernel governs eight lazy workers.</p>

<p>
  <img alt="Version 0.0.1" src="https://img.shields.io/badge/Version-0.0.1-0EA5E9?style=flat-square" />
  <img alt="Rust Edition 2024 · 1.100.x" src="https://img.shields.io/badge/Rust-2024_%C2%B7_1.100.x-EA580C?style=flat-square&logo=rust&logoColor=white" />
  <img alt="License MIT" src="https://img.shields.io/badge/License-MIT-16A34A?style=flat-square" />
  <img alt="Phase Full Vision Induction" src="https://img.shields.io/badge/Phase-Full_Vision_Induction-2563EB?style=flat-square" />
  <img alt="Standard ASD-STE100 Issue 9" src="https://img.shields.io/badge/Docs-ASD--STE100_Issue_9-475569?style=flat-square" />
  <img alt="350 Tool Dossiers" src="https://img.shields.io/badge/Dossiers-350-D97706?style=flat-square" />
  <img alt="63 Verified arXiv Papers" src="https://img.shields.io/badge/arXiv-63_Verified_Papers-B91C1C?style=flat-square&logo=arxiv&logoColor=white" />
</p>

<p>
  <a href="#why-sharbh">Why Sharbh</a> ·
  <a href="./features/matrix.md">Features</a> ·
  <a href="./specs/README.md">Specs</a> ·
  <a href="#system-architecture">Architecture</a> ·
  <a href="#resource-exit-budgets">Budgets</a> ·
  <a href="#control-plane-and-security">Security</a> ·
  <a href="#16-track-verdict-ledger">Verdicts</a> ·
  <a href="#design-and-research-atlas">Atlas</a> ·
  <a href="#frozen-adr-decisions">ADRs</a>
</p>

</div>

---

> [!IMPORTANT]
> **Full Vision Induction and `/egm-draft`:** This repository holds 350 tool dossiers, 14 feature specs, 7 frozen ADRs, 9 reconciled normative crate specs in [specs/README.md](./specs/README.md), and 63 verified arXiv references. Release slicing starts next.

Sharbh is a modular, local-first, pure-Rust **Agentic Development Environment (ADE)** for CLI, GUI (**macOS, Windows, and Linux**), Web, Mobile, Tablet, and TV. Core crates use the `MIT` license. Sharbh is the de-facto ADE host for complex software factories such as `trinity`, `mycelium`, and `yantra` inside isolated workspaces. Sharbh follows the principle of sensible defaults: zero-config startup, fail-closed security, and progressive disclosure.

Sharbh replaces paid SaaS collaboration (Notion, Linear, Jira, Slack, LFS) with Git refs, `loro` CRDTs, `iroh` QUIC, and `BEP 52` BitTorrent v2. It reuses permissive crates, open wire standards, Git formats, OCI, and optional CNCF infrastructure as commodity building blocks.

---

## Why Sharbh

| Dimension | Common Desktop ADEs | Sharbh Design Target |
| :--- | :--- | :--- |
| **Idle memory** | Electron shells use `741–2,397 MiB` RAM (RSCode M1 Max and `ADEMark` v2). | `<50 MB` `srxd`, `<15 MB` `srx-pty`, and `<250 MB` GPU desktop base. |
| **Token overhead** | `ADEMark` reports `19.5K–120K+` background "hello tax" tokens. | `<1k`-token minimal prompt mode, `50–100`-token `SKILL.md` stubs, and native `CAS` output compaction (`read_cas_span`). |
| **Runtime stack** | Split TypeScript, Bun, Electron, Python, and Go daemons with patched npm trees. | One pure-Rust control kernel (`srxd`) plus 8 lazy disposable Rust worker binaries. |
| **Policy and secrets** | Default Full Access modes, fail-open hooks, and API keys in child environments. | Single-hop `AgentPolicyGate`, Z3-checked `Cedar` policies, OS confinement, and local-CA credential proxy. |
| **Holdouts and proofs** | Agents read test files or retry blindly on `Unknown` results. | Separate-namespace `srx-oracle`, `Bucket D`/`Bucket N` separation, and 3 cached verification lanes. |
| **Scale model** | Mandatory Docker or cloud accounts for local development. | Zero Docker or K8s locally; routed multi-arch `srx compute` (SSH/TTL VMs) and lazy `srx-cluster` burst. |

---

## System Architecture

### Process and IPC Topology

```mermaid
flowchart TD
    subgraph Clients["Swappable Clients (In-Process Editor)"]
        TuiClient["Ratatui TUI (SSH and CLI baseline)"]
        GpuClient["GPU Desktop (gpui, rune, iced, or floem + AccessKit 10-15 Hz)"]
    end

    subgraph Kernel["Immutable Trusted Kernel (srxd, under 50 MB idle RSS)"]
        AdeKernel["srx-kernel (Task DAG IR, Resource Lease Broker, 5 breakers, HolisticCheckpoint)"]
        AdeVcs["srx-vcs (Git 3.0 SHA-1/SHA-256, gix reads, git/jj writes, CoW worktrees, Refinery)"]
        AdeSandbox["srx-sandbox (Landlock/seccomp, cedar-policy, local-CA proxy, 3-tier egress lattice)"]
    end

    subgraph Peers["Crash-Isolated OS Peers"]
        PtyShim["srx-pty (1-per-workspace-group, under 15 MB base, N-1 skew, OSC 133/7501/7577)"]
        Oracle["srx-oracle (Separate mount/K8s NS, srx-oracle.db, AuthorView/AuditorView)"]
    end

    subgraph Workers["8 Lazy Disposable Workers (cgroup v2 / kqueue reaper)"]
        WCore["srx-index · srx-agent · srx-llm · srx-verify"]
        WEdge["srx-voice · srx-collab · srx-wasm · srx-cluster"]
    end

    subgraph Interop["External Interop Bridges (Out-of-Process)"]
        ExtAll["agentgateway/kgateway · LLM HTTP · Dolt/Neon · Verus/Lean4/Kani · ADEMark/ADE-bench/adebench · K8s Burst"]
    end

    Clients -->|"Framed UDS RPC (PeerCred + FD Cap Token)"| Kernel
    Kernel -->|"OS-keyring reconnect secret"| PtyShim
    Kernel -->|"Typed AuditorView barrier"| Oracle
    Kernel -->|"Lease-bound RPC + SCM_RIGHTS"| Workers
    AdeSandbox -->|"AgentPolicyGate to Credential Injector"| Interop
    Workers -->|"MCP, ACP, CLI, or HTTP"| Interop
```

### Risk-Tiered Verification Pipeline

```mermaid
flowchart LR
    Turn["Agent Turn"] --> Gate["AgentPolicyGate (Cedar + OPA)"]
    Gate --> T0["Tier 0 (under 200 ms): cargo check, ast-grep-core, srx-lint"]
    T0 --> T1["Tier 1 (Seconds): proptest, turmoil, Miri, Z3, Kani"]
    T1 --> T2["Tier 2 (Async): Verus, Lean 4, VVAH, Strix, cargo-fuzz"]
    T2 --> Holdout["srx-oracle Holdout Barrier"]
    Holdout --> Queue["Refinery Merge Queue + HolisticCheckpoint"]
```

---

## Resource Exit Budgets

A host-wide **Resource Lease Broker** tracks CPU RSS, GPU VRAM or unified memory, codec slots, and priority (`Interactive > Foreground > Batch`). It hooks Linux PSI and macOS `memorystatus`. It ages `Batch` work to prevent starvation and reclaims donated slots via TTL after child crashes.

| Component | Budget (16 GB Host) | Lifecycle and Notes |
| :--- | :--- | :--- |
| `srxd` | `<50 MB` idle RSS (`<150 ms` start) | Never evicted; owns `srx-kernel.db` and `srx-audit.db`. |
| `srx-pty` | `<15 MB` base RSS (`<50 ms` start) | 1-per-workspace-group mux; survives daemon restarts (`N-1` skew). |
| `srx-oracle` | `<30 MB` idle RSS | Separate mount/K8s NS; decrements probe caps before execution. |
| `srx-agent` | `<40 MB` idle RSS | Native `CAS` compaction (`read_cas_span`), `rmcp`, `SKILL.md`. |
| `srx-index` | `<30 MB` idle RSS | Owns `srx-index.db`; LRU LSP children (`400 MB–2 GB`). |
| `srx-verify` | `<40 MB` idle RSS | `ast-grep-core`, `srx-lint` (`harper-core`), `Z3`, DST, `sigstore`. |
| `srx-voice` | `10–15 MB` VAD (`1.5–2 GB` active) | CPU `Silero VAD` stays resident; `Parakeet INT8` wakes on demand. |
| `srx-collab` | `<40 MB` idle RSS | `iroh` QUIC P2P, 1 CRDT, `webrtc-rs`, optional `livekit-webrtc`. |
| `srx-wasm` | `<25 MB` idle RSS | `wasmtime 48.0.x` LTS; immutable CAS FD execution. |
| `srx-llm` | `<50 MB` manager + VRAM lease | 5 s soft unload ack before force-kill. |
| `srx-cluster` | `<50 MB` idle (not spawned offline) | Isolates `kube-rs`, `async-nats`, and `SPIFFE` (`cargo tree` wall). |
| Clients | `<30 MB` TUI / `<250 MB` GPU base | Shared Unix-socket RPC; `AccessKit` throttled at `10–15 Hz`. |

---

## Control Plane and Security

<p align="center">
  <img src="./design/assets/containment.jpg" alt="Winged lion-headed Sharabheshwara restraining Narasimha under a cosmic mandala" width="100%" />
</p>

Sharabha contained Narasimha through higher sovereign order. Sharbh contains autonomous agents through `Cedar`, OS isolation, `srx-oracle`, and five SQLite breakers.

Three orthogonal control axes compile into `Cedar` as the single policy source:

| Axis | Levels | Hard Guard |
| :--- | :--- | :--- |
| **Autonomy Mode** | `Manual` · `Pair/XP` · `Supervised Wave` · `Dark Factory` | `Dark Factory × Tier 3` blocks without per-session override. |
| **Sandbox Tier** | `Tier 1` (microVM) · `Tier 2` (OS NS/LSM or Seatbelt) · `Tier 3` (worktree-only) | `Tier 3` inherits zero sockets or tokens; same-UID residual risk recorded. |
| **Egress Tier** | `Airgap-Local` · `LAN/VPN-Mesh` · `Internet-Relay` | Tainted external reads forbid non-airgap egress without human approval. |

Key storage and security invariants:

* **Four single-writer SQLite databases:** `srx-kernel.db`, `srx-audit.db` (hash-chained append-only), `srx-index.db` (rebuildable), and `srx-oracle.db` (isolated).
* **Cross-DB atomicity:** Transactional outbox in `srx-kernel.db` mirrors idempotently to `srx-audit.db`.
* **Two-phase `HolisticCheckpoint`:** Commits DB branch, VCS snapshot, flat-log offset, and memory snapshot. Append-only audit, breaker, and oracle ledgers never rewind.
* **Host credential proxy:** Generates an ephemeral per-session local CA (`SSL_CERT_FILE`, `NODE_EXTRA_CA_CERTS`, `rustls` roots) and enforces IPv4/IPv6 SSRF blocks.
* **Hop order:** Remote HTTP MCP traffic moves strictly from `AgentPolicyGate` (`agentgateway` or `kgateway`) to `Credential Injector` to upstream.

---

## 16-Track Verdict Ledger

Read [AGENTS.md](./AGENTS.md) for canonical verdict rules across **350** cataloged dossiers:

| Verdict | Count | Share | Role in Sharbh |
| :--- | ---: | ---: | :--- |
| **`Supersede`** | 112 | 32.0% | Build differentiating ADE surfaces and workflows first-party in pure Rust. |
| **`Foundation`** | 57 | 16.3% | Reuse permissive Rust crates, FFI wrappers, and open wire standards. |
| **`Interop`** | 137 | 39.1% | Invoke optional external tools, CLIs, benchmarks, or cluster runners. |
| **`Disqualified`** | 44 | 12.6% | Do not bundle or link due to license, security, or archive status. |

<details>
<summary><b>Inspect the 6 Checked-Out Workspace Audits and Key Additions</b></summary>

* **`opencode` (`MIT`, `Supersede`):** Event-sourced SQLite inbox, single-encode SSE (`553.9 ms -> 12.4 ms`), 3-value tools, shadow-Git revert; rejects TS/Bun core and no-tests desktop ban.
* **`rscode` (`Apache-2.0`, `Supersede`):** **Not an ADE.** Removed AI chat, agents, MCP, and remote/SSH; proves Rust GPU editor speed (`234 MiB` vs `741 MiB` on M1 Max).
* **`orca` (`MIT`, `Supersede`):** CoW worktrees (`clonefile`/`FICLONE`), `prepareHandover`, `CMD_FENCED_WRITE`, `OSC 7501`; rejects Electron `45.6.1`, 32 npm patches, and Full Access default.
* **`mycelium` (no root `LICENSE`, `Supersede`):** Clean-room patterns only (`Bucket D`/`N`, `EvidenceTier`, `TrustRank × ActionRisk`, `O_RDONLY | O_NOFOLLOW`, `two-halves` liveness).
* **`trinity` (no root `LICENSE`, `Supersede`):** Clean-room patterns only (`ForgeView`/`CrucibleView` barrier, EGM cold review, DSSE, `DEFERRED.md`, 5 SQLite circuit breakers).
* **`yantra` (deleted `LICENSE`, `Supersede`):** Clean-room patterns only (transactional idempotency, `UNIQUE WHERE released_at IS NULL` leases, canonical completion, `PIPELINE_STAGE`).
* **`anomalyco` (23 projects):** 5 `Foundation` (`rune`, `opencode-ai` with 38 providers, `psychoscript`, `models.dev`, `tear`), 8 `Supersede`, 9 `Interop`, 1 `Disqualified`.
* **Orchestration and compression:** `omo` (`SUL-1.0`, `Supersede`), `senpi` (`MIT`, `Interop`), `caveman`, `headroom`, `rtk`, `context-mode` (`ELv2`), `llmlingua`, `repomix`, and `code2prompt` (`Supersede`).
* **Auth rotation and gateways:** OpenCode `v2.6.4` `sql.ts` plaintext-token audit and community plugins (`Supersede`), `bifrost` (`Apache-2.0`, `Interop`), and `cliproxyapi` (`Disqualified`, ToS risk).
* **Benchmarks and STE-100:** `ADEMark`, `ADE-bench`, and `adebench` (`Interop` CI targets), plus `harper-core` (`Foundation`) and `asd-ste100-linters` (`Supersede`).

</details>

---

## Design and Research Atlas

| Artifact | Contents |
| :--- | :--- |
| [specs/README.md](./specs/README.md) | Nine reconciled normative Rust crate specifications (`/egm-draft`), workspace DAG, glossary, and 7-Goldfish audit ledger. |
| [features/matrix.md](./features/matrix.md) | Extensive Cross-ADE matrix (106 features), token-saving matrix, and auth-rotation matrix. |
| [features/README.md](./features/README.md) | Fourteen subsystem feature specs (`tokens`, `auth`, `surfaces`, `collaboration`, `workloads`, `frontier`, `defaults`, and core planes). |
| [design/INDEX.md](./design/INDEX.md) | Master index of all 350 dossiers, 6 workspace audits, and 23 `anomalyco` projects. |
| [design/sharbh.md](./design/sharbh.md) | Full-vision concept brief, Pass-1/Pass-2/Wave-2 audits, 6 TRIZ resolutions, and IFR. |
| [design/landscape.md](./design/landscape.md) | 16-track matrix, crate audit, non-Cargo SBOM, threat model, Mermaid topology, and glossary. |
| [adr/README.md](./adr/README.md) | Seven accepted Architecture Decision Records locking foundation crates and exit triggers. |
| [design/ICONOGRAPHY.md](./design/ICONOGRAPHY.md) | Standardized Sharabheshwara brand rules, color tokens, Lucide UI icons, TUI fallbacks, and status glyphs. |
| [research/README.md](./research/README.md) | 63 verified arXiv papers (`papers.json`, `references.bib`, Mermaid map, and 8 topic briefs). |
| [scripts/README.md](./scripts/README.md) | Cross-platform packaging scripts for CLI, macOS, Windows, Linux, Web, Mobile, Tablet, and TV. |
| [AGENTS.md](./AGENTS.md) | Clean-room rules, verdict tiers, Mermaid standard, arXiv link rule, and ASD-STE100 Issue 9. |

Representative verified arXiv foundations (full list in [research/README.md](./research/README.md)):

* Spec-driven agentic engineering: [`2612.25996v1`](https://arxiv.org/abs/2612.25996v1)
* Capability-scoped harnesses against prompt injection: [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1)
* Formally verified Rust kernel generation (`CuVerFlo`): [`2612.29125v1`](https://arxiv.org/abs/2612.29125v1)
* Deterministic sequence CRDTs (`Eg-walker`): [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1)
* Evidence map of LLM vulnerability discovery: [`2612.26154v1`](https://arxiv.org/abs/2612.26154v1)

---

## Standards and License Boundary

* **ASD-STE100 Issue 9:** All Sharbh docs, ADRs, specs, `SKILL.md` files, CLI help text, UI labels, and errors follow Simplified Technical English. `srx-lint` links `Apache-2.0` `harper-core` and reads `.srx/ste-glossary.toml`. Sharbh ships zero copyrighted ASD dictionary files.
* **Standardized iconography:** [design/ICONOGRAPHY.md](./design/ICONOGRAPHY.md) defines Sharabheshwara brand art, [icon.jpg](./design/assets/icon.jpg), [mark.svg](./design/assets/mark.svg), [mono.svg](./design/assets/mono.svg), `Lucide` (`ISC`) UI icons, TUI fallbacks, and `AccessKit` labels.
* **Mermaid diagrams only:** Use GitHub-compatible Mermaid (`flowchart TD` or `flowchart LR`). Do not add ASCII diagrams.
* **Clickable arXiv links:** Format every arXiv reference as a clickable Markdown link to `https://arxiv.org/abs/...`. Do not write plain IDs. Do not commit third-party PDFs.
* **Cargo license allowlist:** `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, and `Apache-2.0 WITH LLVM-exception` (plus `CC-BY-4.0` for docs and external weights with attribution).
* **Clean-room rule:** Zero code, prompts, templates, or verbatim schemas copied from restricted or all-rights-reserved repos (including `mycelium/`, `trinity/`, and `yantra/`).

---

## Frozen ADR Decisions

All 7 foundation decisions are **Accepted** in [adr/README.md](./adr/README.md) and unlock `/egm-draft`:

Every ADR wraps its crate behind a Sharbh trait. Each ADR records trade-offs, first-party fork paths, and future enhancements.

| # | ADR | Chosen Stack | Blocked Spec |
| :--- | :--- | :--- | :--- |
| 1 | [ADR-0001: GPU UI Framework](./adr/ui.md) | `gpui` (`Apache-2.0`) behind UDS RPC | Desktop client and `AccessKit` |
| 2 | [ADR-0002: CRDT Engine](./adr/crdt.md) | `loro` (`MIT OR Apache-2.0`, Eg-walker) | `DeltaDB` and `srx-collab` |
| 3 | [ADR-0003: Local Search Backend](./adr/search.md) | Bundled SQLite FTS5 (`srx-index.db`) | `srx-index` |
| 4 | [ADR-0004: Text Buffer Line](./adr/buffer.md) | `ropey 1.6.x` (`MIT`) + typed offsets | `srx-editor` |
| 5 | [ADR-0005: VT Parser Backend](./adr/vt.md) | `alacritty_terminal 0.26.x` (opt `libghostty-vt`) | `srx-pty` `VtBackend` |
| 6 | [ADR-0006: Agent Runtime and Transport](./adr/transport.md) | First-party loop + `opencode-ai` (`MIT`, 38 providers) | `srx-llm` and `srx-agent` |
| 7 | [ADR-0007: PTC and Extension Boundary](./adr/sandbox.md) | `WASI 0.3` (`wasmtime 48.0.x`) + opt `psychoscript` | `srx-wasm` and PTC |

---

## Community, Security, and License

* **Contribute:** Read [CONTRIBUTING.md](./CONTRIBUTING.md) and [AGENTS.md](./AGENTS.md).
* **Security:** Report vulnerabilities privately via [SECURITY.md](./SECURITY.md) or `sarvex.jatasra@gmail.com`.
* **Community:** Read [CONDUCT.md](./CONDUCT.md), [GOVERNANCE.md](./GOVERNANCE.md), [MAINTAINERS.md](./MAINTAINERS.md), and [SUPPORT.md](./SUPPORT.md).
* **Version:** [VERSION](./VERSION) (`0.0.1`, SemVer `MAJOR.MINOR.BUGFIX`). Track changes in [CHANGELOG.md](./CHANGELOG.md).
* **License:** `MIT` License ([LICENSE](./LICENSE)). See [NOTICE](./NOTICE) for attribution.
