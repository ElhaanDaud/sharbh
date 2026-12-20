# Wrath

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [anomalyco/wrath](https://github.com/anomalyco/wrath)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Rust** local plugin-hub triad (**`wrathd`** daemon on `127.0.0.1:8787`, **`wrath`** CLI, **`wrath-mcp`** MCP server)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Wrath** (`anomalyco/wrath`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/wrath` | SPDX `Apache-2.0` | stars `174` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Wrath (`anomalyco/wrath`, `Apache-2.0`) is an experimental **Rust** local plugin-automation hub aimed at smart-home control. Its clean **daemon + CLI + MCP triad** (`wrathd` + `wrath` + `wrath-mcp`) is the exact multi-binary layout Sharbh studies and hardens for software engineering.

* **Daemon + CLI + MCP triad:** Splits resident state coordination (`wrathd`), human scripting (`wrath` CLI), and LLM tool exposure (`wrath-mcp`) into three focused Rust binaries.
* **Local control server (`127.0.0.1:8787`):** Runs `wrathd` on the loopback interface serving the local control UI and plugin API with zero cloud relay required.
* **Everything-is-a-plugin design:** Isolates device drivers, protocols, and automations behind modular plugin boundaries (`Hue`, `Lutron Caseta`, `Insteon`, `Home Assistant`, weather, solar triggers).
* **Scoped agent auth (`WRATH_AGENT_TOKEN`):** Passes scoped bearer tokens to `wrath-mcp` so AI assistants invoke only authorized capabilities.
* **Human-approval hold gate:** Holds sensitive mutations (garage doors, locks, alarms, disarming security) for explicit manual human confirmation before execution.
* **Natural-language routines & scenes:** Lets agents query rooms, devices, and scenes while keeping destructive actions behind approval holds.
* **Apple Home bridge:** Exposes managed local plugins through a standard HomeKit-compatible local bridge.
* **Zero Python/Node sidecars:** Runs entirely in pure Rust without embedded JS runtimes or external database containers.
* **Clear architectural study value:** Validates compact Rust daemon topology and approval-gated MCP surfaces under permissive `Apache-2.0`.
* **Non-ADE domain scope:** Built-in home-automation plugins fall entirely outside Sharbh's 16 developer ADE tracks.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `wrath` CLI communicating with the local `wrathd` hub daemon. |
| TUI | Not shipped | Relies on CLI commands and the localhost web UI (`127.0.0.1:8787`). |
| Desktop GUI | Not shipped | Uses local browser UI served by `wrathd`. |
| IDE | MCP target | Exposes capabilities to coding/AI hosts via `wrath-mcp`. |
| Web | Localhost UI | Local control UI served on `127.0.0.1:8787`. |
| Mobile | Indirect (`Apple Home`) | Bridges devices to Apple Home rather than shipping a custom IDE app. |
| Tablet | Indirect (`Apple Home`) | Same HomeKit bridge path. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Agent token var:** `WRATH_AGENT_TOKEN` authenticates `wrath-mcp` against `wrathd` with scoped permissions.
* **Default loopback port:** Local control UI and API bind `127.0.0.1:8787`.
* **Sensitive-action policy:** Locks, alarms, and garage doors enter a mandatory human-confirmation hold instead of executing autonomously.

---

## Architecture

```mermaid
flowchart LR
    CLI["wrath CLI"] --> Daemon["wrathd Rust Daemon (127.0.0.1:8787)"]
    Agent["LLM Client"] --> MCP["wrath-mcp (WRATH_AGENT_TOKEN)"]
    MCP --> Gate["Human Approval Hold (Locks / Alarms)"]
    Gate --> Daemon
    Daemon --> Plugins["Device Plugins (Hue / Lutron / Insteon / HA)"]
```

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Holds `174` GitHub stars with active commits pushed `2026-12-20`.
* **Default local binding:** Serves control UI/API on `127.0.0.1:8787` using `3` core binaries (`wrathd`, `wrath`, `wrath-mcp`).
* **Measured ADE runtime benchmarks:** Experimental home-automation hub publishes no idle-RSS or multi-agent concurrency benchmarks (`unmeasured` developer-IDE load profile).

---

## Architectural Trade-offs, Security & User Pain Points

* **Home-automation domain mismatch:** Device drivers (`Hue`, `Lutron`, `Insteon`, `Apple Home`) add zero utility to a software-engineering ADE.
* **No sandboxed plugin runtime:** General plugin hubs lack capability-capped `WASI`/`wasmtime` fuel and memory limits or signed CAS FD execution.
* **Missing Z3-analyzable `Cedar` policies:** Simple bearer tokens and fixed hold lists lack formal Z3-verified authorization rules.
* **Single HTTP port vs. split Unix sockets:** Binding `127.0.0.1:8787` mixes human/UI/agent traffic compared to separate `SO_PEERCRED`-checked `client`, `worker`, and `admin` Unix sockets.
* **No blind oracle or lease broker:** Lacks `srx-oracle` isolation, `Landlock`/microVM sandboxing, and GPU/RAM lease scheduling needed by coding agents.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` pure-Rust proof of the **daemon + CLI + MCP triad** paired with `WRATH_AGENT_TOKEN` scoping and mandatory human-approval holds for sensitive actions.

### How Sharbh Outperforms or Uses It

* **Hardened ADE triad (`Supersede`):** Adapts the daemon + CLI + MCP pattern into Sharbh's `MIT` **Immutable Trusted Kernel**: `<50 MB` idle `srxd` with separate `client`/`worker`/`admin` Unix sockets (`SO_PEERCRED`/`LOCAL_PEERCRED`), crash-isolated `srx-pty` (`N-1 proto_minor` skew, `prepareHandover`), and lazy `srx-agent` + `srx-mcp` (`rmcp`, `50`–`100` token stubs).
* **Sandboxed plugins (`srx-wasm`):** Executes third-party extensions inside `wasmtime` (`srx-wit`, `fuel`/memory caps, offline `sigstore` verification, CAS FD launch) rather than unsandboxed native plugins.
* **Formal `Cedar` + `AgentPolicyGate`:** Replaces static hold lists with Z3-analyzable `Cedar` policies covering shell, VCS, network egress, and secret injection.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unsandboxed third-party native plugins loaded directly inside the control daemon.
* Single-socket ambient trust mixing unprivileged children with admin controls.
* Consumer IoT / home-automation domain sprawl inside an engineering ADE.

---

## Primary Sources

* [anomalyco/wrath GitHub repository](https://github.com/anomalyco/wrath)
* [Wrath LICENSE (Apache-2.0)](https://github.com/anomalyco/wrath/blob/main/LICENSE)
* [Model Context Protocol specification](https://modelcontextprotocol.io)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
