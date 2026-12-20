# Restate (`restatedev/restate`)

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [restatedev/restate](https://github.com/restatedev/restate)
* **Access & License:** Source-available, **`BSL-1.1`** for core server (GitHub SPDX `NOASSERTION`; converts to **Apache-2.0** 4 years after each release); client SDKs **MIT**
* **Language / Stack:** **Rust** single-binary partitioned log-centric server (Tokio) + polyglot SDKs (TypeScript, Python, Java, Go, Rust)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Restate** (`restatedev/restate`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `restatedev/restate` | SPDX `NOASSERTION` | release `v1.8.2` | stars `4,850` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Restate combines a partitioned log-centric Rust runtime with durable Virtual Objects so distributed services and AI agent loops recover deterministically from crashes without external queue databases.

* **Single-binary runtime:** Ships coordinator, partitioned log storage, ingress router, and `RocksDB`-backed metadata inside one Rust executable with zero external history DB dependencies.
* **Three service primitives:** Organizes application code into stateless `Basic Services`, stateful keyed `Virtual Objects`, and multi-step `Workflows`.
* **Key-scoped Virtual Objects:** Acts as durable actors holding isolated key-value state (`ctx.get`, `ctx.set`, `ctx.clear`) journaled atomically alongside execution steps.
* **Race-free sequential execution:** Queues concurrent invocations targeting the same `Virtual Object` key sequentially to avoid manual distributed locks.
* **Step journaling & replay:** Records RPC results, timers (`ctx.sleep`), `awakeables`, and state mutations inside an append-only journal for exact replay on handler restart.
* **Leader-aware ingress routing:** Routes incoming `HTTP/2` and `gRPC` requests directly to the node owning the target key's partition (`--partition`).
* **Polyglot push-based SDKs:** Invokes user handlers over `HTTP/2` or `AWS Lambda` (`ctx.run`, `ctx.service_client`) rather than forcing long-lived polling workers like `Temporal`.
* **BSL-1.1 Change Date rule:** Automatically converts each published version to `Apache-2.0` 4 years after its release date (`LICENSE`).
* **Additional Use Grant:** Permits free internal production use while forbidding a commercial `Public Restate Platform Service` for third parties.
* **AI agent durability hooks:** Provides `ctx.awakeable` for human-in-the-loop approvals, durable retries across flaky LLM calls, and session-keyed agent state (`restate-server`).

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | `restate-server` runtime daemon and `restate` admin/inspection CLI. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No desktop app. |
| IDE | Not shipped | No editor extension. |
| Web | Supported | Built-in Web UI for inspecting invocations, journals, services, and Virtual Object state. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Runtime config & env vars:** `RESTATE_CONFIG`, `RESTATE_ROLES`, `RESTATE_NODE_NAME`, and `RESTATE_CLUSTER_NAME` configure multi-node partitions and roles via TOML or env overrides.
* **SDK clients:** `MIT`-licensed Rust, TypeScript, Python, Java, and Go SDKs expose `ctx.run`, `ctx.get`, `ctx.set`, and durable `awakeable` primitives.
* **Deployment wrappers:** Official Helm charts, Docker images, and AWS Lambda deployment adapters target Kubernetes and serverless hosts.

---

## Architecture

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

## Empirical Metrics & Benchmarks

* **Latency & throughput profile:** Restate's comparative benchmarks report tens of thousands of actions/sec with low single-digit to double-digit millisecond p50/p99 latencies on transactional workflows (upstream-published claims; independent ADE inner-loop numbers `unmeasured`).
* **Repository baseline:** `v1.8.2` carries `4,850` GitHub stars with active commits pushed `2026-12-19`.
* **License conversion delay:** Each release remains restricted under `BSL-1.1` for `4` years before converting to `Apache-2.0`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Non-OSI `BSL-1.1` server license:** Fails Sharbh's `MIT` license allowlist (`AGENTS.md` Section 1) and blocks embedding or distributing the server inside open-source platforms.
* **Multi-service platform prohibition:** The Additional Use Grant bars third-party managed hosting of Restate services, creating legal risk for multi-tenant SaaS adopters.
* **4-year conversion lag:** Waiting 4 years for `Apache-2.0` conversion leaves current runtime features permanently behind source-available terms.
* **Operational split with MIT SDKs:** Developers often see `MIT` on client SDK repos and miss that the required server binary carries `BSL-1.1` (`SPDX NOASSERTION`).
* **Replay determinism requirements:** Non-deterministic side effects outside `ctx.run` still corrupt journal replay if developers bypass SDK wrappers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean single-binary Rust architecture demonstrating low-latency partitioned journaling and lock-free keyed Virtual Objects.
* Push-based invocation model avoids heavyweight external databases required by older orchestrators.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh performs zero bundling, linking, or code copying from the `BSL-1.1` Restate server inside its `MIT` core.
* **SQLite-native local durability:** Sharbh journals per-step agent checkpoints, tool results, and approval awakeables directly inside transactional `rusqlite` tables in `srx-kernel.db` under `MIT`.
* **Permissive scale-out option:** Teams needing distributed multi-node durable orchestration use optional `Temporal` (`MIT`, see [Temporal dossier](../temporal/README.md)) as external `Interop`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Taking `BSL-1.1` source-available server dependencies inside an `MIT` local-first ADE.
* Requiring a separate cluster server daemon for single-developer local agent checkpointing.

---

## Primary Sources

* [restatedev/restate GitHub repository](https://github.com/restatedev/restate)
* [Restate official website and architecture docs](https://restate.dev)
* [Restate BSL-1.1 license text](https://github.com/restatedev/restate/blob/main/LICENSE)
* [Restate comparative benchmark reports](https://restate.dev/blog/)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B, Section 17.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Temporal Dossier](../temporal/README.md)
* [Design Directory Index](../README.md)
