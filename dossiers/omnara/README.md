# Omnara

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/omnara-ai/omnara` (`omnara-ai/omnara`, ~3.5k GitHub stars; `https://omnara.com`)
* **Access & License:** **Open Source** (`Apache-2.0`; optional hosted Omnara Cloud SaaS)
* **Language / Stack:** **Python** (**FastAPI**, **SQLAlchemy**), **Go** (`omnarad` agent daemon), **PostgreSQL**, **Redis**, **Next.js** / **React**, **React Native**
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `omnara-ai/omnara` | SPDX `Apache-2.0` | release `cluster-v0.2.42` | stars `3,502` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Launches local sessions, connects `omnarad`, and manages YAML agent configs. |
| **TUI** | None | No standalone terminal multiplexer TUI. |
| **Desktop GUI** | None | Uses web dashboard rather than a native desktop binary. |
| **IDE** | None | Integrates with external CLIs and editors; no native code editor. |
| **Web** | Full | Next.js control plane streams live feeds, logs, and permission prompts. |
| **Mobile** | Full | React Native iOS/Android apps deliver push alerts and remote approval actions. |
| **Tablet** | Partial | Scales web and mobile layouts without dedicated split-pane tablet ergonomics. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Self-hostable durable control plane:** Omnara records every step and message inside PostgreSQL. Crashed workers resume without re-execution of completed tool calls.
* **Outbound daemon (`omnarad`):** Local machines and remote VMs connect outbound to the control plane. Users avoid manual SSH tunnels, VPNs, or open inbound ports.
* **Three-mode tool permissions:** Built-in, MCP, and custom tools follow `always_allow`, `always_ask`, or `always_deny`. An `always_ask` call halts execution in `awaiting_permission` state until human approval.
* **Mobile approval routing:** Smart push notifications deliver blocked prompts to mobile clients so operators steer runs away from the desk.
* **Config-as-code YAML:** Agent prompts, tool allowances, and MCP bindings live in YAML files suited for pull-request review and live API updates.

---

## Architectural Trade-offs and Limitations

* **Heavy server stack:** Self-hosting requires Docker Compose, PostgreSQL, Redis, Python FastAPI read/write servers, and Next.js frontends.
* **High local-first friction:** Single-developer laptop workflows pay database and container overhead that a local-first daemon avoids.
* **Centralized cloud trust:** Hosted Omnara Cloud routes code transcripts and permission decisions through a third-party control plane unless self-hosted.
* **Coarse permission model:** Three static tool modes lack path-scoped, network-scoped, or argument-scoped `Cedar` ABAC policies.
* **No integrated code workspace:** Omnara lacks a native terminal multiplexer, `ropey` editor, CoW worktrees, and `ChangeId` stacked diffs.

---

## How Sharbh Surpasses or Uses This

### What Makes Omnara Effective Today

* Routes blocked `awaiting_permission` tool prompts straight to Web and Mobile with push alerts.
* Maintains outbound daemon connectivity (`omnarad`) without inbound port exposure or manual VPN setup.
* Stores durable execution traces and YAML agent configs for crash recovery and PR-reviewed policy changes.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero-infra P2P sync:** `srxd` links all six device surfaces directly over `iroh` (`QUIC`, E2E encrypted). No Postgres or Redis server is needed.
* **Fine-grained `Cedar` approvals:** Sharbh pairs routed mobile approvals with path-scoped, domain-scoped, and argument-scoped `Cedar` policies and OS sandboxes.
* **Durable single-binary journal:** Embedded append-only state replaces FastAPI plus PostgreSQL for single-node durability while optional Postgres remains `Interop`.
* **Native ADE surfaces:** Users inspect diffs, approve tools, and drive `srx-editor` from one `MIT` Rust workspace.

### Structural Weaknesses Sharbh Refuses to Inherit

* Mandatory Docker Compose, PostgreSQL, and Redis footprint for self-hosted remote approvals.
* Coarse three-state tool permissions without kernel-level syscall or filesystem enforcement.
* Split multi-language stack across Python, Go, TypeScript, and React Native.

---

## Cross-References

* [OpenCode Mobile Dossier](../opencode-mobile/README.md)
* [Claude Code Web Dossier](../claude-code-web/README.md)
* [MCP Dossier](../mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
