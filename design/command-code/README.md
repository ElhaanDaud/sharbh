# Command Code (`commandcode.ai`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Command Code](https://commandcode.ai)
* **Access & License:** **Proprietary / commercial**
* **Language / Stack:** Node.js CLI (`command-code`, installed via `npm i -g command-code`) supporting open and frontier LLMs (Claude, DeepSeek, GPT, Qwen)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Command Code** (`commandcode.ai`)

---

## Core Concepts & Technical Mechanisms

### Open-Model-Tuned CLI Harness & Safety Hooks
* Targets efficient multi-provider token usage across open-weight and commercial models with MCP integration, Git worktree isolation, and configurable command safety hooks.

### `taste-1` & `.commandcode/taste/taste.md`
* Originally marketed `taste-1` as a *"meta neuro-symbolic AI model with continuous reinforcement learning."*
* Independent technical audits of the CLI package established that `taste-1` is **not** a separately trained neural model; instead, it is a prompt/context extraction pipeline that scans Git history, user corrections, transcripts, and repository files, compiles observed conventions into human-readable Markdown profiles under **`.commandcode/taste/taste.md`** (categorized by language, framework, architecture, and CLI style), and injects them into whichever LLM is active.
* Profiles can be manually edited, reset, or shared across teams (`npx taste push` / `npx taste pull`).

### Surfaces and Unofficial / Power-User Variations
* **Command Code Desktop App / Studio:** Runs on macOS, Windows, and Linux with a bundled agent runtime. It provides a file browser, chat, line-level diff viewer, and terminal drawer. It also supports Git commit, push, pull, parallel chats, and cloud sandboxes.
* **CLI (`cmd`):** Ships as a `~40 MB` single binary. It supports `/loop`, `/compact`, `/fork`, `/btw`, `--add-dir`, `--yolo`, and `cmd update`. Users press `Shift+Tab` to cycle permission modes. It also loads Mods and `/skills`.
* **Plan Mode (`/plan`, `cmd --plan`):** Writes a read-only Markdown plan to `~/.commandcode/plans/<name>.md`. Users add inline comments in GitHub style. They press `Ctrl+R` to revise or `Ctrl+A` to approve.
* **Design Mode (`/design`):** Opens a live browser preview on localhost. Users click DOM elements to attach them to the chat prompt.

---

## Architectural Trade-offs & Limitations

* **Proprietary closed CLI & misleading branding:** Closed-source Node.js package (`npm i -g`) obscures the exact extraction prompts, data egress behavior, and telemetry sent to external endpoints.
* **Node.js/npm runtime & supply-chain exposure:** Global `npm`/`npx` installation drags Node.js runtime memory overhead and exposes local developer repositories to unpinned package-registry supply-chain risks.
* **Unverified kernel sandboxing & unauthenticated preference syncing:** Safety hooks operate at the CLI layer rather than `Landlock`/`seccomp`/microVM confinement; pushing/pulling `taste.md` profiles lacks `TrustRank` taint protection against prompt-injection poisoning from untrusted repositories.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Storing inferred repository conventions as plain, human-editable Markdown (`taste.md`) makes coding preferences inspectable, versionable in Git, and portable across models without fine-tuning weights.
* Open-model-friendly harness ergonomics tuned for token efficiency.

### How Sharbh Outperforms or Uses It
* **Transparent, local-only `.srx/taste.md` extraction inside `srx-vcs`:** Replaces proprietary black-box `taste-1` with a clean-room, deterministic Rust extractor deriving concise coding-style rules directly from **accepted vs. rejected diff hunks**, `ChangeId` provenance, and local formatter/linter deltas — written transparently to **`.srx/taste.md`** with zero hidden cloud calls or misleading ML claims.
* **Prompt-injection protection on shared style files:** Assigns repo-supplied `.srx/taste.md` entries explicit `TrustRank` scores under Sharbh's **`TrustRank × ActionRisk`** memory non-amplification rule so untrusted cloned repos cannot smuggle privilege-escalating instructions inside style preferences.
* **Pure-Rust single-binary execution:** Runs entirely inside `srxd` (`<50 MB` idle RSS) and `srx-agent` (`<40 MB` idle) with native `MCP`, `ACP`, CoW worktrees, `srx-sandbox` confinement, and `Cedar` deny-wins policies — zero Node.js or global `npm`/`npx` distribution.
* **Native `srx-design` browser element picker:** Replaces proprietary Design Mode with a local `srx-design` element picker tied to local `.srx/taste.md` extraction. This workflow inspects DOM nodes locally with zero cloud calls.
* **Optional local LoRA path when real weight adaptation is wanted:** Developers who actually want continuous local model adaptation can promote sanitized, taint-scrubbed JSONL trajectories through Domain G (`Unsloth` / `Axolotl` / `TRL`) with signed adapter promotion rather than confusing prompt extraction with RL fine-tuning.

### Structural Weaknesses Sharbh Refuses to Inherit
* Opaque proprietary CLI extraction pipelines marketed as neuro-symbolic RL models.
* Global Node.js/`npx` distribution lacking `sigstore` attestations or OS kernel sandboxing.
* Injecting untrusted external style files directly into system prompts without `TrustRank` gating or diff-based human review.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 15, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
