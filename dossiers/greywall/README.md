# Greywall

* **Category:** Section 5. Cloud ADEs, Sandboxes & Local OS Isolation Primitives
* **Source / Distribution:** `https://github.com/greyhavenhq/greywall` (`greywall`, `greyproxy`, `greywatch`)
* **Access & License:** **Apache-2.0**
* **Language / Stack:** Native Linux and macOS sandbox CLI with companion transparent proxy
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GreyhavenHQ/greywall` | SPDX `Apache-2.0` | release `v0.3.7` | stars `322` | pushed `2026-10-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `greywall`, `--learning`, and `--watch` (`greywatch`) modes for local commands. |
| **TUI** | None | No native terminal UI dashboard exists. |
| **Desktop GUI** | None | No desktop app exists. |
| **IDE** | None | No editor integration or LSP client exists. |
| **Web** | Partial | `greyproxy` provides a live browser dashboard for traffic audits and approvals. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot interface exists. |

---

## Core Concepts and Technical Mechanisms

* **Deny-by-default sandbox:** Greywall blocks host filesystem access, network egress, and risky commands outside the active project folder.
* **Transparent network proxy:** `greyproxy` captures sandbox traffic through Linux namespaces or TUN interfaces as SOCKS5 and DNS flows.
* **Live approval dashboard:** Operators view, allow, or block outbound requests in real time through a local web dashboard.
* **Credential substitution:** `greyproxy` injects API keys at the HTTP layer so raw secrets never enter the agent process.
* **Trace learning mode:** The `--learning` flag runs commands under `strace` on Linux or `eslogger` on macOS.
* **Template output:** Learning mode condenses observed file paths and network domains into a JSON policy profile.
* **Watch mode:** `greywatch` runs with permissive filesystem and `*/*` network rules to observe traffic before policy lock-down.

---

## Architectural Trade-offs and Limitations

* **Permissive `strace` learning trap:** Learning mode observes every path an agent touches during one run. Overbroad paths such as `~/.ssh`, cache roots, or `*` domains can enter the generated allowlist.
* **Silent drift in watch mode:** Agents under permissive `*/*` watch mode expose the host before operators apply denials.
* **Platform privilege needs:** `eslogger` on macOS and TUN or `strace` setup on Linux require elevated host permissions.
* **Separate web control plane:** Traffic approvals live in a standalone browser UI rather than inside the ADE surface.
* **Untrusted repo risk:** Generated profiles risk wide rules if users generate them inside hostile repositories.

---

## How Sharbh Surpasses or Uses This

### What Makes Greywall Effective Today

* Enforces deny-by-default kernel isolation without Docker containers.
* Keeps raw API keys outside sandboxed agent processes through proxy-side secret injection.
* Gives operators live visibility into outbound domains and HTTP traffic.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Native `srx-proxy` vault:** Sharbh injects scoped credentials inside its pure-Rust daemon proxy with strict host allowlists and zero raw secret env vars.
* **Fail-closed policy synthesis:** `srx-policy` never auto-trusts `strace` output. It treats trace data as untrusted suggestions that require explicit human diff approval.
* **Sensitive-path blocklists:** Sharbh hard-blocks credential directories, SSH keys, and shell startup files even during observation runs.
* **Unified ADE approvals:** Outbound domain requests surface inside `srx-ui` across CLI, TUI, Desktop GUI, Web, and Mobile.
* **Zero permissive watch default:** Sharbh rejects `*/*` allow-all observation defaults for untrusted repositories.

### Structural Weaknesses Sharbh Refuses to Inherit

* Permissive `strace` learning profiles that encode accidental host reads into permanent allowlists.
* Broad `*/*` watch modes that expose secrets before lockdown.
* Disconnected browser-only dashboards outside the main ADE control plane.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 5)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
