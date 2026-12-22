# A2A (Linux Foundation)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [a2aproject/A2A](https://github.com/a2aproject/A2A)
* **Access & License:** Open-source, **Apache-2.0** (Linux Foundation / Agentic AI Foundation)
* **Language / Stack:** Open protocol specification (`JSON-RPC 2.0`, `HTTP+JSON/REST`, `gRPC`, `SSE`) with multi-language SDKs (`Python`, `Go`, `TypeScript`, `Java`, `.NET`, `Rust`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **A2A** (Linux Foundation)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `a2aproject/A2A` | SPDX `Apache-2.0` | release `v1.0.1` | stars `27,029` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

The Agent2Agent (A2A) protocol (`v1.0.1`) is a Linux Foundation open standard for cross-vendor discovery, authentication, and task delegation between independent AI agents. Launched by Google in April 2025 and transferred to the Linux Foundation in June 2025, it complements `MCP` (agent-to-tool) and `ACP` (editor-to-agent UI).

* **Agent Card discovery:** Publishes a signed JSON manifest detailing agent identity, endpoint URLs, supported transports, OAuth/security schemes, and declared skills (`/.well-known/agent-card.json` pattern).
* **Task lifecycle object:** Tracks asynchronous multi-turn work with a task ID, `contextId`, message history, and explicit states (`working`, `input-required`, `completed`, `failed`).
* **Message and Part model:** Wraps turns inside `Message` payloads carrying heterogeneous `Part` items for plain text, raw bytes, file URIs, or structured JSON data.
* **Artifact outputs:** Separates final deliverables (`Artifact`) from intermediate conversation turns so downstream pipelines consume typed outputs cleanly.
* **Opaque remote execution:** Coordinates peer agents across vendors without exposing internal prompts, memory graphs, private tools, or proprietary weights.
* **Three wire bindings:** Standardizes equivalent semantics across `JSON-RPC 2.0`, `HTTP+JSON/REST`, and `gRPC` so clients pick their native stack.
* **Streaming and webhooks:** Supports synchronous replies, polling, real-time `SSE` streaming, and asynchronous push-notification webhooks for long-running remote tasks.
* **Enterprise authentication:** Reuses standard web security primitives (`OAuth 2.0`, scoped tokens, bearer headers, and signed Agent Cards) rather than inventing a custom auth scheme.
* **Multi-language SDKs:** Ships official `a2aproject` SDKs covering Python (`a2a-sdk`), Go (`a2a-go`), TypeScript (`@a2a-js/sdk`), Java, C#/.NET, and Rust bindings.
* **Clear boundary vs `MCP`:** A2A delegates peer-to-peer sub-tasks across agents, while `MCP` binds a single agent to local tools, databases, and APIs.
* **Linux Foundation governance:** Neutral multi-vendor governance under the Agentic AI Foundation prevents single-vendor schema lock-in.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Partial | Reference samples and conformance CLI tools; no single standalone user desktop CLI. |
| TUI | None | Protocol specification and SDKs only. |
| Desktop GUI | None | No first-party GUI; surfaced through host ADEs or enterprise portals. |
| IDE | None | Exposed optionally by remote coding agents or IDE extensions. |
| Web | Partial | JSON/HTTP/REST/SSE specification with web-compatible discovery documents and docs portal. |
| Mobile | None | No mobile app; clients may speak HTTP/JSON bindings. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Transport parity:** Implementations may declare preferred bindings inside the Agent Card (`JSON-RPC 2.0`, `gRPC`, or `HTTP+JSON`) with optional streaming/push capability flags.
* **Extension URIs:** A2A v1.0 supports vendor-scoped extension declarations inside Agent Cards so optional metadata travels cleanly without breaking core validators.
* **Gateway integrations:** Enterprise stacks pair A2A endpoints with `agentgateway`, `kgateway`, or `Bifrost` for egress authorization, token auditing, and PII filtering.
* **Rust ecosystem:** Community and official Rust crates implement `serde`-typed Agent Cards, tasks, and HTTP/SSE clients, keeping wire parsing lightweight when needed.

---

## Architecture

```mermaid
flowchart LR
  Caller["Local Agent (Sharbh srx-agent)"] --> Gate["AgentPolicyGate + Cedar"]
  Gate --> Proxy["Optional agentgateway Proxy"]
  Proxy --> Card["Remote Agent Card Discovery"]
  Proxy --> Task["A2A v1.0 Task (JSON-RPC / HTTP / gRPC)"]
  Task --> Stream["SSE Stream or Push Webhook"]
  Stream --> Taint["Tainted Artifact (TrustRank + VerificationEnvelope)"]
```

* Sharbh places policy authorization, egress mediation, and taint tracking around every remote A2A boundary so opaque remote agents never gain implicit local trust.

---

## Release Notes and Feature Evolution

* **`v1.0.1` (`pushed 2026-12-16`, `27,010` stars, `Apache-2.0`, Linux Foundation / AAIF):** Standardizes `/.well-known/agent-card.json` discovery, `Task` lifecycles (`working`, `input-required`, `completed`, `failed`), typed `Artifact` outputs, extension URIs, and `JSON-RPC 2.0`, `HTTP+JSON`, and `gRPC` bindings.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Spec / Endpoint / Header | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Agent Card discovery** | `/.well-known/agent-card.json` | Signed manifest of skills, auth, and bindings | Verified peer manifest |
| **Wire bindings** | `JSON-RPC 2.0`, `HTTP+JSON`, `gRPC` | Equivalent task and message semantics | Same-host uses `UDS` instead |
| **Streaming & push** | `SSE` stream, push webhooks | Long-running async progress updates | Opt-in `srx-relay` / gateway |
| **Auth scheme** | `OAuth 2.0`, bearer headers, signed cards | Standard web auth primitives | `AgentPolicyGate` + `Cedar` |
| **Extension URIs** | Card extension declarations | Vendor-scoped metadata extensions | Strictly typed `serde` checks |

---

## Developer Workflow Analysis

1. **Discover peer:** Caller fetches and verifies the remote signed `/.well-known/agent-card.json` manifest.
2. **Dispatch task:** Caller submits a typed `Task` over `JSON-RPC 2.0`, `HTTP+JSON`, or `gRPC` through the egress proxy.
3. **Stream updates:** Caller reads `SSE` progress events and handles `input-required` interrupts cleanly.
4. **Taint artifacts:** Returned `Artifact` payloads enter `VerificationEnvelope` tagged with low `TrustRank` taint.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `27,010` GitHub stars, release `v1.0.1`, pushed `2026-12-16`, license `Apache-2.0`.
* **Local vs remote overhead:** Protocol specification adds HTTP/gRPC framing, TLS, and Agent Card discovery overhead; Sharbh reserves A2A strictly for cross-host or cross-organization calls instead of same-machine subagents.
* **Benchmark note:** No Sharbh-internal throughput benchmark compares A2A `gRPC` vs local `UDS` RPC inside this repository.

---

## Architectural Trade-offs, Security & User Pain Points

* **Overkill for local subagents:** Running local HTTP/gRPC servers and Agent Card discovery just to coordinate same-machine workers adds latency, memory overhead, and localhost attack surface.
* **Opaque-agent trust gap:** Because remote agents hide their internal prompts, tool calls, and data lineage, callers cannot verify how an artifact was produced without independent tests or provenance checks.
* **Prompt injection propagation:** Cross-agent delegation chains can relay indirect prompt injections from an untrusted peer artifact directly into a caller's workspace.
* **Auth and webhook complexity:** Operating `OAuth 2.0` discovery, signed cards, and internet-facing webhook callbacks raises deployment complexity relative to local stdio or `UDS`.
* **Spec evolution churn:** Early pre-v1.0 drafts shifted field names and capability schemas before stabilizing in `v1.0.1`, requiring version-pinned interop tests.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Neutral Linux Foundation `Apache-2.0` standard (`v1.0.1`, `27,010` stars), signed `/.well-known/agent-card.json` discovery, `Task` lifecycle, typed `Artifact` outputs, `JSON-RPC 2.0`/`HTTP+JSON`/`gRPC` bindings, and multi-language SDKs. |
| **Weaknesses** | Overkill HTTP/gRPC/OAuth overhead for same-machine subagents, opaque remote execution hides prompts/tools, and cross-agent delegation chains can relay prompt injections. |
| **Opportunities** | Expose opt-in enterprise A2A `v1.0.1` delegation strictly behind `AgentPolicyGate`, `Cedar`, and optional `agentgateway` while using authenticated `UDS` for local subagents. |
| **Threats** | Pre-v1.0 schema churn requires version-pinned interop tests; blind acceptance of remote `Artifact` payloads risks workspace tampering or indirect injection. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`A2A` (`v1.0.1`)** | `Apache-2.0` (`$0` open spec & SDKs) | Cross-vendor, cross-host peer agent delegation with `OAuth 2.0` and `SSE`. | Heavy HTTP/gRPC and card-discovery overhead on one laptop. |
| **`Sharbh` local `UDS`** | `MIT` (`$0` core software) | Same-machine subagent IPC inside `srxd` and `srx-agent`. | Zero HTTP listener overhead or external auth infrastructure. |
| **`MCP` / `ACP`** | Open permissive protocols (`$0` spec) | Tool binding (`MCP`) and editor-to-agent UI (`ACP`). | Complementary contracts; do not replace cross-host agent delegation. |

* **Operational TCO:** Spec and SDKs are free (`Apache-2.0`); enterprise cost centers on operating `OAuth 2.0`, signed Agent Cards, webhooks, and `agentgateway`. Exact `gRPC` vs. local `UDS` throughput remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Enterprise Platform Architect Persona:** Connects cross-vendor remote agents using signed Agent Cards, `OAuth 2.0`, and `JSON-RPC 2.0` / `gRPC` bindings.
* **Gateway Operator:** Routes outbound A2A traffic through `agentgateway`, `kgateway`, or `Bifrost` for egress authorization and PII filtering.
* **Local ADE Developer:** Coordinates same-machine Sharbh subagents over fast `UDS` without spawning HTTP/gRPC listeners.
* **Switching costs:** Low for `serde`-typed Rust clients speaking `v1.0.1`; moderate when migrating pre-v1.0 draft schemas or custom webhook receivers.

---

## STRIDE Threat Model

| Threat | Mechanism in `A2A` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue peer publishes a forged Agent Card to intercept delegated tasks. | Verify signed `/.well-known/agent-card.json` manifests and `OAuth 2.0` identity. |
| **Tampering** | Untrusted peer returns altered `Artifact` data or injects indirect prompts. | Tag all returned outputs low `TrustRank` inside `VerificationEnvelope`. |
| **Repudiation** | Opaque remote agents hide internal tool calls and prompt lineage. | Log outbound task IDs, gateway verdicts, and `srx.policy_applied=true` locally. |
| **Information Disclosure** | Delegated `Message`/`Part` payloads leak local workspace secrets across vendors. | Filter egress via `AgentPolicyGate`, `Cedar`, and optional `agentgateway`. |
| **Denial of Service** | Slow remote `SSE` streams or webhook loops stall local task queues. | Isolate remote A2A calls asynchronously with strict timeouts outside `srxd`. |
| **Elevation of Privilege** | Delegated task chain escalates caller permissions through opaque peers. | Never grant remote peers implicit local trust or mutating host capabilities. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Indirect prompt injection via remote `Artifact`** | High | High | `TrustRank` policy check | Taint remote artifacts before workspace edits or privileged prompts. |
| **Pre-v1.0 schema mismatch breaks client** | Medium | Medium | `serde` validation error | Pin `v1.0.1` interop tests and strict `serde` decoders. |
| **Webhook callback exposure on solo laptop** | High | Low | Network listener audit | Disable A2A HTTP/gRPC listeners by default on local machines. |
| **Latency overhead on same-host subagents** | Low | High | IPC profiling | Route same-host workers over authenticated `UDS` inside `srxd`. |
| **Opaque remote failure leaves task stuck** | Medium | Medium | Task state timeout | Track explicit `input-required`/`failed` transitions with cancel hooks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform architects and multi-vendor AI teams that connect opaque remote agents across organizational boundaries. |
| **Positioning & Messaging** | Neutral Linux Foundation (`AAIF`) open standard (`Apache-2.0`, `v1.0.1`) for cross-vendor Agent Card discovery and asynchronous `Task` delegation. |
| **Distribution & Acquisition Channels** | GitHub specification repo (`a2aproject/A2A`, `27,029` stars), `a2a-protocol.org`, and official `Python`, `Go`, `TypeScript`, `Java`, `.NET`, and `Rust` SDKs. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` protocol specification and SDKs; monetization sits on external enterprise auth (`OAuth 2.0`), gateway infrastructure (`agentgateway`, `kgateway`), and hosted remote agents. |
| **Sales Motion & Adoption Loop** | Standards-led developer adoption: publish `/.well-known/agent-card.json`, expose `JSON-RPC 2.0`/`HTTP+JSON`/`gRPC` endpoints with `SSE` or webhooks, and federate partner agents. |
| **Ecosystem, Partnerships & Moats** | Google origin transferred to Linux Foundation `AAIF` creates neutral multi-vendor governance alongside complementary `MCP` and `ACP` specs. |
| **Retention, Expansion & Risks** | Multi-language SDKs embed A2A across enterprise gateways; pre-v1.0 schema churn, prompt injection across opaque `Artifact` chains, and heavy local HTTP/OAuth overhead limit solo-laptop use. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Position `A2A v1.0.1` strictly as an opt-in enterprise `Interop` bridge behind `AgentPolicyGate`, `Cedar`, and optional `agentgateway` egress proxies (`srx.policy_applied=true`).
* **Zero-lock-in land-and-expand path:** Route same-machine subagent calls inside `srxd` and `srx-agent` over authenticated `UDS`. Quarantine remote A2A `Artifact` payloads with low `TrustRank` inside `VerificationEnvelope`.
* **Clear boundary messaging:** Keep remote A2A HTTP/gRPC listeners off by default on solo laptops so users avoid web-stack latency and webhook exposure.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Provides a neutral, Linux Foundation-governed `Apache-2.0` standard for cross-vendor agent delegation and capability discovery.
* Supports streaming (`SSE`), polling, and async webhooks across `JSON-RPC 2.0`, `HTTP+JSON`, and `gRPC` transports.
* Complements `MCP` and `ACP` cleanly without overlapping tool-binding or editor-UI contracts.

### How Sharbh Outperforms or Uses It
* **Local `UDS` beats A2A on one machine:** Same-machine Sharbh subagents communicate over authenticated Unix Domain Sockets inside `srxd` and `srx-agent` with zero HTTP listener overhead.
* **Optional enterprise `Interop`:** Exposes outbound and inbound A2A v1.0 delegation strictly behind `AgentPolicyGate`, `Cedar` policies, and optional `agentgateway` egress proxies (single hop, `srx.policy_applied=true`).
* **Tainted remote artifacts:** Labels all returned A2A messages and artifacts with low `TrustRank` taint tags so outputs pass `VerificationEnvelope` checks before modifying workspace code.

### Structural Weaknesses Sharbh Refuses to Inherit
* No default A2A HTTP/gRPC listeners spawned on solo developer laptops.
* No blind execution of opaque remote agent outputs without taint tracking and policy checks.
* No local multi-agent orchestration routed through heavyweight web stacks when `UDS` suffices.

---

## Primary Sources

* [a2aproject/A2A GitHub repository](https://github.com/a2aproject/A2A)
* [A2A Protocol official specification site](https://a2a-protocol.org/)
* [Linux Foundation A2A project announcement](https://www.linuxfoundation.org/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A, Section 18.2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
