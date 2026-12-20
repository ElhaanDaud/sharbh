# `senpi` (`code-yeongyu/senpi`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [code-yeongyu/senpi](https://github.com/code-yeongyu/senpi)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript / **Bun** (fork of `badlogic/pi-mono`, powering the `OmO` / `omo` v5.x CLI ecosystem)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`senpi`** (`code-yeongyu/senpi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `code-yeongyu/senpi` | SPDX `MIT` | release `v2026.12.20-3` | stars `543` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

### Standalone Extension-Friendly Runtime for `OmO`
* Forks `badlogic/pi-mono` into an extension-friendly TypeScript/Bun execution runtime powering `oh-my-openagent` (`OmO` / `omo` v5.x CLI) workflows.
* Retains `pi-mono`'s lightweight loop, extensible hook/package model, and multi-provider wire normalization while tailoring runtime primitives for `OmO`'s multi-agent role presets and skill conventions.

---

## Architectural Trade-offs & Limitations

* **TypeScript / Bun runtime requirement:** Cannot be linked into a pure-Rust Cargo workspace; running it adds a Bun process alongside any native Rust ADE daemon.
* **Fork divergence from upstream `pi`:** Tracking a `pi-mono` fork introduces separate update cadence, extension compatibility drift, and auditing overhead compared to a single unified Rust runtime.
* **No first-party OS kernel sandbox or immutable policy plane:** Relies on host/external confinement rather than `Landlock`/`seccomp`/microVM enforcement and Z3-analyzable `Cedar` policies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Serves as the MIT-licensed runtime substrate powering `OmO` (`omo` v5.x CLI) workflows and TypeScript/Bun agent extensions.
* Preserves lightweight session-loop ergonomics and provider abstraction inherited from `pi-mono`.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Users invested in `OmO` v5.x workflows can attach `senpi` / `omo` externally across stdio **ACP**/CLI boundaries behind `srx-sandbox`, `AgentPolicyGate`, and the host credential-injecting egress proxy — never embedded inside Sharbh's `MIT` Rust core.
* **Native pure-Rust replacement for `OmO` workflows:** Sharbh executes its own `srx-agent` (`<40 MB` idle RSS, zero Bun/TS) combining `Kibitzer`-style read-only sidecar memory warnings (OmO clean-room), Task DAG IR waves, `<1k`-token minimal mode, branchable session trees, and `srx-oracle` blind holdout verification.
* **Unified `Cedar` and sandbox enforcement:** Even when `senpi` runs as an external `Interop` child, `srx-sandbox` enforces Tier 1/2 OS confinement and `egress_tier` boundaries so external Bun extensions cannot read host credentials or escape the assigned worktree.

### Structural Weaknesses Sharbh Refuses to Inherit
* Embedding a forked TypeScript/Bun runtime inside Sharbh's pure-Rust daemon or worker graph.
* Allowing external JS/TS extension hooks to bypass immutable `Cedar` policies, egress proxies, or `srx-oracle` isolation.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Sections 4, 7, 18.1, 19)
* [Pi Dossier](../pi/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
