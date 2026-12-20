# FreeHand

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** `https://github.com/microsoft/FreeHand` (`microsoft/freehand`, ~13,728 GitHub stars; PyPI `freehand-ai`, [arXiv:2612.02442](https://arxiv.org/abs/2612.02442))
* **Access & License:** **Open Source** (`MIT`)
* **Language / Stack:** **Python 3.10+** CLI harness, single **Bash** tool, ~200-word prompt, self-managed context file
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/FreeHand` | SPDX `MIT` | release `v0.1.6` | stars `13,742` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Minimal Python CLI (`freehand-ai`) installed via `pip` or `uv`. |
| **TUI** | None | No rich full-screen terminal multiplexer UI. |
| **Desktop GUI** | None | No native graphical desktop client. |
| **IDE** | None | No code editor, LSP panel, or diff workbench. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Bitter Lesson thesis:** Research paper [arXiv:2612.02442](https://arxiv.org/abs/2612.02442) argues that heavy harness presets help weak models but cage frontier models.
* **One Bash tool:** FreeHand replaces dozens of preset file, search, and diff tools with one general shell interface. Frontier models compose standard Unix commands directly.
* **~200-word system prompt:** FreeHand describes the runtime environment briefly and drops prescriptive step-by-step workflow rules.
* **Self-managed context:** Models read, prune, and edit their own conversation history file instead of fixed automatic compaction thresholds.
* **Per-turn resource meter:** Every turn returns live feedback for context size, cached tokens, dollar cost, and elapsed time.
* **Benchmark result:** Across five domains and three frontier families, FreeHand beat first-party harnesses in 11 settings. It cut cost by ~45–49%.

---

## Architectural Trade-offs and Limitations

* **Weak-model regression:** Smaller local models still score lower without structured tools and explicit guides.
* **Unconfined shell risk:** One raw Bash tool grants broad host execution power unless sealed inside a strict OS sandbox and policy engine.
* **Python runtime dependency:** Operators need Python 3.10+ rather than a fast static Rust binary with instant startup.
* **Zero structured UX or audit:** FreeHand omits typed edit receipts, `ChangeId` stacked diffs, interactive approvals, GUI diff review, and P2P sync.
* **Single-agent CLI scope:** FreeHand lacks persistent PTY daemons, parallel CoW worktrees, blinded `srx-oracle` verification, and multi-surface clients.

---

## How Sharbh Surpasses or Uses This

### What Makes FreeHand Effective Today

* Demonstrates empirically ([arXiv:2612.02442](https://arxiv.org/abs/2612.02442)) that minimal prompts and one shell cut cost and latency for frontier models.
* Gives models an explicit per-turn token, cache, cost, and time meter for self-budget control.
* Eliminates brittle tool-routing layers that fight capable reasoning models.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Adaptive dual-mode `srx-agent`:** Sharbh ships a Bitter-Lesson minimal mode (short prompt, sandboxed shell, live meter, self-managed context) for frontier models. It enables structured tools for small local models automatically.
* **Hardened shell boundary:** Even in minimal one-shell mode, every command runs inside Seatbelt, Landlock, `seccompiler`, or `WASI 0.3` under `Cedar` policies.
* **Zero-Python native runtime:** `srx` boots instantly in pure Rust with immutable `blake3` session receipts and per-turn cost telemetry.
* **Complete ADE ecosystem:** CoW worktrees, `ChangeId` stacked diffs, `srx-oracle`, and `srx-ui` cover CLI, TUI, Desktop GUI, IDE, Web, Mobile, Tablet, and TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unsandboxed single-shell host access without default kernel containment or `Cedar` limits.
* One-size-fits-all harness minimalism that degrades smaller on-device local models.
* Raw CLI-only research scope with zero receipts, diff review, or multi-surface client architecture.

---

## Cross-References

* [Pi Dossier](../pi/README.md)
* [mini-swe-agent Dossier](../mini-swe-agent/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [Gemini CLI Dossier](../gemini-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
