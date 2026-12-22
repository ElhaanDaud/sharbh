# OrcaReplay

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [Continuum-AI-Corp/OrcaReplay](https://github.com/Continuum-AI-Corp/OrcaReplay)
* **Access & License:** Open-source, **Apache-2.0** code; **`CC-BY-4.0`** for `orca-trace v0` specification
* **Language / Stack:** **TypeScript** (~88.5%), **Python** (~6.1%), **JavaScript** (~5.4%), **`orca-trace v0`** archives, shadow **Git** store
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`orcareplay`** (`Continuum-AI-Corp/OrcaReplay`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Continuum-AI-Corp/OrcaReplay` | SPDX `Apache-2.0` | release `v0.5.0` | stars `1,244` | pushed `2026-10-01` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `orca record` to capture runs, replay traces offline, and fork checkpoints. |
| **TUI** | None | No interactive terminal dashboard for timeline inspection exists. |
| **Desktop GUI** | None | No native desktop trace viewer ships upstream. |
| **IDE** | None | No integrated editor or diff-gutter overlay exists. |
| **Web** | None | No browser client or `wasm32` trace explorer exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Transparent `MCP` proxy tee:** Rewrites `MCP` server configuration automatically to record bidirectional JSON-RPC schemas, calls, results, and errors.
* **Trace query `MCP` server:** Exposes saved execution archives back over `MCP` so agents diagnose past errors themselves.
* **Step-level model fork:** Re-runs a single failed checkpoint against a different LLM for side-by-side comparison.
* **Portable archive spec:** Uses the open `CC-BY-4.0` `orca-trace v0` layout (integrity manifest, `events.jsonl`, causal DAG, CAS blobs, shadow Git store).

---

## Core Concepts & Technical Mechanisms

OrcaReplay (`Continuum-AI-Corp/OrcaReplay`) is an `Apache-2.0` TypeScript/Python boundary recorder (`1,242` stars) that captures LLM, `MCP`, PTY, and file edits below agent frameworks into portable `orca-trace v0` archives (`CC-BY-4.0`) for offline replay and checkpoint forks.

* **Framework-agnostic boundary capture:** Intercepts LLM calls, `MCP` traffic, PTY commands, and filesystem edits below `LangGraph`, `CrewAI`, and `Aider`.
* **Portable `orca-trace v0` archive:** Combines an integrity manifest, append-only `events.jsonl`, causal DAG, content-addressed blobs, and a shadow Git store.
* **Transparent `MCP` tee:** Injects a proxy tee into `MCP` configs to capture bidirectional JSON-RPC schemas, arguments, results, and errors.
* **PTY shell capture:** Wraps Linux and macOS pseudo-terminals to record commands, exit codes, and durations alongside per-turn file diffs.
* **Deterministic offline replay:** Replays captured runs without hitting live LLM providers or incurring token cost.
* **Step-level checkpoint forks:** Sends a failed turn to an alternate model to compare outcomes side by side.
* **Trace query `MCP` server:** Allows active coding agents to search recorded trace history for root-cause debugging.
* **Node.js and Python overhead:** Multi-runtime capture (~88.5% TS, ~6.1% Python, ~5.4% JS) adds idle RSS and startup latency compared with native Rust.
* **Observation-only posture:** Proxies and PTY wrappers record traffic without enforcing OS sandboxes, `Cedar` gates, or pre-write secret redaction.
* **Shadow Git subprocess churn:** Maintaining a separate shadow Git store spawns extra subprocesses during heavy file-mutation runs.

```mermaid
flowchart LR
    Agent["Agent (LangGraph / CrewAI / Aider)"] --> Tee["MCP Tee + HTTP Proxy + PTY Wrapper"]
    Tee --> Store["orca-trace v0 (manifest + events.jsonl + DAG + CAS + Shadow Git)"]
    Store --> Replay["Offline Replay & Model Fork (CLI)"]
    Store --> Query["Trace Query MCP Server"]
    Sharbh["Sharbh srx-trace (Pure Rust + Cedar + Pre-Write srx-redact + ChangeId)"] -.supersedes.-> Tee
```

---

## Release Notes and Feature Evolution

* **`v0.5.0` (verified `2026-12-20`, `1,242` stars):** Active `Apache-2.0` release implementing `orca record`, `orca-trace v0`, `MCP` teeing, and offline checkpoint forks.
* **Spec licensing:** `orca-trace v0` published separately under `CC-BY-4.0` for cross-tool interoperability with attribution.
* **Update cadence:** Last pushed `2026-10-01`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Artifact | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `orca record` | CLI | Captures LLM, `MCP`, PTY, file edits | Built-in `srx-trace` inside `srxd` |
| `events.jsonl` | Archive | Append-only causal event stream | Zero-copy Rust append log + CAS |
| Integrity manifest | Archive | Checksums archive payload entries | BLAKE3 + `DSSE` signed receipts |
| Shadow Git store | Checkpoints | Captures per-turn diffs externally | Zero-copy `srx-vcs` `ChangeId` snaps |
| `MCP` proxy tee | Capture | Rewrites `MCP` config transparently | Native daemon `MCP` router + `Cedar` |
| `orca-trace v0` | Export | `CC-BY-4.0` portable spec format | Optional attributed export target |

---

## Developer Workflow Analysis

1. **Wrap run:** Developer launches an agent under `orca record`, which inserts the `MCP` tee, PTY wrapper, and shadow Git tracker.
2. **Archive capture:** Every prompt, tool call, shell exit code, and file diff writes into an `orca-trace v0` directory with causal DAG links.
3. **Offline debug and fork:** Team replays failures offline or forks a single turn to test a different model without re-running prior steps.
4. **Sharbh upgrade:** `srx-trace` captures typed events directly inside `<15 MB` `srxd` with pre-write `srx-redact`, `Cedar` enforcement, `ChangeId` checkpoints, and interactive timeline DAGs across CLI, TUI, Desktop, and Web (`ADR-0001`).

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `1,242` GitHub stars on `Continuum-AI-Corp/OrcaReplay`, release `v0.5.0`, pushed `2026-10-01`, SPDX `Apache-2.0` (`CC-BY-4.0` spec).
* **Language split:** ~`88.5%` TypeScript, ~`6.1%` Python, ~`5.4%` JavaScript.
* **Capture overhead and RSS:** Per-turn latency and shadow Git CPU cost remain `Unmeasured`.
* **Archive compression ratio:** Disk footprint per typical coding session remains `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Missing secret redaction gate (pain point):** Raw socket, `MCP`, and PTY capture risks saving plaintext API keys and tokens permanently inside `events.jsonl` or CAS blobs.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `Continuum-AI-Corp/OrcaReplay` `v0.5.0` as of `2026-12-20`.
* **No execution enforcement (pain point):** Observation-only tees record unsafe actions after they run rather than blocking them fail-closed.
* **CLI-only debugging (pain point):** Lacks TUI, Desktop GUI, or Web timeline explorers for branching causal DAGs.
* **Shadow Git churn (pain point):** Heavy edit loops trigger frequent external Git subprocess invocations.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Clean framework-agnostic boundary capture (`1,242` stars, `v0.5.0`); open `CC-BY-4.0` `orca-trace v0` spec; deterministic offline replay; step-level model forks; trace query `MCP` server. |
| **Weaknesses** | Heavy TypeScript/Python overhead; observation-only (no `Cedar` or OS sandbox); no pre-write secret redaction; shadow Git subprocess churn; CLI-only UX. |
| **Opportunities** | Adopting `orca-trace v0` as an optional attributed export format while capturing zero-copy, redacted, policy-enforced traces natively in pure Rust. |
| **Threats** | Plaintext credential leakage inside shared trace archives if teams export raw captures without scrubbing. |

### Strategic Takeaways

* **SO:** Capture causal DAGs, LLM/MCP/PTY events, and diffs natively inside pure-Rust `srx-trace` with zero framework patches.
* **WO:** Support optional `orca-trace v0` archive export with proper `CC-BY-4.0` attribution for ecosystem interop.
* **ST:** Apply mandatory pre-write `srx-redact` and `Cedar` gates before writing any payload to disk or CAS.
* **WT:** Never maintain external shadow Git subprocesses when native `ChangeId` snapshots exist inside `srx-vcs`.

---

## Competitive Positioning and TCO

| Dimension | `OrcaReplay` (`v0.5.0`) | Cloud Trace SaaS | `Sharbh` (`srx-trace`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0` + `CC-BY-4.0` spec | Subscription SaaS | `MIT` core (`$0`) | Attributed interop |
| **Capture Runtime** | TS (~88.5%) + Python + JS | SDK hooks in app | Pure-Rust inside `<15 MB` `srxd` | Zero proxy bloat |
| **Checkpoints** | Shadow Git subprocesses | Prompt logs only | Zero-copy `ChangeId` snapshots | Instant forks |
| **Security Gate** | Observation only | Redaction add-ons | Pre-write `srx-redact` + `Cedar` | Fail-closed capture |
| **Surfaces** | CLI only | Web dashboards | CLI, TUI, Desktop, IDE, Web | Interactive DAG UI |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Eval Engineer** | Replay and fork failed turns across models offline. | CLI-only inspection and shadow Git churn. | Low; `orca-trace v0` exportable. | Visual DAG forks + `ChangeId` snaps. |
| **Security Lead** | Guarantee trace archives never store raw secrets. | No built-in pre-write redaction gate. | Zero; fail-closed scrubbing. | Mandatory `srx-redact` + `DSSE`. |
| **Agent Debugger** | Inspect exact `MCP` payloads below frameworks. | Node/Python proxy overhead per run. | Low; standard `MCP` schemas. | Zero-copy daemon `MCP` router. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Altered trace archive impersonates valid run. | Integrity manifest checksums. | Sign manifests with `DSSE` / Ed25519 keys. |
| **Tampering** | Config rewrite inserts malicious third-party `MCP` tee. | Local wrapper ownership. | Native `srxd` `MCP` router avoids config rewriting. |
| **Repudiation** | Disputed edit missing from partial trace. | Boundary capture across PTY/MCP/FS. | Immutable hash-chained `srx-audit.db` logs. |
| **Information Disclosure** | Raw API keys captured inside `events.jsonl` / CAS. | None enforced pre-write. | Mandatory `srx-redact` + `srx-proxy --broker`. |
| **Denial of Service** | Massive binary edits bloat shadow Git / CAS store. | Content-addressed dedup. | Retention caps, size limits, compression. |
| **Elevation of Privilege** | Replay or fork executes destructive tool live. | Offline replay avoids live LLM calls. | Isolate forked replay inside `srx-sandbox`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Secret saved inside shared trace archive** | Critical | High | Credential exposure on share | Secret scanner | Pre-write `srx-redact` + brokered keys. |
| **Shadow Git stalls on huge monorepo** | Medium | Medium | Sluggish agent turns | Timeout alert | Zero-copy `srx-vcs` `ChangeId` snapshots. |
| **`MCP` config rewrite breaks custom client** | Medium | Medium | Tool startup failure | JSON parse error | Native in-daemon `MCP` tee inside `srxd`. |
| **Replay diverges on non-deterministic clock** | Low | Medium | Flaky eval comparison | Diff mismatch | Virtualize timestamps/env in `srx-sandbox`. |
| **Forked model runs destructive shell cmd** | High | Low | Host files altered during eval | Sandbox policy | Force replay/fork runs inside CoW sandboxes. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Agent debugger engineers and evaluation teams running `LangGraph`, `CrewAI`, or `Aider` who need zero-code-change flight recordings and offline step forks. |
| **Positioning & Messaging** | Positions as a framework-agnostic boundary recorder (`orca record`) producing portable `CC-BY-4.0` `orca-trace v0` archives for offline replay and model forks. |
| **Distribution & Acquisition Channels** | Distributes `Apache-2.0` CLI packages (`v0.5.0`, 1,244 stars) via `Continuum-AI-Corp/OrcaReplay`, npm/Node ecosystems, and the open `orca-trace v0` archive format. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` tool and `CC-BY-4.0` archive specification; hosted team replay or enterprise commercial pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Zero-friction CLI wrapper loop: run `orca record` to insert an `MCP` tee, PTY wrapper, and shadow Git store, then replay or fork failed turns offline. |
| **Ecosystem, Partnerships & Moats** | Framework-agnostic capture below `LangGraph`, `CrewAI`, and `Aider`, paired with an exposed trace-query `MCP` server and open `orca-trace v0` spec. |
| **Retention, Expansion & Risks** | Portable archives reduce lock-in, while raw secrets in `events.jsonl`, shadow Git subprocess churn, TS/Python runtime weight (`Unmeasured` RSS), and CLI-only UX slow adoption. |

### Sharbh Counter-GTM Playbook

* Displace OrcaReplay when teams hit CLI-only debugging limits, shadow Git subprocess overhead on large repos, or plaintext secret exposure inside `events.jsonl` and CAS blobs.
* Migrate capture workflows into pure-Rust `srx-trace` inside `<15 MB` `srxd` (`ADR-0001`) with mandatory pre-write `srx-redact`, `Cedar` gates, `srx-vcs` `ChangeId` snapshots, and `DSSE` receipts.
* Counter observation-only TS/Python wrappers with fail-closed `srx-sandbox` replay isolation, six-surface visual DAG timelines, and optional `CC-BY-4.0` `orca-trace v0` export under an `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes OrcaReplay Effective Today

* Captures LLM, `MCP`, PTY, and file changes cleanly below agent frameworks with zero code edits (`1,242` stars).
* Publishes the open `orca-trace v0` format under `CC-BY-4.0` for portable archives.
* Enables deterministic offline replay and step-level model forks via CLI and `MCP`.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party Rust `srx-trace` engine:** Replaces TypeScript/Python overhead with zero-copy append logs inside `<15 MB` `srxd` and mandatory pre-write `srx-redact` (`ADR-0001`).
* **Policy-enforced capture and `ChangeId` snaps:** Pairs `srx-pty` and `srx-sandbox` with `Cedar` gates and zero-copy `srx-vcs` snapshots instead of shadow Git subprocesses.
* **Multi-surface DAG UI and spec interop:** Renders causal DAGs and fork comparisons across CLI, TUI, Desktop GUI, and Web while optionally emitting `orca-trace v0` archives with `CC-BY-4.0` attribution.

### Structural Weaknesses Sharbh Refuses to Inherit

* High-overhead TypeScript and Python capture wrappers on every agent invocation.
* Observation-only proxies lacking capability firewalls or pre-write secret redaction.
* CLI-only trace workflows omitting visual DAG inspection and integrated diff review.

---

## Primary Sources

* [Continuum-AI-Corp/OrcaReplay GitHub repository](https://github.com/Continuum-AI-Corp/OrcaReplay)
* [OrcaReplay Releases (`v0.5.0`)](https://github.com/Continuum-AI-Corp/OrcaReplay/releases)
* [OpenTelemetry GenAI Conventions](https://opentelemetry.io/docs/specs/semconv/gen-ai/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
