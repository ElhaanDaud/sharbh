# OrcaReplay

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** `https://github.com/continuum-ai-corp/orcareplay` (`orca record` CLI)
* **Access & License:** **Open Source** (`Apache-2.0` code; `CC-BY-4.0` for `orca-trace v0` specification)
* **Language / Stack:** **TypeScript** core (~88.5%), **Python** (~6.1%), and **JavaScript** (~5.4%)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Continuum-AI-Corp/OrcaReplay` | SPDX `Apache-2.0` | release `v0.5.0` | stars `1,242` | pushed `2026-10-01` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `orca record` wraps agent runs, replays traces offline, and forks checkpoints. |
| **TUI** | None | No terminal dashboard for timeline inspection. |
| **Desktop GUI** | None | No native desktop trace viewer. |
| **IDE** | None | No integrated editor or diff-gutter overlay. |
| **Web** | None | No browser client or `wasm32` trace explorer. |
| **Mobile** | None | No iOS or Android companion app. |
| **Tablet** | None | No iPadOS or Android tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

---

## Core Concepts and Technical Mechanisms

* **Boundary capture:** OrcaReplay records LLM, MCP, PTY, and file changes at the process and socket boundary. It operates below agent frameworks such as LangGraph, CrewAI, and Aider.
* **Portable trace archive:** The `orca-trace v0` format stores an integrity manifest, an append-only `events.jsonl` stream, and a causal DAG. Content-addressed blobs and a shadow Git store hold full payloads.
* **Transparent MCP tee:** The launcher rewrites MCP server configuration to insert a proxy tee. The tee records bidirectional JSON-RPC schemas, calls, results, and errors.
* **PTY shell capture:** A pseudo-terminal wrapper on Linux and macOS captures shell commands, exit codes, and durations. Per-turn diffs track file edits accurately.
* **Offline replay and fork:** Teams replay saved runs offline without live provider calls. Step-level forks send a failed turn to a different model for side-by-side comparison.
* **Trace query MCP:** OrcaReplay exposes recorded traces as an MCP server. Agents inspect past execution history to diagnose errors.

---

## Architectural Trade-offs and Limitations

* **Node.js and Python overhead:** The TypeScript and Python runtime increases idle memory and startup latency compared with native Rust.
* **No OS isolation:** Socket proxy and PTY wrappers observe actions but do not enforce sandbox policy.
* **CLI-only UX:** Lack of a TUI, Desktop GUI, or Web timeline limits interactive checkpoint inspection.
* **External Git dependency:** Shadow Git stores add subprocess churn on heavy file mutation workloads.
* **No secret redaction gate:** Raw socket and PTY capture risks secret retention without strict pre-write redaction.

---

## How Sharbh Surpasses or Uses This

### What Makes OrcaReplay Effective Today

* Captures LLM, MCP, PTY, and filesystem events below framework boundaries without code edits.
* Publishes the `orca-trace v0` specification under `CC-BY-4.0` for tool interoperability.
* Supports deterministic offline replay and single-turn checkpoint forks across models.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **First-party Rust trace engine:** `srx-trace` replaces the TypeScript runtime with zero-copy append logs and `<15 MB` daemon RSS.
* **Policy-enforced capture:** `srx-pty` and `srx-sandbox` pair capture with `Cedar` authorization so unsafe calls fail closed before execution.
* **Native VCS integration:** `srx-vcs` uses `ChangeId` snapshots instead of external shadow Git subprocesses for zero-copy checkpoints.
* **Unified timeline surfaces:** `srx-ui` renders causal trace DAGs, diffs, and fork comparisons across CLI, TUI, Desktop GUI, and Web.
* **Attribute-safe spec reuse:** Sharbh keeps `MIT` core code and can emit `orca-trace v0` archives with `CC-BY-4.0` attribution.

### Structural Weaknesses Sharbh Refuses to Inherit

* High-overhead TypeScript and Python capture processes on every agent invocation.
* Observation-only proxies with no capability firewall or secret redaction gate.
* CLI-only trace workflows without visual DAG inspection or integrated diff review.

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
