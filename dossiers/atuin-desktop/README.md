# Atuin Desktop (`atuinsh/desktop`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [atuinsh/desktop](https://github.com/atuinsh/desktop)
* **Access & License:** Open-source, **`Apache-2.0`** (upstream repository **archived read-only** in 2026)
* **Language / Stack:** **Rust** execution engine (**Tauri** backend) + TypeScript/web frontend + local **SQLite** storage + optional Atuin Hub sync
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Atuin Desktop** (`atuinsh/desktop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `atuinsh/desktop` | SPDX `Apache-2.0` | release `v0.2.20` | stars `2,442` | pushed `2026-04-29` | status `ARCHIVED` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Atuin Desktop (`atuinsh/desktop`) turned static operational docs into local-first **executable runbooks** combining Markdown prose with stateful shell, SQL, HTTP, and metrics blocks inside a Tauri desktop shell.

* **Block-based runbook model:** Mixes Markdown commentary with runnable shell scripts, SQL queries, HTTP requests, and structured output views inside one document.
* **Rust + Tauri execution backend:** Delegates block execution, local storage, and OS process management to a Rust Tauri backend paired with a webview frontend.
* **Local-first SQLite persistence:** Stores runbook definitions, block states, and execution history locally inside SQLite without requiring cloud sign-in for solo use.
* **Optional Atuin Hub sync:** Syncs team runbooks across devices via Atuin Hub when users opt into shared workspaces.
* **Inline variable chaining:** Passes captured outputs from earlier shell, SQL, or HTTP blocks into downstream template variables inside the same runbook.
* **Built-in database query blocks:** Executes SQL queries against configured Postgres, MySQL, or SQLite targets and renders tabular results inline.
* **HTTP request blocks:** Fires parameterized REST requests inline during incident response or staging smoke checks.
* **Replacement for rotting wikis:** Aims to prevent runbook drift by keeping documentation and executable commands inside one versionable artifact.
* **`Apache-2.0` open-beta licensing:** Published source under permissive `Apache-2.0` during open beta before the repository entered archival freeze.
* **2026 archival freeze:** Upstream archived `atuinsh/desktop` read-only (`v0.2.20`, last pushed `2026-04-29`), ending active maintenance and security fixes.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Not shipped | Companion to Atuin CLI, though runbook execution centers on the desktop app. |
| TUI | Not shipped | No interactive terminal UI inside `atuinsh/desktop`. |
| Desktop GUI | Primary (archived) | Tauri desktop app (`v0.2.20`) hosting webview-rendered runbook blocks. |
| IDE | Not shipped | No VS Code or JetBrains extension. |
| Web | Optional sync | Optional Atuin Hub cloud workspace for sharing runbooks across teams. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Storage & sync:** Uses local SQLite state with optional Atuin Hub sync tokens when cloud collaboration is enabled.
* **Tauri runtime:** Standard webview debugging and platform-specific Tauri bundle artifacts across macOS, Linux, and Windows.
* **Community wrappers:** Minimal independent wrapper ecosystem following the 2026 repository archival.

---

## Architecture

```mermaid
flowchart LR
    User["Operator / SRE"] --> Webview["Tauri Webview Frontend (Archived)"]
    Webview --> Rust["Rust Tauri Backend (v0.2.20)"]
    Rust --> Blocks["Shell / SQL / HTTP / Markdown Blocks"]
    Rust --> SQLite["Local SQLite Runbook DB"]
    Rust -. "Optional" .-> Hub["Atuin Hub Sync"]
```

---

## Release Notes and Feature Evolution

* **`v0.2.20` (`pushed 2026-04-29`, `2,442` stars, `Apache-2.0`, `ARCHIVED`):** Shipped open-beta executable Markdown runbooks pairing a Rust/Tauri execution engine with local SQLite and optional Atuin Hub sync before entering read-only archival.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Mechanism / Block Type | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Local state store** | Local SQLite DB | Persists runbooks, block state, and execution history | `srx-kernel.db` WAL store |
| **Team sync** | Atuin Hub sync tokens | Optional cloud sharing across team workspaces | P2P `iroh` + Git-versioned runbooks |
| **Executable blocks** | Markdown, shell, SQL, HTTP, metrics | Runs Postgres/MySQL/SQLite queries and REST checks inline | `srx-pty` + `srx-sandbox` blocks |
| **Variable chaining** | Template variables | Passes captured outputs into downstream blocks | Typed Task DAG outputs |

---

## Developer Workflow Analysis

1. **Open versioned runbook:** Operator loads a Markdown runbook inside the Tauri desktop app backed by local SQLite.
2. **Run stateful blocks:** Operator clicks through shell scripts, SQL queries, and parameterized HTTP checks without switching windows.
3. **Chain captured outputs:** Earlier block outputs populate downstream template variables inside the same incident or smoke-test document.
4. **Record and share:** Execution history saves locally in SQLite, with optional Atuin Hub sync for team visibility.

---

## Empirical Metrics & Benchmarks

* **Adoption & archival baseline:** Reached `2,442` GitHub stars before archiving (`v0.2.20`, final push `2026-04-29`).
* **Measured runtime benchmarks:** Upstream publishes no quantitative idle-RSS, cold-start latency, or block-execution throughput benchmarks (`unmeasured` webview memory footprint).
* **Maintenance status:** `0` ongoing upstream patches or security releases after archival.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived upstream codebase:** Read-only repository leaves Tauri, webview JS packages, and SQL/HTTP drivers without ongoing security updates.
* **Tauri webview UI overhead:** Couples executable terminal workflows to webview chrome rather than a native GPU renderer sharing PTY blocks directly.
* **No ADE policy or sandbox gate:** Runs shell and SQL blocks without `Cedar` policy authorization, OS-level `Landlock`/microVM sandboxing, or `TrustRank` taint tracking.
* **Disconnected from agent Task DAGs:** Focuses on manual human-clicked runbooks rather than replayable agent-verified `VerificationEnvelope` procedures.
* **Missing tamper-evident audit trails:** Lacks unified `srx-audit.db` recording linking executed runbook steps to `ChangeId` commits and approver identities.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Proved the ergonomics of uniting Markdown narrative with typed, stateful shell, SQL, HTTP, and metrics blocks inside one local-first artifact.

### How Sharbh Outperforms or Uses It

* **Native typed runbook blocks (`Supersede`):** Sharbh embeds executable runbooks directly into its pure-Rust `MIT` block/pane engine over `srx-pty`, `srx-sandbox`, and `srx-telemetry`—with zero Tauri webview dependency.
* **Policy-gated execution:** Every runnable shell, SQL, or HTTP block passes `Cedar` approvals, `TrustRank` tagging, and reproducible `srx-audit.db` provenance logs.
* **Unified `ChangeId` linkage:** Runbooks execute safely inside CoW worktrees and attach directly to `srx-kernel` task DAGs and `VerificationEnvelope` receipts.

### Structural Weaknesses Sharbh Refuses to Inherit

* Taking runtime dependencies on an archived upstream desktop repository.
* Embedding Tauri webviews into a native GPU ADE.
* Executing operational shell or SQL blocks outside default-deny `srx-sandbox` isolation.

---

## Primary Sources

* [atuinsh/desktop GitHub repository (archived)](https://github.com/atuinsh/desktop)
* [Atuin official website](https://atuin.sh)
* [Atuin Desktop open-source announcement](https://blog.atuin.sh)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
