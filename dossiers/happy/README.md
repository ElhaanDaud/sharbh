# Happy / Happier

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/slopus/happy` and sibling `https://github.com/happier-dev/happier` (`https://happy.engineering`, `https://happier.dev`)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **TypeScript** desktop app and CLI, **E2E-encrypted relay**, **iOS and Android** apps, **web** client
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `slopus/happy` | SPDX `MIT` | release `cli-1.2.5` | stars `25,136` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches local Claude Code, Codex, and ACP agent sessions linked to remote devices. |
| **TUI** | None | No standalone terminal multiplexer or SSH TUI workspace. |
| **Desktop GUI** | Native (desktop wrapper) | Runs parallel sessions on a local machine for Claude Code, Codex, and Grok. |
| **IDE** | None | Control room for sessions and approvals; no integrated code editor or LSP host. |
| **Web** | Full | Browser client connects through the same E2E-encrypted relay channel. |
| **Mobile** | Native | iOS and Android apps send prompts, show push alerts, and approve permissions remotely. |
| **Tablet** | Partial | Mobile apps operate on tablets; no dedicated multi-pane tablet ADE layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **End-to-end encrypted relay:** Local hosts and mobile devices encrypt session transcripts before relay transit. The relay routes ciphertext and metadata only.
* **Evolution to Happier:** `slopus/happy` launched the mobile agent harness. Sibling repo `happier-dev/happier` extends support across more agents and devices.
* **Remote permission approvals:** When an agent stops for command permission, push alerts arrive on phones so users approve or deny actions remotely.
* **Bring-your-own subscriptions:** Wraps existing Claude Code, Codex, Grok, OpenCode, Pi, Cursor, and ACP accounts with no separate token billing.
* **Multiplayer co-control:** Team members join the same encrypted session to watch outputs and steer agents together.

---

## Architectural Trade-offs and Limitations

* **Central relay metadata dependency:** While payloads stay encrypted, relay servers still see connection metadata and require uptime or self-hosting.
* **Control-room-only scope:** Happy and Happier lack an integrated `ropey` editor, `ChangeId` stacked diffs, CoW worktrees, and SCIP/AST code indexes.
* **JS/mobile stack footprint:** Separate desktop, web, and mobile JS apps increase idle memory and protocol drift relative to one Rust core.
* **No TUI or TV surface:** Operators on headless SSH links lack a native multiplexer UI and wallboard monitor.
* **Thin security gate:** Phone approval buttons approve raw agent commands without `Cedar` least-privilege policies, OS sandboxes, or blind `srx-oracle` checks.

---

## How Sharbh Surpasses or Uses This

### What Makes Happy and Happier Effective Today

* Sets a clear privacy bar with E2E encryption between desktop agent hosts and mobile phones.
* Delivers push-alert permission approvals and multiplayer co-control across existing agent subscriptions.
* Extends cleanly from `slopus/happy` into `happier-dev/happier` with ACP support.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Direct P2P `iroh` QUIC mesh:** `srx-net` builds direct encrypted peer paths with NAT hole-punch. This cuts relay dependence and metadata exposure.
* **CRDT multiplayer state:** `srx-store` uses `loro` CRDT logs for conflict-free co-control, inline diff notes, and offline device sync.
* **All-in-one Rust ADE:** `srxd` and `srx-ui` pair mobile approvals with `srx-editor`, `srx-vcs` CoW worktrees, `ChangeId` stacked diffs, and TUI/TV parity.
* **Policy-scoped mobile approvals:** Phones approve typed `Cedar` capability grants instead of blind shell strings, backed by `srx-oracle` verification.

### Structural Weaknesses Sharbh Refuses to Inherit

* Relay-centric routing as the primary path for multi-device encrypted sync.
* Split JS desktop, web, and mobile control planes with zero code editor or worktree core.
* Binary yes/no phone approvals over ambient-permission CLI commands.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Happy or Happier.

---

## Cross-References

* [ACP Dossier](../acp/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
