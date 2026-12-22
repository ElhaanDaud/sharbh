# `senpi` (`code-yeongyu/senpi`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [code-yeongyu/senpi](https://github.com/code-yeongyu/senpi)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** TypeScript and **Bun** runtime (`bun.lock`, fork of `badlogic/pi-mono`, powering `oh-my-openagent` / `OmO` v5.x CLI via `@code-yeongyu/omo-senpi`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`senpi`** (`code-yeongyu/senpi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `code-yeongyu/senpi` | SPDX `MIT` | release `v2026.12.21-7` | stars `544` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Headless and interactive CLI runs (`omo` / `senpi`) built for TypeScript and `Bun`. |
| **TUI** | Full | Inherits lightweight terminal session UX from `pi-mono` tuned for `OmO` presets. |
| **Desktop GUI** | None | Terminal-only runtime; no standalone native desktop GUI. |
| **IDE** | Partial | Connects indirectly via terminal panes, hooks, and `ACP`/CLI wrappers rather than a native plugin. |
| **Web** | None | No hosted or bundled browser IDE workspace. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Runtime package bridge:** `@code-yeongyu/omo-senpi` links `OmO` v5.x orchestration presets straight onto `senpi`.
* **Workflow trigger keywords:** `ultrawork` (`ulw`) activates single-agent autonomous verify loops; `mass ulw` fans out parallel dependency graphs.
* **Global install path:** Docs favor `bun add -g` over slower `npm` installs for `senpi` and `omo` binaries.
* **Fork divergence note:** Tracks rapid date-versioned releases (`v2026.12.20-3`), diverging from minimal upstream `badlogic/pi-mono` extension APIs.

---

## Core Concepts and Technical Mechanisms

`senpi` (`v2026.12.20-3`, `MIT`) is an extension-first `TypeScript`/`Bun` fork of `badlogic/pi-mono` acting as the execution host for `oh-my-openagent` (`OmO` v5.x) multi-agent workflows.

* **`pi-mono` fork foundation:** Retains `pi-mono`'s lean agent loop and multi-provider layer while adding built-in intent gates and prompt presets.
* **Native `OmO` v5.x host:** Runs `oh-my-openagent` through `@code-yeongyu/omo-senpi`, replacing earlier `OpenCode`-plugin glue.
* **Autonomous `ultrawork` (`ulw`):** Executes single-keyword plan, edit, and verify loops across codebases.
* **Parallel `mass ulw` graphs:** Spawns dependency-ordered waves of sub-agents through `senpi` extension hooks.
* **Intent-based model routing:** Maps profiles (`capable`, `deep work`) to fallback chains across `Claude`, `GPT`, `Gemini`, `Kimi`, and `GLM`.
* **Sidecar `Kibitzer` warnings:** Hosts read-only sidecar memory agents that alert primary agents before repeated errors.
* **`Bun`-first runtime:** Runs fast startup, `bun add -g` installs, and `bun.lock` dependency locking.
* **Fork lifecycle divergence:** Date-versioned `v2026.12.20-3` releases drift from upstream `badlogic/pi-mono` extension APIs.
* **Unconfined extension hooks:** `TypeScript` extensions run in-process with access to env vars unless wrapped externally.
* **No blind holdout oracle:** Autonomous `ulw` loops check workspace tests without separate `srx-oracle` holdout isolation.

```mermaid
flowchart LR
  User["Developer / OmO v5.x User"] --> Gate["srx-sandbox + AgentPolicyGate (Cedar)"]
  Gate --> Bridge["External stdio ACP / CLI Boundary"]
  Bridge --> Senpi["senpi Runtime (Bun / TypeScript / pi-mono fork)"]
  Senpi --> OmO["OmO Presets (ulw / mass ulw / Kibitzer Sidecar)"]
  Senpi --> Proxy["Host Egress Proxy (egress_tier Enforcement)"]
```

---

## Release Notes and Feature Evolution

* **`OmO` v5.0 runtime split:** Extracted `oh-my-openagent` off `OpenCode` plugins onto standalone `senpi` (`@code-yeongyu/omo-senpi`).
* **`v2026.12.20-3` (`543` stars, pushed `2026-12-20`):** Active `MIT` release with `ulw`, `mass ulw`, model fallback profiles, and `Kibitzer` sidecars.
* **Sharbh intake status (verified `2026-12-20`):** Optional out-of-process `ACP`/CLI **`Interop`**; clean-room Rust equivalent lives inside `srx-agent`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Pkg | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `@code-yeongyu/omo-senpi` | Package | Links `OmO` v5.x presets to `senpi` | External `Bun` install only |
| `ulw` / `ultrawork` | Keyword | Single-agent autonomous verify loop | Mirrored in `srx-agent` |
| `mass ulw` | Keyword | Parallel dependency-graph waves | Mirrored in `Task DAG IR` |
| `Kibitzer` sidecar | Role | Read-only mistake-warning agent | Clean-room `srx-agent` role |
| `bun.lock` | Lockfile | Pins `Bun` JS/TS dependencies | Never enters Cargo graph |

---

## Developer Workflow Analysis

1. **Attach existing `OmO` install:** Users invoke `senpi`/`omo` externally over `stdio` `ACP` or CLI.
2. **Wrap inside `srx-sandbox`:** Sharbh isolates the `Bun` process behind `AgentPolicyGate` and worktree bounds.
3. **Proxy egress outside process:** Host egress proxy injects `API` keys so `TS` extensions cannot read raw secrets.
4. **Verify independently:** `srx-oracle` runs blind holdout tests outside the autonomous `ulw` loop.
5. **Adopt native Rust path:** New teams run pure-Rust `srx-agent` (`<40 MB` idle RSS, zero `Bun`/`TS`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `543` GitHub stars, release `v2026.12.20-3`, pushed `2026-12-20`, SPDX license `MIT` (`code-yeongyu/senpi`).
* **Release velocity:** Date-versioned `v2026.12.20-3` releases reflect fast fork iteration tied to `OmO` v5.x.
* **Benchmark note:** Sharbh holds no measured idle-RSS or task-latency comparison between `senpi` (`Bun`/`TS`) and pure-Rust `srx-agent` (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **`TypeScript` and `Bun` overhead:** Adds a separate `Bun` process and GC heap beside any native Rust ADE daemon.
* **Fork drift risk:** Diverging from `badlogic/pi-mono` doubles maintenance and breaks extension compatibility across versions.
* **No native OS sandbox:** Lacks built-in `Landlock`, `seccomp`, or microVM isolation; host bounds need external wrappers.
* **Extension hook trust gap:** Arbitrary `TS` extensions run in-process with env access unless confined externally.
* **No blind holdout oracle:** `ulw` loops test against workspace suites without `srx-oracle` holdout separation.
* **CVEs and advisories:** No specific NVD CVE identifier is verified for `v2026.12.20-3` as of `2026-12-20`; unconfined `TS` extensions remain the primary risk.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `MIT` substrate (`543` stars, `v2026.12.20-3`); `ulw`/`mass ulw` DAGs; `Kibitzer` sidecar pattern; multi-provider fallback profiles. |
| **Weaknesses** | `TypeScript`/`Bun` GC runtime; fork drift from `pi-mono`; no OS sandbox; unconfined in-process extension hooks; no holdout oracle. |
| **Opportunities** | Let `OmO` v5.x users keep workflows via sandboxed `ACP` `Interop` while `srx-agent` ships native `Kibitzer` + DAG waves (`FF-AGT-002`). |
| **Threats** | Malicious or buggy `TS` extensions reading host `API` keys and rapid fork churn breaking pinned workflows. |

### Strategic Takeaways

* **SO:** Expose `senpi`/`omo` externally over `stdio` `ACP` inside `srx-sandbox` and `AgentPolicyGate` (`FF-AGT-002`).
* **WO:** Deliver clean-room `Kibitzer` sidecars, `Task DAG IR` waves, and `<1k`-token minimal mode inside pure-Rust `srx-agent` (`ADR-0001`, `ADR-0002`).
* **ST:** Keep `API` keys in the host egress proxy and require `srx-oracle` holdouts after `ulw` runs (`ADR-0004`, `ADR-0005`, `ADR-0007`).
* **WT:** Never embed `Bun` or `TypeScript` runtimes inside `srxd` or let third-party extensions bypass `Cedar`.

---

## Competitive Positioning and TCO

| Dimension | `senpi` (`MIT` `Interop`) | Upstream `pi-mono` (`MIT`) | `Sharbh srx-agent` (`MIT` Core) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` (`$0` + API) | `MIT` (`$0` + API) | `MIT` core (`$0`) | Clean-room `MIT` |
| **Idle Footprint** | `Bun` + `TS` GC heap | `Node`/`Bun` heap | `<40 MB` pure-Rust target | Low idle RSS |
| **Offline / Air-Gap** | Local endpoint possible | Local endpoint possible | Full `AirgapLocal` default | Local-first |
| **Sandbox & Oracle** | External wrapper needed | External wrapper needed | Built-in `Landlock` + `srx-oracle` | Fail-closed |
| **Sharbh Status** | Optional `ACP` `Interop` | Separate dossier | Built-in primary agent | Pure-Rust core |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **`OmO` v5.x Power User** | Run `ulw` / `mass ulw` safely. | No OS sandbox or key isolation. | Zero; attach over `stdio` `ACP`. | Sandboxed `senpi` `Interop`. |
| **Rust ADE Maintainer** | Avoid `Bun`/`TS` fork drift. | `pi-mono` fork breaks plugins. | Low; use native `srx-agent`. | Single pure-Rust daemon. |
| **Security Engineer** | Confine `TS` extensions. | In-process hooks read env vars. | Low; proxy keys on host. | `Cedar` + egress boundary. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised `npm`/`bun` package update. | `bun.lock` pinning. | Verify package checksums before install. |
| **Tampering** | `TS` extension mutates test files. | External review only. | Isolate worktree + `srx-oracle` holdouts. |
| **Repudiation** | Disputed `mass ulw` wave edit. | Session logs. | Emit `VerificationEnvelope` per task. |
| **Information Disclosure** | Extension reads raw `API` keys. | None inside `senpi`. | Seal keys in host egress proxy. |
| **Denial of Service** | `mass ulw` wave exhausts API quota. | Manual profile caps. | Cap concurrency via `AgentPolicyGate`. |
| **Elevation of Privilege** | Unsandboxed shell call hits host. | None built-in. | Wrap inside `srx-sandbox` (`Landlock`/`Seatbelt`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Malicious `TS` extension leaks keys** | Critical | Medium | Host credential loss | Egress proxy block | Keep zero raw keys in guest env. |
| **Fork upgrade breaks `OmO` hooks** | Medium | High | Failed agent startup | Release version check | Pin `bun.lock` or run `srx-agent`. |
| **`ulw` loop games workspace tests** | High | Medium | False green PR | `srx-oracle` holdout | Run blind acceptance suite separately. |
| **Parallel `mass ulw` quota spike** | Medium | Medium | API budget blowout | Token budget alert | Enforce wave concurrency cap. |
| **Unsandboxed destructive shell call** | Critical | Low | Host filesystem damage | `srx-sandbox` denial | Never run outside sandbox boundary. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power users of `oh-my-openagent` (`OmO` v5.x) running autonomous `ultrawork` (`ulw`) and `mass ulw` agent loops in terminals (`544` stars). |
| **Positioning & Messaging** | Extension-first `TypeScript` and `Bun` fork of `badlogic/pi-mono` serving as the fast native execution host for `OmO` v5.x workflows. |
| **Distribution & Acquisition Channels** | GitHub releases (`code-yeongyu/senpi`, `v2026.12.21-7`), npm/Bun package `@code-yeongyu/omo-senpi` (`bun add -g`), and `ohmyopenagent.com`. |
| **Pricing, Packaging & Monetization** | Open-source `MIT` license (`$0` software cost plus user API spend across Claude, GPT, Gemini, Kimi, and GLM); commercial revenue is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Community-led CLI/TUI installation via `bun add -g` pulls in `ulw` verify loops, `Kibitzer` sidecars, and intent-based model fallback profiles. |
| **Ecosystem, Partnerships & Moats** | Tight coupling to the `OmO` v5.x ecosystem after splitting from `OpenCode` plugins, backed by rapid date-versioned releases. |
| **Retention, Expansion & Risks** | Fork divergence from `pi-mono`, `Bun` GC overhead, zero built-in OS sandboxing, unconfined `TS` extension env access, and no `srx-oracle` holdouts. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Attach external `senpi` and `omo` installs over `stdio` `ACP` inside `srx-sandbox` and `AgentPolicyGate` (`FF-AGT-002`) with zero runtime lock-in.
* **Zero-lock-in land-and-expand path:** Guard API keys in the host egress proxy and validate `ulw` edits with `srx-oracle` blind holdouts (`ADR-0004`, `ADR-0007`). Migrate teams to `<40 MB` pure-Rust `srx-agent` (`ADR-0001`, `ADR-0002`).
* **Boundary messaging:** Keep `Bun` and `TypeScript` runtimes out of `MIT` `srxd` so in-process extensions never read host secrets or bypass `Cedar` policies.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` runtime substrate that runs `OmO` v5.x (`ultrawork`, `mass ulw`, model fallback profiles, `Kibitzer` sidecar) with rapid iteration.
* Fast `Bun` ergonomics and clean extension hooks inherited from `pi-mono`.

### How Sharbh Outperforms or Uses It

* **Optional out-of-process `Interop`:** `OmO` v5.x users attach `senpi`/`omo` externally over `stdio` `ACP` or CLI inside `srx-sandbox`, `AgentPolicyGate`, and the host egress proxy (`ADR-0001`, `ADR-0006`, `FF-AGT-002`).
* **Native pure-Rust replacement:** `srx-agent` (`<40 MB` idle RSS, zero `Bun`/`TS`) implements clean-room `Kibitzer`-style read-only sidecar warnings, `Task DAG IR` waves, `<1k`-token minimal mode, branchable session trees, and `srx-oracle` blind holdouts under `MIT` (`ADR-0002`, `ADR-0003`, `ADR-0008`).
* **Enforced egress and `Cedar` bounds:** External `senpi` processes cannot read host `API` keys or escape assigned worktree boundaries (`ADR-0004`, `ADR-0005`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* No forked `TypeScript` or `Bun` runtime linked or embedded inside `srxd` or worker crates.
* No third-party `JS`/`TS` extension hooks allowed to bypass immutable `Cedar` policies, egress proxies, or `srx-oracle` isolation.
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
