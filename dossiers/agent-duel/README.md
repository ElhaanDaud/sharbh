# Agent Duel

* **Category:** Section 8C. Memory, QA/Browser, SRE & Evaluation Harnesses
* **Source / Distribution:** `https://github.com/bottomless/agent-duel` (`112` GitHub stars, live enrichment 2026-12-20)
* **Access & License:** Open-source copyleft, **AGPL-3.0-or-later** (verified via GitHub `/license` API; flagged `NOASSERTION` by classifier; clean-room reference only)
* **Language / Stack:** **TypeScript** desktop app running blind A/B model duels in separate Git worktrees over bundled OpenCode
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bottomless/agent-duel` | SPDX `NOASSERTION` | release `v0.4.0-beta.33` | stars `112` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Desktop-driven workflow rather than a headless CLI benchmark runner. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | Native | Desktop app displaying blind side-by-side results before revealing model names. |
| **IDE** | None | No IDE extension. |
| **Web** | Partial | Votes feed an external public leaderboard. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Blind A/B model duels:** Sends one prompt to two hidden models inside separate Git worktrees so reviewers judge diffs without brand bias.
* **Vote-before-reveal UX:** Keeps model identities masked until the user casts a vote, then carries the winning worktree forward.
* **Public leaderboard feed:** Aggregates anonymized votes into a shared model ranking board.

---

## Architectural Trade-offs and Limitations

* **`AGPL-3.0-or-later` copyleft license:** Incompatible with Sharbh's `MIT` core allowlist. Zero code, prompts, or schemas may be reused.
* **Single-engine coupling:** Bundles OpenCode for cloud model execution rather than an engine-agnostic pure-Rust runtime with local weights.
* **Cloud telemetry assumption:** Feeds votes to an external leaderboard, which conflicts with `AirgapLocal` privacy defaults.
* **No blind proof checks:** Relies on human preference votes without `srx-verify` `Lane0` checks or `srx-oracle` hidden holdout scores.

---

## How Sharbh Surpasses or Uses This

### What Makes Agent Duel Effective Today

* Solves reviewer confirmation bias cleanly through vote-before-reveal blind A/B worktree duels.
* Carries the winning worktree directly forward instead of discarding generated code.
* Simple, memorable workflow for evaluating real repository tasks.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Built-in `srx duel` (`v0.2.0`):** Ships MIT-licensed blind A/B comparisons directly inside `srx-vcs` CoW worktrees and `srx-ui` diff views.
* **Evidence plus blind vote:** Pairs anonymized diff review with deterministic `VerifyLane::Lane0` and `srx-oracle` scores before reveal.
* **Local-first privacy:** Stores duel ratings locally inside `srx-kernel.db` with zero mandatory public leaderboard upload.
* **Model-agnostic fan-out:** Compares local weights, BYOK providers, and optional BYO CLIs under `srx-sandbox`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0-or-later` copyleft licensing inside a core evaluation workflow.
* Uploading private repository evaluation telemetry to external leaderboards by default.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Agent Duel.

---

## Cross-References

* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8C)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
