# Berd

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/block/berd` (`1,102` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **TypeScript** desktop app from Block wrapping the **Goose** backend with per-folder worktree chats, skills, and sharing
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `block/berd` | SPDX `Apache-2.0` | release `v0.6.5` | stars `1,102` | pushed `2026-12-09` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Delegates runtime execution to the companion `Goose` backend CLI/server. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | Native | Primary TypeScript desktop client for project chats, skills, and connections. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | None | No standalone web thin client. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Per-folder worktree chats:** Associates each project chat directly with isolated Git worktree behavior.
* **Goose backend reuse:** Layers desktop UX over Block's existing `Goose` agent runtime rather than inventing a new engine.
* **Unified skills and connections:** Packages agent definitions, skills, and external MCP connections in one desktop pane.
* **Agent sharing workflow:** Lets teams export and share configured agents across developers.

---

## Architectural Trade-offs and Limitations

* **TypeScript desktop shell:** Carries higher idle RAM and startup latency than native pure-Rust `gpui` (`<= 180 MiB` PSS).
* **Single-backend coupling:** Ties desktop workflows to the `Goose` backend instead of an engine-agnostic kernel with ACP interop.
* **No `Cedar` or blind oracle core:** Lacks per-tool taint tracking, `ScopedReverseProxy`, and isolated hidden holdout verification.
* **Desktop-only reach:** Omits SSH-friendly `Ratatui` TUI, `wasm32` Web, Mobile, Tablet, and TV clients.

---

## How Sharbh Surpasses or Uses This

### What Makes Berd Effective Today

* Official Block open-source project (`1,102` stars, `Apache-2.0`) with cohesive desktop UX.
* Combines per-folder worktrees, skills, connections, and agent sharing clearly.
* Builds cleanly on top of the existing `Goose` ecosystem.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Engine-agnostic pure-Rust stack:** `srxd` and `srx-ui` (`gpui`) serve native `srx-agent` plus optional BYO CLIs without binding to one backend.
* **Signed shareable configs:** Exports declarative `SKILL.md` and workflow manifests verified via `TrustRank` and committed `HEAD` rules.
* **Hardware-grade isolation:** Enforces OS sandboxes, `Cedar` taint policies, and `srx-proxy --broker` secret custody across every connection.
* **All six surfaces:** Delivers CLI, TUI, Desktop, Web, Mobile, Tablet, and TV parity.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy TypeScript desktop packaging over a single proprietary-coupled backend adapter.
* Unverified shared agent configs that widen permissions on import.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Berd.

---

## Cross-References

* [Goose Dossier](../goose/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
