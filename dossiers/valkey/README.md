# Valkey

* **Category:** Section 10. Database, Schema, Migration & Data-Engineering Agents (Domain B)
* **Source / Distribution:** [valkey-io/valkey](https://github.com/valkey-io/valkey) *(`valkey.io`)*
* **Access & License:** Open-source, **BSD-3-Clause** (`COPYING`, `REUSE.toml`, `LICENSES/`)
* **Language / Stack:** **C** (`CMakeLists.txt` 3.24+ / `Makefile`) in-memory distributed key-value and cache server (optional `BUILD_LUA`, `BUILD_ZSTD`, Sentinel, Cluster, RDMA)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Valkey** (`valkey-io/valkey`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `valkey-io/valkey` | SPDX `BSD-3-Clause` | release `9.2.2` | stars `28,143` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `valkey-server`, `valkey-cli`, `valkey-sentinel`, and `valkey-benchmark` across Linux, macOS, FreeBSD, NetBSD, and OpenBSD. |
| **TUI** | None | Interactive CLI REPL only. |
| **Desktop GUI** | None | Headless server daemon. |
| **IDE** | None | Accessed via external database clients and RESP2/RESP3 drivers. |
| **Web** | None | No built-in web admin UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Build options (`CMakeLists.txt`):** Supports `BUILD_LUA` (`static` default, `module`, or `no`), `BUILD_ZSTD` (`no` default, streaming RDB/replication compression), `BUILD_UNIT_GTESTS`, and RDMA testing (`runtest-rdma`).
* **REUSE license governance:** Ships `REUSE.toml` and `LICENSES/` directory tracking file-level `BSD-3-Clause` compliance alongside `GOVERNANCE.md` and `AGENTS.md`.
* **Triple-branch security releases (`2026-12-09`):** Simultaneously ships `9.2.2`, `9.1.5`, and `9.0.9` patching eight CVEs (`CVE-2026-125939` through `CVE-2026-125947`, excluding `125942`).
* **Module & cluster runners:** Ships `runtest-cluster`, `runtest-moduleapi`, `runtest-sentinel`, `valkey.conf`, and `sentinel.conf`.

---

## Core Concepts and Technical Mechanisms

* **Clean `BSD-3-Clause` Redis fork:** Formed under Linux Foundation governance right before Redis changed licenses, preserving permissive open-source reuse (unlike `DSAL`-restricted `dragonfly`).
* **Native data-structure server:** Serves strings, hashes, lists, sets, sorted sets, streams, and extensible C/Rust loadable modules over RESP2/RESP3.
* **Replication, Cluster & Sentinel HA:** Includes diskless replication (`repl-diskless-load swapdb`), slot migration (`CLUSTER MIGRATESLOTS`), AOF persistence, and Sentinel failover monitoring.
* **Optional Lua engine (`BUILD_LUA`):** Bundles Lua scripting by default (`static`), which expands memory-safety exposure — several `9.2.2` CVEs involved Lua/debugger states.
* **C memory-safety reality (`9.2.2`):** Patched use-after-free, heap buffer overflow, integer overflow, and Sentinel credential-disclosure CVEs on `2026-12-09` (`CVE-2026-125939`–`125947`).
* **Why Sharbh uses it as Interop:** Sharbh stores local agent state in pure-Rust embedded stores (`srx-audit.db`) and treats Valkey (`BSD-3-Clause`) strictly as an optional out-of-process cache/KV target via RESP client `Interop`.

```mermaid
flowchart LR
    App["Target Repo Cache Layer"] --> Sbx["srx-sandbox (RESP2/RESP3 Client)"]
    Sbx -.->|"Optional Interop (TLS + ACL)"| VK["Valkey 9.2.2 (BSD-3-Clause)"]
    VK --> HA["Cluster / Sentinel / AOF"]
```

---

## Release Notes and Feature Evolution

* **`9.2.2` (`2026-12-09`, pushed `2026-12-23`, `28,143` stars, `BSD-3-Clause`):** Security release patching `CVE-2026-125939` (script debugger UAF test), `CVE-2026-125940` (`RESTORE` hash expired-field UAF), `CVE-2026-125941` (4 GiB arg-splitter heap overflow via `FUNCTION RESTORE`), `CVE-2026-125943` (debugger print heap overflow), `CVE-2026-125944` (Sentinel hello password disclosure), `CVE-2026-125945` (Sentinel newline config injection), `CVE-2026-125946` (`HSETEX` int overflow), and `CVE-2026-125947` (Lua `CLUSTER REPLICATE NO ONE` UAF); fixes `SET ... GET` `IFEQ`/`IFNE` divergence and `swapdb` crash.
* **`9.1.5` (`2026-12-09`):** Backports the same `2026-12-09` security batch onto the `9.1` branch.
* **`9.0.9` (`2026-12-09`):** Backports the same `2026-12-09` security batch onto the `9.0` branch.

---

## Application Settings, Keybindings, and Configuration Schema

* **License & build files:** `COPYING` (`BSD-3-Clause`, Copyright 2024–present Valkey contributors; 2006–2020 Redis Ltd.), `REUSE.toml`, `CMakeLists.txt` (`3.24+`), `Makefile`.
* **Runtime configuration:** `valkey.conf` (bind, TLS, ACLs, AOF, `repl-diskless-load`), `sentinel.conf` (quorum, auth, hostnames).
* **OpenSSF tracking:** Root `README.md` badges OpenSSF Scorecard and Codecov.

---

## Developer Workflow Analysis

1. **Out-of-process `Interop` only:** Connect to user-managed or containerized Valkey instances over RESP2/RESP3 with TLS and scoped ACLs.
2. **Enforce patch floor:** Alert operators running `< 9.2.2` / `< 9.1.5` / `< 9.0.9` due to Sentinel password disclosure and memory-corruption CVEs.
3. **Disable Lua scripting when unused:** Build or configure instances with `BUILD_LUA=no` or ACL restrictions against `EVAL`/`FUNCTION RESTORE` in untrusted workloads.
4. **Never link C server code:** Keep Sharbh core free of C server code and embedded daemons.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `28,143` stars on `valkey-io/valkey` (`BSD-3-Clause`), release `9.2.2`.
* **Throughput benchmarks:** `Unmeasured` inside Sharbh's harness.

---

## Security Posture, CVEs, and User Pain Points

* **Eight CVEs patched in `9.2.2` (`2026-12-09`):** Demonstrates classic C memory-safety risks (use-after-free, heap buffer overflow, integer overflow) plus Sentinel auth disclosure (`CVE-2026-125944`) and config injection (`CVE-2026-125945`).
* **Lua & `RESTORE` surface:** Untrusted clients sending `FUNCTION RESTORE`, `RESTORE`, or script-debugger commands triggered half of the `9.2.2` advisories.
* **Network exposure hazard:** Historically default-unauthenticated Redis/Valkey deployments suffer compromise if bound to `0.0.0.0` without ACLs and TLS.
* **User pain points:** Operating Sentinel/Cluster topology safely requires disciplined TLS, ACLs, and rapid patch-day rollouts across three minor branches.

---

## SWOT Analysis

* **Strengths:** Clean `BSD-3-Clause` license (`REUSE.toml`), Linux Foundation governance, `28,143` stars, fast multi-branch CVE patching (`9.2.2`/`9.1.5`/`9.0.9`), and full Redis protocol compatibility.
* **Weaknesses:** Written in C (recurring UAF/overflow CVE classes); optional Lua engine widens attack surface; external daemon footprint.
* **Opportunities:** Permissive OSS `Interop` cache target for Sharbh users migrating off source-available Redis or `DSAL`-restricted `dragonfly`.
* **Threats:** Competes with `dragonfly` (higher multi-thread claims, `DSAL` license) and managed cloud Redis-compatible services.

---

## Competitive Positioning and TCO

| Dimension | Valkey (`9.2.2`) | Sharbh Local State (`srx-audit.db`) |
| --- | --- | --- |
| Primary license | `BSD-3-Clause` | Clean-room `MIT` core |
| Implementation | C (`CMakeLists.txt` / `Makefile`) | Pure Rust (`Edition 2024`) |
| Memory safety | Manual C (`8` CVEs on `2026-12-09`) | Safe Rust default |
| Licensing risk | Permissive (`REUSE.toml`) | Permissive `MIT` |
| Topology | Standalone / Sentinel / Cluster | Embedded zero-daemon store |
| Role in Sharbh | Optional cache/KV `Interop` | Native local ADE state |

* **Operational TCO:** Avoids embedding a C server daemon in Sharbh while giving enterprises a license-clean `BSD-3-Clause` KV target.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Backend engineer:** Wants a permissive `BSD-3-Clause` RESP2/RESP3 cache and data-structure server compatible with existing Redis clients.
* **Platform operator:** Wants predictable multi-branch security patches (`9.2.2`/`9.1.5`/`9.0.9`), OpenSSF visibility, and Linux Foundation governance.
* **Security team:** Wants TLS, ACLs, disabled `EVAL`/`FUNCTION RESTORE` for untrusted apps, and fast CVE upgrade alerts.
* **Switching costs:** Low from Redis `7.2`; zero for Sharbh core because Valkey remains optional out-of-process `Interop`.

---

## STRIDE Threat Model

| Category | Risk in Valkey (`9.2.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| --- | --- | --- |
| **Spoofing** | Sentinel hello redirects monitor (`CVE-2026-125944`) | Require `9.2.2+` + mutual TLS |
| **Tampering** | Newline injects Sentinel config (`CVE-2026-125945`) | Validate hostnames + patch floor |
| **Repudiation** | Shared default user hides caller | Require per-service ACLs + audit logs |
| **Information Disclosure** | Sentinel leaks primary password | Redact credentials + upgrade to `9.2.2+` |
| **Denial of Service** | 4 GiB arg overflow / UAF crashes server | Bound client payload + restrict `RESTORE` |
| **Elevation of Privilege** | Lua/debugger UAF (`CVE-2026-125939`/`43`/`47`) | Deny `EVAL`/`SCRIPT DEBUG` via ACLs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Instance runs `< 9.2.2` / `< 9.1.5` / `< 9.0.9` | 8 known CVEs | Critical | `INFO server` probe | Warn and block unsafe prod connections |
| `valkey.conf` binds public interface w/o ACL | Exposed KV store | Critical | Bind/ACL lint | Default loopback + ACL + TLS |
| Lua scripting enabled for untrusted clients | UAF / sandbox break | High | ACL check | Restrict `EVAL`/`FUNCTION` commands |
| `swapdb` crash during slot migration | Replica downtime | Medium | Release check | Pin `9.2.2+` fix (`#5143`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Backend engineers, cloud-native operators, and enterprises wanting a permissive `BSD-3-Clause` Redis-compatible key-value store. |
| **Positioning & Messaging** | Markets the Linux Foundation-stewarded, truly open-source data-structure server (`valkey.io`, `9.2.2`) free from source-available license traps. |
| **Distribution & Acquisition Channels** | Distributed via `valkey-io/valkey` (`28,143` stars), Linux distros, Docker, Helm, and managed cloud offerings (AWS, GCP, Aiven, etc.). |
| **Pricing, Packaging & Monetization** | Free `BSD-3-Clause` software (`$0`); third-party cloud vendors sell managed hosting. Cloud vendor ARR is `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Ecosystem replacement motion: drop-in migration from Redis `7.2` backed by major cloud providers and Linux Foundation governance. |
| **Ecosystem, Partnerships & Moats** | Multi-vendor stewardship, `REUSE.toml` license hygiene, drop-in RESP compatibility, and synchronized multi-branch security patching. |
| **Retention, Expansion & Risks** | Deep cloud support reduces fork risk; C memory-safety CVE cadence (`9.2.2` patched 8 CVEs) and `dragonfly` benchmarks remain ongoing pressures. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility positioning:** Treat Valkey (`BSD-3-Clause`) as the preferred permissive KV `Interop` target over `DSAL`-restricted `dragonfly` or source-available Redis.
* **Zero-lock-in land-and-expand path:** Keep Sharbh core state pure-Rust embedded while helping backend teams test and harden Valkey integrations inside `srx-sandbox`.
* **Boundary messaging:** Flag `< 9.2.2` / `< 9.1.5` / `< 9.0.9` deployments immediately and enforce loopback/TLS/ACL defaults with Lua disabled where unused (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes Valkey Effective Today

* Offers `BSD-3-Clause` license clarity under Linux Foundation stewardship (`28,143` stars, `9.2.2`), `REUSE.toml` compliance, Redis drop-in compatibility, and rapid triple-branch security patching.

### How Sharbh Outperforms or Uses It

* **Preferred KV `Interop`:** Connects optionally over RESP2/RESP3 when user projects require an external cache, ahead of `Disqualified` `dragonfly`.
* **Pure-Rust local state:** Keeps Sharbh's own audit and session stores memory-safe and daemon-free inside `srx-audit.db`.
* **Security-floor guardrails:** Warns on unpatched `< 9.2.2` servers and recommends ACL restrictions against `EVAL`/`RESTORE`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Writing core state stores in manual-memory C with recurring UAF/overflow CVE batches (`9.2.2`).
* Leaving Sentinel, `EVAL`, or `FUNCTION RESTORE` reachable to untrusted clients.
* Bundling an external cache daemon inside local developer workstations.

---

## Primary Sources

* [valkey-io/valkey Repository (BSD-3-Clause)](https://github.com/valkey-io/valkey)
* [Valkey Official Website](https://valkey.io)
* [Valkey `9.2.2` Release Notes](https://github.com/valkey-io/valkey/releases/tag/9.2.2)
* [Valkey `CMakeLists.txt`](https://github.com/valkey-io/valkey/blob/unstable/CMakeLists.txt)

---

## Cross-References

* [Dragonfly Dossier](../dragonfly/README.md)
* [Turso Dossier](../turso/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 10)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
