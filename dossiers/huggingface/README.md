# Hugging Face (Hub and Inference Providers)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Hugging Face](https://huggingface.co) | [Inference Providers Docs](https://huggingface.co/docs/inference-providers/index)
* **Access & License:** **Proprietary** hosted platform (Hub storage and Inference Providers router; model weights carry individual upstream licenses such as `MIT`, `Apache-2.0`, or custom terms)
* **Language / Stack:** Hosted model registry (`https://huggingface.co`) and OpenAI-compatible serverless routing API (`https://router.huggingface.co/v1`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Hugging Face**
<!-- srx:research:start -->
* **Verified Snapshot:** source `huggingface.co` (Hub mirror + `router.huggingface.co/v1` Inference Providers) | license `Proprietary` | verified `2026-12-23` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Official `hf` / `huggingface-cli` Python CLI; Sharbh fetches weights via `srx-proxy` HTTPS without Python or `hf-hub`. |
| **TUI** | None | No first-party terminal UI ships. |
| **Desktop GUI** | None | Web platform and SDKs only. |
| **IDE** | Indirect | Supported through OpenAI-compatible base URLs and local weight downloads. |
| **Web** | Full | Model cards, Inference Playground, datasets, access tokens, and billing console. |
| **Mobile** | None | Mobile browser access only. |
| **Tablet** | None | Mobile browser access only. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Provider routing suffixes:** Append `:fastest`, `:cheapest`, `:auto`, or an explicit partner (for example `:together`, `:novita`, `:fal`, `:cerebras`, `:fireworks`) to `model` IDs on `router.huggingface.co/v1`.
* **Ambient token variables:** Official SDKs read `HF_TOKEN` from the process environment. Sharbh blocks ambient environment reads inside workers (`P-02`) and imports tokens into the OS keyring.
* **Dual-role credential split:** Sharbh splits Hugging Face tokens into `hf-weights` (passive weight downloads, zero prompt egress) and `hf-inference` (`router.huggingface.co/v1` cloud prompt egress).
* **Cross-origin LFS redirects:** Large Hub downloads redirect (`302`/`307`) to storage hosts such as `cas-bridge.xethub.hf.co`. `srx-proxy` strips `Authorization` on cross-origin redirects.

---

## Core Concepts and Technical Mechanisms

Hugging Face serves two roles for developers: a public registry for open-weight model files (`GGUF`, `safetensors`, `ONNX`, and legacy pickle `.bin`) and a unified serverless inference router (`router.huggingface.co/v1`).

* **OpenAI-compatible router:** Exposes `POST /v1/chat/completions` and `POST /v1/embeddings`, plus audio and multimodal partner routes.
* **Partner aggregation:** Routes language-model traffic across serverless partners (for example Together AI, Cerebras, Fireworks, DeepInfra, Fal.ai, and Replicate) with zero extra platform markup.
* **Dynamic `auto` routing:** Evaluates price, time-to-first-token (`TTFT`), throughput, and error rates to select an upstream host.
* **Explicit provider pinning:** Suffixes like `:together` pin traffic to one named partner and fail if that partner does not host the model.
* **Hub credit tiers:** Pro, Team, and Enterprise subscriptions include monthly inference credits applied toward partner token costs.
* **Gated repositories:** Gated model cards return `401` HTML or JSON responses until the user accepts license terms and supplies a scoped token.
* **Legacy weight risks:** Python pickle `.bin` files execute arbitrary code on load. GGUF files can embed untrusted Jinja2 `tokenizer.chat_template` strings.
* **Client dependency exclusion:** Published `mistralrs-core 0.8.1` pulls `hf-hub` and `reqwest` unconditionally, so Sharbh excludes `hf-hub` from default `srx-llm` builds ([ADR-0011](../../adr/0011-inference.md)).

```mermaid
flowchart LR
    Srx["srx-llm (UserGlobal Config Only)"] --> Split["Credential Split (hf-weights vs hf-inference)"]
    Split -->|"hf-inference"| Proxy["srx-proxy (JSON Body Pin + ZDR Check)"]
    Proxy --> Router["router.huggingface.co/v1"]
    Router --> Partners["Upstream Partners (:together / :cerebras / :fireworks)"]
    Split -->|"hf-weights (4 MiB Range)"| Mirror["huggingface.co LFS Mirror (Commit OID + SHA-256)"]
    Mirror --> Cas["WeightCasStore (0400, provenance.json)"]
```

---

## Release Notes and Feature Evolution

* **2025–2026 Inference Providers launch:** Consolidated serverless inference under `router.huggingface.co/v1` with `provider="auto"`, `:cheapest` / `:fastest` / `:<partner>` suffixes, and zero markup over partner rates.
* **OpenRouter routing integration:** Language-model traffic uses dynamic provider metrics (price, speed, error rate) under the hood.
* **Sharbh intake status (verified `2026-12-23`):** Optional user-global **`Interop`** platform; Sharbh keeps `WeightCasStore` offline import and `AirgapLocal` as defaults.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Field | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `router.huggingface.co/v1` | `UserGlobal` / `OrgMdm` | Blocked in untrusted repo configs | `ConfigWeakenDenied` on repo override |
| `hf-weights` / `hf-inference` | OS keyring slot | Separate passive vs. egress scopes | `srx-policy` detects `hf_` prefix |
| `:fastest` / `:cheapest` / `:auto` | Model ID suffix | Blocked by default | `allow_dynamic_routing = false` |
| `ZdrAssurance` | Route metadata | `SelfReportedAggregator` (pinned) or `Unverified` (bare/dynamic) | Tagged in `srx-proto::llm` |
| `--sha256` + commit OID | CLI ingest | Required for unsigned Hub weights | `TrustRank::UserPinned` only |

---

## Developer Workflow Analysis

1. **Offline local cache import:** Developer runs `srx model import` against local GGUF files to populate `WeightCasStore` without any token or network call.
2. **Digest-pinned mirror fetch:** For day-zero unsigned models, developer passes an immutable 40-hex commit OID and `--sha256` for one-time `UserPinned` ingest (`ModelWeight` only).
3. **Optional cloud inference:** Developer registers `hf-inference` in the OS keyring and pins an allowlisted `:provider` suffix inside `UserGlobal` config.
4. **Cross-family review:** `StaticModelCatalog::family_for_model()` strips `<org>/` and `:<provider>` so `deepseek-ai/DeepSeek-V3:together` enforces `P-04` distinct-family `Verify`.
5. **Fallback safety:** Under `AirgapLocal`, Sharbh blocks all Hugging Face network calls and routes solely to `SupervisedAirgap` local engines.

---

## Empirical Metrics and Benchmarks

* **Inference Providers markup:** `0%` platform markup over partner rates; monthly included credits vary by Pro, Team, or Enterprise plan (`Undisclosed` live schedule per model).
* **Router hop latency and TTFT:** Depends on upstream partner selection and region (`Unmeasured` inside Sharbh CI).
* **Local `hf-hub` build weight:** Excluded from `srx-llm` to preserve `< 25 MiB` idle RSS and zero `reqwest` dependencies ([ADR-0011](../../adr/0011-inference.md)).

---

## Security Posture, CVEs, and User Pain Points

* **Unverifiable wire-level `ZDR`:** External router flags cannot prove zero data retention cryptographically on the wire.
* **Dynamic host switching:** Bare model IDs or `:fastest` / `:cheapest` suffixes switch partners between turns, hurting prompt KV-cache reuse and widening data exposure.
* **Untrusted model artifacts:** Pickle `.bin` checkpoints allow arbitrary code execution; GGUF `tokenizer.chat_template` strings can inject tool-call delimiters.
* **Redirect credential leakage:** Cross-origin `302` / `307` redirects during multi-gigabyte downloads risk forwarding `Authorization` headers unless stripped.
* **CVEs and advisories:** Hosted SaaS service; no standalone NVD CVE covers the hosted router as of `2026-12-23`.

---

## Architectural Trade-offs and Limitations

1. **Multi-tenant intermediary hop:** Adds an extra TLS hop and router failure domain between Sharbh and inference hardware partners.
2. **Closed router weights:** Exact dynamic routing scores and live partner health weights remain opaque server-side.
3. **No Sharbh `DSSE` signatures on upstream repos:** Community weights lack `TUF` anti-rollback metadata and `DSSE` v1 PAE Ed25519 provenance unless mirrored by a `Sharbh Hub` notary.
4. **Separate weight license terms:** Hub access does not guarantee permissive SPDX licenses; curated `Sharbh Hub` manifests enforce `P-13` allowlists independently.
5. **Zero offline execution:** `router.huggingface.co/v1` fails inside `AirgapLocal` repositories.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Largest open-weight catalog; zero-markup Inference Providers router; explicit `:<partner>` pinning; single token across text, embeddings, and multimodal partners. |
| **Weaknesses** | No wire-verifiable `ZDR`; no `DSSE`/`TUF` provenance on upstream weight repos; legacy pickle hazards; opaque `auto` routing heuristics. |
| **Opportunities** | Serve as a federated passive weight mirror (`hf-weights`) and optional pinned `hf-inference` `Interop` target inside Sharbh. |
| **Threats** | Upstream link rot or silent force-pushes on floating branches; malicious `chat_template` strings; accidental repo-config redirect of `hf_` tokens. |

### Strategic Takeaways

* **SO:** Pair Hugging Face's broad catalog with `Sharbh Hub`'s `4 MiB` chunk-verified `DSSE` manifests so users fetch weights safely with zero Hub blob egress.
* **WO:** Keep `hf-hub` and `reqwest` out of `srx-llm` and route all HTTPS downloads through `srx-proxy` with cross-origin `Authorization` stripping.
* **ST:** Split `hf-weights` and `hf-inference` credentials, block `:fastest` / `:cheapest` / `:auto` by default, and override untrusted GGUF `chat_template` strings.
* **WT:** Require immutable commit OIDs and `--sha256` digests for unsigned weights and never allow persistent unsigned bypass configs.

---

## Competitive Positioning and TCO

| Dimension | Hugging Face (`Proprietary` `Interop`) | `OpenRouter` (`Proprietary` `Interop`) | `Sharbh Hub` + `WeightCasStore` (`MIT`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `0%` Inference markup; Pro credits | `~5.5-8%` credit fee + token cost | `MIT` core (`0%` markup) | Zero middleman |
| **Idle Footprint** | Cloud SaaS (Python `hf-hub` optional) | Cloud SaaS | Native Rust (`srx-llm`) | `< 25 MiB` idle RSS |
| **Offline / Air-Gap** | Manual local download only | Blocked (cloud-only) | Local snapshot + `WeightCasStore` | Local-first |
| **Integrity Proof** | Git commit OID | No weight hosting | `TUF` + `DSSE` Ed25519 + `4 MiB` chunks | Verified ingest |
| **Sharbh Status** | Optional `UserGlobal` `Interop` | Optional `UserGlobal` `Interop` | Built-in client + sibling static index | `AirgapLocal` default |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Local Model Builder** | Fetch new open-weight GGUF releases cleanly | Python `hf-hub` bloat and unsigned files | Low (local `WeightCasStore` import) | `srx-proxy` Range fetch + `--sha256` pin |
| **API Evaluator** | Test open models across partners with one token | Managing separate Together/Cerebras/Fireworks keys | Low (user-global `hf-inference`) | Sticky pin + `family_for_model()` `Verify` |
| **Security Engineer** | Stop secret leaks and pickle execution | Ambient `HF_TOKEN` and untrusted templates | Zero (`UserGlobal` lock) | Split keyring scopes + `chat_template` override |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Repo config swaps Hugging Face `base_url` | `ConfigWeakenDenied` for repo `[llm.providers.*]` | Low |
| **Tampering** | Upstream repo force-pushes altered GGUF | Immutable 40-hex commit OID + `--sha256` / `DSSE` | Low for pinned digests |
| **Repudiation** | Disputed upstream partner on `auto` route | `allow_dynamic_routing = false` + `CacheMissReason::UpstreamHostChanged` | Medium on unattested SaaS |
| **Information Disclosure** | `302` redirect leaks `hf_` token or non-`ZDR` host logs prompt | Strip `Authorization` cross-origin; `ZdrAssurance` tags; `hf_` prefix scanner | Medium on `SelfReportedAggregator` |
| **Denial of Service** | Oversized download exhausts disk or `429` loops stall workers | `bytes_written > expected_bytes` abort; `QuotaDepleted` backoff | Low |
| **Elevation of Privilege** | GGUF `chat_template` injects tool delimiters or `.bin` runs pickle | Reject `.bin`/pickle; canonical `chat_template` override; `SupervisedAirgap` | Low |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Cross-origin LFS redirect forwards `hf_` token** | Critical | Low | Token disclosure to mirror host | `srx-proxy` origin check | Strip `Authorization`; abort after `5` hops |
| **Repo config redirects `hf-inference` URL** | Critical | Medium | Prompt and key exfiltration | `ConfigWeakenDenied` | Refuse repo layer; print `UserGlobal` command |
| **Unpinned `:fastest` hop drops KV cache** | Low | High | Higher token bill + `ZDR` drift | `has_dynamic_aggregator_suffix` | Block unless `allow_dynamic_routing = true` |
| **Gated repo returns `401` HTML instead of GGUF** | Low | Medium | Failed model import | GGUF magic + SHA-256 check | Fail closed with scoped `hf-weights` hint |
| **Untrusted GGUF template smuggles delimiters** | High | Medium | Prompt-injection tool attempt | `TrustRank` + `Cedar` gate | Override with canonical template inside `SupervisedAirgap` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML engineers, open-weight builders, and teams downloading `GGUF`/`safetensors` models or testing serverless partners under one Hub token. |
| **Positioning & Messaging** | Markets the Hub as the central open-weight registry and `router.huggingface.co/v1` as a zero-markup multi-partner inference gateway. |
| **Distribution & Acquisition Channels** | Self-serve web platform (`huggingface.co`), open-source Python `hf` / `huggingface-cli` tooling, model cards, and partner integrations. |
| **Pricing, Packaging & Monetization** | `0%` Inference Providers markup over partner token rates; Pro, Team, and Enterprise plans bundle monthly credits (`Undisclosed` live model schedule). |
| **Sales Motion & Adoption Loop** | Bottom-up developer adoption starts with free public weight downloads, then converts users into Inference Playground credits and Team/Enterprise plans. |
| **Ecosystem, Partnerships & Moats** | Network effects across public models, datasets, and serverless partners (`:together`, `:cerebras`, `:fireworks`, `:novita`, `:fal`) create high catalog pull. |
| **Retention, Expansion & Risks** | Saved repos and org access tokens hold teams. Opacity of `auto` routing, unverified wire-level `ZDR`, and missing upstream `DSSE` signatures limit regulated enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Interop wedge & trigger:** Keep Hugging Face as an optional `UserGlobal` `Interop` mirror and pinned `:provider` endpoint for developers already holding `hf_` tokens (`ADR-0014`).
* **Migration & proof-of-value:** Split `hf-weights` (passive `4 MiB` Range download) from `hf-inference` (cloud prompt egress), exclude `hf-hub` and `reqwest` from `srx-llm` (`ADR-0011`), and pair mirrors with `WeightCasStore` offline imports.
* **Counter-messaging:** Offer verified `TUF` + `DSSE` Ed25519 manifests via `Sharbh Hub` with canonical `chat_template` overrides and `AirgapLocal` defaults under clean-room `MIT` core code.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* One OpenAI-compatible router URL unlocks many serverless open-weight partners at zero platform markup.
* Hub hosts the broadest catalog of open-weight GGUF, `safetensors`, and `ONNX` model releases.

### How Sharbh Outperforms or Uses It

* **Split-scope `UserGlobal` `Interop`:** Separates passive `hf-weights` downloads from cloud `hf-inference` calls inside the OS keyring and `srx-proxy`, blocking repo overrides (`ADR-0014`).
* **Pure-Rust, zero-`hf-hub` client:** Keeps `srx-llm` under `25 MiB` idle RSS and free of `reqwest` and `hf-hub` (`ADR-0011`).
* **Verified manifest trust fabric:** Pairs federated Hugging Face mirrors with `Sharbh Hub` `TUF` + `DSSE` Ed25519 manifests, `4 MiB` chunk SHA-256 checks, canonical `chat_template` overrides, and `StaticModelCatalog::family_for_model()` normalization.

### Structural Weaknesses Sharbh Refuses to Inherit

* Never link `hf-hub` or Python SDKs inside the core ADE runtime.
* Never allow ambient `HF_TOKEN` reads inside worker processes or repo-level `base_url` overrides.
* Never accept pickle `.bin` weights, floating unpinned URLs, or silent `:fastest` / `:cheapest` host switching.

---

## Primary Sources

* [Hugging Face Inference Providers Documentation](https://huggingface.co/docs/inference-providers/index)
* [Hugging Face Hub Documentation](https://huggingface.co/docs/hub/index)
* [Hugging Face safetensors Documentation](https://huggingface.co/docs/safetensors)
* [Hugging Face Security and Pickle Scanning Guide](https://huggingface.co/docs/hub/security-pickle)

---

## Cross-References

* [OpenRouter Dossier](../openrouter/README.md)
* [OpenCode Zen / Go Dossier](../opencode-zen/README.md)
* [Candle Dossier](../candle/README.md)
* [Dedicated Platforms Design](../../design/platforms.md)
* [ADR-0014: Dedicated Platforms](../../adr/0014-platforms.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Design Directory Index](../README.md)
