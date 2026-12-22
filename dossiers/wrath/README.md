# Wrath

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [anomalyco/wrath](https://github.com/anomalyco/wrath)
* **Access & License:** Open-source, **`Apache-2.0`**
* **Language / Stack:** **Rust** local plugin-hub triad (**`wrathd`** daemon on `127.0.0.1:8787`, **`wrath`** CLI, **`wrath-mcp`** MCP server)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Wrath** (`anomalyco/wrath`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/wrath` | SPDX `Apache-2.0` | stars `177` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `wrath` CLI communicates with the local `wrathd` hub daemon. |
| **TUI** | None | Uses CLI commands and the localhost web UI (`127.0.0.1:8787`). |
| **Desktop GUI** | None | Uses the local browser UI served by `wrathd`. |
| **IDE** | Partial | Exposes capabilities to coding/AI hosts via `wrath-mcp`. |
| **Web** | Partial | Local control UI served on loopback `127.0.0.1:8787`. |
| **Mobile** | Partial | Bridges devices to Apple Home rather than shipping a custom mobile app. |
| **Tablet** | Partial | Same Apple HomeKit bridge path. |
| **TV** | None | No TV interface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent token var (`WRATH_AGENT_TOKEN`):** Authenticates `wrath-mcp` against `wrathd` with scoped permissions.
* **Default loopback port:** Local control UI and HTTP API bind `127.0.0.1:8787`.
* **Sensitive-action hold gate:** Locks, alarms, and garage doors enter a manual human-confirmation hold before execution.
* **Plugin ecosystem:** Ships home-automation device plugins (`Hue`, `Lutron Caseta`, `Insteon`, `Home Assistant`, weather, solar triggers).

---

## Core Concepts & Technical Mechanisms

Wrath (`anomalyco/wrath`, `Apache-2.0`) is an experimental **Rust** local plugin-automation hub for smart-home control. Its clean **daemon + CLI + MCP triad** (`wrathd` + `wrath` + `wrath-mcp`) models the multi-binary layout that Sharbh hardens for software engineering.

* **Daemon + CLI + MCP triad:** Splits resident state (`wrathd`), human scripting (`wrath` CLI), and LLM tool exposure (`wrath-mcp`) into three Rust binaries.
* **Local control server (`127.0.0.1:8787`):** Serves the local UI and plugin API over loopback with zero cloud relay required.
* **Modular plugin boundary:** Isolates device drivers and automations (`Hue`, `Lutron Caseta`, `Insteon`, `Home Assistant`, weather, solar triggers).
* **Scoped agent auth (`WRATH_AGENT_TOKEN`):** Restricts `wrath-mcp` callers with scoped bearer tokens instead of unrestricted local admin access.
* **Human-approval hold gate:** Pauses sensitive mutations (`locks`, `alarms`, `garage doors`) for explicit human confirmation.
* **Natural-language routines:** Lets agents query rooms, devices, and scenes while keeping destructive actions behind holds.
* **Apple Home bridge:** Exposes managed local plugins through a `HomeKit`-compatible local bridge.
* **Zero Python or Node sidecars:** Runs purely in Rust without embedded `JS` runtimes or external database containers.
* **Reference triad topology:** Validates compact `daemon` + `CLI` + `MCP` packaging under permissive `Apache-2.0`.
* **Out-of-scope domain:** Home-automation drivers fall outside Sharbh's `16` developer ADE tracks.

```mermaid
flowchart LR
    CLI["wrath CLI"] --> Daemon["wrathd Rust Daemon (127.0.0.1:8787)"]
    Agent["LLM Client"] --> MCP["wrath-mcp (WRATH_AGENT_TOKEN)"]
    MCP --> Gate["Human Approval Hold (Locks / Alarms)"]
    Gate --> Daemon
    Daemon --> Plugins["Device Plugins (Hue / Lutron / Insteon / HA)"]
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Triad bootstrap (`anomalyco/wrath`)** | Shipped `wrathd`, `wrath`, and `wrath-mcp` in pure Rust (`Apache-2.0`). | Proved lightweight local daemon + CLI + MCP binary separation. |
| **Approval hold & token scoping** | Added `WRATH_AGENT_TOKEN` and hold gates for locks, alarms, and garage doors. | Demonstrated practical human-in-the-loop pause points for MCP actions. |
| **Active 2026 commits** | Repository reached `174` stars with commits pushed `2026-12-20`; no formal semver tag recorded. | Remains experimental smart-home software (`Unmeasured` release tags). |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Env / Port | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `WRATH_AGENT_TOKEN` | `wrath-mcp` env | Scoped bearer token authenticating MCP tool calls against `wrathd`. |
| `127.0.0.1:8787` | `wrathd` bind | Default loopback address serving control UI and plugin API. |
| Approval hold rules | Daemon policy | Pauses sensitive device actions pending manual human approval. |
| **Full config schema** | Daemon / plugins | Exact TOML/YAML plugin manifest fields remain `Undisclosed` in this snapshot. |

---

## Developer Workflow Analysis

1. **Start local daemon:** Operator launches `wrathd` bound to loopback `127.0.0.1:8787` with configured device plugins.
2. **Script via CLI:** User inspects or toggles local devices and scenes through the `wrath` CLI.
3. **Connect MCP host:** Operator sets `WRATH_AGENT_TOKEN` and attaches `wrath-mcp` to an AI client.
4. **Approve sensitive actions:** Requests targeting locks, alarms, or garage doors pause in the hold queue until a human confirms.
5. **Bridge local ecosystems:** HomeKit clients consume exposed devices without mandatory cloud relays.

---

## Empirical Metrics and Benchmarks

* **Adoption baseline:** Holds `174` GitHub stars with commits pushed `2026-12-20`.
* **Binary topology:** Splits runtime across `3` core binaries (`wrathd`, `wrath`, `wrath-mcp`) on loopback `127.0.0.1:8787`.
* **Idle RSS & concurrency:** No idle-RSS or multi-agent concurrency benchmarks are published (`Unmeasured`).
* **Formal verification / CVE counts:** No Z3 policy metrics or CVE advisories are recorded (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed native plugins:** Third-party plugins lack capability-capped `WASI`/`wasmtime` fuel limits or signed CAS FD execution.
* **Single HTTP port exposure:** Binding `127.0.0.1:8787` mixes UI, human, and agent traffic instead of split `SO_PEERCRED` Unix sockets.
* **No formal `Cedar` policy engine:** Static bearer tokens and fixed hold lists lack Z3-analyzable authorization rules.
* **Domain mismatch:** Smart-home drivers (`Hue`, `Lutron`, `Insteon`, `Apple Home`) add zero value to code editing or CI workflows.
* **Missing ADE isolation:** Omits `srx-oracle` blind holdouts, `Landlock`/microVM sandboxing, and GPU/RAM lease scheduling.

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Clean `Apache-2.0` pure-Rust triad (`wrathd`/`wrath`/`wrath-mcp`); `WRATH_AGENT_TOKEN` scoping; explicit human-approval holds; zero cloud relay. |
| **Weaknesses** | Experimental smart-home scope (`174` stars); single loopback HTTP port; unsandboxed native plugins; static hold lists without `Cedar`. |
| **Opportunities** | Triad binary layouts and approval-gated MCP surfaces apply cleanly to local-first developer daemons. |
| **Threats** | Purpose-built ADE daemons (`srxd`) deliver stronger `SO_PEERCRED` socket separation, `wasmtime` sandboxes, and formal policy verification. |

### Strategic Takeaways

* Adopt the clean 3-binary separation pattern while upgrading auth to split Unix sockets and Z3-analyzable `Cedar` rules.
* Do not import IoT/home-automation plugin dependencies into Sharbh.

---

## Competitive Positioning and TCO

| Option | License & Domain | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Wrath (`anomalyco/wrath`)** | `Apache-2.0` smart-home hub | Pure-Rust triad; `Unmeasured` RSS; local-only loopback operation | Zero license fee; experimental non-ADE scope |
| **Sharbh (`srxd` + `srx` + `srx-mcp`)** | Pure-Rust **`MIT`** ADE triad | `<50 MB` idle `srxd` target; full offline `Airgap-Local` support | Zero license fee; formal `Cedar` + `wasmtime` extensions |
| **Generic home-automation bridges** | Mixed OSS/proprietary ecosystems | Often Python/Node containers (`Unmeasured` RSS) | Higher container and ops maintenance cost |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **ADE daemon architect** | Study compact pure-Rust daemon + CLI + MCP layouts with approval holds. | Zero switching friction: apply the pattern directly inside `srxd`, `srx`, and `srx-mcp`. |
| **Local-first hobbyist** | Control home devices over loopback without vendor cloud relays. | Out of scope for Sharbh; keep Wrath for smart-home tasks. |
| **Security engineer** | Enforce capability-bounded plugins and split admin/worker IPC channels. | Moderate design gap in Wrath requires replacing HTTP bearer tokens with `SO_PEERCRED` + `Cedar`. |

---

## STRIDE Threat Model

| Threat | Mechanism in Wrath | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Local processes reaching `127.0.0.1:8787` can probe bearer auth paths. | Split `client`, `worker`, and `admin` Unix sockets with `SO_PEERCRED`. |
| **Tampering** | Native plugins loaded inside `wrathd` share daemon memory space. | Run plugins inside `wasmtime` (`srx-wasm`) with fuel and memory caps. |
| **Repudiation** | Hold approvals lack immutable `ChangeId` cryptographic receipts. | Sign approvals and mutations inside `srxd` provenance logs. |
| **Information Disclosure** | `WRATH_AGENT_TOKEN` in child env risks leaking across sibling tools. | Scope tokens in-process and drop secrets from child subprocess envs. |
| **Denial of Service** | Uncapped plugin calls can block the single loopback control daemon. | Enforce `wasmtime` fuel caps and crash-isolated `srx-pty` workers. |
| **Elevation of Privilege** | Compromised native plugin gains full `wrathd` OS permissions. | Execute signed CAS FD extensions behind `Cedar` + `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Native plugin crashes control daemon** | High | Medium | Daemon exit | Isolate third-party plugins in `srx-wasm` (`wasmtime`) sandboxes. |
| **Loopback port collision on `8787`** | Low | Medium | Bind error | Use per-user Unix domain sockets inside `srxd`. |
| **Static hold list misses new risky tool** | High | Medium | Policy audit | Require Z3-analyzable `Cedar` default-deny rules for every tool. |
| **Scope drift into IoT plugin maintenance** | Low | High | Architecture review | Restrict Sharbh crates strictly to software-engineering ADE tracks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Local-first smart-home tinkerers and Rust daemon architects studying compact `daemon + CLI + MCP` separation patterns. |
| **Positioning & Messaging** | Positions `Wrath` (`177` stars, no semver tag) as an experimental `Apache-2.0` pure-Rust smart-home hub (`wrathd` + `wrath` + `wrath-mcp`) with zero cloud relay and human-approval holds. |
| **Distribution & Acquisition Channels** | Distributes directly from source via `anomalyco/wrath` on GitHub, connecting Apple HomeKit bridges and local `127.0.0.1:8787` web/HTTP endpoints. |
| **Pricing, Packaging & Monetization** | Ships free open-source Rust code under `Apache-2.0` (`$0` license cost) with zero cloud SaaS backend or commercial tier (`Undisclosed` commercialization plan). |
| **Sales Motion & Adoption Loop** | Attracts local-first builders via three-binary Rust clarity (`wrathd`, `wrath`, `wrath-mcp`), `WRATH_AGENT_TOKEN` scoping, and manual holds on locks, alarms, and garage doors. |
| **Ecosystem, Partnerships & Moats** | Integrates smart-home ecosystems (`Hue`, `Lutron Caseta`, `Insteon`, `Home Assistant`, Apple Home) and standard `MCP` clients with zero Python or Node sidecars. |
| **Retention, Expansion & Risks** | Risks include experimental IoT-only domain scope, single `127.0.0.1:8787` HTTP port mixing UI/human/agent traffic, unsandboxed native plugins inside `wrathd`, and static hold lists without `Cedar`. |

### Sharbh Counter-GTM Playbook

* Win Rust systems builders drawn to Wrath's `wrathd`/`wrath`/`wrath-mcp` triad and `WRATH_AGENT_TOKEN` pause gates who need an engineering ADE rather than smart-home device drivers.
* Adopt the three-binary layout inside Sharbh's `MIT` Immutable Trusted Kernel (`<50 MB` `srxd`, `srx` CLI, lazy `srx-mcp` with `rmcp` `50`–`100` token stubs, `FF-DAEMON-001`, `ADR-0001`, `ADR-0002`). Sandbox plugins in `srx-wasm` (`wasmtime` + `srx-wit` + offline `sigstore`, `ADR-0004`, `ADR-0006`).
* Replace ambient `127.0.0.1:8787` trust and static hold lists with partitioned `client`/`worker`/`admin` `SO_PEERCRED` Unix sockets, Z3-analyzable `Cedar` `AgentPolicyGate`, and `srx-sandbox` (`ADR-0005`, `ADR-0007`, `ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean `Apache-2.0` pure-Rust proof of the **daemon + CLI + MCP triad** paired with `WRATH_AGENT_TOKEN` scoping and manual human-approval holds for sensitive actions.

### How Sharbh Outperforms or Uses It

* **Hardened ADE triad (`Supersede`):** Adapts the daemon + CLI + MCP pattern into Sharbh's `MIT` **Immutable Trusted Kernel**: `<50 MB` idle `srxd` with separate `client`/`worker`/`admin` Unix sockets (`SO_PEERCRED`/`LOCAL_PEERCRED`), crash-isolated `srx-pty` (`N-1 proto_minor` skew, `prepareHandover`), and lazy `srx-agent` + `srx-mcp` (`rmcp`, `50`–`100` token stubs) (`ADR-0001`, `ADR-0002`, `FF-DAEMON-001`).
* **Sandboxed plugins (`srx-wasm`):** Executes third-party extensions inside `wasmtime` (`srx-wit`, `fuel`/memory caps, offline `sigstore` verification, CAS FD launch) rather than unsandboxed native plugins (`ADR-0004`, `ADR-0006`).
* **Formal `Cedar` + `AgentPolicyGate`:** Replaces static hold lists with Z3-analyzable `Cedar` policies covering shell, VCS, network egress, and secret injection (`ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never load unsandboxed third-party native plugins inside the control daemon.
* Never rely on single-socket ambient trust mixing unprivileged children with admin controls.
* Never add consumer IoT or home-automation domain sprawl inside an engineering ADE.

---

## Primary Sources

* [anomalyco/wrath GitHub repository](https://github.com/anomalyco/wrath)
* [Wrath LICENSE (Apache-2.0)](https://github.com/anomalyco/wrath/blob/main/LICENSE)
* [Model Context Protocol specification](https://modelcontextprotocol.io)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B, Section 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
