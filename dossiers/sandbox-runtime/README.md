# Sandbox Runtime

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [anthropics/sandbox-runtime](https://github.com/anthropics/sandbox-runtime) *(renamed from `anthropic-experimental/sandbox-runtime`; `@anthropic-ai/sandbox-runtime`, `srt` CLI)*
* **Access & License:** Open-source, **Apache-2.0** (experimental research preview)
* **Language / Stack:** **TypeScript / Node.js** wrapper over **macOS `Seatbelt`**, **Linux `bubblewrap`**, and early **Windows `WFP`/restricted tokens**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`sandbox-runtime`** (`anthropics/sandbox-runtime`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/sandbox-runtime` | SPDX `Apache-2.0` | release `v0.0.84` | stars `7,621` | pushed `2026-12-18` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Wraps arbitrary shell commands and `MCP` `stdio` servers with the `srt` prefix. |
| **TUI** | None | No interactive terminal UI exists. |
| **Desktop GUI** | None | No desktop app ships upstream. |
| **IDE** | None | No standalone editor integration outside `Claude Code` hooks. |
| **Web** | None | No browser interface exists. |
| **Mobile** | None | No iOS or Android app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Package & binary:** Distributed via `@anthropic-ai/sandbox-runtime` exposing the `srt` CLI command prefix.
* **Sensitive write blocks:** Default rules deny writes to high-risk paths such as `.git/hooks` and core config files.
* **Network & socket rules:** Filters egress via domain allowlists, wildcard patterns, and Unix socket allowlists.
* **Experimental TLS inspection:** Optional proxy generates an ephemeral certificate authority to mask HTTPS credentials in flight.

---

## Core Concepts & Technical Mechanisms

Sandbox Runtime (`anthropics/sandbox-runtime`, `7,604` stars) is an `Apache-2.0` experimental Node.js wrapper (`srt`) powering OS-native filesystem and network isolation for `Claude Code` bash calls and local `MCP` `stdio` servers without Docker.

* **Container-free OS isolation:** Wraps child processes directly with native kernel controls rather than heavy Docker daemons.
* **macOS `Seatbelt` backend:** Generates dynamic `Seatbelt` profiles and invokes `sandbox-exec` (note: deprecated by Apple).
* **Linux `bubblewrap` backend:** Isolates processes and network egress using `bubblewrap` and Linux network namespaces.
* **Early Windows backend:** Uses Windows Filtering Platform (`WFP`), write-restricted tokens, and NTFS ACLs rather than full `AppContainer` parity.
* **Default sensitive-path blocks:** Prevents writes to `.git/hooks` and core repository configuration files automatically.
* **Domain & Unix socket allowlists:** Enforces egress domain rules, wildcard patterns, and Unix socket filters through a companion proxy.
* **Experimental ephemeral CA proxy:** Offers optional HTTPS TLS inspection to mask credentials inside outbound requests.
* **`MCP` `stdio` wrapping:** Applies identical file and network constraints to local `MCP` servers with a single `srt` prefix.
* **Node.js startup overhead:** Launches a Node.js interpreter wrapper on every sandboxed invocation instead of a static Rust binary.
* **Experimental & policy gaps:** Standalone JSON configs lack `Cedar` verification, audit ledgers, worktree awareness, and strict TLS trust guarantees.

```mermaid
flowchart LR
    Cmd["Shell Command / Local MCP Server"] --> SRT["srt CLI (@anthropic-ai/sandbox-runtime / Node.js)"]
    SRT --> Mac["macOS: sandbox-exec (Seatbelt)"]
    SRT --> Lin["Linux: bubblewrap + netns"]
    SRT --> Win["Windows: WFP + Restricted Tokens + ACLs"]
    SRT --> Proxy["Egress Proxy (Allowlists / Exp. Ephemeral CA)"]
    Sharbh["Sharbh srx-sandbox (Pure Rust + Cedar + srx-proxy --broker)"] -.supersedes.-> SRT
```

---

## Release Notes and Feature Evolution

* **`v0.0.84` (verified `2026-12-20`, `7,604` stars):** Rapidly updated experimental `Apache-2.0` release pushed `2026-12-18`.
* **Repo rename:** Moved from `anthropic-experimental/sandbox-runtime` to `anthropics/sandbox-runtime`.
* **Cross-OS status:** Mature Linux/macOS paths alongside early Windows `WFP`/token support.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Feature | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `srt <cmd>` | CLI | Wraps shell command or `MCP` server | Native in-process `srx-sandbox` |
| `.git/hooks` block | FS rules | Default write deny on sensitive paths | Hard-coded `Cedar` deny invariants |
| Domain / socket allowlists | Network | Egress filter proxy rules | Host-pinned `srx-policy` egress |
| Ephemeral CA proxy | TLS | Experimental HTTPS secret masking | `srx-proxy --broker` (no MITM CA) |
| JSON policy files | Config | Standalone per-tool JSON configs | Verified `Cedar` policies in `.srx/` |
| Windows `WFP` / tokens | Platform | Early restricted-token isolation | Explicit `AppContainer` + warn |

---

## Developer Workflow Analysis

1. **Install wrapper:** Developer installs `@anthropic-ai/sandbox-runtime` via `npm` or enables it inside `Claude Code` hooks.
2. **Prefix command:** `srt` wraps a bash command or local `MCP` `stdio` server with JSON path/domain rules.
3. **Filtered execution:** OS kernel primitives block `.git/hooks` writes and unauthorized egress domains while forwarding allowed requests via proxy.
4. **Sharbh upgrade:** Pure-Rust `srx-sandbox` removes Node.js cold starts, compiles typed `Cedar` rules without string-built profiles, avoids host MITM CA trust stores, and reports explicit Windows `AppContainer`/`WFP` capability status (`ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `7,604` GitHub stars on `anthropics/sandbox-runtime`, release `v0.0.84`, pushed `2026-12-18`, SPDX `Apache-2.0`.
* **Node.js wrapper latency:** Exact per-invocation cold-start time versus native Rust `srx-sandbox` remains `Unmeasured`.
* **Windows parity status:** Formal equivalence testing against full `AppContainer` isolation remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **High-signal defaults:** Default write blocks on `.git/hooks` and `MCP` `stdio` wrapping raise the baseline sharply over unsandboxed CLIs.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `anthropics/sandbox-runtime` `v0.0.84` as of `2026-12-20`.
* **Deprecated `sandbox-exec` risk (pain point):** Apple marks `sandbox-exec` deprecated, creating long-term OS compatibility exposure.
* **Ephemeral MITM CA risk (pain point):** Installing experimental local TLS-inspection CAs weakens host TLS trust boundaries.
* **Windows `AppContainer` gap (pain point):** Write-restricted tokens and `WFP` ACLs require careful maintenance and lack clean package identity isolation.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong validation (`7,604` stars, `v0.0.84`, `Apache-2.0`); container-free OS sandboxing; smart `.git/hooks` defaults; wraps local `MCP` `stdio` servers cleanly; cross-OS coverage. |
| **Weaknesses** | Experimental `v0.0.x` status; Node.js cold start per invocation; deprecated `sandbox-exec` strings; early Windows `AppContainer` gap; ephemeral MITM CA trust risk; standalone JSON rules. |
| **Opportunities** | Delivering zero-Node native Rust `srx-sandbox` compiled from typed `Cedar` policies with explicit capability self-tests and brokered egress (no MITM CA). |
| **Threats** | macOS OS changes breaking `sandbox-exec`; misconfigured ephemeral CA certificates weakening host HTTPS security. |

### Strategic Takeaways

* **SO:** Enforce default write blocks on `.git/hooks`, SSH keys, and config roots across every shell and `MCP` worker inside `srx-sandbox`.
* **WO:** Compile typed `Cedar` policies straight into kernel primitives (`Landlock`/`seccomp`, `Seatbelt` with self-tests, `AppContainer`/`WFP`) with zero Node.js overhead (`ADR-0007`).
* **ST:** Replace experimental ephemeral MITM TLS CAs with `srx-proxy --broker` credential injection outside sandbox processes.
* **WT:** Never claim strict Windows isolation silently when host `WFP` or `AppContainer` rights are missing; fail closed or warn clearly.

---

## Competitive Positioning and TCO

| Dimension | `Sandbox Runtime` (`v0.0.84`) | `Greywall` (`v0.3.7`) | `Sharbh` (`srx-sandbox`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | `MIT` core (`$0`) | Pure permissive stack |
| **Idle Footprint** | Node.js wrapper per call | Native CLI + proxy | In-process Rust (`srxd`) | Sub-ms zero spawn |
| **Offline / Air-Gap** | Fully offline local | Fully offline local | Full `AirgapLocal` default | Zero cloud needed |
| **Secret Handling** | Exp. ephemeral MITM CA | `greyproxy` HTTP inject | `srx-proxy --broker` | Zero host MITM CA |
| **Policy Engine** | Standalone JSON files | Auto-learned JSON | Typed `Cedar` + audit log | Fail-closed verified |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Security Eng** | Isolate shell tools & `MCP` servers without Docker. | Node.js cold starts & MITM CA risks. | Low; path/domain rules map to `Cedar`. | Native Rust + `srx-proxy --broker`. |
| **Windows Developer** | Run reliable sandboxed agents on Windows. | Early `WFP`/ACL gaps vs `AppContainer`. | Low; explicit capability flags. | Honest `AppContainer` + fallbacks. |
| **ADE Platform Lead** | Audit every denied syscall and egress call. | Standalone JSON lacks audit ledger. | Zero; native `srx-audit.db`. | Unified `Cedar` + `DSSE` receipts. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue process trusts forged ephemeral MITM CA. | Ephemeral per-run proxy CA. | Eliminate host MITM CA; use `srx-proxy --broker`. |
| **Tampering** | Agent rewrites `.git/hooks` for persistence. | Default write block on `.git/hooks`. | Enforce immutable `Cedar` denies across configs. |
| **Repudiation** | Disputed blocked egress or file attempt. | Stderr warnings only. | Signed deny receipts in `srx-audit.db`. |
| **Information Disclosure** | Wildcard domain rule leaks code/secrets. | Domain allowlist proxy. | Host-pinned egress + DLP scrubbing. |
| **Denial of Service** | Node.js spawn storm on rapid tool loops. | OS process limits. | In-process pure-Rust `srx-sandbox` setup. |
| **Elevation of Privilege** | String-built `Seatbelt` profile injection bug. | Dynamic profile templates. | Typed `Cedar` compiler + runtime self-tests. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **macOS update removes `sandbox-exec` flag** | High | Medium | macOS sandbox fails to launch | Startup self-test | Fail closed + offer `WASI 0.3` / microVM. |
| **Ephemeral CA weakens TLS validation** | Critical | Low | Credential interception risk | Security audit | Replace MITM CA with brokered HTTP inject. |
| **Windows lacks `WFP` admin privileges** | Medium | High | Weak network isolation | Capability probe | Surface clear warning; refuse fake strictness. |
| **String escape breaks generated profile** | High | Low | Overbroad file access | Policy unit test | Typed compiler + fuzzing in CI. |
| **Missing `bubblewrap` on Linux host** | Low | Medium | Linux wrapper exits | Preflight check | Native `Landlock` + `seccomp` fallback. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent security engineers and Claude Code operators who want container-free OS filesystem and network isolation for bash tools and `MCP` `stdio` servers. |
| **Positioning & Messaging** | Lightweight `Apache-2.0` `srt` CLI (`@anthropic-ai/sandbox-runtime`) that wraps macOS `Seatbelt`, Linux `bubblewrap`, and early Windows `WFP` without Docker. |
| **Distribution & Acquisition Channels** | `npm` (`@anthropic-ai/sandbox-runtime`), `anthropics/sandbox-runtime` GitHub (`7,621` stars, `v0.0.84`), Claude Code hooks, and Anthropic blog posts. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` experimental research preview (`v0.0.84`); zero standalone commercial pricing. |
| **Sales Motion & Adoption Loop** | Distributed alongside Claude Code sandboxing docs, which pulls developers into JSON path/domain rules via one `srt <cmd>` CLI prefix. |
| **Ecosystem, Partnerships & Moats** | Anthropic engineering brand trust and sensible `.git/hooks` write blocks drove fast mindshare, though experimental `v0.0.x` JS wrappers lack deep moats. |
| **Retention, Expansion & Risks** | Node.js per-invocation cold starts, Apple-deprecated `sandbox-exec` strings, experimental MITM TLS CA trust risks, and Windows `AppContainer` parity gaps hurt production trust. |

### Sharbh Counter-GTM Playbook

* **Zero-Node and TLS-trust wedge:** Displace `v0.0.84` Node.js `srt` cold starts, string-built `sandbox-exec` profiles, and experimental host MITM CAs on enterprise workstations.
* **Migration and PoV path:** Convert JSON path and domain rules into typed `Cedar` policies inside pure-Rust `srx-sandbox` (`ADR-0007`). Replace MITM TLS inspection with `srx-proxy --broker`, `Landlock`/`seccomp`/self-tested `Seatbelt`/explicit `AppContainer` diagnostics, and `srx-audit.db` (`DSSE` receipts).
* **Counter-messaging:** Deliver millisecond in-process `srxd` kernel confinement under `MIT` with zero Node runtime tax and honest cross-OS capability verification.

---

## How Sharbh Surpasses or Uses This

### What Makes Sandbox Runtime Effective Today

* Proves fast OS-native sandboxes replace Docker for everyday coding agent commands (`7,604` stars, `v0.0.84`).
* Ships sensible default write blocks on high-risk repository paths like `.git/hooks`.
* Isolates local `MCP` `stdio` servers with one clean `srt` prefix.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero Node.js cold start (`srx-sandbox`):** Executes in pure Rust inside `srxd` with millisecond setup and low RSS (`ADR-0007`).
* **Typed `Cedar` compiler + brokered keys:** Compiles declarative `Cedar` rules into kernel filters without ad-hoc string templates and swaps secrets in `srx-proxy --broker` without ephemeral MITM CAs.
* **Explicit cross-OS parity:** Uses `Landlock`/`seccomp`/namespaces on Linux, self-tested `Seatbelt` on macOS, and explicit `AppContainer`/`WFP` diagnostics on Windows.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js runtime cost on every shell tool invocation.
* Fragile string-built `Seatbelt` profiles and undocumented Windows `AppContainer`/`WFP` gaps.
* Experimental certificate-authority MITM flows weakening TLS trust guarantees.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from Sandbox Runtime.

---

## Primary Sources

* [anthropics/sandbox-runtime GitHub repository](https://github.com/anthropics/sandbox-runtime)
* [Sandbox Runtime Releases (`v0.0.84`)](https://github.com/anthropics/sandbox-runtime/releases)
* [Anthropic Engineering: Claude Code Sandboxing](https://www.anthropic.com/engineering/claude-code-sandboxing)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
