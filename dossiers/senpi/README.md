# `senpi` (`code-yeongyu/senpi`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [code-yeongyu/senpi](https://github.com/code-yeongyu/senpi)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript and **Bun** runtime (`bun.lock`, fork of `badlogic/pi-mono`, powering `oh-my-openagent` / `OmO` v5.x CLI via `@code-yeongyu/omo-senpi`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`senpi`** (`code-yeongyu/senpi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `code-yeongyu/senpi` | SPDX `MIT` | release `v2026.12.20-3` | stars `543` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`senpi` (`v2026.12.20-3`) is YeonGyu Kim's extension-first TypeScript/Bun fork of `badlogic/pi-mono`, acting as the execution substrate for `oh-my-openagent` (`OmO` / `omo` v5.x) multi-agent workflows.

* **Batteries-included `pi-mono` fork:** Keeps `pi-mono`'s lightweight agent loop and multi-provider normalization while adding built-in intent gates, model-family prompt presets, and runtime lifecycle tooling.
* **Native `OmO` v5.x host:** Powers `oh-my-openagent` starting in v5.0 (packaged as `@code-yeongyu/omo-senpi`), replacing earlier OpenCode-plugin wiring with a standalone runtime.
* **Autonomous `ultrawork` / `ulw` loops:** Drives `OmO`'s single-keyword autonomous plan, implement, and verify cycles across codebases.
* **Parallel `mass ulw` graph mode:** Spawns dependency-graph waves of parallel sub-agents managed through `senpi` extension hooks.
* **Intent-based model routing:** Supports abstract profiles (such as `capable` or `deep work`) with automatic fallback chains across Claude, GPT, Gemini, Kimi, and GLM providers.
* **Resident sidecar patterns (`Kibitzer`):** Hosts read-only sidecar memory agents that warn primary agents before repeating known mistakes.
* **Bun-first toolchain:** Uses `Bun` for fast startup, package execution (`bun add -g`), and lockfile resolution (`bun.lock`).

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Headless and interactive CLI execution (`omo` / `senpi`) built for TypeScript and Bun. |
| TUI | Full | Inherits lightweight terminal session UX from `pi-mono` tailored for `OmO` role presets. |
| Desktop GUI | None | Terminal-only runtime; no standalone native desktop GUI. |
| IDE | Partial | Integrates indirectly through terminal panes, hooks, and ACP/CLI wrappers rather than a native IDE plugin. |
| Web | None | No hosted or bundled browser IDE workspace. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runtime package bridge:** `@code-yeongyu/omo-senpi` links `OmO` v5.x orchestration presets directly onto the `senpi` runtime substrate.
* **Workflow trigger keywords:** `ultrawork` (`ulw`) activates single-agent autonomous verification loops; `mass ulw` fans out parallel dependency graphs.
* **Global install path:** Documentation favors `bun add -g` over slower `npm` installs for `senpi` and companion `omo` CLI binaries.
* **Fork divergence note:** Tracks its own rapid release cadence (`v2026.12.20-3`), diverging from minimal upstream `badlogic/pi-mono` extension APIs.

---

## Architecture

```mermaid
flowchart LR
  User["Developer / OmO v5.x User"] --> Gate["srx-sandbox + AgentPolicyGate (Cedar)"]
  Gate --> Bridge["External stdio ACP / CLI Boundary"]
  Bridge --> Senpi["senpi Runtime (Bun / TypeScript / pi-mono fork)"]
  Senpi --> OmO["OmO Presets (ulw / mass ulw / Kibitzer Sidecar)"]
  Senpi --> Proxy["Host Egress Proxy (egress_tier Enforcement)"]
```

* Keeping `senpi` strictly behind `srx-sandbox` and `AgentPolicyGate` lets `OmO` v5.x users keep existing workflows without bringing Bun or TypeScript into `srxd`.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `543` GitHub stars, release `v2026.12.20-3`, pushed `2026-12-20`, SPDX license `MIT` (`code-yeongyu/senpi`).
* **Release velocity:** Rapid date-versioned releases (`v2026.12.20-3`) reflect active fork iteration coupled closely to `OmO` v5.x.
* **Benchmark note:** Sharbh contains no measured idle-RSS or task-latency comparison between `senpi` (Bun/TS) and native pure-Rust `srx-agent`.

---

## Architectural Trade-offs, Security & User Pain Points

* **TypeScript and Bun overhead:** Requires a separate Bun process and GC heap alongside any native Rust ADE daemon; cannot link inside Cargo.
* **Fork drift risk:** Diverging from upstream `badlogic/pi-mono` doubles maintenance tracking and creates extension compatibility breaks across versions.
* **No native OS sandbox:** Lacks built-in `Landlock`, `seccomp`, or microVM isolation; host filesystem and network limits must come from external wrappers.
* **Extension hook trust gap:** Arbitrary TypeScript extensions run inside the agent process with full access to environment variables unless confined externally.
* **No formal holdout oracle:** Autonomous `ulw` loops verify against workspace tests without native `srx-oracle` blind holdout separation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Permissive `MIT` runtime substrate powering `OmO` v5.x (`ultrawork`, `mass ulw`, model fallback profiles, `Kibitzer` sidecar) with rapid iteration.
* Fast `Bun` ergonomics and clean extension hooks inherited from `pi-mono`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop`:** `OmO` v5.x users attach `senpi`/`omo` externally over `stdio` `ACP` or CLI inside `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy.
* **Native pure-Rust replacement:** `srx-agent` (`<40 MB` idle RSS, zero Bun/TS) implements clean-room `Kibitzer`-style read-only sidecar warnings, Task DAG IR waves, `<1k`-token minimal mode, branchable session trees, and `srx-oracle` blind holdouts natively under `MIT`.
* **Enforced egress and `Cedar` bounds:** External `senpi` processes cannot read host API keys or escape assigned worktree boundaries.

### Structural Weaknesses Sharbh Refuses to Inherit
* No forked TypeScript or Bun runtime linked or embedded inside `srxd` or worker crates.
* No third-party JS/TS extension hooks allowed to bypass immutable `Cedar` policies, egress proxies, or `srx-oracle` isolation.
* No rapid fork divergence separating runtime core upgrades from extension contracts.

---

## Primary Sources

* [code-yeongyu/senpi GitHub repository](https://github.com/code-yeongyu/senpi)
* [oh-my-openagent documentation](https://ohmyopenagent.com/)
* [Upstream Pi dossier](../pi/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 7, 18.1, 19)
* [Pi Dossier](../pi/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
