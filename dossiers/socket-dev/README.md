# Socket (socket.dev)

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [Socket](https://socket.dev)
* **Access & License:** **Proprietary** commercial SaaS + Firewall + MCP (`socket-cli` is `MIT`; `sfw-free` uses custom license terms)
* **Language / Stack:** Closed cloud analysis engine, Node/Python/Go CLI wrappers, local install firewall proxy, MCP server
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Socket** (`socket.dev`)
<!-- srx:research:start -->
* **Verified Snapshot:** source `socket.dev` (Socket Firewall Enterprise + `socket-cli` `MIT` + `sfw-free` custom) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `socket-cli` (`MIT`) scans dependencies; `Socket Firewall` (`sfw`) wraps package managers. |
| **TUI** | None | Ships no full-screen interactive terminal UI; emits formatted CLI text. |
| **Desktop GUI** | None | No standalone native desktop client ships. |
| **IDE** | Partial | Connects via `socket-mcp` inside `VS Code`, `Cursor`, and `Claude Desktop`. |
| **Web** | Full | Primary SaaS console manages risk alerts, org rules, threat feeds, PR checks, and reports. |
| **Mobile** | None | No native mobile app ships. |
| **Tablet** | None | No native tablet app ships. |
| **TV** | None | No TV client ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **`Socket Firewall` (`sfw`):** Intercepts `npm`, `yarn`, `pnpm`, `pip`, `uv`, and `cargo` package installs inline.
* **`socket-mcp` integration:** Exposes package risk scores, archive inspection, and threat feeds directly to AI coding agents.
* **Enterprise proxy mode:** *Socket Firewall Enterprise* supports on-premise HTTPS proxy deployment with custom license/security policies.

---

## Core Concepts & Technical Mechanisms

Socket inspects open-source package code behavior beyond `CVE` lists to catch supply-chain attacks, typosquats, and hostile install scripts before execution.

* **Behavioral package analysis:** Flags install hooks, `shell exec`, `env` probes, network calls, and obfuscated archive code.
* **Typosquat & clone checks:** Catches look-alike and hallucinated package names before lockfile updates merge.
* **`Socket Firewall` (`sfw`):** Proxies `npm`, `yarn`, `pnpm`, `pip`, `uv`, and `cargo` metadata/tarballs inline.
* **`socket-cli` (`MIT`):** Scans dependency trees, inspects org policies, and applies patches from the terminal.
* **`Socket` `MCP` server (`socket-mcp`):** Lets AI agents check risk scores and archive contents before adding deps.
* **Build-time blind spot:** Registry proxies miss arbitrary host execution inside Rust `build.rs` and `proc-macro` crates.
* **Enterprise `HTTPS` proxy:** Deploys on-premise `CA`-backed interception for organization-wide package policies.
* **License split:** `socket-cli` uses `MIT`, while `sfw-free` uses custom non-OSI terms excluded from `MIT` core.
* **Heuristic bypass gap:** Static rules miss delayed payloads, native blobs, or novel obfuscation techniques.
* **Offline metadata gap:** Online threat-feed lookups slow air-gapped or offline builds without structural sandboxing.

```mermaid
flowchart LR
    Build["Package Install Hook or build.rs / Proc-Macro"] --> Box["Capability-Starved Sandbox"]
    Box --> Fs["OUT_DIR Write Only"]
    Box --> Net["Zero Network Access"]
    Box --> Env["Zero Secret Env Vars"]
    Fs --> Gate["Single-Hop AgentPolicyGate"]
    Net --> Gate
    Env --> Gate
    Gate --> Pass["Allow with Receipt"]
    Gate --> Block["3-Line Block Notice and DeclassificationReceipt"]
```

---

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Behavioral analyzer & `socket-cli`** | Published `MIT` CLI scanner paired with closed cloud behavioral scoring. | Moved supply-chain triage ahead of reactive CVE advisories. |
| **`Socket Firewall` (`sfw`)** | Intercepted `npm`, `yarn`, `pnpm`, `pip`, `uv`, and `cargo` installs live. | Blocked known malware before install hooks executed (`sfw-free` custom terms). |
| **`socket-mcp` & Enterprise Firewall** | Added agent MCP checks and on-premise HTTPS proxy deployment. | Brought risk lookups to AI coding loops with commercial licensing. |

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Tool | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `sfw` wrapper | Workstation / CI | Intercepts package-manager registry fetches inline. |
| `socket-mcp` | IDE / agent | Exposes risk lookups and archive inspection to agents. |
| Firewall Enterprise policy | Org proxy | Configures license/security rules and on-prem HTTPS CA. |
| **Behavioral scoring config** | Closed SaaS | Detection weights and threat-feed rules remain `Undisclosed`. |

---

## Developer Workflow Analysis

1. **Wrap package manager:** Operator routes `npm`/`pip`/`uv`/`cargo` through `sfw` or enterprise HTTPS proxy.
2. **Query before install:** Coding agent invokes `socket-mcp` to inspect package risk scores and archive contents.
3. **Block known threats:** Firewall halts typosquats or flagged install scripts before execution.
4. **Manage org policies:** Security team reviews PR checks and risk feeds inside the web console.
5. **Isolate `build.rs` separately:** Rust teams still need OS sandboxing for `build.rs` and proc-macros during compile.

---

## Empirical Metrics and Benchmarks

* **Install-time interception:** Proxies `npm`, `pip`, and `cargo` metadata/tarballs in real time (`Unmeasured` exact ms overhead inside Sharbh CI).
* **Enterprise deployment:** *Socket Firewall Enterprise* adds on-premise HTTPS proxy deployment (`socket.dev`).
* **Pricing & false-positive rates:** Commercial seat pricing and novel-payload miss rates remain `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Custom firewall license:** `sfw-free` carries custom non-OSI terms blocking embedding inside `MIT` ADEs.
* **Closed behavioral engine:** Detection heuristics for typosquatting, obfuscation, and exfiltration stay proprietary cloud SaaS.
* **Proxy trust & CA pinning:** On-prem HTTPS interception demands local CA lifecycle management and egress isolation.
* **Build-time host gap:** `build.rs` and proc-macros still execute full host code during Rust compilation.
* **Noisy denial UX risk:** Multi-screen warnings without concise fixes encourage bypass flags.
* **CVE record:** No verified single CVE advisory appeared in this snapshot (`Unmeasured`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Moves defense ahead of CVEs via behavioral checks; `sfw` blocks known malware inline; `socket-mcp` guards AI deps; `socket-cli` is `MIT`. |
| **Weaknesses** | Proprietary cloud feeds; custom `sfw-free` terms; misses `build.rs`/proc-macro host execution; online latency in air-gapped builds. |
| **Opportunities** | Combining capability-starved `OUT_DIR`-only sandboxes with `DeclassificationReceipt` stops zero-day payloads even offline. |
| **Threats** | Structural pure-Rust containment (`srx-sandbox` + single-hop `AgentPolicyGate`) defeats novel malware without threat-feed round-trips. |

### Strategic Takeaways

* Isolate install hooks, `build.rs`, and proc-macros inside `OUT_DIR`-only sandboxes with zero network and zero secret envs.
* Print concise 3-line block notices with exact capability, package path, and signed `DeclassificationReceipt` command.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Socket (`socket.dev`)** | Proprietary SaaS (`socket-cli` `MIT`, `sfw-free` custom) | Proxy + cloud threat feeds; degraded offline | Commercial Enterprise pricing `Undisclosed`; SaaS/CA lock-in |
| **Aikido `SafeChain`** | `AGPL-3.0-or-later` dual license | CLI install wrapper only | Copyleft barrier for `MIT` core |
| **Sharbh (`srx-sandbox`)** | Pure-Rust **`MIT`** structural sandbox | `OUT_DIR`-only, zero net/secrets; full `Airgap-Local` | Zero license cost; stops zero-day payloads offline |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Rust / polyglot dev** | Stop hostile install hooks, `build.rs`, and proc-macros from stealing secrets. | Low switching cost: turn on `srx-sandbox` `OUT_DIR`-only builds locally. |
| **AI agent operator** | Prevent hallucinated/typosquatted packages before lockfile commits. | Easy shift from `socket-mcp` to `AgentPolicyGate` + lockfile checks. |
| **Air-gapped enterprise team** | Block novel supply-chain payloads with zero cloud threat-feed lookup. | Strong pull off SaaS proxies to structural OS confinement. |

---

## STRIDE Threat Model

| Threat | Mechanism in Socket | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Hallucinated or typosquatted package names enter lockfiles. | Require lockfile review + single-hop `AgentPolicyGate` (`Cedar`). |
| **Tampering** | Hostile `build.rs` or proc-macros modify files outside `OUT_DIR`. | Restrict writes strictly to `OUT_DIR` inside `srx-sandbox`. |
| **Repudiation** | Ad-hoc bypass flags override firewall warnings untracked. | Issue signed `DeclassificationReceipt` for any scoped exception. |
| **Information Disclosure** | Install hooks or `build.rs` read env secrets and phone home. | Deny outbound network and strip secret env vars by default. |
| **Denial of Service** | Online metadata proxy lookups stall offline/air-gapped builds. | Enforce structural containment offline with zero feed round-trip. |
| **Elevation of Privilege** | Novel obfuscated payloads evade static behavioral rules. | Confine execution via `Landlock`/`seccomp`/Seatbelt/microVM. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Zero-day `build.rs` steals `~/.ssh`/env** | Critical | Medium | Sandbox block | Confine `build.rs`/proc-macros with zero net and zero secrets. |
| **Developer bypasses noisy warning** | High | High | Override log | Emit crisp 3-line block notice + scoped `DeclassificationReceipt`. |
| **Custom `sfw-free` license enters core** | High | Low | `cargo-deny` / audit | Never bundle `sfw-free`; build pure-Rust `MIT` isolation. |
| **Air-gapped build hangs on feed timeout** | Medium | High | Timeout metric | Rely on offline structural sandboxing first. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security engineering leads, DevSecOps teams, and polyglot JS/Python/Rust shops that stop typosquats and hostile package install scripts. |
| **Positioning & Messaging** | Markets behavioral supply-chain analysis that catches malware ahead of reactive `CVE` feeds via `Socket Firewall` (`sfw`) and `socket-mcp`. |
| **Distribution & Acquisition Channels** | `SocketDev/socket-cli` (`MIT`), `sfw` package-manager wrapper across `npm`, `yarn`, `pnpm`, `pip`, `uv`, and `cargo`, plus `socket-mcp` in `VS Code`, `Cursor`, and `Claude Desktop`. |
| **Pricing, Packaging & Monetization** | Proprietary commercial SaaS and *Socket Firewall Enterprise* on-prem proxy (`Undisclosed` seat pricing); `socket-cli` is `MIT` while `sfw-free` uses custom non-OSI terms. |
| **Sales Motion & Adoption Loop** | Bottom-up GitHub PR checks and `sfw` workstation installs expand into enterprise HTTPS proxy rules and threat feeds in the web console. |
| **Ecosystem, Partnerships & Moats** | Closed cloud behavioral risk scoring, broad package-ecosystem coverage, and `socket-mcp` pre-install lookups for AI coding agents. |
| **Retention, Expansion & Risks** | Custom `sfw-free` license blocks `MIT` reuse, build-time `build.rs` and `proc-macro` execution bypasses registry proxies, and `AirgapLocal` builds lose cloud feeds. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Replace proxy-only package firewalls when Rust or polyglot teams hit unconfined `build.rs` and `proc-macro` host risk, custom `sfw-free` license blocks, or air-gapped feed timeouts.
* **Concrete migration and proof-of-value:** Turn on `srx-sandbox` (`FF-SEC-001`, `ADR-0004`) to lock install hooks, `build.rs`, and proc-macros to `OUT_DIR` with zero network and zero secret env vars. Gate overrides with single-hop `Cedar` `AgentPolicyGate` and signed `DeclassificationReceipt` records (`ADR-0002`, `ADR-0007`).
* **Counter-messaging:** Structural containment stops zero-day payloads offline with concise 3-line block notices instead of closed SaaS threat-feed round-trips.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Moves defense past reactive CVEs by flagging install scripts, env probes, network calls, typosquats, and obfuscation.
* Protects AI code loops via `socket-mcp` before edits commit.
* Intercepts hostile package installs before execution via `Socket Firewall`.

### How Sharbh Outperforms or Uses It

* **Capability-starved pure-Rust sandbox (`srx-sandbox`):** Isolates package install hooks, Rust `build.rs` scripts, and proc-macros inside an `OUT_DIR`-only sandbox with zero network and zero secret env vars (`ADR-0004`, `ADR-0006`, `FF-SEC-001`).
* **Single-hop `AgentPolicyGate`:** Evaluates installs, overrides, and MCP checks through one deny-wins `Cedar` hop, issuing signed **`DeclassificationReceipt`** records for scoped exceptions (`ADR-0002`, `ADR-0007`).
* **3-line notice & offline containment:** Prints exact capability, package path, and exception command—blocking novel payloads offline with zero threat-feed round-trip (`ADR-0001`, `ADR-0003`, `ADR-0005`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never trust heuristic risk scores alone when host-level install hooks, `build.rs`, or proc-macros run unconfined.
* Never grant build scripts default access to network sockets or developer secrets.
* Never require proprietary SaaS firewall terms for local endpoint isolation.
* Never bury policy denials behind noisy multi-screen logs or silent bypass flags.

---

## Primary Sources

* [Socket Official Site](https://socket.dev)
* [Socket Firewall Overview](https://socket.dev/features/firewall)
* [SocketDev/socket-cli Repository (`MIT`)](https://github.com/SocketDev/socket-cli)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
