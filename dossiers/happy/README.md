# Happy / Happier

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [slopus/happy](https://github.com/slopus/happy) (sibling [happier-dev/happier](https://github.com/happier-dev/happier))
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript** CLI, desktop app, web client, native **iOS/Android** apps, **E2E-encrypted relay**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`happy`** (`slopus/happy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `slopus/happy` | SPDX `MIT` | release `cli-1.2.5` | stars `25,156` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches local `Claude Code`, `Codex`, and `ACP` sessions linked to remote devices. |
| **TUI** | None | No standalone terminal multiplexer or SSH TUI workspace exists. |
| **Desktop GUI** | Native (desktop wrapper) | Drives parallel local sessions for `Claude Code`, `Codex`, and `Grok`. |
| **IDE** | None | Control room for sessions and approvals; no integrated code editor or LSP host. |
| **Web** | Full | Browser client connects through the same E2E-encrypted relay channel. |
| **Mobile** | Native | iOS and Android apps send prompts, receive push alerts, and approve permissions remotely. |
| **Tablet** | Partial | Mobile apps run on tablets; no dedicated multi-pane tablet ADE layout. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Evolution to Happier:** `slopus/happy` established the mobile agent harness; sibling `happier-dev/happier` extends coverage across more agents and devices.
* **BYO subscriptions:** Wraps existing `Claude Code`, `Codex`, `Grok`, `OpenCode`, `Pi`, `Cursor`, and `ACP` accounts without separate token markup.
* **Multiplayer co-control:** Shares an encrypted session channel so teammates observe output and steer runs together.
* **Push-alert permission gates:** Routes stopped-agent prompts directly to iOS and Android push notifications for remote approval.

---

## Core Concepts & Technical Mechanisms

Happy / Happier (`slopus/happy`, `25,136` stars) is an `MIT` cross-device TypeScript control room with native iOS and Android apps that links local coding agents (`Claude Code`, `Codex`, `Grok`, `OpenCode`, `Pi`, `Cursor`, `ACP`) through an E2E-encrypted relay.

* **End-to-end encrypted relay:** Encrypts session transcripts on local hosts and phones before relay transit so relays route ciphertext and metadata only.
* **Native mobile approvals:** Sends push alerts when agents pause for permission so users approve or deny actions remotely on iOS/Android.
* **Sibling expansion (`happier-dev/happier`):** Extends the original `slopus/happy` harness to broader agent and device matrices including `ACP`.
* **BYO subscription model:** Uses existing vendor logins across `7` agent families with zero separate token billing.
* **Multiplayer co-control:** Lets multiple teammates join one encrypted session to inspect runs and steer agents together.
* **Multi-client parity (Desktop/Web/Mobile):** Provides synchronized control-room UX across desktop wrapper, web client, and phone apps.
* **Central relay metadata dependency:** Relays still observe connection timing/metadata and require uptime or self-hosting.
* **Control-room-only scope:** Omits a `ropey` code editor, `ChangeId` stacked diffs, CoW worktrees, and `SCIP`/AST code indexes.
* **Split JS/mobile stack footprint:** Maintaining separate TypeScript desktop, web, and mobile stacks raises idle memory and protocol drift.
* **Binary yes/no approval gap:** Phone buttons approve raw ambient-permission CLI commands without `Cedar` least-privilege policies or blind `srx-oracle` checks.

```mermaid
flowchart LR
    Host["Local Host (Claude / Codex / Grok / OpenCode / Pi / Cursor / ACP)"] --> Relay["E2E-Encrypted Relay (Ciphertext + Metadata)"]
    Relay --> Web["Web Client"]
    Relay --> Mobile["iOS / Android Apps (Push Alerts + Approvals)"]
    Relay --> Desk["Desktop Wrapper"]
    Sharbh["Sharbh srx-net (Direct iroh QUIC P2P + Loro CRDT + Cedar Grants)"] -.supersedes.-> Relay
```

---

## Release Notes and Feature Evolution

* **`cli-1.2.5` (verified `2026-12-20`, `25,136` stars):** Active `MIT` release pushed `2026-12-20` with broad adoption across mobile-first coding workflows.
* **Ecosystem fork/sibling:** `happier-dev/happier` builds out expanded multi-agent and `ACP` support alongside `slopus/happy`.
* **Relay-backed growth:** Scales remote push approvals across desktop, web, and mobile with E2E payload encryption.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Component | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| E2E-encrypted relay | Transport | Routes ciphertext across devices | Direct `iroh` QUIC P2P (`srx-net`) |
| Push-alert approvals | Mobile UX | Remote yes/no command sign-off | Typed `Cedar` capability grants |
| Multiplayer co-control | Collab | Shared live encrypted session | `loro` CRDT logs (`srx-store`) |
| BYO CLI wrappers | Agents | `7` supported agent ecosystems | Native `srx-agent` + optional `ACP v2` |
| Web / Desktop / Mobile | Surfaces | Separate JS/TypeScript clients | One pure-Rust kernel + 6 surfaces |

---

## Developer Workflow Analysis

1. **Host link:** Developer starts the Happy CLI or desktop wrapper next to `Claude Code`, `Codex`, `Grok`, or `ACP` sessions.
2. **Away-from-desk steering:** Transcripts stream encrypted via relay to iOS, Android, and Web clients.
3. **Remote approval:** Push alert wakes the phone when a permission prompt hits; developer taps approve/deny to resume the local run.
4. **Sharbh upgrade:** `srx-net` establishes direct `iroh` QUIC P2P connections with NAT hole-punching, `srx-store` syncs multiplayer edits via `loro` CRDTs, and mobile biometrics grant scoped `Cedar` capabilities instead of raw shell strings (`ADR-0001`, `ADR-0006`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `25,136` GitHub stars on `slopus/happy`, release `cli-1.2.5`, pushed `2026-12-20`, SPDX `MIT`.
* **Agent coverage:** Wraps `7` named ecosystems (`Claude Code`, `Codex`, `Grok`, `OpenCode`, `Pi`, `Cursor`, `ACP`).
* **Relay latency and idle RSS:** Exact end-to-end relay RTT and desktop/mobile RSS remain `Unmeasured`.
* **Self-host footprint:** Operational cost of self-hosting relay infrastructure remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong E2E payload bar:** Encrypting session transcripts prior to relay transit stops relay operators from reading plaintext code or prompts.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `slopus/happy` `cli-1.2.5` as of `2026-12-20`.
* **Relay metadata exposure (pain point):** Central relay servers still observe peer connectivity timing and require uptime or self-hosting.
* **Binary yes/no mobile approvals (pain point):** Tapping approve on a phone screen unlocks broad ambient-permission CLI commands without scoped `Cedar` bounds.
* **No code/diff/TUI core (pain point):** Lacks an integrated editor, stacked diffs, SSH TUI, TV wallboard, and blind `srx-oracle` verification.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive adoption (`25,136` stars, `cli-1.2.5`, `MIT`); true E2E payload encryption; native iOS/Android push approvals; multiplayer co-control; BYO support across `7` agent ecosystems incl. `ACP`. |
| **Weaknesses** | Central relay metadata and uptime dependency; split JS desktop/web/mobile stack; control-room only (no editor, diffs, CoW worktrees, `SCIP`, TUI, or TV); binary yes/no shell approvals. |
| **Opportunities** | Combining mobile push approvals and E2E encryption with direct `iroh` QUIC P2P, `loro` CRDT multiplayer, and typed `Cedar` capability grants. |
| **Threats** | Relay outages stalling mobile control; users fatiguing on binary phone prompts and approving risky commands blindly. |

### Strategic Takeaways

* **SO:** Deliver native mobile/tablet biometric approvals and live session steering over direct `iroh` QUIC P2P (`srx-net`, `ADR-0006`).
* **WO:** Replace relay-only sync with `loro` CRDT logs (`srx-store`) so multiplayer rooms and offline devices converge cleanly.
* **ST:** Upgrade binary yes/no prompts into typed, least-privilege `Cedar` capability grants backed by `srx-sandbox` and `srx-oracle`.
* **WT:** Never split desktop, web, and mobile clients across disconnected JS stacks lacking one shared Rust ADE kernel.

---

## Competitive Positioning and TCO

| Dimension | `Happy / Happier` (`cli-1.2.5`) | `VibeTunnel` (`v1.0.0-beta.18`) | `Sharbh` (`srx-net` + `srx-store`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `MIT` (`$0` + relay) | `MIT` (`$0` + tunnel) | `MIT` core (`$0`) | Pure permissive stack |
| **Transport** | Central E2E relay | External `Tailscale`/`ngrok` | Direct `iroh` QUIC P2P | Minimal metadata |
| **Multiplayer** | Shared relay session | Single browser view | `loro` CRDT conflict-free sync | Offline-ready rooms |
| **Approvals** | Binary yes/no shell prompt | Raw shell typing | Typed `Cedar` capability grants | Biometric scoped auth |
| **Surfaces** | CLI, Desktop, Web, Mobile | CLI, tray, Web | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Mobile-First Builder** | Approve and steer agents securely from a phone. | Binary yes/no prompts miss blast radius. | Low; BYO subscription model. | Typed `Cedar` grants + diff preview. |
| **Privacy-Focused Dev** | Sync sessions across devices without plaintext cloud. | Central relay sees timing/metadata. | Low; standard `ACP` support. | Direct `iroh` QUIC NAT hole-punch. |
| **Distributed Team** | Co-control one agent run with teammates. | No inline `ChangeId` diffs or CRDT docs. | Zero; open `loro` CRDT sync. | `srx-collab` rooms + diffs. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue device joins multiplayer session channel. | E2E key exchange over relay. | Hardware passkey + pinned `iroh` device IDs. |
| **Tampering** | Relay modifies ordering or drops approval messages. | Ciphertext transit protection. | Signed `loro` CRDT causal DAG + sequence checks. |
| **Repudiation** | Disputed team approval on a destructive action. | Shared session chat log. | Biometric-signed `Cedar` grant in `srx-audit.db`. |
| **Information Disclosure** | Relay logs connection graph and peer metadata. | Payload E2E encryption. | Direct `iroh` P2P avoids central relay transit. |
| **Denial of Service** | Relay outage disconnects all mobile companions. | Optional self-hosted relay. | Direct P2P + offline queue convergence. |
| **Elevation of Privilege** | Approval fatigue grants broad ambient CLI command. | Push notification pause gate. | Scoped, expiring `Cedar` capability tokens. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Central relay downtime** | Medium | Medium | All remote mobile control stops | Disconnect banner | Direct `iroh` QUIC P2P path stays live. |
| **User taps approve blindly on phone** | Critical | Medium | Destructive host shell action | Missing diff context | Scoped `Cedar` grant + `srx-sandbox` cap. |
| **JS client protocol skew after update** | Medium | Medium | Mobile/desktop desync | Version mismatch | Single shared `srx-proto` contract across OSes. |
| **Host sleeps during active session** | Low | High | Push alerts stop arriving | Heartbeat drop | Clear offline status + queued local resumption. |
| **Split repo/mobile state lacks diffs** | Medium | High | Blind review away from desk | UX gap | Embedded mobile `ChangeId` diff viewer. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Mobile-first builders and distributed developers who steer `Claude Code`, `Codex`, `Grok`, `OpenCode`, `Pi`, `Cursor`, and `ACP` sessions from iOS, Android, and Web. |
| **Positioning & Messaging** | Positions `Happy / Happier` (`cli-1.2.5`) as a zero-markup, E2E-encrypted remote control room with native mobile push approvals and multiplayer co-control. |
| **Distribution & Acquisition Channels** | Viral GitHub presence (`slopus/happy` with `25,156` stars plus sibling `happier-dev/happier`), `happy.engineering`, CLI wrapper installs, and mobile app stores. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` (`$0`) BYO-subscription model with zero separate token markup. Optional self-hosted relay ops cost and commercial cloud plans are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Solo developers link local agent CLIs to their phone for push-alert approvals, then invite teammates into shared E2E-encrypted multiplayer rooms. |
| **Ecosystem, Partnerships & Moats** | Broadest BYO compatibility (`7` agent ecosystems with `ACP`), native iOS/Android push UX, and `happier-dev/happier` sibling momentum create strong mobile mindshare. |
| **Retention, Expansion & Risks** | Cross-device habit loops drive daily retention. Central relay metadata/uptime dependency, split JS stacks, and binary yes/no shell approvals create security and UX risks. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target privacy-conscious builders tired of central relay metadata or outages, separate editors and diff tools on phone approvals, and risky binary yes/no shell prompts.
* **Migration & proof-of-value motion:** Keep BYO `ACP` workflows while switching transport to direct `iroh` QUIC P2P (`srx-net`), `loro` CRDT rooms (`srx-store`, `srx-collab`), mobile `ChangeId` diffs (`srx-vcs`), and biometric `Cedar` grants (`ADR-0001`, `ADR-0006`).
* **Counter-messaging:** Replace relay-bound JS wrappers and blind phone taps with one `MIT` pure-Rust kernel that delivers direct P2P sync, inline `srx-editor` diffs, `srx-sandbox`, and `srx-oracle` checks.

---

## How Sharbh Surpasses or Uses This

### What Makes Happy and Happier Effective Today

* Sets a strong privacy bar with E2E encryption between desktop hosts and mobile phones (`25,136` stars, `MIT`).
* Delivers native iOS/Android push approvals and multiplayer co-control across `7` BYO agent ecosystems including `ACP`.
* Extends smoothly via sibling `happier-dev/happier` without charging separate token markups.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Direct P2P `iroh` QUIC mesh (`srx-net`):** Establishes encrypted peer paths with NAT hole-punching, cutting relay dependence and metadata exposure (`ADR-0006`).
* **`loro` CRDT multiplayer (`srx-store`):** Provides conflict-free co-control, inline diff notes, and offline device convergence.
* **All-in-one ADE with scoped approvals:** Pairs mobile approvals with `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, TUI/TV parity, and typed `Cedar` capability grants (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Relay-centric routing as the primary path for multi-device encrypted sync.
* Split JS desktop, web, and mobile control planes lacking a code editor or worktree core.
* Binary yes/no phone approvals over ambient-permission CLI commands.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Happy or Happier.

---

## Primary Sources

* [slopus/happy GitHub repository](https://github.com/slopus/happy)
* [happier-dev/happier GitHub repository](https://github.com/happier-dev/happier)
* [Happy Website](https://happy.engineering/)

---

## Cross-References

* [ACP Dossier](../acp/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
