# Headroom (`headroomlabs-ai/headroom`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source Repository:** `https://github.com/headroomlabs-ai/headroom` (also mirrored under `chopratejas/headroom`)
* **Access and License:** Open-source **`Apache-2.0`**
* **Language / Stack:** Local HTTP proxy, CLI wrappers (`headroom wrap claude`, `headroom wrap codex`), Python/TS SDKs, MCP server, Rust-accelerated JSON module, and ~500 MB `Kompress` prose model
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `headroomlabs-ai/headroom` | SPDX `Apache-2.0` | release `v0.46.0` | stars `82,411` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `headroom proxy` and `headroom wrap` launch and attach the local compression proxy. |
| **TUI** | None | Proxy logs and stats emit to terminal or JSONL files. |
| **Desktop GUI** | None | No native desktop app ships. |
| **IDE** | Indirect | Wraps `claude`, `codex`, `cursor`, `copilot`, `aider`, and `opencode` via `headroom wrap`. |
| **Web** | None | Local HTTP proxy only (`127.0.0.1:8787`). |
| **Mobile** | None | No mobile client ships. |
| **Tablet** | None | No tablet layout ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Proxy flags:** `headroom proxy --port 8787 --host 127.0.0.1 --budget <USD> --log-file <path> --no-optimize --no-cache --no-ccr --no-ccr-proactive-expansion --intercept-tool-results --telemetry`.
* **Environment vars:** `HEADROOM_TELEMETRY=on` enables aggregate opt-in telemetry; `HEADROOM_MODE` warns when conflicting with a shared proxy.
* **Tool pass-through:** `headroom wrap <target> -- <args>` forwards extra flags straight to the wrapped agent CLI.

---

## Core Concepts and Technical Mechanisms

Headroom compresses LLM context payloads between coding agents and model providers. It preserves exact raw payloads locally for recovery on demand.

### Pipeline Stages

* **`ContentRouter`:** Classifies each context block by type (JSON, code, logs, or prose) and routes it to a matching compressor.
* **`SmartCrusher`:** Uses Rust-accelerated parsing (under `50 ms`) to collapse repeated JSON arrays, deduplicate keys, and flatten nested objects (`60–95%` reduction).
* **`CodeAwareCompressor`:** Parses source code via Tree-sitter to strip comments, docstrings, and excess whitespace while it keeps logic intact.
* **`Kompress` (`Kompress-v2-base`):** Runs a ~500 MB compact model trained on agent traces to compress prose, docs, and unstructured logs.
* **`CCR` (Compress-Cache-Retrieve):** Stores raw uncompressed bytes locally by content hash. Agents call `headroom_retrieve` to fetch full detail when needed.
* **`CacheAligner`:** Normalizes volatile timestamps, request IDs, and shifting prefixes inside live messages so provider prompt KV-cache prefixes hit.

```mermaid
flowchart LR
    Wrap["Wrapped CLI (headroom wrap)"] --> Proxy["headroom proxy (127.0.0.1:8787)"]
    Proxy --> Router["ContentRouter (SmartCrusher / CodeAware / Kompress)"]
    Router --> Align["CacheAligner + CCR Hash Store"]
    Align --> Prov["LLM Provider"]
```

### Reported Benchmarks

* **Code search (100 results):** `17,765` tokens drop to `1,408` tokens (`~92%` cut).
* **SRE incident logs:** `65,694` tokens drop to `5,118` tokens (`~92%` cut).
* **GitHub issue triage:** `54,174` tokens drop to `14,761` tokens (`~73%` cut).
* **General codebase exploration:** `78,502` tokens drop to `41,254` tokens (`~47%` cut).
* **Net multi-prompt inputs:** `~26–40%+` input-token cuts with `95–100%` reported accuracy on QA and eval suites.

---

## Release Notes and Feature Evolution

* **`v0.46.0` (`pushed 2026-12-20`, `82,349` stars, `Apache-2.0`):** Combines Rust-accelerated `SmartCrusher` (`<50 ms`), Tree-sitter `CodeAwareCompressor`, `Kompress-v2-base` (`~500 MB`), `CacheAligner`, `CCR` (`headroom_retrieve`), and `headroom wrap` tool launchers.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Flag / Env | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Proxy bind** | `headroom proxy --host --port` | `127.0.0.1:8787` loopback default | In-process `srx-agent` (no proxy hop) |
| **Budget & logging** | `--budget <USD>`, `--log-file <jsonl>` | Daily spend cap and JSONL logs | `srx-kernel` SQLite circuit breakers |
| **Feature toggles** | `--no-optimize`, `--no-cache`, `--no-ccr`, `--no-ccr-proactive-expansion` | Disables compression, cache, or `CCR` | Typed `.srx/config.toml` toggles |
| **Tool interception** | `--intercept-tool-results` | Captures tool payloads for `CCR` | Native `CAS` + `read_cas_span` |
| **Wrapper targets** | `headroom wrap <claude\|copilot\|codex\|aider\|cursor\|opencode> -- <args>` | Spawns proxy and configures CLI | First-party `srx` runtime |
| **Telemetry & mode** | `--telemetry`, `HEADROOM_TELEMETRY=on`, `HEADROOM_MODE` | Opt-in aggregate stats | Denied under `AirgapLocal` |

---

## Developer Workflow Analysis

1. **Launch proxy or wrapper:** Developer runs `headroom proxy --port 8787 --budget 10.00` or `headroom wrap claude`.
2. **Compress by type:** `ContentRouter` sends JSON to `SmartCrusher`, code to `CodeAwareCompressor`, and logs to `Kompress`.
3. **Preserve prefix cache:** `CacheAligner` stabilizes volatile timestamps and request IDs so provider KV caches hit.
4. **Retrieve exact spans:** Raw payloads sit hash-keyed in `CCR` for on-demand `headroom_retrieve` calls.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `82,349` GitHub stars (`headroomlabs-ai/headroom`, release `v0.46.0`, pushed `2026-12-20`).
* **Upstream savings claims:** Reports `~92%` cuts on code search and SRE logs, `~73%` on GitHub issues, `~47%` on exploration, `~26–40%+` net input cuts, and `<50 ms` `SmartCrusher`.
* **Independent replay:** Sharbh pure-Rust head-to-head replay remains `Unmeasured` inside CI.

---

## Security Posture, CVEs, and User Pain Points

* **External proxy hop:** Python/TS sidecar runs outside `AgentPolicyGate` and local-CA custody.
* **Unmanaged `Kompress` weights:** Optional `~500 MB` model allocates RAM/VRAM outside `ResourceLeaseBroker`.
* **Comment-strip hazard:** Removing docstrings can delete `SAFETY:` invariants and contract notes.
* **LAN exposure risk:** Passing `--host 0.0.0.0` exposes the local proxy across untrusted networks.

---

## Architectural Trade-offs and Limitations

* **External proxy hop:** Running Headroom as a local HTTP proxy adds a Python or TypeScript process outside `AgentPolicyGate` and local-CA custody.
* **Unmanaged model memory:** The optional `Kompress` ~500 MB weights consume RAM or VRAM outside a host-wide lease broker.
* **Lossy-code risk:** Stripping comments or docstrings can erase safety invariants, `SAFETY:` notes, or contract comments that an agent needs.
* **Separate MCP surface:** Exposing `headroom_retrieve` via an external MCP server adds extra schema tokens and round-trips.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `Apache-2.0` (`v0.46.0`, `82,349` stars), `ContentRouter`, Rust-accelerated `SmartCrusher` (`<50 ms`), `CodeAwareCompressor`, `Kompress-v2-base` (`~500 MB`), `CacheAligner`, and `CCR` (`headroom_retrieve`). |
| **Weaknesses** | External Python/TS proxy outside `AgentPolicyGate`, unmanaged `~500 MB` `Kompress` weights outside `ResourceLeaseBroker`, comment-stripping hazard on `SAFETY:` invariants, and separate MCP schema cost. |
| **Opportunities** | Embed prefix stabilization, JSON collapse, safety-preserving AST skeletons, and `read_cas_span` directly in pure-Rust `srx-agent` with lease-governed optional neural compression. |
| **Threats** | Passing `--host 0.0.0.0` exposes unauthenticated local traffic; stripping docstrings removes critical invariants and triggers subtle agent regressions. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Headroom` (`v0.46.0`)** | `Apache-2.0` (`$0` OSS) | Local HTTP proxy wrapping `claude`, `codex`, `cursor`, `copilot`, `aider`, `opencode`. | Extra Python/TS proxy hop and optional `~500 MB` model RAM. |
| **`Caveman` (`v5.1.0`)** | `Apache-2.0` from `v3.0.0+` (`$0` OSS) | Output brevity skills plus `Trim-2` local tool-log proxy. | Telegraphic prose risk on human-facing outputs. |
| **`Sharbh srx-agent`** | `MIT` (`$0` core software) | In-process pure-Rust `CAS`, `read_cas_span`, `SAFETY:` preservation, and `srx-llm` leases. | Integrated directly into Sharbh rather than `headroom wrap` shims. |

* **Cost and benchmark TCO:** Software is free (`Apache-2.0`); upstream claims `~92%` cuts on code search/SRE logs, `~73%` on GitHub issues, and `~26–40%+` net input cuts. Independent Sharbh Rust head-to-head replay remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / Incident Engineer Persona:** Compresses `65,694`-token incident logs down to compact slices while keeping exact raw retrieval in `CCR`.
* **Multi-CLI Developer:** Attaches `headroom wrap <target>` across `claude`, `codex`, `cursor`, and `opencode` with `--budget <USD>` caps.
* **Safety-Focused Systems Team:** Replaces lossy comment stripping with AST skeletons that preserve `SAFETY:` invariants and doc contracts.
* **Switching costs:** Low for loopback proxy clients (`127.0.0.1:8787`); moderate when moving JSONL `--log-file` billing scripts to `srx-kernel` SQLite circuit breakers.

---

## STRIDE Threat Model

| Threat | Mechanism in `Headroom` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Local process binds `127.0.0.1:8787` ahead of `headroom proxy`. | Remove separate HTTP proxy hop by running compaction in-process in `srx-agent`. |
| **Tampering** | `CodeAwareCompressor` strips `SAFETY:` comments or contract invariants. | Preserve `SAFETY:`, doc contracts, and compiler directives in Sharbh AST skeletons. |
| **Repudiation** | Separate proxy JSONL logs drift from agent task and `ChangeId` receipts. | Store compaction receipts and spend limits inside `srx-kernel` SQLite. |
| **Information Disclosure** | `--host 0.0.0.0` or opt-in `HEADROOM_TELEMETRY=on` exposes traffic outside `AgentPolicyGate`. | Enforce `AirgapLocal` deny rules and keep all raw bytes inside local-CA custody. |
| **Denial of Service** | Unmanaged `~500 MB` `Kompress` weights compete with builds for RAM/VRAM. | Govern optional neural compressors inside `srx-llm` under `ResourceLeaseBroker`. |
| **Elevation of Privilege** | Prompt injection recovered via `headroom_retrieve` steers wrapped CLI tools. | Tag `read_cas_span` outputs with `TrustRank` before policy-gated execution. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Deleted `SAFETY:` comment causes unsafe patch** | High | Medium | Review / test failure | Keep safety comments, doc contracts, and compiler directives during skeleton generation. |
| **LAN exposure from `--host 0.0.0.0`** | High | Low | Socket / config audit | Eliminate external HTTP proxy hop inside `srx-agent`. |
| **RAM pressure from unmanaged `Kompress` model** | Medium | Medium | OS memory pressure alert | Manage optional model weights through `srx-llm` VRAM leases. |
| **`HEADROOM_MODE` conflicts with shared proxy** | Low | Medium | Startup warning log | Use typed `.srx/config.toml` toggles inside one daemon. |
| **Extra MCP schema bloat from `headroom_retrieve`** | Low | High | Prompt-token counter | Expose one native `read_cas_span` primitive with minimal stub text. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Heavy coding-agent users (`claude`, `codex`, `cursor`, `copilot`, `aider`, `opencode`) and SRE teams who cut token bills on large search, log, and issue payloads. |
| **Positioning & Messaging** | Promotes `Headroom` (`v0.46.0`) as a drop-in local HTTP proxy (`headroom wrap`) that cuts net prompt tokens `~26–40%+` (`~92%` on code search/SRE logs) with lossless `CCR` recovery. |
| **Distribution & Acquisition Channels** | High-momentum GitHub repo (`headroomlabs-ai/headroom`, `82,411` stars), `headroom wrap` CLI shims, Python/TS SDKs, MCP server (`headroom_retrieve`), and `Kompress-v2-base` weights. |
| **Pricing, Packaging & Monetization** | Open-source `Apache-2.0` (`$0`) local proxy and compression pipeline. Enterprise licenses, managed cloud plans, and ARR are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-code `headroom wrap <agent>` install shows immediate `--budget <USD>` savings on live agent sessions and encourages team-wide proxy adoption. |
| **Ecosystem, Partnerships & Moats** | Broad wrapper compatibility across six rival CLIs, Rust-accelerated `SmartCrusher` (`<50 ms`), `CacheAligner` KV-cache protection, and `~500 MB` `Kompress` model form a strong wedge. |
| **Retention, Expansion & Risks** | `--log-file` billing scripts create stickiness. Unmanaged `Kompress` VRAM pressure, `--host 0.0.0.0` exposure, and `CodeAwareCompressor` `SAFETY:` comment loss threaten safety. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target teams on `headroom wrap` who hit extra proxy-hop friction, `~500 MB` unmanaged `Kompress` RAM contention, or broken builds from stripped `SAFETY:` comments.
* **Migration & proof-of-value motion:** Move `--budget` tracking and `CCR` span retrieval into in-process `MIT` `srx-agent` (`CAS` + `read_cas_span`). Pair with `srx-kernel` SQLite circuit breakers, `ResourceLeaseBroker` (`srx-llm`), and `TrustRank` (`AgentPolicyGate`, `AirgapLocal`).
* **Counter-messaging:** Deliver lossless hash-keyed compaction and prompt prefix alignment natively inside one Rust daemon with zero Python/TS sidecar hops, zero MCP schema bloat, and intact `SAFETY:` invariants.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Routes JSON, code, logs, and prose to specialized compressors instead of applying one blind text filter.
* Protects server-side prompt KV-cache prefixes through `CacheAligner` stabilization.
* Pairs aggressive compression with lossless hash-keyed recovery (`CCR`).

### How Sharbh Outperforms or Uses It

* **In-process pure-Rust pipeline (`srx-agent`):** Sharbh runs prefix stabilization, JSON collapse, AST skeletons, and `CAS` storage directly in Rust with zero Python proxy hop.
* **Single `read_cas_span` primitive:** Sharbh exposes one native `CAS` span reader instead of a separate external MCP server.
* **Safety-comment preservation:** Sharbh preserves `SAFETY:`, doc contracts, and compiler directives during AST skeleton generation.
* **Lease-governed prose compression:** Any optional neural prose compressor runs inside `srx-llm` under explicit VRAM leases.

### Structural Weaknesses Sharbh Refuses to Inherit

* Python or Node.js proxy processes sitting outside `AgentPolicyGate`.
* Unmanaged 500 MB sidecar models outside the Resource Lease Broker.
* Blind comment stripping that deletes safety invariants from source files.

---

## Primary Sources

* [headroomlabs-ai/headroom GitHub Repository](https://github.com/headroomlabs-ai/headroom)
* [Headroom Releases (`v0.46.0`)](https://github.com/headroomlabs-ai/headroom/releases)

---

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Caveman Dossier](../caveman/README.md)
* [RTK Dossier](../rtk/README.md)
* [Design Directory Index](../README.md)
