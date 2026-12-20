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

## Core Concepts & Technical Mechanisms

Socket inspects open-source package code behavior rather than CVE lists alone. It stops supply-chain attacks, typosquat packages, and hostile install scripts before malicious code runs on developer laptops or CI runners.

* **Behavioral package analysis:** Detects risky capabilities inside archives, such as install hooks, shell exec, env var reads, network probes, and obfuscated code.
* **Typosquat and clone checks:** Flags look-alike names and hallucinated package names before lockfile updates merge.
* **Socket Firewall (`sfw`):** Intercepts package-manager installs (`npm`, `yarn`, `pnpm`, `pip`, `uv`, `cargo`) and blocks known malware inline.
* **Socket CLI:** Scans dependency trees, inspects organization policies, and applies dependency patches from the terminal.
* **Socket MCP Server:** Lets AI agents query package risk scores, inspect archive files, and check threat feeds before they add dependencies.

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

## Surface Audit

| Surface | Availability | Notes |
| :--- | :--- | :--- |
| `CLI` | Yes | `socket-cli` (`MIT`) scans dependencies and policies; **Socket Firewall** (`sfw`) wraps package managers. |
| `TUI` | No | Socket provides no full-screen interactive terminal interface. Output uses formatted CLI text. |
| `Desktop GUI` | No | Socket ships no standalone native desktop client. |
| `IDE` | Partial | Connects via `socket-mcp` inside VS Code, Cursor, and Claude Desktop. No heavy native IDE plugin. |
| `Web` | Yes | Primary SaaS console manages risk alerts, org rules, threat feeds, PR checks, and reports. |
| `Mobile` | No | Socket offers no native mobile app. |
| `Tablet` | No | Socket offers no native tablet app. |
| `TV` | No | Socket offers no native TV client. |

---

## Empirical Metrics and Benchmarks

* **Install-time interception:** Proxies `npm`, `pip`, and `cargo` metadata/tarball requests in real time before package install scripts execute (`Unmeasured` exact millisecond latency overhead inside Sharbh CI).
* **Enterprise deployment scope:** *Socket Firewall Enterprise* adds configurable license/security policies and on-premise HTTPS proxy deployment (`socket.dev`).
* **License split:** `socket-cli` carries `MIT`, while `sfw-free` carries custom non-OSI license terms.

---

## Security Posture, CVEs, and User Pain Points

* **Custom firewall license terms:** `sfw-free` restricts redistribution/embedding inside `MIT` open-source ADEs.
* **Closed behavioral risk engine:** Detection heuristics for typosquatting, obfuscated install scripts, and exfiltration remain proprietary cloud SaaS.
* **Proxy trust & cert pinning:** On-premise HTTPS proxy interception requires local CA management and strict loopback/egress isolation.
* **Noisy denial UX risk:** Multi-screen security warnings without concise remediation reasons encourage developers to pass bypass flags.

---

## Architectural Trade-offs & Limitations

* **Heuristic bypass gap:** Static behavioral rules miss delayed payloads, native binary blobs, or clever code obfuscation.
* **Build-time blind spots:** Registry proxies guard download and install hooks well, but Rust `build.rs` and proc-macros run full host code during compile.
* **Proprietary cloud backend:** Full risk scores, threat feeds, and firewall rules depend on Socket SaaS endpoints and custom license terms.
* **Network round-trip latency:** Online metadata lookups slow offline builds and air-gapped developer setups.
* **No unified ADE receipt:** Firewall blocks lack cryptographic linkage to local agent policy decisions and operator override records.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Moves defense past reactive CVEs by flags on install scripts, env probes, network calls, typosquats, and obfuscated code.
* Protects AI code loops through `socket-mcp` so agents verify package safety before edit commit.
* Intercepts hostile package installs before execution on laptops via **Socket Firewall**.

### How Sharbh Outperforms or Uses It
* **Capability-starved pure-Rust sandbox:**
  * Isolates package install hooks AND Rust `build.rs` scripts and proc-macros inside one `OUT_DIR`-only sandbox.
  * Denies outbound network access and strips secret environment variables by default, so zero-day malware cannot exfiltrate credentials.
* **Single-hop `AgentPolicyGate` integration:**
  * Routes every package install, override, and MCP safety check through one deny-wins `Cedar` hop.
  * Issues a signed **`DeclassificationReceipt`** whenever an operator grants a scoped exception for network or host access.
* **Structured 3-line block notice:**
  * Prints exact capability violated, target package or crate path, and one explicit command to inspect or grant a scoped receipt.
* **Zero cloud requirement for isolation:**
  * Structural containment blocks novel payloads even offline with zero threat-feed round-trip.

### Structural Weaknesses Sharbh Refuses to Inherit
* Never trusts heuristic risk scores alone if a tool permits host-level install hooks, `build.rs`, or proc-macros.
* Never grants build scripts default access to network sockets or developer secrets.
* Never requires proprietary SaaS firewall terms for local endpoint isolation.
* Never swallows policy denials behind noisy multi-screen logs or silent bypass flags.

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
