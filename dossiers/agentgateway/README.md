# agentgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [agentgateway/agentgateway](https://github.com/agentgateway/agentgateway)
* **Access & License:** Linux Foundation / `AAIF`, **Apache-2.0** (donated by Solo.io)
* **Language / Stack:** Standalone **Rust** proxy binary (`tokio`, `hyper`, `tonic`, `cel-rust`) — **NOT published on `crates.io`**; embedded inside `kgateway` v2.1+
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`agentgateway`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentgateway/agentgateway` | SPDX `Apache-2.0` | release `v1.8.1` | stars `6,937` | pushed `2026-12-20` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

`agentgateway` (`v1.8.1`) is an AI-native Rust data-plane proxy donated by Solo.io to the Linux Foundation's `AAIF` for stateful streaming `LLM`, `MCP`, and `A2A` traffic that traditional HTTP proxies handle poorly.

* **Native `MCP` multiplexing and federation:** Proxies `stdio`, HTTP, SSE, and Streamable HTTP `MCP` servers plus OpenAPI endpoints with dynamic tool discovery and per-tool filtering.
* **Native `A2A` routing:** Supports Agent-to-Agent capability discovery, modality negotiation, and task coordination across multi-agent trust boundaries.
* **CEL-based RBAC (`cel-rust`):** Validates JWTs against JWKS endpoints and enforces fine-grained tool-level authorization inside `AgentgatewayPolicy` CRDs.
* **Content guardrails and PII filtering:** Supports regex scrubbing, OpenAI moderation, AWS Bedrock Guardrails, Google Model Armor, and webhook filters on prompt/response streams.
* **LLM routing and spend governance:** Centralizes multi-provider routing, failover, rate/budget caps, and prompt enrichment.
* **Built-in OpenTelemetry (`OTel`):** Emits metrics, structured logs, and distributed traces capturing token counts, latency, tool payloads, and policy decisions per step.
* **Standalone binary (not `crates.io`):** Distributed as an external Rust binary and embedded inside `kgateway` v2.1+, never linkable via Cargo into `srxd`.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | Standalone `agentgateway` binary configured via YAML or Kubernetes Gateway API CRDs. |
| TUI | None | Headless proxy daemon; no TUI. |
| Desktop GUI | None | No desktop app. |
| IDE | None | Not an IDE plugin; proxies remote MCP/LLM endpoints consumed by agents and IDEs. |
| Web | Partial | Built-in admin/UI pages for inspecting configured MCP targets, routes, and live calls externally. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Kubernetes integration:** Embedded directly in `kgateway` v2.1+ via `AgentgatewayPolicy` and `AgentgatewayBackend` Gateway API CRDs.
* **Transport bridging:** Bridges local `stdio`, legacy SSE, Streamable HTTP, and OpenAPI definitions behind one authenticated MCP endpoint.
* **Single-hop marker:** Sharbh transmits `srx.policy_applied=true` so either local `AgentPolicyGate` or remote `agentgateway` applies masking and token counting — never both.
* **External binary policy:** Discovered by `srx doctor` when installed externally; never bundled inside Sharbh's `MIT` desktop release archives.

---

## Architecture

```mermaid
flowchart LR
  Local["srxd AgentPolicyGate (rmcp + Cedar)"] --> Mark["srx.policy_applied=true (Single Hop)"]
  Mark --> AGW["External agentgateway Binary (Tokio / Hyper / cel-rust)"]
  AGW --> RBAC["JWT / JWKS + CEL Per-Tool RBAC"]
  AGW --> PII["PII Scrub + Guardrails + OTel Traces"]
  PII --> Up["Remote HTTP MCP / A2A / LLM Providers"]
```

* Keeping `agentgateway` strictly out-of-process and single-hop avoids duplicate PII masking, skewed OTel token counts, and `srxd` binary bloat.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `6,937` GitHub stars, release `v1.8.1`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`agentgateway/agentgateway`).
* **Governance tier:** Linux Foundation / `AAIF` hosted Rust proxy project.
* **Benchmark note:** Sharbh contains no measured proxy-hop latency benchmark comparing direct `srx-mcp` `stdio` calls against `agentgateway` Streamable HTTP routing.

---

## Architectural Trade-offs, Security & User Pain Points

* **Not on `crates.io`:** Cannot be embedded as a library crate inside Sharbh's Cargo graph; requires external sidecar lifecycle management.
* **Double-masking / double-counting risk:** Placing `agentgateway` blindly behind `AgentPolicyGate` (`rmcp` + `Cedar`) executes PII masking, RBAC, and OTel accounting twice.
* **CEL vs `Cedar` policy divergence:** Running `cel-rust` remotely alongside Z3-analyzable `Cedar` locally risks conflicting rules unless monotonic deny-wins holds.
* **Solo-laptop overhead:** Running an external proxy daemon strictly for local `stdio` MCP tools adds avoidable hops and config weight.
* **External guardrail latency:** Invoking remote webhook/cloud guardrails (Bedrock, Model Armor) breaks offline workflows and adds tail latency.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Purpose-built Rust data plane for stateful streaming `MCP`, `A2A`, and `LLM` traffic without garbage-collection pauses.
* Mature `JWT`/JWKS `CEL` RBAC, guardrail hooks, `OTel` telemetry, and `kgateway` v2.1+ Kubernetes integration under `Apache-2.0`.

### How Sharbh Outperforms or Uses It
* **Optional remote `Interop` sidecar:** Used only for external/remote HTTP `MCP` or `A2A` egress across team or enterprise boundaries while keeping local `stdio` MCP direct via `srx-agent` (`rmcp`).
* **Single `AgentPolicyGate` hop:** Propagates `srx.policy_applied=true` so masking, rate limits, and token counting run exactly once across local and edge hops.
* **Explicit external discovery:** Models `agentgateway` as an optional external binary discovered via `srx doctor` — never pretending a `crates.io` library exists.

### Structural Weaknesses Sharbh Refuses to Inherit
* No mandatory proxy daemon for solo offline laptop sessions.
* No duplicate masking or divergent `CEL`/`Cedar` overrides across stacked proxies.
* No external proxy binaries bundled inside Sharbh's `MIT` desktop archives.

---

## Primary Sources

* [agentgateway/agentgateway GitHub repository](https://github.com/agentgateway/agentgateway)
* [agentgateway official documentation](https://agentgateway.dev/)
* [AAIF project announcement](https://aaif.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 16B, 17.2, 18.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
