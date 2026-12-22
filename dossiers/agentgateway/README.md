# agentgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [agentgateway/agentgateway](https://github.com/agentgateway/agentgateway)
* **Access & License:** Linux Foundation / `AAIF`, **Apache-2.0** (donated by Solo.io)
* **Language / Stack:** Standalone **Rust** proxy binary (`tokio`, `hyper`, `tonic`, `cel-rust`) — **NOT published on `crates.io`**; embedded inside `kgateway` v2.1+
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **`agentgateway`**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `agentgateway/agentgateway` | SPDX `Apache-2.0` | release `v1.8.1` | stars `6,967` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone `agentgateway` binary configured via YAML or Kubernetes Gateway API CRDs. |
| **TUI** | None | Headless proxy daemon; no TUI. |
| **Desktop GUI** | None | No desktop app. |
| **IDE** | None | Not an IDE plugin; proxies remote `MCP`/`LLM` endpoints consumed by agents and IDEs. |
| **Web** | Partial | Built-in admin/UI pages for inspecting configured `MCP` targets, routes, and live calls externally. |
| **Mobile** | None | No mobile client. |
| **Tablet** | None | No tablet client. |
| **TV** | None | No TV surface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Kubernetes integration:** Embedded directly in `kgateway` v2.1+ via `AgentgatewayPolicy` and `AgentgatewayBackend` Gateway API CRDs.
* **Transport bridging:** Bridges local `stdio`, legacy `SSE`, Streamable `HTTP`, and `OpenAPI` definitions behind one authenticated `MCP` endpoint.
* **Single-hop marker:** Sharbh transmits `srx.policy_applied=true` so either local `AgentPolicyGate` or remote `agentgateway` applies masking and token counting — never both.
* **External binary policy:** Discovered by `srx doctor` when installed externally; never bundled inside Sharbh's `MIT` desktop release archives.

---

## Core Concepts & Technical Mechanisms

`agentgateway` (`v1.8.1`) is an AI-native `Rust` data-plane proxy donated by Solo.io to the Linux Foundation's `AAIF` for stateful streaming `LLM`, `MCP`, and `A2A` traffic that traditional `HTTP` proxies handle poorly.

* **Native `MCP` multiplexing and federation:** Proxies `stdio`, `HTTP`, `SSE`, and Streamable `HTTP` `MCP` servers plus `OpenAPI` endpoints with dynamic tool discovery and per-tool filtering.
* **Native `A2A` routing:** Supports Agent-to-Agent (`A2A`) capability discovery, modality negotiation, and task coordination across multi-agent trust boundaries.
* **`CEL`-based `RBAC` (`cel-rust`):** Validates `JWTs` against `JWKS` endpoints and enforces tool-level authorization inside `AgentgatewayPolicy` `CRDs`.
* **Content guardrails and `PII` filtering:** Supports regex scrubbing, `OpenAI` moderation, `AWS Bedrock Guardrails`, `Google Model Armor`, and webhook filters on streams.
* **`LLM` routing and spend governance:** Centralizes multi-provider routing, failover, rate/budget caps, and prompt enrichment.
* **Built-in `OpenTelemetry` (`OTel`):** Emits metrics, structured logs, and distributed traces capturing token counts, latency, tool payloads, and policy decisions per step.
* **Pure-Rust async stack:** Built on `tokio`, `hyper`, `tonic`, and `cel-rust` without garbage-collection pauses.
* **Standalone binary (not `crates.io`):** Distributed as an external `Rust` binary and embedded inside `kgateway` v2.1+, never linkable via `Cargo` into `srxd`.
* **Single-hop contract (`srx.policy_applied=true`):** Prevents duplicate `PII` masking and double-counted `OTel` tokens across local and remote hops.
* **External `srx doctor` discovery:** Discovered strictly when installed externally — never bundled inside Sharbh `MIT` archives.

```mermaid
flowchart LR
  Local["srxd AgentPolicyGate (rmcp + Cedar)"] --> Mark["srx.policy_applied=true (Single Hop)"]
  Mark --> AGW["External agentgateway Binary (Tokio / Hyper / cel-rust)"]
  AGW --> RBAC["JWT / JWKS + CEL Per-Tool RBAC"]
  AGW --> PII["PII Scrub + Guardrails + OTel Traces"]
  PII --> Up["Remote HTTP MCP / A2A / LLM Providers"]
```

---

## Release Notes and Feature Evolution

* **`AAIF` donation & `kgateway` v2.1+:** Solo.io donated `agentgateway` to the Linux Foundation `AAIF`; embedded into `kgateway` v2.1+ with `AgentgatewayPolicy` and `AgentgatewayBackend` CRDs.
* **`v1.8.1` (`6,937` stars, pushed `2026-12-20`):** Active `Apache-2.0` standalone `Rust` binary (not on `crates.io`).
* **Sharbh intake status (verified `2026-12-20`):** Permanent optional remote **`Interop`** sidecar for team/enterprise `HTTP` `MCP`/`A2A` egress.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / CRD / Header | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `AgentgatewayPolicy` | K8s CRD | `JWT`/`JWKS` + `cel-rust` `RBAC` | Align monotonically with `Cedar` |
| `AgentgatewayBackend` | K8s CRD | `MCP`, `A2A`, `LLM` upstream targets | Remote `Interop` route target |
| `srx.policy_applied=true` | Header | Marks single-hop masking/accounting | Emitted by `AgentPolicyGate` |
| `YAML` config | Standalone | Routes, `OpenAPI`, guardrails, `OTel` | Discovered via `srx doctor` |
| `OpenTelemetry` | Observability | Token, latency, and policy spans | Local `AdeSpanEvent` (`OTLP`) |

---

## Developer Workflow Analysis

1. **Solo laptop default:** `srx-agent` (`rmcp`) talks directly to local `stdio` `MCP` servers behind `AgentPolicyGate` (`Cedar`) with zero proxy daemon.
2. **Enterprise/remote opt-in:** Operator installs `agentgateway` externally (discovered by `srx doctor`) or uses `kgateway` v2.1+ for team `HTTP` `MCP`/`A2A` egress.
3. **Single-hop handoff:** `srxd` sets `srx.policy_applied=true` so `PII` masking, rate caps, and `OTel` token accounting run once.
4. **Enforce monotonic deny-wins:** Local `Cedar` and remote `cel-rust` rules remain deny-wins so neither layer weakens security.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `6,937` GitHub stars, release `v1.8.1`, pushed `2026-12-20`, SPDX license `Apache-2.0` (`agentgateway/agentgateway`).
* **Governance tier:** Linux Foundation / `AAIF` hosted `Rust` proxy project.
* **Benchmark note:** Sharbh contains no measured proxy-hop latency benchmark comparing direct `srx-mcp` `stdio` calls against `agentgateway` Streamable `HTTP` routing (`Unmeasured`).

---

## Security Posture, CVEs, and User Pain Points

* **Not on `crates.io` (pain point):** Cannot be embedded as a library crate inside Sharbh's Cargo graph; requires external sidecar lifecycle management.
* **Double-masking / double-counting risk (pain point):** Placing `agentgateway` blindly behind `AgentPolicyGate` (`rmcp` + `Cedar`) executes `PII` masking, `RBAC`, and `OTel` accounting twice.
* **`CEL` vs `Cedar` policy divergence:** Running `cel-rust` remotely alongside `Z3`-analyzable `Cedar` locally risks conflicting rules unless monotonic deny-wins holds.
* **Solo-laptop overhead:** Running an external proxy daemon strictly for local `stdio` `MCP` tools adds avoidable hops and config weight.
* **External guardrail latency:** Invoking remote webhook/cloud guardrails (`Bedrock`, `Model Armor`) breaks offline workflows and adds tail latency.
* **CVEs and advisories:** No specific NVD CVE entries verified for `v1.8.1` as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Purpose-built zero-GC `Rust` data plane (`6,937` stars, `v1.8.1`, `Apache-2.0`, `AAIF`); native `MCP`/`A2A`/`LLM` streaming; `JWT`/`CEL` `RBAC` + `OTel`. |
| **Weaknesses** | Not published on `crates.io`; external sidecar ops tax for solo laptops; `CEL` vs `Cedar` policy divergence; remote guardrail latency. |
| **Opportunities** | Pairing `srxd` cleanly over a single-hop `srx.policy_applied=true` contract for enterprise `HTTP` `MCP`/`A2A` egress. |
| **Threats** | Double `PII` masking, double `OTel` token counts, or policy-override drift across stacked local and remote proxies. |

### Strategic Takeaways

* **SO:** Keep solo local `stdio` `MCP` direct via `rmcp` + `Cedar`, routing enterprise remote `HTTP` `MCP`/`A2A` to `agentgateway` `Interop` (`FF-MCP-002`).
* **WO:** Send `srx.policy_applied=true` on every hop so masking, limits, and token accounting execute once.
* **ST:** Discover `agentgateway` externally via `srx doctor` — never bundle it inside Sharbh `MIT` archives (`ADR-0001`, `ADR-0006`).
* **WT:** Enforce monotonic deny-wins between local `Cedar` and remote `cel-rust` policies.

---

## Competitive Positioning and TCO

| Dimension | `agentgateway` (`Interop`) | `Envoy` (L4/L7 Proxy) | `Sharbh` (`AgentPolicyGate`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` (`AAIF`) | `Apache-2.0` (`CNCF`) | `MIT` core (`$0`) | Pure permissive |
| **Idle Footprint** | External `Rust` daemon | Heavy `C++` proxy | Inside `<50 MB` `srxd` | Zero extra laptop proc |
| **Offline / Air-Gap** | Local sidecar possible | Complex standalone | Full `AirgapLocal` default | Local-first |
| **MCP / A2A Native** | First-class streaming | Weak on stateful `MCP` | Native `rmcp` + `Cedar` | Single-hop |
| **Sharbh Status** | Optional remote `Interop` | Via `kgateway` only | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise Platform Eng** | Govern remote `MCP`/`A2A` egress. | Standard proxies break streaming. | Low; `AAIF` `Apache-2.0` standard. | `srx.policy_applied=true` handoff. |
| **Solo Developer** | Call local `stdio` `MCP` fast. | Extra proxy daemon wastes effort. | Zero; direct `rmcp` default. | `<50 MB` local `srxd`. |
| **Security Architect** | Prevent double-masking / drift. | `CEL` vs `Cedar` policy mismatch. | Zero; monotonic deny-wins rule. | Single-hop `AgentPolicyGate`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Forged `srx.policy_applied=true` skips checks. | `mTLS` / trusted peer boundary. | Trust header only from authenticated `srxd`. |
| **Tampering** | Stacked `CEL` rule loosens local `Cedar` deny. | Deny-wins policy design. | Test cross-layer deny-wins invariants. |
| **Repudiation** | Double-counted or missing `OTel` spans. | Single-hop marker header. | Correlate trace IDs in `srx-audit.db`. |
| **Information Disclosure** | Double-masking mangles placeholders or leaks. | Single-hop `PII` scrubbing. | Test `srx-redact` idempotency. |
| **Denial of Service** | Remote guardrail webhook stalls offline run. | Local `AgentPolicyGate` default. | Timeout + fail-closed fallback. |
| **Elevation of Privilege** | Unauthenticated `MCP` target bypasses `RBAC`. | `JWT`/`JWKS` + `cel-rust`. | Mandatory deny-default policy CRDs. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Double `PII` masking / token counting** | Medium | High | Skewed cost & corrupt payloads | Trace audit | Enforce `srx.policy_applied=true` contract. |
| **Policy drift (`cel-rust` vs `Cedar`)** | High | Medium | Over-permissive tool call | Policy test | Monotonic deny-wins across layers. |
| **External guardrail timeout offline** | Medium | High | Stalled agent turns | Timeout error | Keep cloud guardrails opt-in only. |
| **Assumed `crates.io` library fails build** | Low | Medium | Packaging confusion | Cargo error | Document external binary discovery clearly. |
| **Unwanted daemon overhead on solo laptop** | Low | High | Extra RAM/config burden | `srx doctor` | Direct `rmcp` `stdio` default locally. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform engineers and Kubernetes architects who govern remote streaming `MCP`, `A2A`, and `LLM` egress across multi-team borders. |
| **Positioning & Messaging** | Zero-GC Rust data-plane proxy (`v1.8.1`, `Apache-2.0`, Linux Foundation `AAIF`) built on `tokio`, `hyper`, `tonic`, and `cel-rust` for stateful agent traffic. |
| **Distribution & Acquisition Channels** | GitHub (`agentgateway/agentgateway`, `6,967` stars, pushed `2026-12-21`), `agentgateway.dev`, standalone binary releases (not on `crates.io`), and `kgateway` v2.1+ CRDs. |
| **Pricing, Packaging & Monetization** | `$0` `Apache-2.0` proxy binary and `AgentgatewayPolicy`/`AgentgatewayBackend` CRDs; commercial ecosystem ties to `Solo.io` enterprise Kubernetes gateway offerings (`Undisclosed` pricing). |
| **Sales Motion & Adoption Loop** | Deploy standalone YAML binary or `kgateway` v2.1+ CRDs, bridge `stdio`/`SSE`/Streamable `HTTP`/`OpenAPI`, and enforce `JWT`/`JWKS`, `cel-rust` `RBAC`, `PII` scrubbing, and `OTel`. |
| **Ecosystem, Partnerships & Moats** | Solo.io donation to `AAIF` and native embedding inside `kgateway` v2.1+ position `agentgateway` as the standard Kubernetes-native `MCP`/`A2A` ingress/egress proxy. |
| **Retention, Expansion & Risks** | Deep `Gateway API` CRD integration anchors platform teams; absence from `crates.io`, solo-laptop daemon weight, `CEL` vs `Cedar` policy drift, and remote guardrail latency bound client-side fit. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Discover external `agentgateway` (`v1.8.1`) via `srx doctor` or `kgateway` v2.1+ strictly for enterprise remote `HTTP` `MCP` and `A2A` egress (`FF-MCP-002`).
* **Zero-lock-in land-and-expand path:** Route solo local `stdio` `MCP` directly through `rmcp` + `Cedar` inside `<50 MB` `srxd`. Set `srx.policy_applied=true` on gateway hops so `PII` masking and `OTel` token accounting run once (`ADR-0003`, `ADR-0005`, `ADR-0007`).
* **Clear boundary messaging:** Keep `agentgateway` strictly an optional external binary—never claim a `crates.io` library exists or bundle external proxies inside `MIT` Sharbh desktop archives (`ADR-0001`, `ADR-0002`, `ADR-0006`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Purpose-built `Rust` data plane for stateful streaming `MCP`, `A2A`, and `LLM` traffic without garbage-collection pauses.
* Mature `JWT`/`JWKS` `CEL` `RBAC`, guardrail hooks, `OTel` telemetry, and `kgateway` v2.1+ Kubernetes integration under `Apache-2.0`.

### How Sharbh Outperforms or Uses It

* **Optional remote `Interop` sidecar:** Used only for external/remote `HTTP` `MCP` or `A2A` egress across team or enterprise boundaries while keeping local `stdio` `MCP` direct via `srx-agent` (`rmcp`) (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-MCP-002`).
* **Single `AgentPolicyGate` hop:** Propagates `srx.policy_applied=true` so masking, rate limits, and token counting run exactly once across local and edge hops (`ADR-0003`, `ADR-0005`, `ADR-0007`).
* **Explicit external discovery:** Models `agentgateway` as an optional external binary discovered via `srx doctor` — never pretending a `crates.io` library exists (`ADR-0002`, `ADR-0008`).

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
