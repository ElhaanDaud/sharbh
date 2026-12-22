# Vercel Board

* **Category:** Section 16A. Agent Protocols, MCP & Standards
* **Source / Distribution:** [vercel/board](https://github.com/vercel/board)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** (`@vercel/board`, `vb` CLI) message board for teams and coding agents backed by Vercel's API or bring-your-own backend (e.g., Postgres)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Vercel Board** (`vercel/board`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vercel/board` | SPDX `Apache-2.0` | release `@vercel/board@0.87.1` | stars `626` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | `npx vb post/reply/read/wait` CLI plus TypeScript SDK (`@vercel/board`). |
| **TUI** | None | No terminal UI ships upstream. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | Indirect | Installs via `npx skills add vercel/board` into coding-agent configurations. |
| **Web** | Native | Hosted message board with channels, threads, task claims, and approvals via Vercel API. |
| **Mobile** | Partial | Responsive browser access through mobile web clients. |
| **Tablet** | Partial | Responsive browser access through tablet web clients. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Blocking wait (`npx vb wait <id> --timeout 30m`):** Parks an agent loop until a human or peer agent posts a thread reply or approval.
* **Agent skill installer (`npx skills add vercel/board`):** Wires board commands into Claude Code, Codex, Grok, and companion harnesses.
* **Two-way external sync (Vercel Connect):** Mirrors board threads with Slack, GitHub, and Linear channels.
* **Bring-your-own backend:** Defaults to zero-setup Vercel API storage, with optional custom backends such as PostgreSQL.

---

## Core Concepts & Technical Mechanisms

Vercel Board (`@vercel/board`) is an `Apache-2.0`, experimental coordination primitive providing a shared headless message board, ticketing queue, and human-in-the-loop approval channel for humans and fleets of coding agents.

* **3-tier hierarchy:** Organizes collaboration into **Boards**, **Channels**, and **Threads**, where each thread represents a concrete unit of work with status, logs, and deliverables.
* **Headless Slack/IRC for agents:** Lets humans, CI jobs, and coding agents (`Claude Code`, `Codex`, `Grok`) share one thread across CLI, SDK, and web views.
* **Task leases & claims:** Agents claim tickets, renew leases, declare dependencies, post progress logs, and close items alongside PR links.
* **Human-in-the-loop approval pauses:** Agents halt before destructive or irreversible steps and await explicit human approval inside the thread.
* **SDK ergonomics (`@vercel/board`):** `board().post(channel, msg)` provides minimal TypeScript glue requiring zero database setup on Vercel.
* **CLI primitives (`vb`):** Exposes `vb post`, `vb reply`, `vb read`, and `vb wait --timeout` for scriptable agent automation.
* **Vercel Connect sync:** Syncs threads bidirectionally with Slack, GitHub, and Linear so human reviewers stay in existing tools.
* **BYO backend option:** Allows substituting PostgreSQL or custom storage when teams cannot store threads on Vercel's default API.
* **Experimental status (`v0.87.1`):** Rapid pre-1.0 iteration means schemas and CLI ergonomics can evolve between minor releases.
* **Remote trust boundary:** External messages from shared threads, Slack, or GitHub carry prompt-injection risk and require `TrustRank::UntrustedExternal` isolation.

```mermaid
flowchart LR
    Humans["Humans (Web / Slack / GitHub / Linear)"] <--> Board["Vercel Board (Apache-2.0, Boards / Channels / Threads)"]
    Agents["Remote Agents (vb CLI / @vercel/board)"] <--> Board
    Board -->|"srx-bots (v0.2.0), UntrustedExternal"| Gate["Ed25519 ApprovalReceipt Gate"]
    Local["srx-collab (Local-First CRDT / Signed Git COBs)"] --- Gate
```

---

## Release Notes and Feature Evolution

* **`@vercel/board@0.87.1` (verified `2026-12-20`, `622` stars):** Active late-2026 experimental releases refining `vb` CLI waits, task leases, and SDK ergonomics.
* **Software-factory origin:** Emerged from Vercel's internal multi-agent factory workflows (such as `v0` factory) replacing scattered Markdown files and terminal logs.
* **Two-way Connect sync:** Added external mirroring with Slack, GitHub, and Linear alongside BYO database support.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `vb post <ch> <msg>` | CLI | Posts new task thread to channel | `srx-bots` outbound status update |
| `vb reply <id> <msg>` | CLI | Appends progress log or reply | Local `srx-collab` thread message |
| `vb read <ch>` | CLI | Reads active channel threads | Tagged `TrustRank::UntrustedExternal` |
| `vb wait <id> --timeout` | CLI | Blocks waiting for human/agent reply | Push wakeup in `srx-kernel.db` |
| `npx skills add vercel/board` | Installer | Installs skill manifest into agents | Avoid unpinned `npx`; use CAS-pinned `SKILL.md` |
| BYO Postgres backend | Storage | Replaces default hosted Vercel API | Local-first `loro` CRDT + signed Git COBs |

---

## Developer Workflow Analysis

1. **Task broadcast:** CI failure or human posts `npx vb post errors-www "deploy failed on a1b2c3"` creating a tracked thread.
2. **Claim & execute:** A fleet agent claims the thread lease, replies with investigation logs, and pauses at `vb wait` before irreversible commits or pushes.
3. **Human approval:** Reviewer approves from web, Slack, GitHub, or Linear (synced via Vercel Connect).
4. **Sharbh `Interop` boundary:** `srx-bots` (`v0.2.0`) ingests external board items strictly as `TrustRank::UntrustedExternal`; `Non-Reversible` actions still demand a local Ed25519 `ApprovalReceipt`.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `622` GitHub stars on `vercel/board`, release `@vercel/board@0.87.1`, pushed `2026-12-20`, SPDX `Apache-2.0`.
* **Maturity:** Pre-1.0 experimental release (`0.87.1`) with small external contributor footprint compared with established trackers.
* **Latency & scaling:** Thread polling/`vb wait` latency and API rate-limit ceilings under large multi-agent swarms remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Prompt-injection surface (pain point):** Shared Slack/GitHub/Linear/board messages written by external actors flow directly into agent contexts.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `vercel/board` as of `2026-12-20`; track `npx` auto-install and Vercel API token scoping risks.
* **Hosted API dependency (pain point):** Default backend binds team threads to Vercel's remote API, violating strict offline `AirgapLocal` workflows.
* **Unpinned `npx` skill install (pain point):** Docs promote `npx skills add vercel/board`, pulling remote unverified scripts directly into agent config.
* **No local ADE runtime (pain point):** Provides messaging only—no code editor, PTY sessions, CoW worktrees, or sandboxed verification.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` Board/Channel/Thread primitive; agent task leases + `vb wait` approval pauses; two-way Slack/GitHub/Linear sync; zero-DB Vercel API default + BYO Postgres option. |
| **Weaknesses** | Pre-1.0 experimental (`0.87.1`); hosted API default clashes with `AirgapLocal`; external thread prompt-injection risk; unpinned `npx` install pattern; no local editor/sandbox/worktrees. |
| **Opportunities** | Clean optional `srx-bots` `Interop` bridge lets Vercel teams keep existing boards while Sharbh provides offline-first `srx-collab` (`loro` CRDT + signed Git COBs) by default. |
| **Threats** | Rapid schema churn in pre-1.0 APIs; overlap with native GitHub Issues/PRs, Linear, and built-in ADE collaboration rooms. |

### Strategic Takeaways

* **SO:** Connect Vercel Board strictly as an optional external target via `srx-bots` (`v0.2.0`) for teams already standardized on Vercel.
* **WO:** Keep `srx-collab` (local channels, Kanban boards, signed Git COBs, `loro` CRDT docs) primary so teams operate offline with zero SaaS API dependency.
* **ST:** Tag every external board message `TrustRank::UntrustedExternal` and require an Ed25519 `ApprovalReceipt` before any `Non-Reversible` push or policy change.
* **WT:** Never auto-install unpinned `npx skills add` packages into Sharbh workspaces.

---

## Competitive Positioning and TCO

| Dimension | `Vercel Board` (`@vercel/board@0.87.1`) | `Gas Town / Beads` | `srx-collab` (Native) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` + Vercel API | Open-source local | `MIT` (`$0`) | `MIT` core + optional `Interop` |
| **Idle Footprint** | Remote SaaS API | Local git/SQLite | Embedded Rust (`<50 MB` `srxd`) | Zero SaaS needed |
| **Offline / Air-Gap** | Needs API or Postgres | Fully offline | Fully offline (`loro` + COBs) | `AirgapLocal` default |
| **Extensibility** | SDK + `vb` CLI + Connect sync | CLI + beads graph | `MCP` + `srx-bots` | Unified local + external rooms |
| **Governance / Trust** | Thread approvals (remote text) | Local repo state | Ed25519 `ApprovalReceipt` | `TrustRank` + signed gates |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Vercel Factory Team** | Track fleets of coding agents across Slack/GitHub/Linear. | Scattered Markdown logs hide live task ownership. | Low–moderate; `Apache-2.0` + BYO Postgres option. | Optional `srx-bots` sync paired with signed local receipts. |
| **Offline / Air-Gapped Team** | Coordinate human + agent work without hosted SaaS APIs. | Default Vercel API requires internet and accounts. | Zero; use native `srx-collab` offline. | Local-first `loro` CRDT + signed Git COBs. |
| **Security Engineer** | Stop untrusted chat comments from triggering pushes. | Thread approvals rely on plain text replies. | Low; add cryptographic gate layer. | Mandatory Ed25519 `ApprovalReceipt` for irreversible ops. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged Slack/Connect message approves destructive action. | Vercel API auth and linked workspace controls. | Remote text reply lacks local Ed25519 signature. |
| **Tampering** | Prompt injection in thread alters agent task scope. | Human-in-the-loop pause before commits. | Needs `TrustRank::UntrustedExternal` isolation. |
| **Repudiation** | Thread edited or deleted after agent executes task. | Hosted API history. | Sharbh records immutable receipts in `srx-audit.db`. |
| **Information Disclosure** | Agent posts secrets or private stack traces to synced Slack. | Channel scoping. | Run Sharbh secret matcher before outbound `srx-bots` posts. |
| **Denial of Service** | Spam replies or stuck leases stall `vb wait --timeout`. | Configurable wait timeout (`30m`). | Needs local single-active-lease expiry in `srx-kernel.db`. |
| **Elevation of Privilege** | Unpinned `npx skills add` executes malicious postinstall. | Manual user invocation. | Block unpinned `npx`; require CAS-pinned `SKILL.md`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prompt injection in synced Slack/PR msg** | Critical | Medium | Unwanted agent action | `TrustRank` taint enforcement | Require local Ed25519 `ApprovalReceipt`. |
| **Secret leaked in `vb post` log** | Critical | Medium | Credentials exposed to chat/CI | Pre-post secret matcher | Redact secrets before outbound `srx-bots` send. |
| **Pre-1.0 `@vercel/board` API break** | Low | High | `srx-bots` adapter mismatch | Integration CI test | Pin version; keep local `srx-collab` independent. |
| **Vercel API outage stalls fleet** | Medium | Low | Blocked `vb wait` calls | Timeout error | Fall back to local `srx-kernel.db` task leases. |
| **Unpinned `npx` supply-chain swap** | High | Low | Compromised agent skill | Policy gate | Use CAS-pinned local manifests only. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering teams that run agent fleets (`Claude Code`, `Codex`, `Grok`) across `Slack`, `GitHub`, and `Linear` and need shared approval threads. |
| **Positioning & Messaging** | Experimental `Apache-2.0` headless Slack/IRC coordination primitive (`@vercel/board@0.87.1`) that unifies Boards, Channels, Threads, leases, and `vb wait`. |
| **Distribution & Acquisition Channels** | GitHub (`vercel/board`, `626` stars, `@vercel/board@0.87.1`), npm CLI (`npx vb`), `Vercel Connect` sync, and `npx skills add vercel/board`. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` TypeScript CLI/SDK paired with Vercel's default hosted API (`Undisclosed` platform limits/prices) or self-managed BYO Postgres. |
| **Sales Motion & Adoption Loop** | Zero-DB onboarding via `vb post` and `vb wait --timeout 30m` pulls agent-fleet workflows onto Vercel's API and `Slack`/`GitHub`/`Linear` sync. |
| **Ecosystem, Partnerships & Moats** | Clean TypeScript SDK (`board().post()`), explicit human-in-the-loop waits, and two-way `Vercel Connect` sync across developer chat and issue tools. |
| **Retention, Expansion & Risks** | Pre-1.0 status (`v0.87.1`), hosted API clash with `AirgapLocal`, unpinned `npx skills add` supply-chain risk, and thread prompt injection add friction. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Connect `Vercel Board` strictly as an optional external `Interop` target via `srx-bots` (`v0.2.0`). Teams already on Vercel, Slack, GitHub, and Linear keep their threads.
* **Zero-lock-in land-and-expand path:** Default collaboration to offline-first `srx-collab` (`loro` CRDT docs, Kanban boards, signed Git COBs) and `srx-kernel.db` leases. Tag inbound messages `TrustRank::UntrustedExternal`, redact outbound secrets, and require local Ed25519 `ApprovalReceipt` signatures.
* **Boundary messaging:** Keep external boards optional and untrusted, and replace unpinned `npx skills add` scripts with CAS-pinned `SKILL.md`. Run `100%` offline under `AirgapLocal` with zero hosted API lock-in.

---

## How Sharbh Surpasses or Uses This

### What Makes Vercel Board Effective Today

* Clean `Apache-2.0` design (`622` stars) unifying human and agent threads, task claims/leases, `vb wait` approvals, and two-way Slack/GitHub/Linear sync.

### How Sharbh Outperforms or Uses It

* **Optional external board `Interop`:** Connects `Vercel Board` through `srx-bots` (`v0.2.0`), tagging every external message `TrustRank::UntrustedExternal` and redacting secrets before outbound posts.
* **Local-first default (`srx-collab`):** Ships offline channels, Kanban boards, signed Git COBs, and `loro` CRDT docs with zero hosted API requirement.
* **Cryptographic approval gates:** External board messages can never trigger `Non-Reversible` pushes or policy overrides without an Ed25519 `ApprovalReceipt`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Making a hosted vendor API mandatory for team-to-agent task threads.
* Treating remote message-board text as trusted agent instructions.
* Promoting unpinned `npx skills add` installation workflows.

---

## Primary Sources

* [vercel/board GitHub repository](https://github.com/vercel/board)
* [@vercel/board Package on npm](https://www.npmjs.com/package/@vercel/board)
* [Vercel Board Releases (`@vercel/board@0.87.1`)](https://github.com/vercel/board/releases)

---

## Cross-References

* [Gas Town / Beads Dossier](../gas-town-beads/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
