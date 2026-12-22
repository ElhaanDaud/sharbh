# Restate (`restatedev/restate`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [restatedev/restate](https://github.com/restatedev/restate)
* **Access & License:** Source-available, **`BSL-1.1`** for core server (GitHub SPDX `NOASSERTION`; converts to **Apache-2.0** 4 years after each release); client SDKs **MIT**
* **Language / Stack:** **Rust** single-binary partitioned log-centric server (Tokio) + polyglot SDKs (TypeScript, Python, Java, Go, Rust)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Restate** (`restatedev/restate`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `restatedev/restate` | SPDX `NOASSERTION` | release `v1.8.2` | stars `4,851` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `restate-server` runtime daemon and `restate` admin/inspection CLI. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | No editor extension. |
| **Web** | Partial | Built-in Web UI for inspecting invocations, journals, services, and Virtual Object state. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No TV interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Runtime config & env vars:** `RESTATE_CONFIG`, `RESTATE_ROLES`, `RESTATE_NODE_NAME`, and `RESTATE_CLUSTER_NAME` configure multi-node partitions and roles via TOML or env overrides.
* **SDK clients:** `MIT`-licensed Rust, TypeScript, Python, Java, and Go SDKs expose `ctx.run`, `ctx.get`, `ctx.set`, and durable `awakeable` primitives.
* **Deployment wrappers:** Official Helm charts, Docker images, and AWS Lambda deployment adapters target Kubernetes and serverless hosts.

---

## Core Concepts & Technical Mechanisms

Restate combines a partitioned log-centric `Rust` runtime with durable `Virtual Objects` so distributed services and AI agent loops recover deterministically from crashes without external queue databases.

* **Single-binary runtime:** Ships coordinator, partitioned log storage, ingress router, and `RocksDB`-backed metadata inside one `Rust` (`Tokio`) executable with zero external history DB dependencies.
* **Three service primitives:** Organizes application code into stateless `Basic Services`, stateful keyed `Virtual Objects`, and multi-step `Workflows`.
* **Key-scoped `Virtual Objects`:** Acts as durable actors holding isolated key-value state (`ctx.get`, `ctx.set`, `ctx.clear`) journaled atomically alongside execution steps.
* **Race-free sequential execution:** Queues concurrent invocations targeting the same `Virtual Object` key sequentially to avoid manual distributed locks.
* **Step journaling & replay:** Records RPC results, timers (`ctx.sleep`), `awakeables`, and state mutations inside an append-only journal for exact replay on handler restart.
* **Leader-aware ingress routing:** Routes incoming `HTTP/2` and `gRPC` requests directly to the node owning the target key's partition (`--partition`).
* **Polyglot push-based SDKs:** Invokes user handlers over `HTTP/2` or `AWS Lambda` (`ctx.run`, `ctx.service_client`) rather than forcing long-lived polling workers like `Temporal`.
* **`BSL-1.1` Change Date rule:** Converts each published version to `Apache-2.0` 4 years after its release date (`LICENSE`).
* **Additional Use Grant:** Permits free internal production use while forbidding a commercial `Public Restate Platform Service` for third parties.
* **AI agent durability hooks:** Provides `ctx.awakeable` for human-in-the-loop approvals, durable retries across flaky LLM calls, and session-keyed agent state (`restate-server`).

```mermaid
flowchart LR
    Caller["Client / Webhook"] --> Ingress["Leader-Aware HTTP/2 Ingress"]
    Ingress --> Log["Partitioned Durable Log (Rust Single Binary)"]
    Log --> Obj["Virtual Objects (Sequential Per Key)"]
    Log --> Wf["Workflows & Basic Services"]
    Log --> Invoker["Push Invoker (HTTP/2 / Lambda)"]
    Invoker --> SDK["MIT Polyglot SDK Worker"]
```

---

## Release Notes and Feature Evolution

* **`v1.8.2` (pushed `2026-12-19`, `4,850` stars):** Active `BSL-1.1` server release adding durable `awakeables`, `Virtual Objects`, and `HTTP/2` push invocation with `MIT` polyglot SDKs.
* **License lag:** GitHub SPDX reports `NOASSERTION` on the core server repo; each release waits `4` years before converting to `Apache-2.0`.
* **Sharbh intake status (verified `2026-12-20`):** Permanently `Disqualified` from Sharbh's `MIT` Cargo graph and release archives.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Env Var | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `RESTATE_CONFIG` | TOML / env | Multi-node partition & storage config | Single local `srx-kernel.db` (`SQLite`) |
| `RESTATE_ROLES` | Cluster | Assigns log/ingress/worker roles | Embedded in single `srxd` daemon |
| `RESTATE_NODE_NAME` / `CLUSTER_NAME` | Identity | Cluster membership identifiers | Local node ID + `iroh` key |
| `--partition` | Routing | Leader-aware key partition routing | Transactional `SQLite` lease keys |
| `ctx.awakeable` | SDK (`MIT`) | Pauses workflow for human approval | Native `Cedar` approval queue in `srxd` |

---

## Developer Workflow Analysis

1. **Deploy server:** Operator starts `restate-server` (`BSL-1.1`) locally or via Helm/Docker with `RESTATE_CONFIG`.
2. **Write handler:** Developer authors `Virtual Objects` or `Workflows` using `MIT` SDK primitives (`ctx.run`, `ctx.get`, `ctx.set`, `ctx.awakeable`).
3. **Inspect journal:** Team monitors invocations and retries via `restate` CLI or the built-in Web UI.
4. **Sharbh approach:** Journals per-step checkpoints, tool results, and approval awakeables directly inside transactional `rusqlite` tables in `srx-kernel.db` under `MIT`, with optional `Temporal` (`MIT`) `Interop` for cluster scale-out.

---

## Empirical Metrics and Benchmarks

* **Latency & throughput profile:** Restate's comparative benchmarks report tens of thousands of actions/sec with low single-digit to double-digit millisecond p50/p99 latencies on transactional workflows (upstream-published claims; independent ADE inner-loop numbers `Unmeasured`).
* **Repository baseline:** `v1.8.2` carries `4,850` GitHub stars with active commits pushed `2026-12-19`.
* **License conversion delay:** Each release remains restricted under `BSL-1.1` for `4` years before converting to `Apache-2.0`.

---

## Security Posture, CVEs, and User Pain Points

* **Non-OSI `BSL-1.1` server license:** Fails Sharbh's `MIT` license allowlist (`AGENTS.md` Section 1) and blocks embedding or distributing the server inside open-source platforms.
* **Multi-service platform prohibition (pain point):** The Additional Use Grant bars third-party managed hosting of Restate services, creating legal risk for multi-tenant SaaS adopters.
* **`4`-year conversion lag:** Waiting `4` years for `Apache-2.0` conversion leaves current runtime features permanently behind source-available terms.
* **Operational split with `MIT` SDKs (pain point):** Developers see `MIT` on client SDK repos and miss that the required server binary carries `BSL-1.1` (`SPDX NOASSERTION`).
* **Replay determinism requirements:** Non-deterministic side effects outside `ctx.run` corrupt journal replay if developers bypass SDK wrappers.
* **CVEs and advisories:** No major NVD CVE entries verified specifically for `restatedev/restate` `v1.8.2` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong single-binary `Rust` (`Tokio` + `RocksDB`) durable execution (`4,850` stars, `v1.8.2`); clean `Virtual Objects`, `awakeables`, and push `HTTP/2` SDKs. |
| **Weaknesses** | Core server carries non-OSI `BSL-1.1` (`4`-year lag to `Apache-2.0`); Additional Use Grant blocks third-party hosting; `MIT` SDK vs `BSL-1.1` server confusion. |
| **Opportunities** | Implementing lightweight crash-safe checkpoint journaling and `awakeable` approvals directly inside `rusqlite` `srx-kernel.db` under pure `MIT`. |
| **Threats** | Accidental `BSL-1.1` contamination in `MIT` core and replay-determinism corruption from unwrapped side effects. |

### Strategic Takeaways

* **SO:** Journal per-step agent checkpoints, tool results, and approval `awakeables` inside transactional `rusqlite` `srx-kernel.db` (`FF-ORC-002`).
* **WO:** Route distributed multi-node durable orchestration strictly to optional permissive `Temporal` (`MIT`) `Interop`.
* **ST:** Exclude `BSL-1.1` `restate-server` code and binaries strictly via `cargo-deny` (`ADR-0001`, `ADR-0006`).
* **WT:** Keep single-developer local checkpointing zero-cluster with zero external `RocksDB`/partition server required.

---

## Competitive Positioning and TCO

| Dimension | `Restate` (`BSL-1.1` Server) | `Temporal` (`MIT` `Interop`) | `Sharbh` (`srx-kernel.db`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `BSL-1.1` (`4`-yr lag) | `MIT` (optional `Interop`) | `MIT` core (`$0`) | Pure `MIT` |
| **Idle Footprint** | Standalone `RocksDB` server | Multi-service cluster | Embedded in `<50 MB` `srxd` | Zero extra daemon |
| **Offline / Air-Gap** | Local server binary | Self-hostable cluster | Full `AirgapLocal` default | Single binary |
| **Hosting Rights** | Restricted (no 3rd-party SaaS) | Unrestricted `MIT` | Unrestricted `MIT` | Zero legal trap |
| **Sharbh Status** | **Disqualified** (`BSL-1.1`) | Optional `Interop` | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Agent Platform Eng** | Resume crashed agent loops cleanly. | `BSL-1.1` blocks product bundling. | Zero; use `SQLite` checkpoints. | Native `srx-kernel.db` journaling. |
| **Compliance Officer** | Clear server + SDK license rights. | `MIT` SDK hides `BSL-1.1` server. | Zero; excluded from Cargo graph. | Single `MIT` pure-Rust codebase. |
| **Distributed Systems Eng** | Scale durable workflows multi-node. | Additional Use Grant limits hosting. | Low via `Temporal` `MIT`. | Optional `Temporal` `Interop`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `awakeable` resumes sensitive task. | Cluster ingress auth config. | `Cedar` + signed human approval. |
| **Tampering** | Side effect outside `ctx.run` breaks replay. | SDK determinism guide. | Immutable `srx-audit.db` receipts. |
| **Repudiation** | Disputed step replay after crash recovery. | Append-only journal. | Hash-chained `srx-audit.db` timeline. |
| **Information Disclosure** | Journal stores unredacted secret responses. | Self-hosted `RocksDB`. | Pre-persist `srx-redact` masking. |
| **Denial of Service** | Unbounded journal growth fills disk. | Partition/retention config. | Retention pruning + Broker caps. |
| **Elevation of Privilege** | Push invoker calls unauthenticated endpoint. | TLS / network policy. | Fail-closed local UDS + `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`BSL-1.1` server bundled in `MIT` ADE** | Critical | Low | Legal compliance breach | `cargo-deny` / audit | Reject PR; keep pure `MIT` core. |
| **Non-deterministic replay divergence** | High | Medium | Corrupted workflow state | Replay mismatch | Idempotency keys + `srx-kernel.db`. |
| **Unredacted secrets in durable journal** | High | Medium | Credential exposure on disk | Secret scan | `srx-redact` before checkpoint write. |
| **SDK/server license mismatch surprise** | Medium | High | Blocked commercial launch | Compliance review | Disclose `BSL-1.1` server prominently. |
| **Extra daemon overhead for local dev** | Low | High | Unneeded ops burden | RSS / port check | Embedded `rusqlite` in `srxd`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Distributed backend and agent-platform engineers who need crash-safe stateful `Virtual Objects`, `Workflows`, and `ctx.awakeable` pauses without external queue DBs. |
| **Positioning & Messaging** | Single-binary `Rust` (`Tokio` + `RocksDB`) partitioned log engine that runs durable push-based `HTTP/2` and Lambda execution with `MIT` polyglot SDKs. |
| **Distribution & Acquisition Channels** | GitHub (`4,851` stars, `v1.8.2`), Docker images, official Kubernetes Helm charts, AWS Lambda adapters, and comparative Temporal latency benchmarks. |
| **Pricing, Packaging & Monetization** | Source-available `BSL-1.1` server (converts to `Apache-2.0` after `4` years) with Additional Use Grant limits on third-party managed hosting; commercial terms `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Developers adopt `MIT` Rust/TS/Python/Go/Java SDKs and self-host `restate-server` internally, which steers multi-tenant or managed platform needs toward vendor deals. |
| **Ecosystem, Partnerships & Moats** | Low-latency single-binary `RocksDB` journal design and `HTTP/2` push invocation avoid long-lived poll workers, though `BSL-1.1` slows broad OSS platform adoption. |
| **Retention, Expansion & Risks** | Non-OSI `BSL-1.1` (`SPDX NOASSERTION`), `4`-year `Apache-2.0` lag, Additional Use Grant SaaS trap, and `MIT` SDK vs `BSL-1.1` server confusion block `MIT` redistribution. |

### Sharbh Counter-GTM Playbook

* **Clean-room `BSL-1.1` risk wedge:** Eliminate non-OSI `BSL-1.1` server exposure, `4`-year conversion lag, and the `MIT`-SDK versus `BSL-1.1`-server legal trap. Exclude `restate-server` via `cargo-deny` (`ADR-0001`, `ADR-0006`).
* **Pure-`MIT` migration path:** Journal per-step agent checkpoints, tool outputs, and approval `awakeables` natively in `rusqlite` `srx-kernel.db` inside `<50 MB` `srxd` (`FF-ORC-002`). Route multi-node scale-out strictly to optional `Temporal` (`MIT`) `Interop`.
* **Auditability and governance messaging:** Ship one unrestricted `MIT` pure-Rust codebase with `srx-redact` pre-persist secret masks, `Cedar` approval queues, and zero external `RocksDB` cluster daemon tax.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean single-binary Rust architecture showing low-latency partitioned journaling and lock-free keyed Virtual Objects.
* Push-based invocation model avoids heavyweight external databases required by older orchestrators.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh performs zero bundling, linking, or code copying from the `BSL-1.1` Restate server inside its `MIT` core (`ADR-0001`, `ADR-0006`).
* **SQLite-native local durability:** Sharbh journals per-step agent checkpoints, tool results, and approval awakeables directly inside transactional `rusqlite` tables in `srx-kernel.db` under `MIT` (`ADR-0002`, `ADR-0004`, `FF-ORC-002`).
* **Permissive scale-out option:** Teams needing distributed multi-node durable orchestration use optional `Temporal` (`MIT`, see [Temporal dossier](../temporal/README.md)) as external `Interop` (`ADR-0003`, `ADR-0005`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Taking `BSL-1.1` source-available server dependencies inside an `MIT` local-first ADE.
* Requiring a separate cluster server daemon for single-developer local agent checkpointing.

---

## Primary Sources

* [restatedev/restate GitHub repository](https://github.com/restatedev/restate)
* [Restate official website and architecture docs](https://restate.dev)
* [Restate BSL-1.1 license text](https://github.com/restatedev/restate/blob/main/LICENSE)
* [Restate comparative benchmark reports](https://restate.dev/blog/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Temporal Dossier](../temporal/README.md)
* [Design Directory Index](../README.md)
