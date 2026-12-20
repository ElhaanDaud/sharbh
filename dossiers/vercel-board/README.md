# Vercel Board

* **Category:** Section 16A. Agent Protocols, MCP & Standards
* **Source / Distribution:** `https://github.com/vercel/board` (`621` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** message board for teams and coding agents backed by Vercel's API
* **Sharbh Verdict:** **Interop**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vercel/board` | SPDX `Apache-2.0` | release `@vercel/board@0.87.1` | stars `622` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Agent and script integration through HTTP API and tooling. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No native desktop app. |
| **IDE** | None | No IDE extension. |
| **Web** | Full | Hosted message board with channels, threads, and tasks for humans and agents. |
| **Mobile** | Partial | Responsive web access via mobile browsers. |
| **Tablet** | Partial | Responsive web access via tablet browsers. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Human-plus-agent channels:** Shares channels, threaded messages, and task records between engineers and coding agents.
* **API-backed task inbox:** Stores threads and work items inside Vercel's API so remote agents can read and post updates.
* **Vendor ecosystem fit:** Aligns naturally with teams already deploying projects and previews on Vercel.

---

## Architectural Trade-offs and Limitations

* **Hosted API dependency:** Requires Vercel's remote API instead of local-first Git/CRDT storage and offline `AirgapLocal` operation.
* **External prompt-injection surface:** Shared thread messages written by outside actors must be treated as untrusted external data.
* **No local runtime or editor:** Does not provide PTY sessions, CoW worktrees, code editing, or sandboxed verification.

---

## How Sharbh Surpasses or Uses This

### What Makes Vercel Board Effective Today

* Clean official vendor design (`621` stars, `Apache-2.0`) for mixed human-agent channels and threads.
* Gives coding agents a structured message board for status updates and tasks.
* Fits smoothly into existing Vercel team workflows.

### How Sharbh Uses It as `Interop`

* **Optional external board target:** Teams using Vercel can connect `Vercel Board` through `srx-bots` (`v0.2.0`) with every external message tagged `TrustRank::UntrustedExternal`.
* **Zero-SaaS local-first default:** `srx-collab` provides offline channels, Kanban boards, signed Git COBs, and `loro` CRDT docs with zero hosted API requirement.
* **Signed action gates:** External board messages cannot trigger `Non-Reversible` pushes or policy overrides without an Ed25519 `ApprovalReceipt`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Making a hosted vendor API mandatory for team-to-agent task threads.
* Treating remote message-board text as trusted agent instructions.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Vercel Board.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
