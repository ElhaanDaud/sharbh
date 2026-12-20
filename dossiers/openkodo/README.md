# OpenKodo (`OpenKodo/openkodo`)

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [OpenKodo/openkodo](https://github.com/OpenKodo/openkodo)
* **Access & License:** Desktop client **MIT**; hosted API/subscription gateway **Commercial** (`api.openkodo.dev`, `openkodo.ai`)
* **Language / Stack:** Forked desktop agent IDE (worktree editor, terminal mux, diff view, chat/CLI) paired with OpenAI/Anthropic-compatible commercial gateway (`https://api.openkodo.dev/v1`, `ok_live_...` keys) and companion editor plugins
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenKodo** (`OpenKodo/openkodo`, `openkodo.ai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `OpenKodo/openkodo` | SPDX `MIT` | release `v0.1.3-openkodo` | stars `32` | pushed `2026-12-15` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

OpenKodo (`v0.1.3-openkodo`) is a beta `MIT`-licensed desktop agent IDE forked from open-source agent-client architecture and paired with a commercial subscription gateway (`api.openkodo.dev`). It bundles parallel `Git` worktrees, editing, terminals, and multi-model quota management behind one SSO-provisioned key.

* **Unified worktree IDE layout:** Combines parallel coding agents running in isolated `Git` worktrees alongside a code editor, diff viewer, terminal mux, and chat/raw CLI panes.
* **Single subscription key (`ok_live_...`):** Replaces juggling separate vendor API keys by authenticating through one OpenKodo key or subscription plan (*Go*, *Pro*).
* **Browser-based `SSO` onboarding:** Provisions client credentials securely via browser SSO instead of hand-editing CLI config files.
* **OpenAI/Anthropic-compatible gateway:** Routes traffic through `https://api.openkodo.dev/v1` serving a curated catalog of frontier and open models (`DeepSeek`, `Claude`, `GLM`).
* **Rolling quota enforcement:** Tracks subscription usage across 5-hour, 7-day, and monthly fixed windows enforced server-side.
* **Companion plugin ecosystem:** Ships helper integrations (such as `openkodo` npm package / `OpenKodo-magpie-plugin`) bridging external tools into the same gateway and quota HUD.
* **Forked OSS desktop base:** Builds upon existing open-source agent IDE client shells (`MIT`) rather than writing a fresh native Rust engine.
* **Dynamic model catalog:** Pulls available model rosters dynamically from the commercial gateway without rebuilding client apps.
* **Early beta maturity:** Small community footprint (`32` GitHub stars, `v0.1.3-openkodo`) compared to mature desktop ADEs.
* **Client/gateway split:** Open-source desktop shell carries `MIT` terms, while billing, model routing, and quota control remain proprietary SaaS.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Gateway compatible with external CLIs via `https://api.openkodo.dev/v1` and `ok_live_...` keys. |
| TUI | None | Desktop GUI shell with raw CLI panes embedded inside tabs. |
| Desktop GUI | Full | Primary forked desktop agent IDE (`v0.1.3-openkodo`) with editor, diffs, terminals, and worktrees. |
| IDE | Full | Integrated worktree editor, diff viewer, and companion editor plugins. |
| Web | Partial | Hosted billing, SSO onboarding, and quota dashboard at `openkodo.ai`. |
| Mobile | None | No native mobile app. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Gateway endpoint override:** Compatible OpenAI/Anthropic clients target `https://api.openkodo.dev/v1` with `ok_live_...` bearer keys.
* **Quota windows:** Plan tiers meter rolling 5-hour, 7-day, and monthly usage windows returned to companion HUD plugins.
* **Plugin packages:** Companion JS/npm bridges (`openkodo` package / `magpie` plugin) expose OpenKodo routing inside third-party agent CLIs.
* **License boundary:** Only the forked client repository carries `MIT`; backend gateway code and model routing rules stay closed-source commercial SaaS.

---

## Architecture

```mermaid
flowchart LR
  Dev["Developer Desktop"] --> IDE["OpenKodo Desktop Client (Forked OSS IDE, MIT)"]
  IDE --> WT["Parallel Git Worktrees + Editor + Diff + Terminal"]
  IDE --> SSO["Browser SSO Onboarding (ok_live_...)"]
  IDE --> GW["Commercial Gateway (api.openkodo.dev/v1)"]
  GW --> Quota["Rolling Quotas (5h / 7d / Monthly)"]
  GW --> Models["DeepSeek / Claude / GLM Catalog"]
```

* Funnelling an `MIT` desktop shell through a single proprietary subscription proxy trades offline privacy and independence for turnkey onboarding.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `32` GitHub stars, release `v0.1.3-openkodo`, pushed `2026-12-15`, license `MIT` (desktop client only).
* **Adoption stage:** Early beta (`0.1.x`) with a small public community relative to established open-source ADEs.
* **Benchmark note:** Sharbh contains no measured idle-RSS, latency, or gateway throughput benchmark run against OpenKodo `v0.1.3-openkodo`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Commercial gateway lock-in:** Default routing, billing, quota telemetry, and dynamic model catalogs depend entirely on proprietary `api.openkodo.dev`.
* **Cloud egress privacy conflict:** Sending all prompts and repository diffs through a centralized commercial proxy violates `Airgap-Local` privacy and offline solo workflows.
* **Forked desktop shell weight:** Inherits Electron/web-shell memory overhead, native-addon fragility, and split IPC rather than a unified pure-Rust daemon/editor.
* **No OS sandboxing or policy kernel:** Lacks `Cedar` capability enforcement, `Landlock`/microVM isolation, blind holdout oracles (`srx-oracle`), or sequential merge queues.
* **Third-party proxy supply-chain risk:** Consolidating multiple vendors under one small third-party gateway concentrates credential and availability risk.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Combines parallel `Git` worktrees, editing, terminals, and live diff inspection in one clean desktop layout.
* Reduces multi-vendor key friction via browser SSO onboarding and unified quota windows.
* Compatible OpenAI/Anthropic gateway works across both its client and external CLIs.

### How Sharbh Outperforms or Uses It
* **Local-first pure-Rust ADE:** Ships unified editing (`ropey` + `Tree-sitter` in-process), terminal mux (`srx-pty`), parallel CoW worktrees (`srx-vcs`), and live diff/Refinery views inside one native binary pair (`srxd <50 MB` idle RSS) with zero forked web shell.
* **Direct local and BYOK routing:** Runs local weights inside `srx-llm` (`mistral.rs`, `Candle`, `llama-server`, `mlx-lm`) and routes optional cloud keys via a host credential-injecting egress proxy pinned to explicit `(scheme, host, path_prefix)` allowlists—keeping `Airgap-Local` 100% offline.
* **Local quota circuit breakers:** Tracks token spend, rolling budgets, and provider health inside `srxd`'s 5 persistent SQLite circuit breakers and `srx diag top` with zero remote proxy.
* **Fail-closed orchestration:** Adds Task DAG IR scheduling, single-lease claiming, `srx-oracle` blind holdouts, and `Cedar` policies across every worktree agent.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory commercial proxy gateway (`api.openkodo.dev`) or proprietary `ok_live_...` keys inside an open ADE.
* No forked Electron/web-shell memory bloat or split IPC.
* No routing private source code through third-party commercial aggregation proxies when local models or direct BYOK suffice.

---

## Primary Sources

* [OpenKodo/openkodo GitHub repository](https://github.com/OpenKodo/openkodo)
* [OpenKodo official site](https://openkodo.ai/)
* [OpenKodo/openkodo releases (v0.1.3-openkodo)](https://github.com/OpenKodo/openkodo/releases)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 2, 18.1, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
