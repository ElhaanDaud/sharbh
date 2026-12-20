<div align="center">

<img src="./design/assets/icon.jpg" alt="Sharbh obsidian-titanium Trishula, crescent moon, and golden wing-blade app icon" width="64" />

<h1>SHARBH</h1>

<p>Local-first pure-Rust runtime for isolated code agents. One immutable kernel governs eight lazy worker domains.</p>

<p>
  <a href="./VERSION"><img alt="Status 0.0.1 Pre-Code" src="https://img.shields.io/badge/Status-0.0.1_Pre--Code-0EA5E9?style=flat-square" /></a>
  <a href="./design/roadmap.md"><img alt="Next v0.1.0 Desktop, TUI, and Mobile" src="https://img.shields.io/badge/Next-v0.1.0_Desktop_%2B_Mobile-475569?style=flat-square" /></a>
  <a href="./specs/README.md"><img alt="Rust Edition 2024" src="https://img.shields.io/badge/Rust-Edition_2024-EA580C?style=flat-square&logo=rust&logoColor=white" /></a>
  <a href="./LICENSE"><img alt="License MIT" src="https://img.shields.io/badge/License-MIT-16A34A?style=flat-square" /></a>
</p>

<p>
  <a href="#why-sharbh">Why Sharbh</a> ·
  <a href="#planned-v010-workflow">v0.1.0 Preview</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#security-model">Security</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#documentation">Docs</a>
</p>

</div>

<!-- srx:sync:start:readme_status -->
> [!NOTE]
> **Release status (`VERSION 0.0.1`):** This repository holds architecture specs, 8 accepted ADRs, and a release roadmap. **Available today:** the [Cross-ADE feature matrix](./features/matrix.md), the [449-tool audit](./design/INDEX.md), [63 arXiv papers](./research/README.md), and [9 crate specs](./specs/README.md). **Next milestone (`v0.1.0`):** a 3-OS Desktop, TUI, Mobile/Relay, and Verify/Index ADE (`30` crates; `9` CLI+TUI binaries, `14` desktop binaries, `srx-mobile`, and `srx-relay`).
<!-- srx:sync:end:readme_status -->

<p align="center">
  <img src="./design/assets/hero.jpg" alt="Sharbh: Winged lion-headed Sharabheshwara with a Trishula, crescent moon, and cobra under a cosmic mandala" width="100%" />
</p>

<p align="center"><sub>Sharabha, Shiva's eight-legged avatar, stopped Narasimha's unchecked fury. Sharbh applies that order to autonomous code agents.</sub></p>

---

## Why Sharbh

Most code-agent tools wrap Electron shells, expose API keys to child processes, and send huge idle prompts. Sharbh ships a zero-config, local-first runtime in pure Rust with fail-closed defaults and no local Docker requirement.

All Sharbh numbers below are **pre-code CI exit budgets**, not released measurements:

| Dimension | Common Desktop Tools | Sharbh Target | Release |
| :--- | :--- | :--- | :--- |
| **Idle memory** | `741–2,397 MiB` RAM (Electron shells) | `<50 MB` `srxd`, `<15 MB` `srx-pty`, `<30 MB` `srx-tui` | `v0.1.0` |
| **Desktop memory** | Multi-process Chromium and Node runtimes | `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` at `1440p`) | `v0.1.0` |
| **Prompt overhead** | `19.5K–120K+` idle tokens per turn | `<1k`-token base prompt and hash-backed log spans (`CAS`) | `v0.1.0` |
| **Secret safety** | API keys and SSH sockets in child env | Zero keys in child env; host proxy injects scoped tokens | `v0.1.0` |
| **Edit rollback** | Manual `git checkout` or lost history | Per-turn `CAS` snapshots and `/undo` rollback | `v0.1.0` |
| **Checks and proofs** | Agents read tests or ignore failures | Isolated hidden holdouts (`srx-oracle`) and 3 check lanes | `v0.1.0` |

---

## Planned v0.1.0 Workflow

**Design preview only — these commands do not exist yet (`VERSION 0.0.1`).** Target platforms for `v0.1.0` are macOS, Linux, Windows (hardened ConPTY and Job Objects), iOS, and Android (`srx-mobile` + `srx-relay`).

```bash
# Planned v0.1.0 workflow (not yet runnable; no install package exists)
srx doctor                    # Check OS sandbox, Cedar rules, and audit chain
srx config show --defaults    # Show built-in fail-closed defaults and layers
srx --ui                      # Start gpui desktop on macOS, Linux, or Windows
srx --tui                     # Start local TUI on SSH or headless hosts

# In-session commands (planned v0.1.0)
:setup                        # Select a local loopback, BYOK, or BYO CLI agent
/context                      # Inspect exact prompt tokens and tokens per second
/undo                         # Restore files from the last CAS turn checkpoint

srx-lint README.md            # Check prose against Simplified Technical English
```

What `v0.1.0` delivers and intentionally caps:

* **ORCA-core + Mobile + Verify/Index (`0A`–`0F`):** Ships CoW worktrees (`srx-vcs`), unified orchestration (`Run`/`Task`/`Dispatch`/`Mailbox`/`DecisionGate`), and `HashAnchoredAnnotation` diff review. Adds GitHub + read-only Linear/Jira views, Markdown/Image/PDF-metadata previews, `srx-mobile`, `srx-relay bridge`, `srx-index`, `srx-verify` (`VerifyLane 0/1/2` + `cvc5`), and `srx-oracle`.
* **Audited RSCode reuse (`Apache-2.0`):** Ports `diff`, native `TokenStore` (zero `wasmtime`), `search` matchers, `pixeldiff` (`srx-drive`), and `PartView`/keybinding/contextkey patterns (`srx-kit`) with `NOTICE` attribution. Bans `onig`, `OFL-1.1` fonts, `exthost`, and `storage`.
* **Autonomy gate:** `0A`–`0E` cap at `Manual`, `PairXp`, and gated `SupervisedWave`. `v0.1.0` GA (`0F`) unlocks `srx-verify`, `srx-oracle`, and `Ship` verdicts; `DarkFactory` stays opt-in.
* **Three-tier BYO CLI interop:** `srx-agent` leads under `NativeCedar`. API-key CLIs use `ByoProxyInjected` (`ToolGate: OsSandboxOnly`). OAuth CLIs require explicit `ByoOAuthEscrow`. `FencedSessionPivot` switches between Chat-UI and interactive `srx-pty`.

---

## Architecture

One resident Rust daemon (`srxd`) owns policy checks, task state, and audit logs. Terminal sessions (`srx-pty`) survive daemon restarts, and worker processes start only on demand.

```mermaid
flowchart TD
    subgraph Clients["Clients (Framed UDS / Named Pipe RPC)"]
        Cli["srx CLI, Ratatui TUI, gpui Desktop (v0.1.0)"]
        Mob["srx-mobile Phone, Tablet, TV + srx-relay (v0.1.0)"]
        Web["srx-web wasm32 Thin Client (v0.3.0)"]
    end

    subgraph Kernel["Trusted Kernel (srxd, under 50 MB)"]
        Core["srx-kernel: DAG, Leases, Breakers"]
        Pol["srx-policy: Cedar Policy Gate"]
        Sup["srx-sandbox: Supervisor Facade"]
    end

    subgraph Helpers["Isolated OS Peers and Helpers"]
        Pty["srx-pty: Session Mux + ConPTY (v0.1.0)"]
        Proxy["srx-proxy and srx-jail (v0.1.0)"]
        Oracle["srx-oracle: Hidden Tests (v0.1.0)"]
    end

    subgraph Workers["Lazy Disposable Workers"]
        W1["v0.1.0: agent, llm, vcs, mcp, lint, relay, index, verify"]
        W2["v0.2.0: webview, bots, design, dream"]
        W3["v0.3-0.4: collab, voice, computer, wasm, cluster"]
    end

    Clients -->|"UDS + Peer Creds"| Kernel
    Kernel -->|"Reconnect Secret"| Pty
    Sup -->|"Spawns"| Proxy
    Kernel -->|"AuditorView Barrier"| Oracle
    Kernel -->|"Lease-Bound RPC"| Workers
    Proxy -->|"Scoped Credentials"| Ext["LLM APIs, MCP, Interop Tools"]
```

<details>
<summary><strong>Component Memory Budgets (16 GB Host Targets)</strong></summary>

A host **Resource Lease Broker** tracks CPU RSS, GPU VRAM, codec slots, and priority (`Interactive > Foreground > Batch`). It hooks Linux PSI and macOS `memorystatus`.

| Component | Target Budget | Milestone | Notes |
| :--- | :--- | :--- | :--- |
| `srxd` | `<50 MB` idle (`<150 ms` start) | `v0.1.0` | Never evicted; owns `srx-kernel.db` and `srx-audit.db`. |
| `srx-pty` | `<15 MB` base (`<50 ms` start) | `v0.1.0` | One mux per workspace group; survives restarts. |
| `srx-proxy`, `srx-jail` | `<15 MB` proxy per session | `v0.1.0` | Built outside `srxd` to keep `srxd` minimal. |
| `srx-agent`, `srx-llm` | `<40 MB` / `<25 MB` idle | `v0.1.0` | Native `CAS` compaction; local models lease VRAM. |
| `srx-ui`, `srx-tui` | `<= 180 MiB` PSS / `<30 MB` | `v0.1.0` | `gpui` desktop (`<= 250 MiB` `VmRSS`); SSH/CLI client. |
| `srx-relay`, `srx-mobile` | `<25 MB` (`0 MB` idle) / `<80–140 MB` | `v0.1.0` | Lazy `srx-relay bridge` + push; iOS/Android `libsrx_mobile.{a,so}`. |
| `srx-oracle`, `srx-verify`, `srx-index` | `<30 MB` / `<40 MB` / `<30 MB` | `v0.1.0` | Hidden holdouts; `VerifyLane 0/1/2` + `cvc5`; LRU LSP pool. |
| `srx-webview`, `srx-bots`, `srx-dream` | Lazy (`0 MB`) / `<30 MB` / Lazy | `v0.2.0` | Out-of-process browser/PDF (`srx-design`); self-hosted webhooks. |
| `srx-collab`, `srx-web` | `<40 MB` / `<8 MB` gzip | `v0.3.0` | `loro`, `iroh`, `BEP 52` COBs/A-V; DOM + Canvas2D PTY client. |
| `srx-voice`, `srx-computer` | `10–15 MB` VAD / Lazy (`0 MB`) | `v0.4.0` | `Parakeet` wakes on speech; pure-Rust 3-OS AX + emulator pane. |
| `srx-wasm`, `srx-cluster` | `<25 MB` / `<50 MB` idle | `v0.4.0` | AOT `WASI 0.3`; K8s crates stay walled inside `srx-cluster`. |

Full budget details live in [design/architecture.md](./design/architecture.md).

</details>

<details>
<summary><strong>Accepted Architecture Decisions (8 ADRs)</strong></summary>

Each external library sits behind a first-party Sharbh trait in [adr/README.md](./adr/README.md):

| ADR | Choice | Scope |
| :--- | :--- | :--- |
| [ADR-0001](./adr/ui.md) | `gpui` (`Apache-2.0`) | Desktop UI and built-in throttled `AccessKit` (`v0.1.0`). |
| [ADR-0002](./adr/crdt.md) | `loro 1.20.0` (`MIT`) | Eg-walker CRDT for `ChangeId` provenance and `srx-collab`. |
| [ADR-0003](./adr/search.md) | SQLite FTS5 + `srx-onnx` | Local search (`srx-index.db`, single `ort` pin). |
| [ADR-0004](./adr/buffer.md) | `ropey 1.6.x` (`MIT`) | Rope text buffer with typed `u64` offsets. |
| [ADR-0005](./adr/vt.md) | `alacritty_terminal` + `srx-pty-sys` | VT parser backend (`libghostty-vt` optional). |
| [ADR-0006](./adr/transport.md) | Patched `opencode-ai` (`MIT`, `.no_auth()`) | Multi-provider LLM transport behind `srx-llm`. |
| [ADR-0007](./adr/sandbox.md) | `WASI 0.3` (`wasmtime >= 48.0.12` LTS) | AOT extensions (`psychoscript` cut from core). |
| [ADR-0008](./adr/microvm.md) | Out-of-process `microsoft/nvx` (`MIT`, `Interop`) | Optional Windows WHP and Linux KVM `Tier1MicroVm` backend. |

</details>

---

## Security Model

Three orthogonal axes compile into [Cedar](https://www.cedarpolicy.com/) as the single policy source:

| Axis | Levels | Hard Guard |
| :--- | :--- | :--- |
| **Autonomy** | `Manual` · `PairXp` · `SupervisedWave` · `DarkFactory` | `DarkFactory` plus `Tier 3` blocks without a signed override. |
| **Sandbox** | `Tier 1` (microVM) · `Tier 2` (OS jail) · `Tier 3` (worktree) | `Tier 3` receives zero sockets or tokens; same-UID risk recorded. |
| **Egress** | `AirgapLocal` · `LanVpnMesh` · `InternetRelay` | Default `AirgapLocal`; tainted inputs block high-risk calls in all tiers. |

Key security and storage invariants:

* **Scoped credential proxy:** `ProxyMode::ScopedReverseProxy` is the default. It injects tokens only on pinned `(scheme, host, path_prefix)` routes while child tools (`cargo`, `git`, `npm`, `brew`, `go`, `uv`, `gh`) keep native OS TLS roots. Operators may enable `ProxyMode::OptInLocalCaMitm` explicitly.
* **Action-scoped taint gates:** Untrusted external reads mark data spans. `Cedar` blocks tainted shell, plugin, protected-path write, and unpinned network actions across **all egress tiers** (`AirgapLocal` included) without explicit approval or an action-scoped receipt. Pinned allowlisted LLM `NetworkRead` calls proceed.
* **Honest OS limits:** macOS `Seatbelt` and Linux `<6.7` (`Landlock V1`) cannot enforce strict kernel airgap alone. `srx doctor` reports `EgressEnforcement::BestEffort` instead of silent downgrade.
* **Isolated SQLite ledgers:** `srx-kernel.db` (`54` tables across `user_version = 1..4`), append-only hash-chained `srx-audit.db` (`7` tables), `srx-index.db`, `srx-oracle.db`, and rebuildable caches (`srx-verify.db`, `srx-advisory.db`) ship in `v0.1.0`. Encrypted `srx-collab.db` ships in `v0.4.0`. Full pre-code scope lives in [features/freeze.md](./features/freeze.md) and [features/plan.md](./features/plan.md).

---

## Roadmap

<!-- srx:sync:start:readme_roadmap_summary -->
All `44` crates map across four releases (`30 + 4 + 2 + 8 = 44`). Sharbh self-hosts at Checkpoint `0C` (`18` crates).
<!-- srx:sync:end:readme_roadmap_summary -->

| Release | Crates | Scope | Platforms |
| :--- | ---: | :--- | :--- |
| **`v0.1.0`** *(Next)* | `30` | 3-OS ORCA-core Desktop + TUI + Mobile/Relay + Verify/Index (`0A`–`0F`): `srxd`, `srx-pty`, `srx-ui`, `srx-editor`, `srx-kit`, `srx-vcs`, `srx-mcp`, `srx-mobile`, `srx-relay`, `srx-index`, `srx-verify` (`cvc5`), `srx-oracle`. | macOS, Linux, Windows, iOS, Android |
| **`v0.2.0`** | `+4` (`34`) | Lazy `srx-webview`, `srx-design`, pure-Rust `srx-bots`, and `srx-dream`. | macOS, Linux, Windows |
| **`v0.3.0`** | `+2` (`36`) | Team `srx-collab` (`loro 1.20` CRDT docs/Kanban, `SSHSIG` COBs, `BEP 52` `librqbit`, A/V) and `srx-web` (`wasm32` DOM + Canvas2D PTY). | Web + P2P teams |
| **`v0.4.0`** | `+8` (`44`) | `srx-voice` (`Parakeet`/`Kokoro`), `srx-computer` (3-OS AX + emulators), `srx-remote`, `srx-cluster`, `srx-telemetry`, `srx-debug`, `srx-wasm`, `srx-wit`. | Voice, AX, SSH, optional K8s |
| **`v1.0.0`** | `44` frozen | Frozen `1.0` wire and SQLite schemas, `10M` fuzz runs, Miri, `72 h` soak, CycloneDX SBOM, and `sigstore` attestations. | All supported targets |

Full exit gates live in [design/roadmap.md](./design/roadmap.md).

---

## Documentation

| Document | Contents |
| :--- | :--- |
| [design/roadmap.md](./design/roadmap.md) | `v0.1.0`–`v1.0.0` crate partition, exit gates, and pre-kickoff freeze checklist. |
| [specs/README.md](./specs/README.md) | Nine normative Rust crate specifications, workspace DAG, and config map. |
| [design/architecture.md](./design/architecture.md) | Master system architecture, CUJs, alternatives, NFRs, and file-by-file plan. |
| [features/matrix.md](./features/matrix.md) | Cross-ADE feature matrix, token-overhead matrix, and auth-rotation matrix. |
| [adr/README.md](./adr/README.md) | Eight accepted Architecture Decision Records and exit triggers. |
| [AGENTS.md](./AGENTS.md) | Clean-room rules, license allowlist, Mermaid standard, and ASD-STE100 rules. |

<details>
<summary><strong>Research, Competitive Audit, and Brand Assets</strong></summary>

<!-- srx:sync:start:readme_research_drawer -->
* [design/INDEX.md](./design/INDEX.md) — Master index of 449 tool dossiers, 3 workspace audits, and 23 `anomalyco` projects.
* [design/landscape.md](./design/landscape.md) — 16-track verdict ledger (`184 Supersede`, `60 Foundation`, `158 Interop`, `47 Disqualified`), crate audit, and threat model.
* [features/README.md](./features/README.md) — 20 feature docs (`16` subsystem specs, `matrix.md`, `freeze.md`, `unified.md`, and `wishlist.md`).
* [research/README.md](./research/README.md) — 63 verified arXiv papers (`papers.json`, `references.bib`, and 8 topic briefs).
* [design/sharbh.md](./design/sharbh.md) — Concept brief and cross-track analysis.
* [design/ICONOGRAPHY.md](./design/ICONOGRAPHY.md) — Brand rules, color tokens, `Lucide` UI icons, and TUI glyph fallbacks.
* [scripts/README.md](./scripts/README.md) — 13 automation and cross-platform packaging scripts (dry-run ready ahead of `v0.1.0`).
<!-- srx:sync:end:readme_research_drawer -->

</details>

---

## Follow, Contribute, and License

* **Follow `v0.1.0-alpha.1`:** Star or Watch this repository, and track [Releases](https://github.com/sarvex/sharbh/releases).
* **Review or file feedback:** Open a structured issue via [GitHub Issues](https://github.com/sarvex/sharbh/issues/new/choose). Read [CONTRIBUTING.md](./CONTRIBUTING.md) and [AGENTS.md](./AGENTS.md) before pull requests.
* **Security:** Report vulnerabilities privately via [SECURITY.md](./SECURITY.md) or `sarvex.jatasra@gmail.com`.
* **License:** Clean-room `MIT` core ([LICENSE](./LICENSE), [NOTICE](./NOTICE)). Permitted Cargo licenses include `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, `Apache-2.0 WITH LLVM-exception`, scoped `ring` (`MIT AND ISC AND OpenSSL`), scoped `CDLA-Permissive-2.0` (`webpki-roots >= 0.26.11`), and transitive `Unicode-3.0` data tables. See [AGENTS.md](./AGENTS.md) for full rules.
* **Community:** [CONDUCT.md](./CONDUCT.md) · [GOVERNANCE.md](./GOVERNANCE.md) · [MAINTAINERS.md](./MAINTAINERS.md) · [SUPPORT.md](./SUPPORT.md) · [CHANGELOG.md](./CHANGELOG.md).
* **Docs standard:** All Sharbh docs follow Simplified Technical English (`ASD-STE100 Issue 9`) with zero bundled copyrighted dictionary files.
