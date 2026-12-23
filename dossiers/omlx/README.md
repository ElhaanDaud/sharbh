# oMLX

* **Category:** Section 8A. Local LLM Inference Engines
* **Source / Distribution:** [jundot/omlx](https://github.com/jundot/omlx) *(`omlx.ai`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** Apple **MLX** server + **SwiftUI** macOS menu-bar app (OpenAI + Anthropic HTTP APIs)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **oMLX** (`jundot/omlx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jundot/omlx` | SPDX `Apache-2.0` | release `v0.8.8` | stars `26,155` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `omlx serve --model-dir <path> --port 8000` starts the local inference server. |
| **TUI** | None | Logs output to stdout; no terminal dashboard. |
| **Desktop GUI** | Full | Native macOS menu-bar app manages server state and settings. |
| **IDE** | Indirect | Coding agents connect over OpenAI-compatible and Anthropic-compatible HTTP endpoints. |
| **Web** | Partial | Exposes local HTTP inference endpoints; no browser IDE client. |
| **Mobile** | None | Targets Apple Silicon macOS hosts. |
| **Tablet** | None | No iPadOS client. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Persistent settings file:** Passing options to `omlx serve` saves configuration automatically to `~/.omlx/settings.json`.
* **Default model directory:** `--model-dir ~/.cache/huggingface/hub` reads standard Hugging Face local weight layouts.
* **Anthropic wire compatibility:** Exposes Anthropic-compatible message endpoints alongside OpenAI-compatible routes so coding agents connect without adapters.
* **Multi-slot SSD prefix cache:** Persists serialized KV blocks on disk across thread switches so resumed prompts skip full prefill.

---

## Core Concepts and Technical Mechanisms

* **Apple Silicon MLX runtime:** Executes quantized weights through Apple `MLX` over Unified Memory Architecture (`UMA`) with zero PCIe copy cost.
* **Paged KV allocation:** Splits Key-Value tensors into fixed memory blocks to reduce unified-memory fragmentation across concurrent prompts.
* **Tiered SSD prefix cache:** Serializes inactive KV blocks to local SSD storage (`safetensors`) and reloads matching prefixes on demand.
* **Multi-slot session isolation:** Tracks multiple distinct coding-agent threads so one conversation never overwrites another slot's cached prefix.
* **Continuous batching:** Schedules interleaved prompt prefills and token decodes inside one Apple Silicon server process.
* **Dual wire protocols:** Serves both OpenAI-compatible (`/v1/models`, `/v1/chat/completions`) and Anthropic-compatible HTTP endpoints.
* **Coding-agent optimization:** Targets repeated long-context prompt shifts from tools such as Claude Code, Cursor, and OpenClaw.
* **Menu-bar lifecycle:** Wraps the `omlx serve` process behind a macOS menu-bar control for desktop users.
* **Config auto-persistence:** Writes active CLI overrides into `~/.omlx/settings.json` for repeatable restarts.
* **Why Sharbh uses it as Interop:** Existing Apple Silicon users can expose `omlx` as a loopback `Interop` backend while Sharbh keeps volatile RAM-only KV reuse inside `srx-llm-local`.

```mermaid
flowchart LR
    Srx["Sharbh srx-llm (probe.rs / http.rs)"] -.->|"Loopback HTTP Interop"| Api["oMLX HTTP (OpenAI + Anthropic)"]
    App["macOS Menu-Bar App"] --> Api
    Api --> Batch["Continuous Batching & Paged KV"]
    Batch --> Mlx["Apple MLX Runtime (UMA / Metal)"]
    Batch --> Ssd["Persistent SSD KV Cache (safetensors)"]
    Mlx --> Cfg["~/.omlx/settings.json"]
```

---

## Release Notes and Feature Evolution

* **`v0.8.8` (pushed `2026-12-23`, verified `2026-12-23`, `26,155` stars, `Apache-2.0`):** Active macOS Apple Silicon serving release providing tiered RAM-plus-SSD prefix KV caching, multi-slot cache retention, OpenAI/Anthropic endpoints, and menu-bar management.
* **Prefix-reuse focus:** Built specifically to cut repeat prompt-prefill stalls when coding agents alternate across multiple long-context threads.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key / Flag | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `omlx serve --model-dir` | CLI flag | Directory holding MLX model weights | Read-only external cache path |
| `--port 8000` | CLI flag | Local HTTP server listen port | Fingerprinted by `probe.rs` |
| `~/.omlx/settings.json` | Config file | Auto-persisted server options | Untrusted external app config |
| SSD KV cache directory | Storage path | Persistent serialized KV blocks | Rejected inside `srx-llm-local` |
| OpenAI `/v1/models` | HTTP endpoint | Lists loaded local models | `RuntimeClass::DiscoveredBestEffort` |
| Anthropic messages API | HTTP endpoint | Serves Claude-style agent clients | Mapped via `EngineKind::Omlx` |

---

## Developer Workflow Analysis

1. **Install and start:** Developer launches the macOS menu-bar app or runs `omlx serve --model-dir ~/.cache/huggingface/hub --port 8000`.
2. **Warm agent prefix:** Coding agent sends a long repository prompt and populates paged RAM and SSD KV blocks.
3. **Switch threads:** Developer flips to a second task; `omlx` retains the first thread in a separate cache slot.
4. **Auto-discover in Sharbh:** `crates/srx-llm/src/probe.rs` fingerprints the loopback `oMLX` endpoint under `RuntimeClass::DiscoveredBestEffort`.
5. **Fallback to native:** When `omlx` stops, `srx-llm` routes cleanly to pure-Rust `srx-llm-local` (`ADR-0011`).

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's benchmark harness.
* **GitHub traction:** `26,155` stars on `jundot/omlx` (`Apache-2.0`), release `v0.8.8`, pushed `2026-12-23`.
* **TTFT savings:** Upstream documentation reports multi-second reductions vs cold 30-90 s prefills on long contexts; exact values depend on model size, SSD speed, and cache hit ratio and remain `Unmeasured` in Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory status:** No Sharbh-verified `CVE-` or `GHSA-` entries recorded at verification date (`2026-12-23`); monitor upstream `jundot/omlx` advisories.
* **Plaintext SSD KV cache risk:** Serializing KV tensors derived from source code and secrets to SSD leaves sensitive context data on disk outside volatile RAM.
* **Unauthenticated localhost endpoint:** Default loopback HTTP listeners trust local processes on the same machine unless bearer tokens are enabled.
* **User pain points:** macOS-only runtime, SSD wear and storage growth from large prefix caches, and Python/MLX dependency updates across macOS releases.

---

## Architectural Trade-offs and Limitations

* **Apple Silicon lock-in:** Depends on Apple `MLX` and `Metal` unified memory; Linux and Windows workstations receive zero coverage.
* **Disk latency vs security:** Persistent SSD KV spilling reduces repeat prefill times, yet it introduces disk I/O jitter and secret-persistence exposure.
* **Python serving path:** Adds Python runtime overhead and packaging drift relative to single-binary pure-Rust inference daemons.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong macOS traction (`26,155` stars, `v0.8.8`, `Apache-2.0`), OpenAI + Anthropic endpoints, menu-bar UX, and multi-slot SSD prefix caching. | Apple Silicon only; unencrypted SSD KV spilling creates data-at-rest risk; depends on Python MLX environment. |
| **Opportunities** | **Threats** |
| High demand from local coding-agent users seeking fast multi-thread prefix reuse on unified-memory Macs. | Pure-Rust engines (`srx-llm-local`, `mistral.rs`) match RAM prefix reuse without Python or disk-spill risk. |

* **Strategic takeaway:** `oMLX` validates multi-slot prefix KV caching for coding agents; Sharbh implements clean-room volatile RAM two-slot reuse in `crates/srx-llm/src/kv.rs` and accepts `oMLX` only as optional loopback `Interop`.

---

## Competitive Positioning and TCO

| Dimension | oMLX (`v0.8.8`) | Sharbh `srx-llm-local` |
| :--- | :--- | :--- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + Apple MLX + SwiftUI menu bar | Pure-Rust `Candle` + `gqa.rs` + `kv.rs` |
| KV cache storage | Tiered RAM + persistent SSD (`safetensors`) | Volatile RAM two-slot `KvArena` only |
| Platform support | macOS Apple Silicon only | Cross-platform target (Metal / CPU / CUDA) |
| API surface | OpenAI + Anthropic HTTP | Native IPC + OpenAI-compatible HTTP |
| Secret exposure at rest | KV blocks persist on disk | Zero KV persistence on SSD |

* **Operational TCO:** Treating `oMLX` as optional `Interop` avoids bundling Python/SwiftUI inside Sharbh and prevents disk-persisted code secrets on developer laptops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **macOS coding-agent developer:** Wants low TTFT when hopping between concurrent long-context coding sessions on Apple Silicon.
* **Anthropic-protocol user:** Connects local agents that expect Anthropic message payloads rather than OpenAI chat schemas.
* **Security-conscious enterprise team:** Rejects unencrypted KV cache files written to laptop SSDs and picks volatile RAM-only `srx-llm-local`.
* **Switching costs:** Low; Sharbh discovers `oMLX` over loopback HTTP, so users switch freely between `oMLX`, `mlx-lm`, and `srx-llm-local`.

---

## STRIDE Threat Model

| Category | Risk in oMLX (`v0.8.8`) | Mitigation in Sharbh (`srx` / `ADR-0006`) |
| :--- | :--- | :--- |
| **Spoofing** | Local process binds port `8000` before `oMLX` | Fingerprint `/v1/models` and `owned_by` in `probe.rs` |
| **Tampering** | Modified SSD KV cache block corrupts completions | Never load external disk KV blocks in `srx-llm-local` |
| **Repudiation** | Missing link between request and cached prefix state | Log endpoint, model, and usage in `srx-audit.db` |
| **Information Disclosure** | Source code and secrets persist inside SSD KV files | Enforce volatile RAM-only `KvArena` (`ADR-0011`) |
| **Denial of Service** | Unbounded SSD cache or concurrent batch fills unified RAM | Cap client concurrency and route under `srxd` leases |
| **Elevation of Privilege** | Untrusted `~/.omlx/settings.json` weakens runtime rules | Treat external server configs as untrusted (`ADR-0006`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| SSD KV cache exposes secret prompt | Data-at-rest leak | High | Policy review | Use volatile `KvArena` for sensitive repos |
| Port `8000` collision with `mlx-lm` | Wrong backend selected | Low | `probe.rs` fingerprint | Narrow `mlx-lm` check away from `omlx` |
| Server exits during macOS sleep/wake | Requests fail | Low | Health timeout | Fall back cleanly to `srx-llm-local` |
| Large prompt triggers UMA swap | UI stall during builds | High | RSS/swap telemetry | Bound slot tokens and active leases |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Apple Silicon developers running local coding agents (Claude Code, Cursor, OpenClaw) on `32 GB`-`128 GB` Macs. |
| **Positioning & Messaging** | Eliminates slow multi-thread prompt re-prefill on Apple Silicon through paged RAM-plus-SSD prefix caching and one menu-bar app. |
| **Distribution & Acquisition Channels** | Distributed via `jundot/omlx` (`26,155` stars, `v0.8.8`, `Apache-2.0`), `omlx.ai`, and macOS package installs. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` open-source app and server (`$0`); commercial offerings or revenue are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up Mac developer adoption driven by fast TTFT on coding-agent thread switches and zero-friction menu-bar setup. |
| **Ecosystem, Partnerships & Moats** | Deep Apple MLX specialization, Anthropic + OpenAI API parity, and SSD cache UX; constrained to macOS hardware. |
| **Retention, Expansion & Risks** | macOS lock-in, SSD security objections, and fast-moving pure-Rust inference engines pressure long-term retention. |

### Sharbh Counter-GTM Playbook

* **Optional loopback bridge:** Auto-discover running `oMLX` instances via `crates/srx-llm/src/probe.rs` and route through `EngineKind::Omlx` in `http.rs` (`ADR-0011`).
* **Volatile RAM prefix parity:** Deliver clean-room two-slot LCP prefix reuse directly inside `crates/srx-llm/src/kv.rs` and `gqa.rs` under `MIT` core (`ADR-0006`).
* **Security-first message:** Emphasize zero SSD KV persistence and cross-platform pure-Rust defaults with no bundled Python stack.

---

## How Sharbh Surpasses or Uses This

### What Makes oMLX Effective Today

* Reached `26,155` stars (`v0.8.8`, `Apache-2.0`) by pairing Apple `MLX` with paged KV allocation, multi-slot SSD prefix caching, dual OpenAI/Anthropic APIs, and a macOS menu-bar UI.

### How Sharbh Outperforms or Uses It

* **Auto-discovered loopback `Interop`:** `crates/srx-llm/src/probe.rs` fingerprints `oMLX` as `RuntimeClass::DiscoveredBestEffort`, and `crates/srx-llm/src/http.rs` routes via `EngineKind::Omlx`.
* **Clean-room volatile KV arena:** `crates/srx-llm/src/kv.rs` (`KvArena`) and `gqa.rs` (`GqaModel`) deliver two-slot prefix reuse strictly in volatile RAM with zero disk spilling (`ADR-0011`).
* **Pure-Rust cross-platform default:** Keeps the `MIT` core (`ADR-0006`) free of Python, SwiftUI, and macOS-only runtime dependencies.

### Structural Weaknesses Sharbh Refuses to Inherit

* Plaintext SSD KV cache persistence that leaves prompt-derived repository data on disk.
* Apple Silicon-only architecture that excludes Linux and Windows workstations.
* Unbounded Python server processes outside the `srxd` Resource Lease Broker.

---

## Primary Sources

* [jundot/omlx Repository (Apache-2.0)](https://github.com/jundot/omlx)
* [oMLX Website](https://omlx.ai/)

---

## Cross-References

* [mlx-lm Dossier](../mlx-lm/README.md)
* [vllm-mlx Dossier](../vllm-mlx/README.md)
* [SGLang Dossier](../sglang/README.md)
* [llmfit Dossier](../llmfit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
