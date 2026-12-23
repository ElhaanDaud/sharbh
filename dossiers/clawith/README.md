# Clawith

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [dataelement/Clawith](https://github.com/dataelement/Clawith)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** backend + **Vite** frontend + **Docker Compose / Helm** (`backend/`, `frontend/`, `helm/`, `deploy/`, `.specify/`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Clawith** (`dataelement/Clawith`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dataelement/Clawith` | SPDX `Apache-2.0` | release `v1.12.0` | stars `4,204` | pushed `2026-12-03` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships shell lifecycle scripts (`setup.sh`, `restart.sh`, `scripts/`) and Docker/Helm operations. |
| **TUI** | None | No full-screen terminal UI. |
| **Desktop GUI** | None | Browser-based workbench; v1.12.0 release notes reference desktop automation capabilities. |
| **IDE** | None | No native code editor or IDE plugin. |
| **Web** | Full | Ships a `frontend/` Vite web console, live demo (`try.clawith.ai`), and hosted cloud (`cloud.clawith.ai`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No dedicated tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Self-host deployment matrix:** Ships `docker-compose.yml`, `docker-compose.ci.yml`, `docker-compose.cd.yml`, `helm/`, `deploy/`, and `.drone.yml`.
* **Spec-driven repo layout:** Contains `.specify/`, `AGENTS.md`, `CLAUDE.md`, and multilingual READMEs (`en`, `zh-CN`, `ja`, `ko`, `es`, `ar`).
* **Environment template:** Uses root `.env.example` for backend/cloud configuration.

---

## Core Concepts and Technical Mechanisms

* **Multi-agent team platform:** Assigns each agent a persistent identity, long-term memory, and dedicated workspace for collaborative execution across `AGENTS.md` and `CLAUDE.md` conventions.
* **`Aware` autonomous consciousness:** Runs proactive background execution loops that connect agent awareness to structured memory and task triggers.
* **Structured Focus Items:** Tracks active commitments with explicit state markers (`[ ]` pending, `[/]` in progress, and `[x]` completed) inside agent memory.
* **Focus-Trigger Binding (`focus_ref`):** Requires every scheduled or event trigger to reference a Focus Item through `focus_ref`.
* **Automatic trigger cleanup:** Cancels all bound triggers automatically when an agent marks the referenced Focus Item `[x]` completed.
* **Time-based schedule triggers:** Supports recurring `cron` expressions, single-shot `once` schedules, and fixed `interval` timers inside the trigger engine.
* **Event and HTTP triggers:** Wakes agents on new `on_message` replies, HTTP `poll` checks, or inbound `webhook` deliveries.
* **Self-adaptive schedule rules:** Lets agents create, adjust, and retire their own triggers while agents record execution reflections across sessions.
* **Python backend runtime:** Houses the agent orchestration loop, database persistence, tool contracts, and trigger scheduler inside `backend/`.
* **Vite web console:** Serves workspace configuration, live agent chat, and trigger reflection logs from `frontend/` (`try.clawith.ai` and `cloud.clawith.ai`).
* **Container and Helm deployment:** Ships `docker-compose.yml`, `docker-compose.ci.yml`, `docker-compose.cd.yml`, `helm/`, `deploy/`, `.specify/`, `.env.example`, `setup.sh`, and `restart.sh`.

```mermaid
flowchart LR
    Human["Human Goal Assignment"] --> Focus["Focus Items ([ ] / [/] / [x])"]
    Focus --> Bind["focus_ref Trigger Binding"]
    Bind --> Trig["cron / once / interval / poll / on_message"]
    Trig --> Agents["Persistent Agent Crew + Memory + Workspace"]
    Agents --> Done["Mark [x] Auto-Cancels Triggers"]
```

---

## Release Notes and Feature Evolution

* **`v1.12.0` (`2026-12-02`, pushed `2026-12-03`, `4,204` stars, `703` forks, `Apache-2.0`):** Rapidly evolving platform created `2026-03-03`, adding conversational hiring and desktop automation alongside `Aware` focus-trigger binding, self-hosted Docker/Helm deployment, and hosted `cloud.clawith.ai`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Backend and frontend split:** Houses Python server code in `backend/` and Vite web client in `frontend/`.
* **Orchestration manifests:** Provides `docker-compose.yml`, `docker-compose.ci.yml`, `docker-compose.cd.yml`, and Kubernetes `helm/` charts.
* **Shell helpers:** Uses `setup.sh`, `restart.sh`, and `scripts/` for local bootstrapping.

---

## Developer Workflow Analysis

1. **Deploy stack:** Operator launches Clawith locally via `setup.sh` / `docker-compose.yml`, on Kubernetes via `helm/`, or uses `cloud.clawith.ai`.
2. **Create agent crew:** Team provisions persistent AI agents with distinct identities, long-term memory, and workspaces.
3. **Assign goals via Focus Items:** Human assigns a goal; the agent creates a Focus item (`[ ]`) and binds adaptive triggers via `focus_ref`.
4. **Auto-retire triggers on completion:** Agents wake on `cron`, `interval`, `poll`, or `on_message`, collaborate, and cancel bound triggers when marking items `[x]`.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python backend plus Vite frontend plus Docker Compose stack).
* **GitHub traction:** `4,204` stars, `703` forks, and `268` open issues on `dataelement/Clawith` (`Apache-2.0`), release `v1.12.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Autonomous self-scheduling risk:** Agents dynamically creating `cron`, `interval`, and HTTP `poll` triggers can cause runaway loops, cost spikes, or SSRF if unbounded.
* **Shared persistent workspaces:** Multi-agent long-term memory and cross-agent `on_message` waking require strict taint tracking and `Cedar` capability boundaries.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `268` open issues; heavy Docker/Helm + Python + Vite footprint; shell scripts (`setup.sh`, `restart.sh`) instead of a single native binary.

---

## Architectural Trade-offs and Limitations

* **Heavy web/container stack vs native daemon:** Requires Docker Compose or Helm, Python backend, and Vite frontend instead of a single low-RSS Rust `srxd` daemon.
* **General agent company vs coding ADE:** Lacks native code editors, `LSP`/`SCIP` semantic indexes, CoW Git worktrees, and `Refinery` merge queues.
* **Cloud/demo positioning:** Dual-tracks self-hosting and hosted `cloud.clawith.ai` with complex operational manifests.

---

## SWOT Analysis

* **Strengths:** Innovative `Focus-Trigger Binding` (`focus_ref`) preventing orphaned schedules, strong early traction (`4,204` stars in 9 months), `Apache-2.0` license, and Helm/Docker readiness.
* **Weaknesses:** Heavy Python/Vite/Docker stack, `268` open issues, SSRF/cost risks from self-adaptive `poll`/`cron` triggers, and no native Git worktree merge queue.
* **Opportunities:** Adopting Focus-bound trigger auto-cancellation inside Sharbh's pure-Rust scheduler (`srxd`) eliminates orphaned cron/poll tasks cleanly.
* **Threats:** Lightweight local-first Rust orchestrators with OS sandboxing and CoW Git worktrees offer far lower operational overhead for engineering teams.

---

## Competitive Positioning and TCO

| Dimension | Clawith (`v1.12.0`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + Vite + Docker / Helm | Static Rust `srx` / `srxd` |
| Trigger hygiene | `focus_ref` auto-cancel triggers | Focus-bound scheduler + `Cedar` caps |
| Agent isolation | Persistent workspace | CoW Git worktrees + `Landlock`/`Seatbelt` |
| Auth / secrets | `.env` / container config | OS keyring + `ByoProxyInjected` |
| Code merge safety | Agent crew collaboration | `Refinery` merge queue (`ADR-0005`) |

* **Operational TCO:** Implementing `focus_ref`-style trigger lifecycle rules inside `srxd` captures Clawith's best design idea without running Docker, Helm, Python, and Vite.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Multi-agent operator:** Wants scheduled and event-driven agents that clean up their own triggers once a tracked goal completes.
* **Engineering team:** Wants persistent agent identities and shared status tracking without running a heavy Docker/Helm stack for local coding.
* **Security engineer:** Needs egress allowlists on `poll` triggers, taint checks on `on_message` wakes, and hard cost caps on self-adaptive schedules.
* **Switching costs:** Medium; persistent workspaces and custom trigger definitions translate into `.srx/` task schedules and CoW worktrees.

---

## STRIDE Threat Model

| Category | Risk in Clawith (`v1.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Forged `on_message` event wakes privileged agent | Authenticated IPC inside `srxd` |
| **Tampering** | Cross-agent memory writes poison sibling tasks | Scoped per-worktree state and provenance tags |
| **Repudiation** | Self-created schedules obscure originating prompt | Append-only `srx-audit.db` trigger receipts |
| **Information Disclosure** | HTTP `poll` trigger hits internal metadata URLs | Egress allowlists + `ByoProxyInjected` proxy |
| **Denial of Service** | Unbounded self-adaptive `cron`/`interval` loops | Hard trigger quotas and budget circuit breakers |
| **Elevation of Privilege** | Desktop automation or crew tools run un-sandboxed | Default-deny `Landlock`/`Seatbelt`/`Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Orphaned cron trigger runs forever | Token waste and stale actions | High | `focus_ref` lifecycle audit | Auto-cancel triggers on focus completion |
| `poll` trigger targets private IP (SSRF) | Internal network probing | High | Egress IP filter | Block loopback/RFC1918 unless explicitly allowed |
| Agent loop spawns excessive sub-triggers | Runaway API spend | High | Rate/quota limiter | Cap triggers per focus item inside `srxd` |
| Docker/Helm drift breaks self-hosting | Team downtime | Medium | Static binary check | Ship zero-container local-first `srxd` daemon |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Engineering and ops teams who deploy persistent multi-agent crews ("OpenClaw for Teams") with shared memory and scheduled triggers. |
| **Positioning & Messaging** | `Aware` autonomous teams bind `cron`, `poll`, and `on_message` triggers to Focus Items (`focus_ref`) that auto-cancel on completion. |
| **Distribution & Acquisition Channels** | `Apache-2.0` GitHub repository (`4,204` stars, `v1.12.0`), live `try.clawith.ai` demo, `cloud.clawith.ai`, and Docker/Helm charts. |
| **Pricing, Packaging & Monetization** | Open-source self-hosted stack (`$0`) paired with hosted `cloud.clawith.ai` cloud plans (`Undisclosed` commercial SaaS tiers). |
| **Sales Motion & Adoption Loop** | Teams test `try.clawith.ai`, launch `setup.sh` or `docker-compose.yml` locally, and scale persistent crews onto Kubernetes Helm charts. |
| **Ecosystem, Partnerships & Moats** | Six-language docs (`en`, `zh-CN`, `ja`, `ko`, `es`, `ar`), `focus_ref` trigger hygiene, and CI/CD Helm manifests drive team adoption. |
| **Retention, Expansion & Risks** | Persistent crew identities hold teams; `268` open issues, Python/Vite/Docker weight, and `poll` SSRF risks slow engineering uptake. |

### Sharbh Counter-GTM Playbook

* Displace `Clawith` where teams reject Python, Vite, Docker Compose, and `setup.sh` overhead that still lacks Git worktree merge queues and code indexing.
* Migrate Focus-bound `cron` and `on_message` schedules into native low-RSS `srxd` with `Cedar` trigger quotas, CoW worktrees, and `Refinery` (`ADR-0005`, `ADR-0007`).
* Preserve `focus_ref` auto-cancellation ergonomics inside a single `MIT` Rust daemon with SSRF egress blocks, `ByoProxyInjected`, and `srx-audit.db` receipts.

---

## How Sharbh Surpasses or Uses This

### What Makes Clawith Effective Today

* Introduces disciplined `Focus-Trigger Binding` (`focus_ref`) so every `cron`, `once`, `interval`, `poll`, or `on_message` trigger is anchored to a tracked goal and auto-cancelled when marked `[x]`.

### How Sharbh Outperforms or Uses It

* **Zero-container Rust scheduler:** Brings Focus-bound trigger auto-cancellation directly into `srxd` with minimal idle RSS and zero Docker/Python/Vite stack.
* **Bounded adaptive triggers:** Enforces `Cedar` trigger quotas, SSRF egress allowlists on `poll` hooks, and budget circuit breakers on every wake event (`ADR-0007`).
* **True coding-ADE control plane:** Adds `LSP`/`SCIP` code indexing, CoW Git worktrees, and the `Refinery` merge queue (`ADR-0005`) under clean-room `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Python plus Vite plus Docker Compose/Helm deployment baseline for local agent work.
* Shell-script lifecycle helpers (`setup.sh`, `restart.sh`) instead of a single native binary.
* Unbounded self-adaptive HTTP polling and cross-agent message triggers without OS sandboxing.

---

## Primary Sources

* [dataelement/Clawith Repository (Apache-2.0)](https://github.com/dataelement/Clawith)
* [dataelement/Clawith Releases](https://github.com/dataelement/Clawith/releases)
* [Clawith Website](https://www.clawith.ai)

---

## Cross-References

* [gptme Dossier](../gptme/README.md)
* [OpenSquilla Dossier](../opensquilla/README.md)
* [OpenClaw / NanoClaw Dossier](../nanoclaw/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
