# Sandbox Runtime

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** [anthropics/sandbox-runtime](https://github.com/anthropics/sandbox-runtime) *(renamed from `anthropic-experimental/sandbox-runtime`; `@anthropic-ai/sandbox-runtime`, `srt` CLI)*
* **Access & License:** **Apache-2.0** (experimental research preview)
* **Language / Stack:** **TypeScript / Node.js** wrapper over native OS sandbox primitives
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anthropics/sandbox-runtime` | SPDX `Apache-2.0` | release `v0.0.84` | stars `7,604` | pushed `2026-12-18` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Wraps arbitrary shell commands and `MCP` servers with the `srt` prefix. |
| **TUI** | None | No interactive terminal interface exists. |
| **Desktop GUI** | None | No desktop app exists. |
| **IDE** | None | No standalone editor integration exists outside Claude Code hooks. |
| **Web** | None | No browser interface exists. |
| **Mobile** | None | No iOS or Android app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot interface exists. |

---

## Core Concepts and Technical Mechanisms

* **OS-native isolation:** Sandbox Runtime avoids container startup overhead and wraps child processes with kernel controls.
* **macOS backend:** On macOS, `srt` invokes `sandbox-exec` with dynamic Seatbelt profile rules.
* **Linux backend:** On Linux, `srt` uses `bubblewrap` with network namespace isolation.
* **Windows backend:** Early Windows support relies on Windows Filtering Platform (`WFP`), write-restricted tokens, and NTFS ACLs rather than full AppContainer parity.
* **Filesystem rules:** Default policies block writes to sensitive paths such as `.git/hooks` and core config files.
* **Network proxy rules:** Egress filters enforce domain allowlists, wildcard patterns, and Unix socket allowlists.
* **TLS inspection option:** An experimental proxy creates an ephemeral certificate authority to mask credentials on HTTPS traffic.
* **MCP server isolation:** Users wrap local `MCP` stdio servers with `srt` to limit file and network access.

---

## Architectural Trade-offs and Limitations

* **Node.js runtime overhead:** Every sandboxed command launches through a Node.js wrapper rather than a static Rust binary.
* **Windows AppContainer gap:** Write-restricted tokens and `WFP` rules require careful ACL upkeep. They lack the clean package identity boundary of a full `AppContainer` profile or microVM.
* **Deprecated macOS CLI:** Apple marks `sandbox-exec` as deprecated, which creates long-term OS compatibility risk.
* **No unified ADE policy:** Rules live in standalone JSON files without `Cedar` verification, audit ledgers, or worktree awareness.
* **Experimental status:** The repository carries an experimental label, and TLS interception adds complex certificate trust risks.

---

## How Sharbh Surpasses or Uses This

### What Makes Sandbox Runtime Effective Today

* Proves that fast OS-native sandboxes replace heavy containers for many local agent commands.
* Sets sensible default write blocks for high-risk repository paths like `.git/hooks`.
* Extends process isolation to local `MCP` servers with one command prefix.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero Node.js cold start:** `srx-sandbox` runs as native Rust inside `srxd` with millisecond policy setup and low RSS.
* **Typed Cedar policy engine:** `srx-policy` compiles declarative `Cedar` rules into platform-specific kernel filters without ad-hoc string templates.
* **Explicit Windows isolation:** Sharbh models Windows `AppContainer`, restricted tokens, and `WFP` egress rules with clear fallback diagnostics. It refuses to claim strict isolation when a host lacks `WFP` rights.
* **First-class credential vault:** `srx-proxy` swaps secrets outside the sandbox process without broad ephemeral MITM trust stores on the host.
* **Coherent Linux and macOS backends:** Sharbh uses `Landlock`, `seccomp`, and namespaces on Linux, plus native macOS sandbox profiles with runtime self-tests.

### Structural Weaknesses Sharbh Refuses to Inherit

* Node.js runtime cost on every shell tool invocation.
* Fragile string-built Seatbelt profiles and undocumented Windows `AppContainer` or `WFP` gaps.
* Experimental certificate-authority MITM flows that weaken TLS trust guarantees.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
