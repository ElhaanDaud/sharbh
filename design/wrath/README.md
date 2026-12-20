# Wrath

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [anomalyco/wrath](https://github.com/anomalyco/wrath)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** (`wrathd` daemon + CLI + `wrath-mcp`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Wrath** (`anomalyco/wrath`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/wrath` | SPDX `Apache-2.0` | stars `174` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Wrath (`anomalyco/wrath`, **`Apache-2.0`**) is a Rust-based local plugin automation hub originally aimed at local device/home-automation control. Its multi-binary topology is the specific architectural reference point Sharbh studies:

* **Daemon + CLI + MCP triad:** Separates a long-running local Rust daemon (**`wrathd`**), a thin human/script CLI, and a dedicated MCP adapter (**`wrath-mcp`**) exposing discovered plugin capabilities to LLM coding agents.
* **Plugin-based local extensibility:** Isolates domain adapters behind plugin interfaces while keeping one central local daemon coordinating state and requests over local IPC.

---

## Architectural Trade-offs & Limitations

* **Stack & runtime profile:** Pure **Rust** multi-binary layout (`wrathd` + CLI + `wrath-mcp`).
* **Licensing & supply-chain posture:** Permissive **`Apache-2.0`**, allowing clean architectural study under Sharbh's rules (no need to pull home-automation crates into the ADE).
* **Domain mismatch:** Its built-in home-automation domain plugins fall completely outside software-engineering ADE workflows.
* **Missing ADE security & isolation primitives:** A general local hub layout alone lacks Sharbh's required Immutable Trusted Kernel guarantees — Z3-analyzable `Cedar` authorization, OS-level `Landlock`/microVM sandboxing, capability-capped `wasmtime 48.0.x` LTS plugins, `sigstore` offline bundle verification + CAS FD execution, blind `srx-oracle` separation, and Resource Lease Broker budgeting.
* **Verdict rationale:** Study local Rust plugin-hub + MCP daemon layout (home-automation domain excluded).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Demonstrates a clean, lightweight pure-Rust split between a resident local daemon (`wrathd`), a scriptable CLI, and a dedicated MCP surface (`wrath-mcp`) — avoiding monolithic embedded-script runtimes or Node/Python sidecars.

### How Sharbh Outperforms or Uses It
* **First-party pure-Rust architecture inside Sharbh:** Adapts the daemon + CLI + MCP hub lesson into Sharbh's hardened **Immutable Trusted Kernel + Open Swappable Extension Planes** topology:
  * Resident `<50 MB` idle `srxd` with separate authenticated `client` / `worker` / `admin` Unix sockets (`SO_PEERCRED` / `LOCAL_PEERCRED` + capability tokens).
  * Separate crash-isolated `srx-pty` surviving daemon restarts (`N-1 proto_minor` skew, `prepareHandover`).
  * Dedicated lazy `srx-agent` exposing `srx-mcp` (`rmcp` `3.15.x`) with progressive schema disclosure (`~50–100` token stubs) and single-hop `AgentPolicyGate` (`Cedar`).
  * Sandboxed plugins inside `srx-wasm` (`wasmtime 48.0.x` LTS, `srx-wit`, `fuel`/memory caps, signed CAS FD execution) instead of unsandboxed native plugins.
* **Home-automation domain excluded:** Omits unrelated device/home-automation integrations to keep Sharbh focused strictly on the 16 developer ADE tracks.

### Structural Weaknesses Sharbh Refuses to Inherit
* **No unsandboxed arbitrary plugins inside the control daemon:** All third-party plugin code runs out-of-process inside capability-limited `srx-wasm` or `srx-sandbox` boundaries.
* **No domain sprawl into home-automation:** Excludes unrelated consumer IoT surfaces.
* **No single-socket ambient trust:** Separates `client`, `worker`, and `admin` sockets so unprivileged children cannot invoke daemon admin controls.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 16B, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
