# OpenClaw (`openclaw/openclaw`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [openclaw/openclaw](https://github.com/openclaw/openclaw)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Node.js, WebSocket gateway bridging messaging channels (Slack, Discord, Telegram, WhatsApp) to MCP/skills and agents
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenClaw** (`openclaw/openclaw`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openclaw/openclaw` | SPDX `MIT` | release `v2026.12.16` | stars `396,556` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `openclaw` manages onboarding, strict Zod config validation, channels, and headless `--json`/`--dry-run` flows. |
| **TUI** | Partial | Interactive wizards (`openclaw onboard`, `openclaw configure --section`). |
| **Desktop GUI** | Companion | Official native tray clients and `ClawX` expose visual sandbox controls. |
| **IDE** | Indirect | Connects coding-agent backends through MCP and skill endpoints. |
| **Web** | Full | Vite + Solid Control Web UI serves dashboards over Tailscale or Teleport. |
| **Mobile** | Companion | iOS and Android apps attach to gateway sessions remotely. |
| **Tablet** | Companion | Responsive web and companion app access. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Strict JSON5 schema (`~/.openclaw/openclaw.json`):** Validates config with Zod at startup; unknown or misspelled keys stop the Gateway immediately.
* **Automation flags:** `--json` emits single parseable stdout documents, `--profile <name>` isolates state directories, and `--dry-run` simulates mutations safely.
* **Live config patch:** `openclaw config set` and `patch` push live updates into running local Gateways per `gateway.reload.mode`.

---

## Core Concepts and Technical Mechanisms

* **Chat-channel WebSocket gateway:** Bridges Slack, Discord, Telegram, and WhatsApp into MCP servers, skill playbooks, and coding-agent backends on port `18789`.
* **Local vs. remote gateway modes:** `mode = "local"` binds strictly to `127.0.0.1`; `mode = "remote"` enforces token auth across Tailscale or Teleport links.
* **Multi-surface dashboard and tray:** Combines Vite/Solid Control Web UI, native `ClawX` desktop tray, and iOS/Android companion apps.
* **Strict Zod JSON5 config:** Reads `~/.openclaw/openclaw.json` and stops startup immediately if unknown or misspelled keys appear.
* **Automation CLI flags:** Supports `--json` parseable output, `--profile <name>` state isolation, and `--dry-run` simulation.
* **Live config patching:** Runs `openclaw config set` and `patch` to update running gateways per `gateway.reload.mode`.
* **Channel CLI lifecycle:** Manages `Telegram`, `WhatsApp`, `Discord`, and `Slack` via `openclaw channels add` and `status --probe`.
* **Isolated workspace root:** Stores agent files under `agents.defaults.workspace` (`~/.openclaw/workspace`).
* **Untrusted `Interop` boundary:** Sharbh tags inbound chat messages via `TrustRank × ActionRisk` and badges outbound posts `Non-Reversible`.

```mermaid
flowchart LR
    Chat["Slack / Discord / Telegram / WhatsApp"] --> Gw["OpenClaw WebSocket Gateway (Node.js, MIT)"]
    Ui["Control Web UI / ClawX / Mobile"] --> Gw
    Gw --> Cfg["~/.openclaw/openclaw.json (JSON5 + Zod)"]
    Gw --> Mcp["MCP Servers / Skills / Coding Agents"]
```

---

## Release Notes and Feature Evolution

* **`v2026.12.16` (`pushed 2026-12-20`, `396,484` stars, `MIT`):** Active release line shipping the Node.js WebSocket gateway, strict Zod-validated JSON5 `openclaw.json`, Vite/Solid Control Web UI, `ClawX` desktop tray, and iOS/Android companion apps.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Key / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Main config** | `~/.openclaw/openclaw.json` (JSON5) | Strict Zod validation; refuses startup on unknown keys | Typed `.srx/config.toml` |
| **Gateway bind & mode** | `gateway.port`, `gateway.bind`, `mode`, `gateway.reload.mode` | `18789`, `"127.0.0.1"`, `"local"` or `"remote"` | `srx-relay` loopback / `iroh` |
| **Workspace default** | `agents.defaults.workspace` | `~/.openclaw/workspace` | Isolated CoW worktrees |
| **Channel CLI** | `openclaw channels add`, `status --probe`, `list --all` | Configures Telegram, WhatsApp, Discord, Slack accounts | Untrusted `srx-bots` connectors |
| **Config & wizard CLI** | `openclaw onboard`, `configure --section`, `config get\|set\|unset\|validate` | Interactive setup and non-interactive mutation | `srx init` / `srx config` |
| **Global flags** | `--json`, `--profile <name>`, `--dry-run` | Machine JSON, isolated profile dirs, simulation mode | `srx` global CLI flags |

---

## Developer Workflow Analysis

1. **Onboarding and validation:** Developer runs `openclaw onboard`, writes `~/.openclaw/openclaw.json`, and checks syntax via `openclaw config validate`.
2. **Channel setup:** Operator registers messaging channels via `openclaw channels add` and verifies health with `openclaw channels status --probe`.
3. **Remote steering:** Developer dispatches tasks and checks alerts from Slack, Discord, Telegram, the Control Web UI, or mobile apps.
4. **Sharbh trust boundary:** Sharbh treats inbound OpenClaw payloads as untrusted `Interop` ingress requiring explicit `Cedar` and human approval gates.

---

## Empirical Metrics and Benchmarks

* **Adoption and cadence:** `396,484` GitHub stars (`openclaw/openclaw`, release `v2026.12.16`, pushed `2026-12-20`).
* **Runtime footprint:** Node.js WebSocket gateway + Vite/Solid UI idle RSS remains `Unmeasured` against `srxd` (`<50 MB`) inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Prompt-injection surface:** Exposing coding agents directly to group chats and external messaging webhooks invites privilege escalation if coupled into local kernels.
* **Non-reversible side effects (pain point):** Outbound chat messages cannot be rolled back by Git or SQLite checkpoints.
* **Node.js service weight (pain point):** Adds an external JS runtime process outside core local coding loops.

---

## Architectural Trade-offs and Limitations

* **Expanded prompt-injection and network attack surface:** Exposing coding agents directly to external messaging webhooks, group chats, and untrusted user input invites privilege escalation if coupled closely to the local host kernel.
* **Node.js runtime and non-reversible side effects:** External chat messages sent by an agent cannot be rolled back by Git or SQLite checkpoints; adds a Node.js service process outside core coding workflows.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `MIT` (`v2026.12.16`, `396,484` stars), strict Zod-validated JSON5 config, multi-channel WebSocket gateway (`Slack`, `Discord`, `Telegram`, `WhatsApp`), `ClawX` tray, and mobile apps. |
| **Weaknesses** | Large prompt-injection surface from external group chats/webhooks, `Non-Reversible` outbound messages, and extra Node.js runtime outside local coding loops. |
| **Opportunities** | Connect strictly as an optional out-of-process `Interop` trigger behind `TrustRank × ActionRisk` and `HolisticCheckpoint` warnings while using `iroh` QUIC P2P + MLS natively for mobile approvals. |
| **Threats** | Coupling group-chat webhooks directly into local kernels risks remote privilege escalation and unrecoverable outbound spam. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`OpenClaw` (`v2026.12.16`)** | `MIT` (`$0` OSS Node.js gateway) | Multi-channel chat gateway (`Slack`, `Discord`, `Telegram`, `WhatsApp`) on port `18789`. | External JS runtime and high chat prompt-injection risk. |
| **`Sharbh srx-collab` (`iroh` + MLS)** | `MIT` (`$0` core software) | Direct E2E encrypted human-to-ADE mobile approvals with zero third-party chat servers. | Native Sharbh peer transport rather than public chat bots. |
| **Custom Webhook Bots** | Varies (`Undisclosed` build cost) | Minimal single-channel integrations. | Lack strict Zod config validation and `ClawX` / web dashboards. |

* **Operational TCO:** Software is free (`MIT`); hosting depends on `Tailscale`/`Teleport` or local machines. Node.js gateway + Vite/Solid UI idle RSS vs. `<50 MB` `srxd` remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Remote Team Operator Persona:** Dispatches tasks and checks alerts from `Slack`, `Discord`, `Telegram`, or `WhatsApp` via `openclaw channels add`.
* **Mobile Companion User:** Steers active gateway sessions from `iOS`/`Android` apps or `ClawX` desktop tray over `Tailscale`/`Teleport`.
* **Security Architect:** Keeps `OpenClaw` strictly outside `srxd` and routes direct human approvals over `iroh` QUIC P2P + MLS.
* **Switching costs:** Low for optional webhook triggers; moderate when retiring channel playbooks in favor of direct `srx-collab` mobile approvals.

---

## STRIDE Threat Model

| Threat | Mechanism in `OpenClaw` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Forged chat message or stolen `remote` mode token triggers gateway jobs. | Keep `OpenClaw` out-of-process and enforce `iroh` QUIC + MLS auth natively. |
| **Tampering** | Indirect prompt injection inside group chats alters privileged agent prompts. | Tag inbound payloads `min(source_ranks)` with `TrustRank × ActionRisk` non-amplification. |
| **Repudiation** | Rapid chat-driven mutations lose clear local approval attribution. | Require explicit human gate approvals recorded inside `srx-audit.db`. |
| **Information Disclosure** | Agent leaks local repo secrets back into shared team chat channels. | Run zero-secret worker sandboxes and redact all outbound payloads. |
| **Denial of Service** | Flood of external group-chat mentions saturates Node.js gateway queues. | Rate-limit external `Interop` triggers independently from `srxd`. |
| **Elevation of Privilege** | Untrusted chat sender invokes mutating or `Tier 3` host tools. | Block mutating actions from untrusted chat ranks without human/`Cedar` gating. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Prompt injection from external group chat** | High | High | `TrustRank` policy deny log | Enforce explicit human gate before privileged prompt entry. |
| **Unwanted `Non-Reversible` outbound message** | High | Medium | Action-badge prompt | Badge outbound messages `Non-Reversible` before `HolisticCheckpoint` restore. |
| **Misconfigured Zod key halts gateway boot** | Low | Medium | `openclaw config validate` | Validate configs cleanly before launching optional `Interop`. |
| **Unauthenticated remote port `18789` exposure** | High | Low | Network / bind audit | Enforce `mode = "local"` (`127.0.0.1`) or authenticated `Tailscale`/`Teleport`. |
| **Node.js gateway adds idle RAM overhead** | Low | Medium | OS RSS check | Keep `OpenClaw` optional and off by default outside `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Remote engineering teams and mobile operators steering coding agents and MCP servers from Slack, Discord, Telegram, or WhatsApp. |
| **Positioning & Messaging** | Viral `MIT` WebSocket chat gateway (`396,556` stars, `v2026.12.16`) turning everyday team messaging apps into remote agent control planes. |
| **Distribution & Acquisition Channels** | GitHub (`openclaw/openclaw`), `docs.openclaw.ai`, npm CLI onboarding (`openclaw onboard`), Vite/Solid Web UI, `ClawX` tray, and mobile stores. |
| **Pricing, Packaging & Monetization** | Free `$0` `MIT` software with self-hosted Tailscale or Teleport links; commercial support revenue remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption via `openclaw channels add` and strict JSON5 Zod validation spreads quickly across team chat channels. |
| **Ecosystem, Partnerships & Moats** | Broad four-channel bot connectors, `--json`/`--dry-run` automation flags, and multi-surface companions build deep workflow habits. |
| **Retention, Expansion & Risks** | Group-chat prompt injection, `Non-Reversible` outbound messages, and Node.js runtime footprint (`Unmeasured` vs `srxd`) threaten security-sensitive deployments. |

### Sharbh Counter-GTM Playbook

* **Optional bridge positioning:** Support `OpenClaw` strictly as an out-of-process `Interop` webhook trigger outside `srxd`, never inside the local trust kernel.
* **Zero-lock-in expansion path:** Tag `OpenClaw` payloads with `TrustRank × ActionRisk`, badge outbound posts `Non-Reversible` before `HolisticCheckpoint`, and route mobile approvals natively via `srx-collab` (`iroh` QUIC + MLS).
* **Boundary messaging:** Teams keep existing Slack or Discord alerts while native encrypted `srx-relay` and `Cedar` policies protect local repositories from chat-borne escalation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Bridges popular team chat platforms cleanly to MCP/skill endpoints via an `MIT`-licensed WebSocket gateway.

### How Sharbh Outperforms or Uses It
* **Optional external trigger `Interop` only:** Treated strictly as an untrusted out-of-process WebSocket/MCP ingress/egress connector kept outside `srxd`.
* **`TrustRank × ActionRisk` and non-reversible action badging:** Tags inbound chat payloads as untrusted (`min(source_ranks)` non-amplification) requiring an explicit human gate before entering privileged prompts; badges outbound OpenClaw messages as `Non-Reversible` before `HolisticCheckpoint` restore runs.
* **Native local-first peer/mobile path:** Sharbh handles direct encrypted human-to-ADE mobile approvals over `iroh` QUIC P2P + MLS inside `srx-collab` with zero third-party chat servers required.

### Structural Weaknesses Sharbh Refuses to Inherit
* Coupling external messaging webhooks directly into the trusted local orchestration kernel.
* Allowing unverified chat messages to trigger mutating or `Tier 3` agent actions without explicit human/Cedar gating.

---

## Primary Sources

* [openclaw/openclaw GitHub Repository](https://github.com/openclaw/openclaw)
* [OpenClaw Official Documentation](https://docs.openclaw.ai)
* [OpenClaw Releases (`v2026.12.16`)](https://github.com/openclaw/openclaw/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
