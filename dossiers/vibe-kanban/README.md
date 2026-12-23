# Vibe Kanban (`BloopAI/vibe-kanban`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [BloopAI/vibe-kanban](https://github.com/BloopAI/vibe-kanban) | [vibekanban.com](https://www.vibekanban.com)
* **Access & License:** Open-source, **Apache-2.0** *(Bloop company shut down April 10, 2026; community-maintained local-first OSS)*
* **Language / Stack:** **Rust** (`Axum` + `Tokio` + `SQLite` metadata + filesystem append-only logs) + **React** / TypeScript frontend (`npx vibe-kanban@latest`)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `BloopAI/vibe-kanban` | SPDX `Apache-2.0` | release `v0.1.48.1796459290` | stars `29,076` | pushed `2026-12-05` | verified `2026-12-23` (`github-api`)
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
* **Lifecycle script automation:** Runs per-repo `setup`, `cleanup`, and `dev server` scripts configured via `Settings -> Repositories` right around each worktree lifecycle.
* **Self-modifying MCP surface:** Exposes `update_setup_script`, `update_cleanup_script`, and `update_dev_server_script` MCP tools so agents configure workspaces programmatically.
* **Debug retention toggle:** Honors `DISABLE_WORKTREE_CLEANUP` so failed or expired task worktrees stay intact for postmortem inspection.
* **Host-header and CSP hardening:** Patched DNS rebinding (`GHSA-6x2m-grfc-8m6f`) with strict `Host`-header checks and Content Security Policy rules on local API routes.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean `Apache-2.0` Rust (`Axum` + `Tokio`) + React Kanban UX with `29,060` stars and simple `npx vibe-kanban@latest` start. | Bloop company shut down April 10, 2026, leaving ongoing maintenance dependent on community volunteers. |
| Proven SQLite metadata + filesystem append-only log split eliminates database bloat and WAL contention under heavy logs. | Localhost HTTP/browser control architecture produced four 2026 security advisories (XSS, proxy bleed, DNS rebinding, unsigned tunnel). |
| Per-task Git worktree isolation and Playwright MCP preview proxies simplify parallel web-app QA. | Cross-compiling `musl` and Windows binaries required vendoring OpenSSL instead of pure-Rust `rustls`. |
| `v0.1.47`–`v0.1.48` removed defunct cloud defaults and fixed eager `OpenCode` spawning and DOM freezes. | No native desktop binary, SSH TUI, LSP editor, `Cedar` sandbox, `Refinery` merge queue, or blind oracle. |

| Opportunities | Threats |
| :--- | :--- |
| Reuse the SQLite-state + flat-file-log storage pattern directly inside Sharbh's `srx-store`. | Four disclosed GHSAs (`GHSA-xjpw-fvhj-34hg`..`GHSA-rrhv-24wq-6q5j`) raise security scrutiny on localhost web orchestrators. |
| Replace browser-over-HTTP control planes with binary `UDS` / Named Pipes (`srx-proto`) to eliminate entire vulnerability classes. | Volunteer-only maintenance risks slower patches for upstream agent CLI changes and OS security bugs. |
| Convert Kanban-to-worktree workflows into Sharbh Task DAGs backed by CoW snapshots and `Refinery` queues. | Competing `MIT` orchestrators (`paradev`, `orca`) offer desktop apps, mobile sync, and active teams. |
| Standardize headless Playwright/browser QA hooks behind fail-closed `srx-sandbox` profiles. | Self-hosted `VK_SHARED_API_BASE` relays expand attack surface if deployed without strict request signing. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Adopt the flat-file log split and card-to-worktree ergonomics inside `srx-store` and `srx-ui` with pure-Rust `rustls` and `srx-proto`.
* **WO (Weaknesses + Opportunities):** Eliminate all four GHSA classes structurally by removing unauthenticated localhost HTTP control APIs in favor of permissioned IPC.
* **ST (Strengths + Threats):** Keep local-first, zero-cloud defaults (`VK_SHARED_API_BASE` lesson) so vendor shutdowns never break developer workflows.
* **WT (Weaknesses + Threats):** Avoid OpenSSL vendoring and React DOM log rendering; use native `gpui` virtualized panes and lazy agent startup.

## Competitive Positioning and TCO

| Dimension | Vibe Kanban (`v0.1.48`) | Direct Rivals (`superset-paradev` / `gas-town-beads`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | `Apache-2.0` community OSS; \$0 license cost plus user BYO agent CLI subscriptions. | `superset-paradev`: `MIT` core + paid cloud sync. `gas-town-beads`: `MIT` Go + Dolt + high API burn. | `MIT` pure-Rust core; \$0 license with hard cost circuit breakers and local `srx-llm` routing. |
| **Idle Footprint** | `Unmeasured` inside Sharbh harness (Rust `Axum` server + Node launcher + browser tab). | `superset-paradev`: Electron + Chromium. `gas-town-beads`: Go + Dolt + `tmux` panes. | `<50 MB` idle `srxd` target with native `gpui` / `Ratatui` and zero browser tab requirement. |
| **Offline / Air-Gap** | Local board works offline after `v0.1.47` cloud strip; wrapped CLIs still need vendor APIs. | Local-first cores; cloud sync optional. | Full air-gapped runtime with `mistral.rs`, `llama-server`, `mlx-lm`, and `iroh` P2P. |
| **Extensibility** | `MCP` server (`update_*_script`), Playwright MCP, repo scripts, and `VK_SHARED_API_BASE`. | `paradev`: `MCP` + TypeScript SDK. `gas-town-beads`: Gas City packs + Dolt SQL. | `MCP`, `ACP` v2, Task DAG IR, `.agents/` rules, and `WASI 0.3` plugins. |
| **Governance / License** | `Apache-2.0`, community-maintained after Bloop shut down April 2026. | `superset-paradev`: `MIT` (active team). `gas-town-beads`: `MIT` + Apache-2.0 Dolt. | `MIT` core repository with pure-Rust dependency allowlist and no OpenSSL vendoring. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Full-Stack Builder** | Track parallel feature cards with live dev-server previews and automated Playwright checks. | Large tool outputs froze the React DOM and browser tabs expose localhost API risks. | Low: Git worktrees and `setup`/`cleanup`/`dev server` scripts export cleanly. | Native `gpui` board with virtualized logs, lazy `srx-webview` previews, and CoW worktrees. |
| **Security Reviewer / AppSec** | Audit local agent orchestrators before approving them for internal engineering laptops. | Four 2026 GHSAs across OAuth XSS, preview-proxy bleed, DNS rebinding, and unsigned relay routes. | Low: minimal proprietary state; SQLite task rows map cleanly to open specs. | Binary `UDS` / Named Pipe IPC (`srx-proto`) removes localhost HTTP attack surface entirely. |
| **Open-Source Maintainer** | Run a self-hosted local-first Kanban board without relying on a VC-backed startup surviving. | Bloop shutdown shifted maintenance onto volunteers with slower release predictability. | Low: standard `Apache-2.0` repo and `npx` runner. | Actively maintained `MIT` pure-Rust stack with `rustls`, zero OpenSSL, and `Refinery`. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Vibe Kanban | Current Mitigation (`v0.1.48`) | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious webpage performs DNS rebinding (`GHSA-6x2m-grfc-8m6f`) against localhost `Axum` API. | Strict `Host`-header validation and CSP rules. | Eliminate localhost HTTP control APIs; bind `srx-proto` strictly to permissioned `UDS` / Named Pipes. |
| **Tampering** | Unsigned relay tunnel route (`GHSA-rrhv-24wq-6q5j`) or agent invokes `update_setup_script` silently. | Advisory fix requiring explicit request signatures on tunnel routes. | Require Ed25519-signed `iroh` frames and `Cedar` user approval before modifying repo lifecycle scripts. |
| **Repudiation** | Deleted task worktree loses context when cleanup runs automatically after an agent failure. | `DISABLE_WORKTREE_CLEANUP` preserves failed worktrees manually; flat logs append outputs. | Hash-chained `srx-audit` WAL retains tool calls, diffs, and oracle receipts after CoW cleanup. |
| **Information Disclosure** | Preview proxy exposes local API routes (`GHSA-r5v8-r4wp-gwfc`) or OAuth XSS leaks tokens (`GHSA-xjpw-fvhj-34hg`). | Patched proxy routing isolation and OAuth callback page sanitization. | Separate preview webviews in sandboxed `srx-webview` origins with zero access to daemon IPC or secrets. |
| **Denial of Service** | Massive LLM tool output freezes React DOM or eager `OpenCode` spawns saturate laptop memory. | `v0.1.48` stops eager `OpenCode` spawns and guards against DOM freezes. | Virtualized `gpui`/`Ratatui` streaming, flat-file log paging, and lazy worker spawn under `ResourceLeaseBroker`. |
| **Elevation of Privilege** | Spawned agent CLIs and repo `setup` scripts run directly with host user permissions. | No OS sandbox, `Cedar` engine, or credential-injecting proxy. | Confine every worker inside `Tier2OsSandbox` (`Landlock`/`Seatbelt`) or `Tier1MicroVm` with `Cedar` rules. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **DNS rebinding or proxy bleed reaches local API** | Critical | Medium | External website triggers shell-executing agent tasks locally. | Unexpected `Host` header or cross-origin preview request. | Remove localhost HTTP control listener completely; switch to `UDS` / Named Pipe IPC. |
| **Large tool log freezes browser Kanban tab** | Medium | High | Operator loses live visibility across all active cards. | Main-thread DOM stall during verbose test/build output. | Stream logs to flat files and render bounded virtualized slices in `gpui`/`Ratatui`. |
| **Agent mutates repo `setup` script via MCP tool** | High | Medium | Persistent command execution triggers on every future worktree. | Git diff or MCP tool-call audit log entry. | Block script-mutation tools unless `Cedar` policy grants explicit human sign-off. |
| **Vendor cloud sunset breaks hosted features (realized)** | High | High | Defunct API endpoints fail on startup or break sync. | April 2026 shutdown notice and failed cloud requests. | Keep local-first zero-cloud defaults; use `iroh` P2P for optional peer sync. |
| **OpenSSL vendoring breaks cross-platform build** | Medium | Medium | Delayed security patches on `musl` or Windows-MSVC targets. | CI link errors during release packaging. | Use pure-Rust `rustls` and `ring` allowlist with zero OpenSSL linkage in `srxd`. |
| **Orphaned dev servers collide after card failure** | Medium | Medium | Port conflicts block subsequent worktree previews. | Port bind error during `dev server` launch. | Manage child process groups and dynamic ports via `ResourceLeaseBroker` cleanup hooks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo full-stack builders and small OSS teams run parallel coding agents with live browser previews. Buyers are individual developers because Bloop shut down commercial operations on April 10, 2026. |
| **Positioning & Messaging** | Vibe Kanban positions as a local-first `Apache-2.0` Kanban board for CLI agents (`Claude Code`, `Codex`, `OpenCode`). It highlights per-task Git worktree isolation and Playwright MCP preview proxies. |
| **Distribution & Acquisition Channels** | Adoption flows through GitHub (`BloopAI/vibe-kanban`, `29,065` stars), `vibekanban.com`, and one-command `npx vibe-kanban@latest` startup. Releases through `v0.1.48.1796459290` sustain organic developer discovery. |
| **Pricing, Packaging & Monetization** | License cost is \$0 under `Apache-2.0` with user BYO agent CLI subscriptions. Bloop ended hosted cloud services due to a free-tier monetization gap; commercial revenue is `Undisclosed` and defunct. |
| **Sales Motion & Adoption Loop** | Zero-touch bottom-up adoption starts with `npx vibe-kanban@latest` and local `Axum` + `Tokio` orchestration. Teams adopt repo `setup`, `cleanup`, and `dev server` scripts in `Settings -> Repositories`. |
| **Ecosystem, Partnerships & Moats** | Core moats are `29,065` GitHub stars, SQLite metadata with flat-file append logs, and self-modifying MCP tools (`update_setup_script`, `update_cleanup_script`, `update_dev_server_script`). Playwright MCP ties visual QA directly to preview proxies. |
| **Retention, Expansion & Risks** | Local-first cloud removal (`VK_SHARED_API_BASE`) retains self-hosters, yet volunteer maintenance creates patch risk. Four 2026 GHSAs (`GHSA-xjpw-fvhj-34hg`, `GHSA-r5v8-r4wp-gwfc`, `GHSA-6x2m-grfc-8m6f`, `GHSA-rrhv-24wq-6q5j`) and OpenSSL vendoring slow enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target Vibe Kanban teams after Bloop's April 2026 shutdown or AppSec reviews flagging four 2026 localhost HTTP GHSAs and React DOM freezes.
* **Migration and proof-of-value:** Import `setup`, `cleanup`, and `dev server` scripts into `srx-store` flat-log Task DAGs. Run them behind `srx-proto` `UDS` IPC, `srx-ui` (`gpui`), `srx-webview`, `srx-sandbox`, `srx-oracle`, and `Refinery` (`ADR-0002`, `ADR-0005`).
* **Counter-messaging:** Keep local-first zero-cloud ownership under `MIT` without vendor sunset risk, OpenSSL vendoring, or unauthenticated localhost HTTP control APIs.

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
