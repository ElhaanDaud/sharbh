# OpenKodo (`OpenKodo/openkodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Access & License:** Desktop client **MIT**; hosted API/license gateway **Commercial** (`api.openkodo.dev`)
* **Language / Stack:** Forked desktop agent IDE (worktree editor, terminal mux, diff views, chat/CLI) paired with a commercial OpenAI/Anthropic-compatible subscription gateway (`https://api.openkodo.dev/v1`, `ok_live_...` keys) and editor-ecosystem quota plugins
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenKodo** (`OpenKodo/openkodo`, `openkodo.ai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OpenKodo/openkodo` | SPDX `MIT` | release `v0.1.3-openkodo` | stars `32` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Unified Worktree-IDE Client
* Bundles parallel AI coding agents executing inside isolated Git worktrees alongside a code editor, integrated terminal multiplexer, live diff views, and chat/CLI panes in a single desktop shell.
* Simplifies multi-model onboarding by routing client authentication through one subscription token (`ok_live_...`) rather than requiring users to configure separate API keys per model vendor.

### Hosted Multi-Model License Gateway
* Terminates OpenAI- and Anthropic-compatible requests at `https://api.openkodo.dev/v1`, enforcing subscription plan tiers (*Go*, *Pro*) with rolling fixed-window quotas (5-hour, 7-day, and monthly limits).
* Exposes companion plugin hooks so external editors and CLIs can display live plan status, quota consumption, and dynamic model catalogs.

---

## Architectural Trade-offs & Limitations

* **Commercial gateway coupling:** Although the desktop shell carries an MIT license, its default model routing, billing, quota telemetry, and dynamic catalog depend on the proprietary `api.openkodo.dev` service.
* **Forked desktop runtime weight:** Inherits the memory, native-addon fragility, and IPC overhead of forked web/Electron agent IDEs rather than a unified pure-Rust editor/daemon architecture.
* **Single-point cloud egress:** Routing all prompts and repository context through a centralized commercial proxy conflicts with `Airgap-Local` privacy guarantees and offline solo operation.
* **No local deterministic verification or OS isolation:** Focuses on IDE layout and subscription aggregation rather than `Cedar` capability policies, `Landlock`/microVM sandboxing, blind holdout oracles, or sequential merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines parallel Git-worktree agent lanes, code editing, terminal multiplexing, and live diff inspection in one unified layout.
* Abstracts multi-provider model switching behind a single OpenAI/Anthropic-compatible catalog and quota HUD.

### How Sharbh Outperforms or Uses It
* **Local-first unified worktree ADE in pure Rust:** Delivers the combined editor (`ropey` + Tree-sitter in-process), terminal mux (`srx-pty`), parallel CoW worktrees (`srx-vcs`), and live diff/Refinery views inside one native binary pair (`srxd <50 MB` idle RSS) with zero forked desktop shell overhead.
* **Direct local and BYOK routing with zero commercial gateway lock-in:** Runs local weights inside lazily spawned `srx-llm` (`mistral.rs` / `Candle` / `llama-server` / `mlx-lm`) and routes optional remote providers through a host credential-injecting egress proxy pinned to explicit `(scheme, host, path_prefix)` allowlists — supporting `Airgap-Local` operation offline.
* **Built-in quota and spend circuit breakers:** Tracks token budgets, rolling spend windows, and provider health inside `srxd`'s 5 persistent SQLite circuit breakers and `srx diag top` rather than remote subscription windows.
* **Fail-closed orchestration:** Adds Task DAG IR scheduling, single-lease claiming (`UNIQUE WHERE released_at IS NULL`), `srx-oracle` blind holdouts, and `Cedar` policy enforcement across every worktree agent.

### Structural Weaknesses Sharbh Refuses to Inherit
* Mandatory commercial API gateway (`api.openkodo.dev`) and proprietary `ok_live_...` key management inside a supposedly open ADE.
* Forked Electron/web-shell memory footprint and split IPC between editor, terminal, and agent host.
* Sending proprietary source code through a third-party aggregation proxy when local models or direct BYOK endpoints suffice.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
