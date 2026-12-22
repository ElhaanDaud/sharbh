# Omnara

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [omnara-ai/omnara](https://github.com/omnara-ai/omnara)
* **Access & License:** Open-source, **Apache-2.0** (optional hosted Omnara Cloud SaaS)
* **Language / Stack:** **Python** (**FastAPI**, **SQLAlchemy**), **Go** (`omnarad` outbound daemon), **PostgreSQL**, **Redis**, **Next.js / React**, **React Native**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`omnara`** (`omnara-ai/omnara`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `omnara-ai/omnara` | SPDX `Apache-2.0` | release `cluster-v0.2.42` | stars `3,506` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches local sessions, connects `omnarad`, and manages YAML agent configurations. |
| **TUI** | None | No standalone terminal multiplexer TUI exists. |
| **Desktop GUI** | None | Uses a web dashboard rather than a native desktop binary. |
| **IDE** | None | Integrates external CLIs and editors; no native code editor. |
| **Web** | Full | Next.js control plane streams live feeds, logs, and permission prompts. |
| **Mobile** | Full | React Native iOS and Android apps deliver push alerts and remote approval actions. |
| **Tablet** | Partial | Scales web and mobile layouts without dedicated split-pane tablet ergonomics. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Outbound daemon (`omnarad`):** Connects outbound from laptops and VMs to the control plane, avoiding SSH tunnels, VPNs, or open inbound ports.
* **Config-as-code specs:** Defines prompts, tools, budgets, and `MCP` bindings in `agent.yaml` plus `SKILL.md` for PR-reviewed policy changes.
* **Three-mode tool gates:** Evaluates built-in, `MCP`, and custom tools as `always_allow`, `always_ask` (`awaiting_permission`), or `always_deny`.
* **External triggers:** Supports Slack, GitHub PR, and webhook triggers with `OpenTelemetry` tracing built in.

---

## Core Concepts & Technical Mechanisms

Omnara (`omnara-ai/omnara`) is an `Apache-2.0` self-hostable managed agent platform (`3,502` stars) combining stateless workers, PostgreSQL durable execution, Redis, Python FastAPI, the Go `omnarad` daemon, Next.js Web UI, and React Native mobile push approvals.

* **Self-hostable durable control plane:** Persists every step and message in PostgreSQL so crashed workers resume without repeating completed tool calls.
* **Outbound `omnarad` daemon:** Reaches the control plane strictly outbound from local laptops or VMs with zero open inbound ports or VPNs.
* **Three-mode tool permissions:** Routes built-in, `MCP`, and custom tools through `always_allow`, `always_ask` (`awaiting_permission`), or `always_deny`.
* **Mobile push approvals:** Delivers blocked `awaiting_permission` prompts to React Native iOS/Android apps for away-from-desk steering.
* **Config-as-code (`agent.yaml` + `SKILL.md`):** Versions prompts, budgets, tool allowances, and `MCP` bindings cleanly in Git pull requests.
* **Observability and budgets:** Ships `OpenTelemetry` tracing, execution budgets, secrets management, and Slack/GitHub/webhook triggers.
* **Heavy server footprint:** Self-hosting requires Docker Compose, PostgreSQL, Redis, Python FastAPI read/write servers, and Next.js frontends.
* **Centralized cloud trust:** Hosted Omnara Cloud routes transcripts and approvals through a third-party control plane unless self-hosted.
* **Coarse three-state permissions:** Static allow/ask/deny flags miss path-scoped, domain-scoped, and argument-scoped `Cedar` ABAC rules.
* **Split multi-language stack:** Maintains Python, Go, TypeScript, Next.js, and React Native runtimes without an integrated editor or CoW worktrees.

```mermaid
flowchart LR
    Local["Local / VM Machine (omnarad Go Daemon)"] -->|outbound only| API["FastAPI + SQLAlchemy (Python)"]
    API --> DB["PostgreSQL (Durable State) + Redis"]
    API --> Triggers["Slack / GitHub PR / Webhooks + OTel"]
    API --> Web["Next.js Web Control Plane"]
    API --> Mob["React Native iOS/Android (awaiting_permission Push)"]
    Sharbh["Sharbh srxd (Single Binary + iroh QUIC P2P + Cedar + srx-editor)"] -.supersedes.-> API
```

---

## Release Notes and Feature Evolution

* **`cluster-v0.2.42` (verified `2026-12-20`, `3,502` stars):** Active `Apache-2.0` release pushed `2026-12-19` with `agent.yaml` + `SKILL.md` configs and outbound `omnarad`.
* **Managed platform positioning:** Targets self-hostable durability and human-in-the-loop approvals comparable to hosted agent APIs.
* **Mobile reach:** Ships full React Native iOS/Android push approval flows alongside the Next.js dashboard.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `agent.yaml` + `SKILL.md` | Config | PR-reviewed prompts, tools, budgets | `.srx/config.toml` + `SKILL.md` |
| `omnarad` | Daemon | Go outbound connector (no inbound ports) | `srxd` + `iroh` QUIC P2P (`srx-net`) |
| `always_allow` / `ask` / `deny` | Policy | Coarse 3-mode tool approval state | Path/arg/net-scoped `Cedar` ABAC |
| PostgreSQL + Redis | Infra | Durable step journal and queue | Embedded WAL log (+ opt PG `Interop`) |
| `OpenTelemetry` | Telemetry | Tracing and spend budgets | Native `srx-trace` + `srx-llm` caps |
| Next.js + React Native | Surfaces | Web + iOS/Android approvals | Unified 6-surface `srx-ui` |

---

## Developer Workflow Analysis

1. **Cluster deploy or SaaS signup:** Team deploys Docker Compose (PostgreSQL, Redis, FastAPI, Next.js) or connects to hosted Omnara Cloud.
2. **Connect `omnarad`:** Developer runs `omnarad` locally to link outbound with zero firewall ports or VPNs.
3. **Config & approve:** Agents defined via `agent.yaml` + `SKILL.md` pause at `awaiting_permission` and push approval prompts to mobile apps.
4. **Sharbh upgrade:** One single pure-Rust `srxd` binary replaces Postgres, Redis, FastAPI, and Go daemons with `iroh` QUIC P2P sync, fine-grained `Cedar` ABAC policies, and integrated `srx-editor` + CoW worktrees across all six surfaces (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,502` GitHub stars on `omnara-ai/omnara`, release `cluster-v0.2.42`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Self-host stack RSS:** Combined memory of PostgreSQL, Redis, FastAPI, Next.js, and `omnarad` remains `Unmeasured`.
* **Push approval latency:** End-to-end round-trip from `awaiting_permission` to resumed execution remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Zero inbound port exposure:** Outbound `omnarad` links avoid fragile port-forwarding and public SSH listeners.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `omnara-ai/omnara` `cluster-v0.2.42` as of `2026-12-20`.
* **Heavy self-host ops (pain point):** Single developers pay Docker Compose, Postgres, Redis, and FastAPI complexity just to approve local prompts.
* **Coarse 3-state permissions (pain point):** Static `always_allow`/`always_ask`/`always_deny` modes cannot constrain specific paths, arguments, or egress domains.
* **No code workspace (pain point):** Omits native terminal mux, `ropey` editor, CoW worktrees, and `ChangeId` stacked diffs.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong outbound daemon model (`omnarad`); durable crash-resilient state (`3,502` stars, `cluster-v0.2.42`, `Apache-2.0`); `agent.yaml` + `SKILL.md` PR reviews; full Web + Mobile push approvals; `OpenTelemetry` built in. |
| **Weaknesses** | Heavy Docker Compose + Postgres + Redis + FastAPI + Next.js stack; coarse 3-mode permissions; no TUI, Desktop GUI, IDE editor, or TV; multi-language maintenance across Python/Go/TS/RN. |
| **Opportunities** | Delivering outbound zero-port mobile approvals and durable step journals inside one `<15 MB` Rust binary with `iroh` P2P and `Cedar` ABAC policies. |
| **Threats** | Enterprises resisting third-party hosted clouds for code transcripts; heavy self-host stacks deterring individual developers. |

### Strategic Takeaways

* **SO:** Match outbound zero-port mobile push approvals directly over E2E-encrypted `iroh` QUIC (`srx-net`, `ADR-0006`).
* **WO:** Replace mandatory Postgres/Redis/FastAPI infra with an embedded single-binary WAL journal, keeping Postgres strictly as optional `Interop`.
* **ST:** Upgrade coarse 3-state permissions into path-, argument-, and domain-scoped `Cedar` ABAC policies enforced by `srx-sandbox`.
* **WT:** Never split one product core across Python, Go, TypeScript, Next.js, and React Native runtimes.

---

## Competitive Positioning and TCO

| Dimension | `Omnara` (`cluster-v0.2.42`) | `Happy / Happier` (`cli-1.2.5`) | `Sharbh` (`srxd` + `srx-net`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (+ optional SaaS) | `MIT` (+ relay) | `MIT` core (`$0`) | Zero cloud cost |
| **Idle Footprint** | Postgres + Redis + FastAPI + Next.js | JS clients + relay | `<15 MB` single Rust binary | Minimal local RSS |
| **Offline / Air-Gap** | Needs Docker Compose self-host | Central relay needed | Full `AirgapLocal` + P2P | Zero external DB |
| **Permission Granularity** | 3-mode static (`allow/ask/deny`) | Binary phone prompt | Path/arg/net `Cedar` ABAC | Least-privilege |
| **Surfaces** | CLI, Web, Mobile | CLI, Desktop, Web, Mobile | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **On-Call Engineer** | Approve blocked agents safely from a phone. | Heavy Docker/PG/Redis setup for self-host. | Low; YAML + `SKILL.md` port cleanly. | Zero-infra `iroh` P2P approvals. |
| **Platform Team** | Review agent policies and budgets in PRs. | Coarse 3-mode flags miss arg/path rules. | Low; open `OpenTelemetry` traces. | `Cedar` ABAC in `.srx/`. |
| **Solo Developer** | Keep durable logs without running servers. | Excessive local container overhead. | Zero; single binary install. | Embedded WAL journal in `srxd`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue daemon connects pretending to be `omnarad`. | Control-plane auth tokens. | Hardware passkey + pinned `iroh` peer IDs. |
| **Tampering** | Webhook modifies queued task before approval. | PostgreSQL durable state. | Signed `DSSE` records in `srx-audit.db`. |
| **Repudiation** | Disputed approval sent from mobile push alert. | Control-plane log history. | Biometric-signed `Cedar` grant per action. |
| **Information Disclosure** | SaaS cloud observes code transcripts/metadata. | Optional self-hosted mode. | Default `AirgapLocal` + direct `iroh` P2P. |
| **Denial of Service** | Flood of webhook triggers drains Redis/PG workers. | Execution budgets. | Hard `srx-llm` 5-breaker + lease caps. |
| **Elevation of Privilege** | `always_allow` flag enables risky file/net access. | Manual YAML review. | Argument/path-scoped `Cedar` + `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Postgres/Redis container fails on host** | High | Medium | All durable approvals halt | Health probe | Embedded single-binary WAL avoids external DBs. |
| **SaaS cloud outage stops mobile alerts** | Medium | Low | Away-from-desk steering stops | Disconnect alert | Direct `iroh` QUIC P2P path stays live. |
| **`always_allow` misconfigured on shell tool** | Critical | Medium | Broad host file modification | Policy audit | Kernel `srx-sandbox` + scoped `Cedar` deny. |
| **Multi-language stack version drift** | Medium | Medium | Broken upgrades across Go/Py/JS | Deploy error | Single pure-Rust workspace build. |
| **Slack/PR trigger loops agent repeatedly** | Medium | Medium | Budget burn spike | OTel budget alert | Hard breaker halts loop cleanly. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | On-call engineers, platform leads, and mobile-first developers that supervise remote coding agents through Web feeds, Slack/PR triggers, and iOS or Android push approvals. |
| **Positioning & Messaging** | Positions as a self-hostable, crash-resilient managed agent platform (`cluster-v0.2.42`, `3,506` stars) featuring zero-inbound-port `omnarad` daemons, `agent.yaml` plus `SKILL.md` PR reviews, and `OpenTelemetry` budgets. |
| **Distribution & Acquisition Channels** | Distributed through `omnara-ai/omnara` (`3,506` stars), `omnara.com`, `Docker Compose` stacks, `omnarad` CLI, Next.js Web UI, and React Native mobile apps. |
| **Pricing, Packaging & Monetization** | Self-hosted platform ships under `Apache-2.0` at `$0` alongside optional hosted `Omnara Cloud` SaaS (tier pricing `Undisclosed`); self-hosters pay `PostgreSQL`, `Redis`, `FastAPI`, and `Next.js` infrastructure overhead. |
| **Sales Motion & Adoption Loop** | Teams adopt via `Omnara Cloud` or `Docker Compose` for instant mobile `awaiting_permission` push prompts, then standardize prompts and budgets in Git via `agent.yaml` and `SKILL.md`. |
| **Ecosystem, Partnerships & Moats** | Outbound `omnarad` NAT traversal, full React Native iOS/Android push workflows, and `OpenTelemetry` plus Slack/GitHub triggers differentiate it from CLI-only orchestrators. |
| **Retention, Expansion & Risks** | Heavy five-runtime ops (`Python`, `Go`, `PostgreSQL`, `Redis`, `Next.js`/`React Native`), coarse three-mode (`always_allow`/`always_ask`/`always_deny`) gates, and absent TUI, Desktop GUI, or `ropey` editor limit solo retention. |

### Sharbh Counter-GTM Playbook

* **Zero-infra & policy-depth displacement wedge:** Win engineers tired of `PostgreSQL`, `Redis`, `FastAPI`, and `Docker Compose` overhead for phone approvals or constrained by coarse three-state tool flags.
* **Single-binary P2P migration path:** Port `agent.yaml` and `SKILL.md` into `.srx/config.toml` and `SKILL.md`, and swap `omnarad`, `Redis`, and `PostgreSQL` for `<15 MB` `srxd` WAL plus `iroh` QUIC (`srx-net`). Enforce path-, arg-, and domain-scoped `Cedar` ABAC in `srx-sandbox` alongside `srx-editor` across all six `srx-ui` surfaces (`ADR-0001`, `ADR-0006`).
* **Crisp counter-messaging:** Frame `Omnara` as a multi-container relay with coarse flags. `MIT` Sharbh delivers zero-SaaS `iroh` mobile approvals, biometric-signed `Cedar` grants in `srx-audit.db`, and a full local ADE.

---

## How Sharbh Surpasses or Uses This

### What Makes Omnara Effective Today

* Routes blocked `awaiting_permission` tool prompts cleanly to Web and Mobile push alerts (`3,502` stars, `cluster-v0.2.42`).
* Connects `omnarad` strictly outbound without inbound port exposure or manual VPN setup.
* Stores durable execution traces and PR-reviewed `agent.yaml` + `SKILL.md` policies with `OpenTelemetry`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero-infra P2P sync (`srx-net`):** Links all six surfaces directly over E2E-encrypted `iroh` QUIC with zero Postgres or Redis required (`ADR-0006`).
* **Fine-grained `Cedar` approvals:** Upgrades coarse 3-mode flags into path-, domain-, and argument-scoped `Cedar` ABAC policies enforced by `srx-sandbox`.
* **Single-binary journal and ADE parity:** Replaces FastAPI, Go, Next.js, and React Native with `<15 MB` `srxd` plus `srx-editor`, CoW worktrees, and `ChangeId` stacked diffs (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory Docker Compose, PostgreSQL, and Redis footprint for self-hosted remote approvals.
* Coarse three-state tool permissions lacking kernel-level syscall or filesystem enforcement.
* Split multi-language stack across Python, Go, TypeScript, and React Native.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Omnara.

---

## Primary Sources

* [omnara-ai/omnara GitHub repository](https://github.com/omnara-ai/omnara)
* [Omnara Releases (`cluster-v0.2.42`)](https://github.com/omnara-ai/omnara/releases)
* [Omnara Website](https://omnara.com/)

---

## Cross-References

* [OpenCode Mobile Dossier](../opencode-mobile/README.md)
* [Claude Code Web Dossier](../claude-code-web/README.md)
* [MCP Dossier](../mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
