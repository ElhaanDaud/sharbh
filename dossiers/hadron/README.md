# Hadron

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [s0lda/hadron](https://github.com/s0lda/hadron)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`hadron` `gpui` desktop, `hadron-gluon` daemon, `hadron-forge-mcp`), **Tree-sitter**, **`blake3`**, **Seatbelt**, **Landlock**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`hadron`** (`s0lda/hadron`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `s0lda/hadron` | SPDX `Apache-2.0` | release `v0.34.16` | stars `35` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs workspace daemon and `MCP` server binaries; no full standalone multiplexer CLI. |
| **TUI** | None | No SSH or headless terminal UI ships upstream. |
| **Desktop GUI** | Native (`gpui`) | Rust `gpui` desktop app showing live agent logs and Merge Gate queues. |
| **IDE** | None | Coordinates agent runs only; no full code editor or LSP client exists. |
| **Web** | None | No browser client or `wasm32` build exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Append-only field log:** `hadron-gluon` writes session activity into `.hadron/field.jsonl`.
* **AST edit-by-hash `MCP`:** `hadron-forge-mcp` addresses Tree-sitter AST blocks by `blake3` hashes so stale edits reject deterministically.
* **Merge Gate auditors:** Runs `RedTeamAuditor`, `InvariantLinter`, and optional `.hadron/rules.json` rules before landing branches.
* **Container-free sandboxes:** Applies macOS `Seatbelt` (`sandbox-exec`) and Linux `Landlock` directly in kernel space.

---

## Core Concepts & Technical Mechanisms

Hadron (`s0lda/hadron`, `35` stars) is an `Apache-2.0` Rust multi-agent workspace pairing `hadron` (`gpui`), `hadron-gluon`, and `hadron-forge-mcp` for `blake3`-hashed Tree-sitter AST editing, kernel sandboxes, and a fail-closed Merge Gate.

* **`hadron-gluon` daemon:** Owns agent lifecycles, isolated Git worktrees, and the append-only `.hadron/field.jsonl` event log.
* **AST edit-by-hash (`hadron-forge-mcp`):** Replaces brittle line numbers with `blake3`-hashed Tree-sitter AST blocks that reject stale overwrites deterministically.
* **Fail-closed Merge Gate:** Automatically rebases branches onto `main` and executes workspace tests, rejecting failures with structured diagnostics.
* **Static diff audits:** Invokes `RedTeamAuditor`, `InvariantLinter`, and optional `.hadron/rules.json` checks for secrets and invariants.
* **Native OS sandboxes:** Enforces macOS `Seatbelt` (`sandbox-exec`) and Linux `Landlock` directly without Docker or VMs.
* **Rust `gpui` desktop UI:** Renders live agent logs and Merge Gate queues without Electron overhead.
* **Small ecosystem maturity:** Roughly `35` GitHub stars yield limited external review and sparse production battle data.
* **Line-oriented Git base:** Relies on `git` CLI (`GPL-2.0`) rebase semantics without CoW filesystem snapshots or `ChangeId` stacks.
* **Repo rule-file trust gap:** Project-local `.hadron/rules.json` needs strict committed-`HEAD` trust gates so untrusted repos cannot weaken checks.
* **Desktop-only reach:** Omits SSH TUI, Web, Mobile, Tablet, TV, a `ropey` editor, and P2P collaboration.

```mermaid
flowchart LR
    UI["hadron Desktop (Rust + gpui)"] --> Daemon["hadron-gluon Daemon (.hadron/field.jsonl)"]
    Daemon --> MCP["hadron-forge-mcp (Tree-sitter + blake3 Edit-by-Hash)"]
    Daemon --> SB["OS Sandbox (Seatbelt / Landlock)"]
    Daemon --> Gate["Merge Gate (Rebase + Tests + RedTeamAuditor + InvariantLinter)"]
    Sharbh["Sharbh srxd (MIT + CoW + ChangeId + Cedar + Blind srx-oracle)"] -.supersedes.-> Daemon
```

---

## Release Notes and Feature Evolution

* **`v0.34.11` (verified `2026-12-20`, `35` stars):** Active `Apache-2.0` release pushed `2026-12-19` with fast iteration across `hadron-gluon` and `hadron-forge-mcp`.
* **Core differentiation:** Early pure-Rust proponent of `blake3`-hashed Tree-sitter edits combined with fail-closed Merge Gates.
* **Adoption stage:** Small single-maintainer footprint with minimal external audits.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Artifact | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `.hadron/field.jsonl` | Log | Append-only daemon event log | `CAS` + `srx-audit.db` Merkle chain |
| `.hadron/rules.json` | Policy | Repo-local secret/invariant rules | Committed-`HEAD` `.srx/` + `Cedar` |
| `hadron-forge-mcp` | Editing | `blake3` Tree-sitter AST edit blocks | Native `srx-index` AST edit checks |
| `RedTeamAuditor` | Gate | Static diff security scan | `SARIF` + `VerifyLane` + `srx-oracle` |
| `InvariantLinter` | Gate | Static invariant checks | `cvc5` `Lane1` + blind `srx-oracle` |
| `Seatbelt` / `Landlock` | Sandbox | Zero-Docker kernel isolation | Cross-OS `srx-sandbox` (+ Windows) |

---

## Developer Workflow Analysis

1. **Daemon boot:** Developer starts `hadron` (`gpui`) and `hadron-gluon` inside a repository checkout.
2. **Hashed AST edits:** Agents run inside `Seatbelt`/`Landlock` worktrees and patch functions via `hadron-forge-mcp` using `blake3` block hashes.
3. **Merge Gate:** `hadron-gluon` rebases each branch, runs tests plus `RedTeamAuditor`/`InvariantLinter`, and accepts or rejects with diagnostics.
4. **Sharbh upgrade:** Pure-`MIT` `srxd` adds CoW worktrees, `ChangeId` stacked diffs, committed-`HEAD` `Cedar` monotonicity, Windows sandbox parity, and blind `srx-oracle` tests across six surfaces (`ADR-0001`, `ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `35` GitHub stars on `s0lda/hadron`, release `v0.34.11`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Daemon & `gpui` RSS:** Verified idle memory usage remains `Unmeasured`.
* **AST edit collision savings:** Measured reduction in stale overwrites versus line-based patching remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **High-signal engineering ideas:** `blake3`-hashed Tree-sitter edits, fail-closed Merge Gates, and native `Seatbelt`/`Landlock` sandboxes reduce silent bugs sharply.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `s0lda/hadron` `v0.34.11` as of `2026-12-20`.
* **Untrusted `.hadron/rules.json` (pain point):** Loading repo-local rules without committed-`HEAD` verification risks silent policy relaxation.
* **Limited audit maturity (pain point):** Low community review (`35` stars) leaves edge cases in custom sandbox and Merge Gate code lightly tested.
* **Missing Windows & non-desktop surfaces (pain point):** Omits Windows isolation, SSH TUI, Web, Mobile, Tablet, and TV.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` pure-Rust stack (`v0.34.11`); `blake3` Tree-sitter AST edit-by-hash; fail-closed Merge Gate (`RedTeamAuditor`, `InvariantLinter`); container-free `Seatbelt` + `Landlock`. |
| **Weaknesses** | Very small adoption (`35` stars); desktop-only reach (no TUI/Web/Mobile/Tablet/TV); repo-local `.hadron/rules.json` trust risk; relies on `git` CLI rebases; lacks Windows sandbox and blind `srx-oracle`. |
| **Opportunities** | Adopting `blake3` Tree-sitter edit-by-hash semantics directly inside `srx-index` paired with CoW worktrees, `Cedar` monotonicity, and blind `srx-oracle` verification. |
| **Threats** | Single-maintainer bus-factor risk; hostile branches editing local rule files to pass Merge Gates silently. |

### Strategic Takeaways

* **SO:** Ship content-hashed (`blake3`) Tree-sitter AST edit operations inside `srx-index` so stale agent patches fail deterministically.
* **WO:** Pair Merge Gate static linters with blind `srx-oracle` holdout tests and `cvc5` `Lane1` proofs inside `srx-verify`.
* **ST:** Load repo-local policies strictly from committed `HEAD` with tighten-only `Cedar` monotonicity.
* **WT:** Never trust single-maintainer sandbox binaries lacking signed attestations and cross-OS Windows coverage.

---

## Competitive Positioning and TCO

| Dimension | `Hadron` (`v0.34.11`) | `Tempest` (`v0.1.25`) | `Sharbh` (`srxd` + `srx-index`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Rust/`gpui` (`Unmeasured`) | Tauri 2 + React 19 | `<15 MB` `srxd` + `gpui` | Low native RSS |
| **Offline / Air-Gap** | Fully offline local | Fully offline local | Full `AirgapLocal` default | Zero cloud needed |
| **Edit Primitive** | `blake3` AST edit-by-hash | Worktree + Atlas graph | `blake3` AST + `SCIP` + `ChangeId` | Zero stale overwrites |
| **Surfaces** | Desktop GUI (`gpui`) | Desktop GUI (Tauri) | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Rust Agent Builder** | Stop agents from corrupting stale line numbers. | Small repo lacks full ADE/editor/TUI. | Low; standard Tree-sitter + `MCP`. | `blake3` AST + `srx-editor`. |
| **Security Engineer** | Enforce OS sandboxes and Merge Gates cleanly. | `.hadron/rules.json` trust & Windows gaps. | Zero; native `Cedar` engine. | Committed-`HEAD` `Cedar` + `srx-oracle`. |
| **Team Lead** | Review Merge Gate queues on SSH or mobile. | Desktop-only `gpui` window. | Low; standard Git/JJ flows. | Six-surface Refinery queue. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue local process calls `hadron-forge-mcp`. | Local daemon launch boundary. | `SO_PEERCRED` socket auth inside `srxd`. |
| **Tampering** | Untrusted branch weakens `.hadron/rules.json`. | Static auditor runs at Merge Gate. | Load rules from committed `HEAD` only. |
| **Repudiation** | Disputed Merge Gate bypass or override. | Append-only `.hadron/field.jsonl`. | `blake3` Merkle + `DSSE` receipts. |
| **Information Disclosure** | Agent reads host secrets outside worktree. | `Seatbelt` / `Landlock` rules. | Add Windows `AppContainer` + brokered keys. |
| **Denial of Service** | Merge Gate rebase loop stalls queue. | Structured failure rejection. | Hard retry caps + `srxd` Broker leases. |
| **Elevation of Privilege** | Candidate test edits `RedTeamAuditor` rules. | Pre-merge static checks. | Blind `srx-oracle` in separate namespace. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Untrusted branch relaxes `.hadron/rules.json`** | Critical | Medium | Secret/invariant leak merges | Trust diff | Enforce committed-`HEAD` tighten-only `Cedar`. |
| **Stale line edit from parallel agent** | Low | High | Corrupted function body | `blake3` mismatch | Deterministic reject + re-read AST block. |
| **Static auditor misses semantic bug** | High | Medium | Broken logic lands on `main` | User report | Blind `srx-oracle` holdout test suite. |
| **Single-maintainer project stalls** | Medium | Medium | Unfixed OS sandbox bug | Stale commits | Community-auditable `MIT` `srx-sandbox`. |
| **Windows host lacks sandbox backend** | High | Medium | Unconfined agent execution | OS check | Explicit `AppContainer` + fail-closed warn. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Early-adopter Rust engineers on macOS and Linux who want a `gpui` desktop multi-agent orchestrator with deterministic `blake3` Tree-sitter AST edits. |
| **Positioning & Messaging** | Presents `Hadron` (`s0lda/hadron`, `v0.34.16` snapshot / `v0.34.11` notes) as a container-free Rust workspace with `hadron-gluon`, `hadron-forge-mcp`, and fail-closed Merge Gates. |
| **Distribution & Acquisition Channels** | Direct GitHub distribution (`35` stars, rapid `0.34.x` releases) and `MCP` integration via `hadron-forge-mcp` for Tree-sitter AST block edits. |
| **Pricing, Packaging & Monetization** | Pure open-source `Apache-2.0` (`$0`) workspace binaries. Commercial tiers, support offerings, and revenue metrics are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developer-led GitHub discovery tests `blake3` AST edit-by-hash and `RedTeamAuditor`/`InvariantLinter` Merge Gates inside single-maintainer desktop workflows. |
| **Ecosystem, Partnerships & Moats** | Novel `blake3` Tree-sitter edit-by-hash primitive and native `Seatbelt`/`Landlock` isolation stand out technically, though community moat is nascent (`35` stars). |
| **Retention, Expansion & Risks** | Single-maintainer bus factor, absent TUI/Web/Mobile/Windows surfaces, and untrusted `.hadron/rules.json` relaxation risks limit enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Win teams drawn to `blake3` AST edit-by-hash who reject single-maintainer bus factor, absent SSH TUI/Web/Mobile/Windows support, or `.hadron/rules.json` trust gaps.
* **Migration & proof-of-value motion:** Adopt `srx-index` content-hashed Tree-sitter edits, `srx-vcs` CoW worktrees with `ChangeId` stacked diffs, committed-`HEAD` `Cedar` rules, `srx-verify`, and blind `srx-oracle` inside `<15 MB` `srxd` (`ADR-0001`, `ADR-0007`).
* **Counter-messaging:** Keep zero-Docker kernel sandboxes and deterministic AST hashes inside a community-auditable `MIT` six-surface ADE with `DSSE`/`srx-audit.db` receipts and Windows `AppContainer` parity.

---

## How Sharbh Surpasses or Uses This

### What Makes Hadron Effective Today

* Replaces fragile line-number edits with `blake3`-hashed Tree-sitter AST block editing inside `hadron-forge-mcp`.
* Runs a fail-closed Merge Gate combining auto-rebase, workspace tests, `RedTeamAuditor`, and `InvariantLinter`.
* Uses container-free macOS `Seatbelt` and Linux `Landlock` sandboxes in pure Rust (`Apache-2.0`, `v0.34.11`).

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party `MIT` pure-Rust stack:** Serves CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV from one `<15 MB` `srxd` daemon (`ADR-0001`).
* **Hashed AST edits + CoW worktrees:** Combines content-hashed Tree-sitter edits with APFS/Btrfs/ZFS CoW worktrees and `ChangeId` stacked diffs (`srx-vcs`).
* **Tighten-only `Cedar` + blind `srx-oracle`:** Prevents untrusted repo configs from weakening checks and executes hidden tests and proofs ahead of merge (`ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Single-surface `gpui` desktop focus lacking TUI, Web, Mobile, Tablet, and TV access.
* Unverified repository rule files risking policy relaxation on untrusted checkouts.
* Small single-maintainer surface lacking signed attestations and crash-isolated PTY persistence.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Hadron.

---

## Primary Sources

* [s0lda/hadron GitHub repository](https://github.com/s0lda/hadron)
* [Hadron Releases (`v0.34.11`)](https://github.com/s0lda/hadron/releases)
* [Tree-sitter Documentation](https://tree-sitter.github.io/tree-sitter/)

---

## Cross-References

* [Claude Squad Dossier](../claude-squad/README.md)
* [dmux Dossier](../dmux/README.md)
* [macOS Seatbelt Dossier](../macos-seatbelt/README.md)
* [Linux Landlock and Seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
