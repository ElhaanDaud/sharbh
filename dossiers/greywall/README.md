# Greywall

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [GreyhavenHQ/greywall](https://github.com/GreyhavenHQ/greywall)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** Native **Linux** (`Landlock`, `Seccomp BPF`, `eBPF`, namespaces/TUN) and **macOS** (`Seatbelt`, `eslogger`) sandbox CLI + **`greyproxy`**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`greywall`** (`GreyhavenHQ/greywall`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GreyhavenHQ/greywall` | SPDX `Apache-2.0` | release `v0.3.7` | stars `322` | pushed `2026-10-17` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `greywall -- <cmd>`, `--learning`, and `--watch` (`greywatch`) modes for local agents. |
| **TUI** | None | No native interactive terminal UI dashboard exists. |
| **Desktop GUI** | None | No native desktop application ships upstream. |
| **IDE** | None | No code editor integration or LSP client exists. |
| **Web** | Partial | `greyproxy` provides a live browser dashboard for traffic audits and allow/block approvals. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet workspace exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transparent proxy (`greyproxy`):** Captures sandbox traffic via Linux namespaces or TUN interfaces as SOCKS5 and DNS flows.
* **Trace learning mode (`--learning`):** Runs workloads under `strace` (Linux) or `eslogger` (macOS) and condenses observed paths/domains into a JSON policy profile.
* **Permissive watch mode (`--watch` / `greywatch`):** Runs with permissive filesystem and `*/*` network rules to display a live activity feed before lockdown.
* **HTTP credential substitution:** Injects API keys at the proxy layer so raw secrets never enter the sandboxed process.

---

## Core Concepts & Technical Mechanisms

Greywall (`GreyhavenHQ/greywall`) is an `Apache-2.0` container-free, kernel-enforced deny-by-default sandbox (`322` stars) paired with `greyproxy` for transparent SOCKS5/DNS filtering and HTTP-layer API key substitution.

* **Deny-by-default kernel sandbox:** Uses `Landlock`, `Seccomp BPF`, and `eBPF` on Linux or `Seatbelt` on macOS without Docker or VMs.
* **Transparent network capture (`greyproxy`):** Redirects outbound sandbox flows through namespaces or TUN interfaces for SOCKS5 and DNS inspection.
* **HTTP credential substitution:** Attaches API keys inside `greyproxy` outside the guest process so agents never read raw secrets.
* **Live approval dashboard:** Displays outbound requests in real time inside a browser UI so operators allow or block domains on the fly.
* **Real-time activity feed (`greywall -- claude`):** Streams every file read, write, and outbound network attempt triggered by wrapped commands.
* **Trace learning mode (`--learning`):** Observes runs via `strace` (Linux) or `eslogger` (macOS) and synthesizes JSON allowlist profiles automatically.
* **Watch mode (`greywatch`):** Runs permissive filesystem and `*/*` network defaults to inspect agent behavior ahead of policy authoring.
* **`strace` learning trap:** Auto-generating allowlists from observed runs risks baking `~/.ssh`, cache roots, or `*` domains into permanent profiles.
* **Permissive watch drift:** Leaving agents under `*/*` watch mode exposes sensitive files and outbound egress prior to lockdown.
* **Elevated tracing privileges:** `eslogger` on macOS and `strace`/TUN setup on Linux require elevated host permissions outside standard user rights.

```mermaid
flowchart LR
    Agent["Wrapped Agent (greywall -- claude)"] --> Kernel["OS Sandbox (Landlock/Seccomp/eBPF or Seatbelt)"]
    Kernel --> Proxy["greyproxy (SOCKS5/DNS + HTTP Key Injection)"]
    Proxy --> Web["Browser Approval Dashboard"]
    Agent -.--learning strace/eslogger.-> Gen["Generated JSON Profile (Overbroad Risk)"]
    Sharbh["Sharbh srx-sandbox + srx-proxy + Fail-Closed Cedar"] -.supersedes.-> Kernel
```

---

## Release Notes and Feature Evolution

* **`v0.3.7` (verified `2026-12-20`, `322` stars):** Active `Apache-2.0` release bundling `greywall`, `greyproxy`, `greywatch`, and `--learning` trace profiling.
* **Update cadence:** Last pushed `2026-10-17`, reflecting active security sandbox iteration.
* **Platform reach:** Covers Linux kernel sandboxing and macOS `Seatbelt` with zero Docker daemon requirement.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Mode | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `greywall -- <cmd>` | CLI | Runs command under deny-by-default rules | Default `srx-sandbox` (`ADR-0007`) |
| `greyproxy` | Network | SOCKS5/DNS proxy + HTTP key injection | Native `srx-proxy --broker` |
| `--learning` | Profiler | `strace` / `eslogger` -> JSON profile | Untrusted diff suggestion only |
| `--watch` (`greywatch`) | Observe | Permissive FS + `*/*` network feed | Disallowed default for untrusted repos |
| Approval dashboard | Web UI | Live allow/block domain UI | In-ADE approvals across 6 surfaces |
| JSON policy profile | Config | Static allowlist of paths and domains | Versioned `Cedar` policies (`srx-policy`) |

---

## Developer Workflow Analysis

1. **Observe or learn:** Developer runs `greywall --watch -- claude` or `greywall --learning` to inspect file reads and outbound domains.
2. **Profile generation:** `--learning` condenses observed syscalls into a JSON allowlist profile for repeat runs.
3. **Locked execution:** Developer executes `greywall -- <cmd>` under kernel rules while `greyproxy` injects API keys and displays approvals in the browser UI.
4. **Sharbh upgrade:** `srx-sandbox` stays deny-by-default with hard-blocked SSH/credential paths, treats traces strictly as human-reviewed policy diffs, and surfaces domain approvals natively across CLI, TUI, Desktop, Web, and Mobile (`ADR-0007`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `322` GitHub stars on `GreyhavenHQ/greywall`, release `v0.3.7`, pushed `2026-10-17`, SPDX `Apache-2.0`.
* **Runtime overhead:** Exact syscall latency impact of `Landlock`/`Seccomp`/`eBPF` plus `greyproxy` remains `Unmeasured`.
* **Profile precision:** False-positive and overbroad-rule rates produced by `--learning` remain `Unmeasured`.
* **Proxy throughput:** Concurrent outbound HTTP/SOCKS5 flow capacity remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong container-free premise:** Kernel-enforced isolation plus proxy-side secret injection stops accidental `.env` or SSH key leaks cleanly.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `GreyhavenHQ/greywall` `v0.3.7` as of `2026-12-20`.
* **Overbroad learning profiles (pain point):** One accidental read during `--learning` can permanently whitelist `~/.ssh`, credential caches, or `*` domains.
* **Exposed watch mode (pain point):** Permissive `*/*` watch defaults leak host access when run against untrusted repositories.
* **Disconnected browser approvals (pain point):** Outbound approval prompts live in a separate web tab instead of the main ADE UI.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Container-free kernel isolation (`Landlock`, `Seccomp BPF`, `eBPF`, `Seatbelt`); proxy-side HTTP credential substitution (`greyproxy`); live egress visibility; permissive `Apache-2.0` license (`322` stars). |
| **Weaknesses** | `--learning` risks encoding overbroad paths (`~/.ssh`, `*`) into permanent profiles; permissive `*/*` watch mode; elevated `eslogger`/TUN privileges; standalone browser dashboard; no Windows support. |
| **Opportunities** | Combining container-free kernel sandboxing and proxy secret injection with hard sensitive-path blocklists and human-reviewed `Cedar` policy diffs. |
| **Threats** | Subtle profile poisoning when developers generate policies inside hostile or compromised repositories. |

### Strategic Takeaways

* **SO:** Ship `srx-proxy --broker` secret injection paired with deny-by-default `Landlock`/`Seatbelt`/`AppContainer` rules (`ADR-0007`).
* **WO:** Treat any syscall or network trace strictly as an untrusted suggestion requiring an explicit human `Cedar` diff review.
* **ST:** Hard-block credential directories, SSH keys, and shell startup files even during observation runs.
* **WT:** Never allow `*/*` watch defaults on untrusted repositories or commit auto-generated allowlists blindly.

---

## Competitive Positioning and TCO

| Dimension | `Greywall` (`v0.3.7`) | `Docker` Containers | `Sharbh` (`srx-sandbox` + `srx-proxy`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0` (`$0`) | Mixed daemon | `MIT` core (`$0`) | Pure permissive stack |
| **Isolation Stack** | `Landlock`/`Seccomp`/`eBPF`/`Seatbelt` | Linux namespaces | OS sandboxes + optional microVM | Zero Docker default |
| **Policy Authoring** | `--learning` JSON auto-gen | Manual Dockerfile | Human-reviewed `Cedar` diffs | Fail-closed invariants |
| **Secret Safety** | `greyproxy` HTTP substitution | Env vars / mounts | `srx-proxy --broker` | Zero guest secrets |
| **Approval UX** | Standalone web dashboard | None built in | CLI, TUI, Desktop, Web, Mobile | In-ADE native alerts |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Security-First Dev** | Confine CLI agents without running Docker. | `--learning` risks overbroad `~/.ssh` rules. | Low; JSON policies translate to `Cedar`. | Hard blocklists + reviewed `Cedar` diffs. |
| **AppSec Engineer** | Inject API keys outside untrusted agent shells. | Separate browser tab for traffic approvals. | Low; standard HTTP/SOCKS5 flow. | Native `srx-proxy --broker` + 6 surfaces. |
| **Cross-OS Team** | Apply identical sandbox posture everywhere. | No Windows backend; elevated `eslogger` setup. | Zero; unified policy abstraction. | macOS, Linux, and Windows parity. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious process hijacks `greyproxy` local port. | Namespace/TUN capture isolation. | Authenticate proxy calls per sandbox instance. |
| **Tampering** | Hostile repo tricks `--learning` into wide allowlist. | Manual profile check required. | Never auto-trust traces; enforce sensitive-path deny. |
| **Repudiation** | Disputed domain allow during incident review. | Live dashboard view. | Durable signed records in `srx-audit.db`. |
| **Information Disclosure** | Permissive `--watch` exposes `.env` / `~/.ssh`. | Deny-by-default outside watch mode. | Hard-block secret dirs even in observe mode. |
| **Denial of Service** | Flood of outbound DNS/HTTP stalls proxy dashboard. | Local SOCKS5/DNS proxy. | Per-sandbox rate limits and lease caps. |
| **Elevation of Privilege** | Elevated `eslogger`/TUN helper abused by guest. | OS privilege boundary. | Drop privileges strictly outside minimal broker. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`--learning` adds `~/.ssh` or `*` domain** | Critical | Medium | Permanent secret exfiltration path | Policy diff review | Hard-coded sensitive blocklist + human diff gate. |
| **Watch mode left on in untrusted repo** | High | Medium | Live credential/file exposure | Mode banner alert | Reject `*/*` watch default on untrusted checkouts. |
| **`eslogger` permission denied on macOS** | Low | High | Tracing/learning unavailable | Startup error | Fall back cleanly to static fail-closed `Seatbelt`. |
| **Agent fails due to blocked legitimate CDN** | Low | High | Build or test stall | Proxy deny alert | One-click scoped domain grant in `srx-ui`. |
| **Credential header sent to wrong host** | Critical | Low | API key leaked to attacker | Host-pin check | Strict host-pinned `Cedar` rules in `srx-proxy`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-first macOS and Linux developers who run local CLI agents (`claude`) and want kernel confinement without Docker daemons; Windows teams lack support. |
| **Positioning & Messaging** | Frames `Greywall` (`v0.3.7`) as container-free `Landlock`, `Seccomp BPF`, `eBPF`, and `Seatbelt` isolation paired with `greyproxy` secret substitution. |
| **Distribution & Acquisition Channels** | Open-source GitHub release channel (`GreyhavenHQ/greywall`, `322` stars), `greywall.io` docs, and drop-in CLI wrapper flows (`greywall -- claude`). |
| **Pricing, Packaging & Monetization** | Pure open-source `Apache-2.0` (`$0`) CLI and `greyproxy` toolset. Commercial tiers, enterprise support, and revenue figures are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Pure self-serve developer adoption uses `--watch` (`greywatch`) activity feeds and `--learning` (`strace`/`eslogger`) JSON policy generation for repeat runs. |
| **Ecosystem, Partnerships & Moats** | Native OS primitives (`Landlock`, `Seatbelt`) and HTTP-layer API key substitution stand apart from heavier container wrappers, though community reach remains modest (`322` stars). |
| **Retention, Expansion & Risks** | JSON policy profiles anchor repeat workflows. Yet `--learning` can bake `~/.ssh` or `*` domains into profiles, and separate browser approvals add friction. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target security engineers burned by `--learning` overbroad allowlists, permissive `*/*` `--watch` defaults, absent Windows support, or browser-tab approval fatigue.
* **Migration & proof-of-value motion:** Translate JSON allowlists into versioned `Cedar` rules inside `srx-policy`. Pair them with `srx-sandbox`, `srx-proxy --broker`, and `srx-audit.db` across six surfaces (`ADR-0001`, `ADR-0007`).
* **Counter-messaging:** Zero Docker and zero blind trace trust. Sharbh pairs host-pinned `srx-proxy --broker` secret injection with hard-blocked secret directories and human-reviewed `Cedar` diffs under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Greywall Effective Today

* Enforces deny-by-default kernel isolation (`Landlock`, `Seccomp BPF`, `eBPF`, `Seatbelt`) without Docker (`322` stars).
* Keeps raw API keys outside sandboxed agent processes through `greyproxy` HTTP-layer secret injection.
* Gives operators live outbound request visibility and interactive allow/block approvals.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `srx-proxy --broker` vault:** Injects scoped credentials inside pure Rust with strict host allowlists and zero raw secret env vars (`ADR-0007`).
* **Fail-closed policy synthesis (`srx-policy`):** Never auto-trusts `strace`/`eslogger` traces; treats observations strictly as untrusted human-reviewed `Cedar` diffs with hard-blocked secret directories.
* **Unified cross-surface approvals:** Surfaces outbound domain prompts natively inside CLI, TUI, Desktop GUI, Web, and Mobile with zero `*/*` watch defaults (`ADR-0001`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Permissive `strace` learning profiles that encode accidental host reads into permanent allowlists.
* Broad `*/*` watch modes exposing secrets ahead of lockdown.
* Disconnected browser-only dashboards outside the main ADE control plane.

---

## Primary Sources

* [GreyhavenHQ/greywall GitHub repository](https://github.com/GreyhavenHQ/greywall)
* [Greywall Releases (`v0.3.7`)](https://github.com/GreyhavenHQ/greywall/releases)
* [Greywall Documentation](https://greywall.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
