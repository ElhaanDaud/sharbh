# Vibe Kanban (`BloopAI/vibe-kanban`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [BloopAI/vibe-kanban](https://github.com/BloopAI/vibe-kanban) | [vibekanban.com](https://www.vibekanban.com)
* **Access & License:** Open-source, **Apache-2.0** *(Bloop company shut down April 10, 2026; community-maintained local-first OSS)*
* **Language / Stack:** **Rust** (`Axum` + `Tokio` + `SQLite` metadata + filesystem append-only logs) + **React** / TypeScript frontend (`npx vibe-kanban@latest`)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BloopAI/vibe-kanban` | SPDX `Apache-2.0` | release `v0.1.48.1796459290` | stars `29,060` | pushed `2026-12-05` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launched via `npx vibe-kanban@latest` local server runner; wraps external agent CLIs. |
| **TUI** | None | Browser-based Kanban UI backed by a local Rust `Axum` server. |
| **Desktop GUI** | None | Web-first local interface (no native GPU desktop binary). |
| **IDE** | Partial | Diff viewer, task board, and local dev-server preview proxy; not a full LSP editor. |
| **Web** | Full | Primary React/TypeScript Kanban board served over localhost (`VK_SHARED_API_BASE` optional self-host). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | Responsive browser only. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Self-hosted API override:** `VK_SHARED_API_BASE` replaces defunct Bloop hosted cloud endpoints removed in `v0.1.47`–`v0.1.48`.
* **Cross-compilation fix:** Later releases vendored OpenSSL to unblock Linux `musl` and Windows-MSVC builds.
* **Playwright MCP hook:** Integrates Playwright MCP servers for automated browser QA over preview environments.
* **Corporate milestone (April 10, 2026):** Bloop ceased commercial operations (free-tier monetization gap) and transitioned the repo to community-maintained local-first OSS.

---

## Core Concepts and Technical Mechanisms

* **Rust `Axum` + `Tokio` local orchestrator:** Spawns and monitors external coding CLIs (`Claude Code`, `Codex`, `OpenCode`) concurrently behind a local HTTP/WebSocket control server and React Kanban board.
* **SQLite metadata + filesystem log split:** Originally stored all agent output inside SQLite, then moved append-only agent logs onto the host **filesystem** to avoid database bloat and WAL contention under heavy concurrent output.
* **Per-task Git worktree isolation:** Assigns every Kanban card its own isolated Git worktree so parallel tasks (for example auth refactor alongside UI updates) never overwrite each other's files.
* **Local preview proxy:** Proxies active dev servers per worktree for human and Playwright MCP visual inspection.
* **Lazy agent startup (`v0.1.48`):** Fixed eager background spawning of unused `OpenCode` binaries on startup and prevented massive LLM tool outputs from freezing the React browser UI.
* **Eliminating cloud dependency:** `v0.1.47`–`v0.1.48` stripped legacy hosted cloud dependencies after Bloop's April 2026 wind-down.

```mermaid
flowchart LR
    Ui["React / TS Kanban Board (Browser)"] --> Api["Rust Axum + Tokio Server (Host-Header Hardened)"]
    Api --> Db["SQLite (Task State)"]
    Api --> Logs["Filesystem (Append-Only Logs)"]
    Api --> W1["Git Worktree A (Claude / Codex / OpenCode)"]
    Api --> W2["Git Worktree B + Playwright MCP"]
```

---

## Release Notes and Feature Evolution

* **April 2026 Company Transition:** Bloop shut down hosted services on April 10, 2026 and transitioned Vibe Kanban into a local-first community-maintained `Apache-2.0` project.
* **`v0.1.47` – `v0.1.48` (Dec 2026):** Removed legacy Bloop cloud defaults (replacing with opt-in `VK_SHARED_API_BASE`), fixed eager spawning of unused `OpenCode` binaries, prevented large LLM tool outputs from freezing React DOM rendering, vendored OpenSSL for `musl`/Windows-MSVC cross-builds, and patched four security advisories (`GHSA-xjpw-fvhj-34hg`, `GHSA-r5v8-r4wp-gwfc`, `GHSA-6x2m-grfc-8m6f`, `GHSA-rrhv-24wq-6q5j`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Repository scripts (`Settings -> Repositories`):** Defines per-repo `setup` scripts (run right after worktree creation), `cleanup` scripts (teardown), and `dev server` scripts (proxied for browser/Playwright previews).
* **Environment variables:** `DISABLE_WORKTREE_CLEANUP` preserves failed/expired worktrees for debugging; `VK_SHARED_API_BASE` points to an optional self-hosted sync relay.
* **MCP server settings (`Settings -> MCP Servers`):** Configures JSON entries per coding agent; Vibe Kanban itself exposes MCP tools (`update_setup_script`, `update_cleanup_script`, `update_dev_server_script`) so agents modify workspace config programmatically.

---

## Developer Workflow Analysis

1. **Board launch:** Developer runs `npx vibe-kanban@latest` to start the local Rust `Axum` server and open the React Kanban board.
2. **Card-to-worktree dispatch:** Creating/starting a card provisions an isolated Git worktree, executes the repo `setup` script, and launches the assigned CLI agent.
3. **Log & preview inspection:** Bulk logs stream to flat files while the preview proxy exposes the worktree dev server to humans and Playwright MCP.
4. **Diff review & landing:** Developer inspects diffs inline, triggers cleanup/dev scripts, and opens PRs.
5. **Failed-run debugging:** Setting `DISABLE_WORKTREE_CLEANUP` leaves failed task worktrees intact for postmortem inspection.

---

## Empirical Metrics and Benchmarks

* **Adoption and release pace:** `29,060` GitHub stars (`BloopAI/vibe-kanban`, `v0.1.48.1796459290`, pushed `2026-12-05`).
* **Runtime footprint:** Exact idle RSS (Rust server + Node/browser tab) and SQLite-to-filesystem write latency improvements remain `Unmeasured` inside Sharbh's benchmark suite.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Local web server spawning external agent CLIs inside host worktrees with user privileges. No `Cedar` policy engine, OS sandbox wrapper, or credential-injecting proxy.
* **Disclosed GitHub Security Advisories (2026):**
  * **`GHSA-xjpw-fvhj-34hg`:** OAuth callback page XSS.
  * **`GHSA-r5v8-r4wp-gwfc`:** Preview proxy local API exposure.
  * **`GHSA-6x2m-grfc-8m6f`:** DNS rebinding vector against local API (fixed with strict `Host`-header checks and CSP).
  * **`GHSA-rrhv-24wq-6q5j`:** Relay tunnel route missing explicit request signatures.
* **Browser UI freezes (pain point):** Massive LLM tool outputs froze the React DOM before `v0.1.47`–`v0.1.48`.
* **Cloud sunset churn (pain point):** Bloop's April 2026 shutdown forced removal of hosted cloud features and self-host migration (`VK_SHARED_API_BASE`).

---

## Architectural Trade-offs and Limitations

* **Localhost HTTP attack surface:** Exposing control APIs to browser tabs invited XSS, preview-proxy bleed, and DNS-rebinding advisories (`4` GHSAs in 2026).
* **OpenSSL vendoring burden:** Cross-compiling `musl` and Windows binaries required vendoring OpenSSL instead of pure-Rust `rustls`.
* **No native editor, PTY mux, or blind oracle:** Requires external editors, lacks crash-surviving `srx-pty` daemons, and omits `srx-oracle` verification gates.
* **Maintenance sustainability:** Company shutdown leaves future development dependent on community volunteers.

---

## How Sharbh Surpasses or Uses This

### What Makes Vibe Kanban Effective Today

* Proves splitting append-only agent logs out of SQLite onto flat files prevents database bloat under parallel log streams.
* Popularizes clean Kanban-to-worktree task isolation and `Apache-2.0` local-first orchestration.

### How Sharbh Outperforms or Uses It

* **Zero localhost HTTP control surface (`srx-proto`):** Eliminates all four `Vibe Kanban` GHSA classes (XSS, DNS rebinding, preview proxy bleed, unsigned tunnel routes) by communicating over permissioned binary `UDS` / Named Pipes — never unauthenticated localhost HTTP (`ADR-0002`, `ADR-0005`).
* **Pure-Rust `rustls` + flat-log split (`srx-store`):** Keeps SQLite WAL strictly for structured DAG/audit rows and streams bulk logs to flat files with zero OpenSSL dependency.
* **Native GPU desktop + CoW worktrees + `Refinery`:** Replaces React-over-localhost and plain `git worktree` with `srx-ui` (`gpui`), `APFS clonefile` / `FICLONE`, `Cedar` sandboxes, and blind `srx-oracle` verification. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Localhost HTTP/browser control planes exposed to DNS rebinding and preview-proxy API bleed.
* Vendored OpenSSL builds instead of pure-Rust `rustls` (isolated outside `srxd`).
* Spawning external agent binaries eagerly on startup before user selection.

---

## Primary Sources

* [Vibe Kanban GitHub Repository](https://github.com/BloopAI/vibe-kanban)
* [Vibe Kanban Official Site & Blog](https://www.vibekanban.com)
* [Vibe Kanban Security Advisories (GHSAs)](https://github.com/BloopAI/vibe-kanban/security/advisories)
* [OpenOrchestrators — Vibe Kanban v0.1.48 Notes](https://openorchestrators.org)

---

## Cross-References

* [Superset / Paradev Dossier](../superset-paradev/README.md)
* [Conductor Dossier](../conductor/README.md)
* [Gas Town and Beads Dossier](../gas-town-beads/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
