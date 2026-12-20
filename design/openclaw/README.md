# OpenClaw (`openclaw/openclaw`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [openclaw/openclaw](https://github.com/openclaw/openclaw)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / Node.js, WebSocket gateway bridging messaging channels (Slack, Discord, Telegram, WhatsApp) to MCP/skills and agents
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenClaw** (`openclaw/openclaw`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openclaw/openclaw` | SPDX `MIT` | release `v2026.12.16` | stars `396,484` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

* **Chat-channel gateway:** Connects external messaging platforms (Slack, Discord, Telegram, WhatsApp) through a Node.js WebSocket gateway into MCP servers, skill playbooks, and coding-agent backends.
* Enables remote task dispatch, status pings, and notification fan-out from chat apps developers already monitor.

### Surfaces and Unofficial / Power-User Variations

* **Desktop GUI:** Official native clients and `ClawX` provide a system tray and visual sandbox settings.
* **Web UI:** The Control Web UI uses Vite and Solid. It serves a WebSocket dashboard over Tailscale or Teleport.
* **Mobile:** iOS and Android companion apps link users to OpenClaw gateway sessions.

---

## Architectural Trade-offs & Limitations

* **Expanded prompt-injection & network attack surface:** Exposing coding agents directly to external messaging webhooks, group chats, and untrusted user input invites privilege escalation if coupled closely to the local host kernel.
* **Node.js runtime & non-reversible side effects:** External chat messages sent by an agent cannot be rolled back by Git or SQLite checkpoints; adds a Node.js service process outside core coding workflows.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Bridges popular team chat platforms cleanly to MCP/skill endpoints via an MIT-licensed WebSocket gateway.

### How Sharbh Outperforms or Uses It
* **Optional external trigger `Interop` only:** Treated strictly as an untrusted out-of-process WebSocket/MCP ingress/egress connector kept outside `srxd`.
* **`TrustRank × ActionRisk` & non-reversible action badging:** Tags inbound chat payloads as untrusted (`min(source_ranks)` non-amplification) requiring an explicit human gate before entering privileged prompts; badges outbound OpenClaw messages as `Non-Reversible` before `HolisticCheckpoint` restore runs.
* **Native local-first peer/mobile path:** Sharbh handles direct encrypted human-to-ADE mobile approvals over `iroh` QUIC P2P + MLS inside `srx-collab` with zero third-party chat servers required.

### Structural Weaknesses Sharbh Refuses to Inherit
* Coupling external messaging webhooks directly into the trusted local orchestration kernel.
* Allowing unverified chat messages to trigger mutating or `Tier 3` agent actions without explicit human/Cedar gating.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
