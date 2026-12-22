# Zhipu GLM-5 Harnesses (`zai-org/GLM-5`)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Z.ai GLM](https://z.ai) | [zai-org/GLM-5](https://huggingface.co/zai-org/GLM-5) | [THUDM / zai-org GitHub](https://github.com/zai-org)
* **Access & License:** GitHub repository (`zai-org/GLM-5`) **Apache-2.0**; Hugging Face model weights **MIT** (verify SPDX per later release checkpoint such as GLM-5.2/5.3); hosted Z.ai API **Commercial**
* **Language / Stack:** Sparse-attention Mixture-of-Experts (`~744B-750B` total / `40B` active parameters), DeepSeek Sparse Attention (`DSA`), OpenAI/Anthropic-compatible API endpoints, and community ACP adapters
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zhipu GLM-5 Harnesses**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zai-org/GLM-5` | SPDX `Apache-2.0` | stars `7,535` | pushed `2026-10-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Called through OpenAI/Anthropic-compatible CLI harnesses and community `ACP` adapters. |
| **TUI** | Indirect | Reached through terminal coding agents (`OpenCode`, `srx-agent`) over Z.ai `API`s or local servers. |
| **Desktop GUI** | None | Foundation model family and `API` rather than a standalone desktop ADE. |
| **IDE** | Indirect | Wired into IDE extensions through compatible chat/tool endpoints and `ACP`. |
| **Web** | Partial | Hosted chat and developer `API` console on `z.ai`. |
| **Mobile** | None | `API` access only. |
| **Tablet** | None | `API` access only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Sparse MoE scaling (`GLM-5` -> `GLM-5.2/5.3`):** Base `GLM-5` pairs `~744B` total / `40B` active parameters with `DeepSeek Sparse Attention (DSA)` and a `200k` context window; `GLM-5.2+` variants extend to `1,000,000` (`1M`) tokens with `IndexShare` reuse.
* **Speculative decoding hooks:** Multi-Token Prediction (`MTP`) layers speed up token generation during serving.
* **Training infrastructure note:** Trained on `~23T-30T+` tokens with asynchronous RL (`slime`), including Huawei Ascend / MindSpore stacks beside standard serving pipelines.
* **Checkpoint license check:** Verify each Hugging Face checkpoint (`GLM-5`, `5.2`, `5.3`) carries `MIT` before inclusion in non-Cargo SBOM inventories.

---

## Core Concepts and Technical Mechanisms

`zai-org/GLM-5` is an `MIT` open-weight sparse Mixture-of-Experts model family (`~744B` total / `40B` active parameters) built for long-horizon agentic coding and tool calls across `200k` to `1M` token contexts.

* **Long-horizon agentic `MoE`:** Activates `40B` parameters per token from `~744B` total (`~750B` on `GLM-5.2/5.3`) for systems coding and multi-step tool chains.
* **`DeepSeek Sparse Attention` (`DSA`):** Limits attention computation to selected tokens so long-context inference stays tractable.
* **`IndexShare` indexer reuse:** Shares sparse attention indexers across layers in `GLM-5.2+` to cut per-token FLOPs at `1M` context.
* **Multi-Token Prediction (`MTP`):** Adds speculative decoding heads that raise generation throughput inside serving engines.
* **Asynchronous `RL` (`slime`):** Post-trains the base checkpoint on long tool-call chains and iterative verification loops.
* **OpenAI/Anthropic wire parity:** Serves drop-in `/v1/chat/completions` and Anthropic-style endpoints via `vLLM`, `SGLang`, or hosted `z.ai` `API`s.
* **Community `ACP` adapters:** Connects terminal and editor hosts through external `ACP` bridges without bespoke agent loops.
* **`MIT` open-weight terms:** Permits self-hosting and SBOM tracking of base `GLM-5` weights, while later checkpoints need per-release SPDX checks.
* **Cluster VRAM baseline:** Even heavily quantized `~744B` checkpoints exceed `16-32 GB` developer laptops, requiring multi-GPU servers or remote `API`s.
* **Long-context taint surface:** `200k-1M` contexts enlarge indirect prompt-injection reach unless paired with deterministic `TrustRank` tracking.

```mermaid
flowchart LR
    Agent["srx-agent / ACP Adapter"] --> Router["srx-llm (OpenAI / Anthropic Compat)"]
    Router --> Local["Self-Hosted Cluster (vLLM / SGLang, MIT Weights)"]
    Router --> Api["Hosted Z.ai Commercial API"]
    Local --> Moe["GLM-5 MoE (~744B Total / 40B Active, DSA)"]
    Api --> Moe
```

---

## Release Notes and Feature Evolution

* **`GLM-5` base launch (`MIT` weights):** Released `~744B` total / `40B` active sparse `MoE` with `DSA`, `MTP`, and `200k` context window.
* **`GLM-5.2` / `GLM-5.3` expansion:** Scaled to `~750B` total / `40B` active and `1M` context via `IndexShare` sparse indexer reuse (verify SPDX per checkpoint).
* **Sharbh intake status (verified `2026-12-20`):** Permanent optional model/endpoint **`Interop`** consumed via `srx-llm` or external `ACP` adapters.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Env | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `OPENAI_BASE_URL` / Anthropic URL | Endpoint | Targets `z.ai`, `vLLM`, or `SGLang` | Routed through `srx-llm` facade |
| `ZAI` / provider `API` key | Secret | Authenticates hosted `z.ai` traffic | Sealed in `srx-sandbox` proxy |
| Checkpoint `SPDX` tag | SBOM | Records license per model revision | Verified in Section 17.2 SBOM |
| Context budget (`200k-1M`) | Serving | Caps KV memory and prompt cost | Bounded by Resource Lease Broker |
| `TrustRank` metadata | Policy | Marks external tool text tainted | Enforced across long contexts |

---

## Developer Workflow Analysis

1. **Choose endpoint mode:** Team picks self-hosted `vLLM`/`SGLang` (`MIT` weights) or commercial `z.ai` `API` (or smaller local fallback on laptops).
2. **Verify checkpoint SPDX:** Automated SBOM check confirms exact license before adding weights to cluster registries.
3. **Route through `srx-llm`:** `srx-agent` stays model-agnostic behind standard OpenAI/Anthropic wire contracts and Resource Lease Broker caps.
4. **Seal keys and taint inputs:** Host egress proxy injects `API` keys while `TrustRank` labels untrusted context chunks.
5. **Fallback offline:** Solo laptops switch to smaller local quantized models inside `mistral.rs` when disconnected.

---

## Empirical Metrics and Benchmarks

* **Parameter footprint:** `~744B` total / `40B` active parameters (base `GLM-5`); `~750B` total / `40B` active on `GLM-5.2/5.3` with `200k` to `1M` context windows.
* **Benchmark positioning:** Official Z.ai releases report competitive open-weight scores on `FrontierSWE`, `PostTrainBench`, `Terminal-Bench`, and `Vending Bench 2` (`Unmeasured` independently inside Sharbh CI).
* **Laptop hardware limit:** Quantized `~744B` weights far exceed `16-32 GB` developer laptops, making remote self-hosting or `API` routing mandatory for solo hardware.

---

## Security Posture, CVEs, and User Pain Points

* **Per-checkpoint license drift:** `GLM-5` weights carry `MIT`, yet bundled scripts, quantizations, and commercial `API` terms differ and need per-release SBOM checks.
* **Massive serving footprint:** Local self-hosting demands multi-GPU server nodes beyond normal workstation VRAM budgets.
* **Hosted `API` data egress:** Commercial `z.ai` cloud `API`s send prompts and code off-host; regional residency rules govern enterprise adoption.
* **Long-context prompt injection:** `1M`-token agentic contexts amplify indirect prompt-injection risk without deterministic `TrustRank` tracking.
* **CVEs and advisories:** Model weights do not carry software NVD CVE IDs; verify `vLLM`/`SGLang`/adapter runtime advisories independently as of `2026-12-20`.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `MIT` open weights (`~744B/40B` active `MoE`); `DSA`/`IndexShare` for `200k-1M` context; `MTP` decoding; standard OpenAI/Anthropic wire APIs. |
| **Weaknesses** | Cannot run on `16-32 GB` laptops; requires multi-GPU Python/CUDA serving stack or commercial `API`; regional residency constraints on hosted `z.ai`. |
| **Opportunities** | Self-hostable frontier-scale open-weight backend behind `srx-llm` for private cluster deployments (`FF-LLM-001`). |
| **Threats** | License drift on later checkpoints, prompt injection inside `1M`-token contexts, and private code egress to commercial `API`s. |

### Strategic Takeaways

* **SO:** Route `GLM-5` endpoints through `srx-llm` so `srx-agent` gains `MIT` open-weight scale with zero model lock-in (`FF-LLM-001`).
* **WO:** Keep solo laptops on smaller local `mistral.rs` models so offline coding works without multi-GPU servers (`ADR-0001`, `ADR-0002`).
* **ST:** Enforce per-checkpoint SBOM SPDX verification, host-proxy key sealing, and `TrustRank` tagging across `1M`-token windows (`ADR-0005`, `ADR-0006`, `ADR-0007`).
* **WT:** Never hard-code `GLM-5` tool-call quirks inside `srx-agent` or assume `744B` weights fit on a laptop.

---

## Competitive Positioning and TCO

| Dimension | `GLM-5` (`MIT` Weights / `Interop`) | Proprietary Frontier `API`s | Local Small `mistral.rs` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `MIT` weights (GPU infra) or `z.ai` `API` | Per-token SaaS billing | `MIT` (`$0` local) | Zero vendor lock |
| **Idle Footprint** | Multi-GPU cluster (`~744B` `MoE`) | Zero local VRAM | Fits `16-32 GB` laptop | Adaptive tiering |
| **Offline / Air-Gap** | Self-hosted cluster only | Blocked (cloud `API`) | Full `AirgapLocal` | Local-first |
| **Context Window** | `200k-1M` (`DSA` / `IndexShare`) | `200k-1M` vendor-capped | Smaller local KV cap | Bounded lease |
| **Sharbh Status** | Optional `srx-llm` `Interop` | Optional BYOK `Interop` | Built-in local path | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Enterprise ML Eng** | Self-host strong coding `MoE` privately. | Multi-GPU stack + license audits. | Low; OpenAI-compat wire `API`. | `srx-llm` + SBOM gate. |
| **Solo Developer** | Code offline on a `16-32 GB` laptop. | `744B` weights exceed laptop RAM. | Zero; auto-select local model. | Direct `mistral.rs` tier. |
| **Security Architect** | Guard `1M`-token agentic prompts. | Long context hides injections. | Low; enforce `TrustRank` + proxy. | Fail-closed egress + taint. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue endpoint impersonates `z.ai` or cluster. | TLS + pinned endpoint config. | Validate endpoint URLs in `srx-llm`. |
| **Tampering** | Altered HF checkpoint injects backdoor. | SHA digests / SBOM checks. | Pin weight hashes before serving. |
| **Repudiation** | Disputed model version produced PR patch. | Serving engine request logs. | Record model ID in `VerificationEnvelope`. |
| **Information Disclosure** | Private source sent to commercial `API`. | Self-hosted cluster option. | Block external egress in `AirgapLocal`. |
| **Denial of Service** | `1M`-token prompt exhausts GPU KV cache. | `DSA` / `IndexShare` savings. | Enforce Resource Lease Broker caps. |
| **Elevation of Privilege** | Prompt injection steers tool execution. | None inside raw weights. | Tag external inputs low `TrustRank` + `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unverified checkpoint license drift** | High | Medium | SBOM / compliance failure | SPDX check gate | Block download until license verified. |
| **Private repo sent to cloud `z.ai`** | High | Medium | IP / residency breach | Egress policy block | Route to self-hosted or local weights. |
| **`1M`-token injection hijacks tools** | Critical | Medium | Unsafe shell/file edits | `TrustRank` + `Cedar` | Require user approval on tainted calls. |
| **Multi-GPU serving outage** | Medium | Medium | Remote inference stalls | Endpoint health check | Fallback to BYOK or local `mistral.rs`. |
| **OOM loading quantized `744B` locally** | Medium | High | Laptop swap / crash | Lease Broker check | Refuse incompatible local weight load. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise ML engineers and security architects self-hosting long-context coding `MoE` weights, plus API buyers via `z.ai` and `ACP` adapters. |
| **Positioning & Messaging** | Open-weight sparse `MoE` (`~744B` total / `40B` active; `~750B` on `5.2`/`5.3`) with `DSA`, `IndexShare` (`1M` context), `MTP` decoding, and OpenAI/Anthropic parity. |
| **Distribution & Acquisition Channels** | Hugging Face `zai-org/GLM-5` (`MIT` weights), GitHub `zai-org/GLM-5` (`Apache-2.0`, `7,535` stars), `vLLM`/`SGLang` serving, and hosted `z.ai` APIs. |
| **Pricing, Packaging & Monetization** | Open `MIT` base weights (`$0` license, multi-GPU infra cost) alongside commercial `z.ai` API billing; exact hosted rates and Sharbh benchmarks stay `Undisclosed` or `Unmeasured`. |
| **Sales Motion & Adoption Loop** | Dual-funnel open-weight pull for private multi-GPU clusters and drop-in `/v1/chat/completions` or `ACP` adoption for `200k-1M` agentic tool chains. |
| **Ecosystem, Partnerships & Moats** | Asynchronous `RL` (`slime`), `DSA` and `IndexShare` long-context efficiency, Huawei Ascend / MindSpore plus CUDA serving parity, and standard wire contracts. |
| **Retention, Expansion & Risks** | `~744B` weights cannot run on `16-32 GB` laptops; per-checkpoint SPDX drift (`5.2`/`5.3`) and `1M`-token prompt injection require strict SBOM and `TrustRank` gates. |

### Sharbh Counter-GTM Playbook

* **Optional bridge compatibility:** Route `GLM-5` endpoints and `ACP` adapters strictly behind `srx-llm` and `AgentPolicyGate` so `srx-agent` stays model-agnostic (`FF-LLM-001`, `ADR-0001`).
* **Zero-lock-in local expansion:** Pair cluster `GLM-5` endpoints with smaller offline `mistral.rs` models on `16-32 GB` laptops, Resource Lease Broker caps, and `VerificationEnvelope` (`ADR-0002`, `ADR-0005`).
* **Boundary messaging:** Keep `GLM-5` optional by enforcing non-Cargo Section 17.2 SPDX checks per checkpoint, sealing API keys in `srx-sandbox`, and tagging `1M`-token inputs via `TrustRank` (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Permissive `MIT` open weights for a frontier-scale tool-calling and reasoning `MoE` model.
* Standard OpenAI/Anthropic-compatible wire `API`s and `IndexShare` sparse attention for `200k-1M` contexts.

### How Sharbh Outperforms or Uses It

* **Optional model/adapter `Interop` only:** Calls `GLM-5` endpoints through `srx-llm` (with Resource Lease Broker budgets for any local quantized derivatives) or external `ACP` adapters behind `AgentPolicyGate` (`ADR-0001`, `ADR-0005`, `FF-LLM-001`).
* **Non-Cargo SBOM license gating:** Tracks downloaded model-weight SPDX tags under Sharbh Section 17.2 SBOM checks while keeping `srx-agent` model-agnostic (`ADR-0002`, `ADR-0006`).
* **Fail-closed egress and `TrustRank`:** Seals `API` keys inside the `srx-sandbox` host proxy and tags untrusted tool outputs across `1M`-token contexts (`ADR-0003`, `ADR-0004`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never couple agent orchestration, sandbox policies, or tool schemas to one model family or hosted `API`.
* Never ingest unverified model checkpoints into automated pipelines without SPDX metadata.
* Never assume `744B`-parameter weights fit on a standard developer laptop without smaller local fallbacks.

---

## Primary Sources

* [Z.ai Official Site & Blog](https://z.ai)
* [zai-org/GLM-5 on Hugging Face (`MIT`)](https://huggingface.co/zai-org/GLM-5)
* [zai-org GitHub Organization](https://github.com/zai-org)

---

## Cross-References

* [OpenRouter Dossier](../openrouter/README.md)
* [mistral.rs Dossier](../mistral-rs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Sections 4, 17.2, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
