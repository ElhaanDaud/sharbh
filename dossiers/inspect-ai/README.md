# Inspect AI (UK AISI)

* **Category:** Section 9. Observability, Tracing, Evals & MCP/LLM Gateways (Domain A)
* **Source / Distribution:** [UKGovernmentBEIS/inspect_ai](https://github.com/UKGovernmentBEIS/inspect_ai)
* **Access & License:** Open-source, **MIT** (`UKGovernmentBEIS/inspect_ai`, UK AI Security Institute)
* **Language / Stack:** Python `3.11+` (`uv`), CLI (`inspect eval`, `inspect view`), VS Code extension, `Docker`/`Kubernetes`/`Proxmox` sandboxing, companion `inspect_evals` (200+ benchmarks)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Inspect AI** (UK AISI)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `UKGovernmentBEIS/inspect_ai` | SPDX `MIT` | release `0.3.298` | stars `3,586` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Inspect AI (`0.3.298`), built by the UK AI Security Institute (`AISI`), is an `MIT`-licensed declarative evaluation framework for measuring model capability, safety, and multi-turn agent behavior reproducibly across standardized benchmark suites.

* **Composable Task primitives:** Structures every eval cleanly from three Python building blocks: `Datasets` (prompts/metadata), `Solvers` (CoT, multi-turn, ReAct loops), and `Scorers` (exact match, symbolic parsers, LLM-graded judges).
* **Companion `inspect_evals` catalog:** Ships 200+ community-maintained benchmarks spanning coding (`SWE-bench`), reasoning (`GPQA`), cyber safety, and agent suites (`GAIA`).
* **Multi-provider and local routing:** Targets `OpenAI`, `Anthropic`, `Google`, `Mistral`, `Groq`, `AWS Bedrock`, `Azure`, plus local zero-egress `vLLM` and `Ollama` servers.
* **Built-in agent and `MCP` tools:** Supports ReAct loops, multi-agent handoffs with shared history, custom tools, `MCP` servers, bash, Python, web browsing, and text editing.
* **Isolated execution sandboxes:** Executes risky code-generation or cyber evaluations safely inside `Docker`, `Kubernetes`, or `Proxmox` sandboxes.
* **Visual log viewer (`inspect view`):** Serves a local browser UI inspecting every token, message turn, tool invocation, and per-sample score transcript.
* **VS Code authoring extension:** Steps through, runs, and debugs eval tasks interactively inside VS Code.
* **CI/CD regression gating:** Exits with structured pass/fail assertions allowing teams to gate model swaps or prompt updates on safety/accuracy thresholds.
* **Offline sovereign execution:** Runs completely air-gapped when pointed at local OpenAI-compatible inference servers and pre-cached datasets.
* **Rapid release cadence:** Active daily maintenance (`0.3.298`, pushed `2026-12-19`) backed by public-sector AI safety engineering.

---

## Surface Audit

| Surface | Support | Notes |
| --- | --- | --- |
| CLI | Full | `inspect eval`, `inspect view`, `inspect score`, and log-management commands (`Python 3.11+` / `uv`). |
| TUI | Partial | Live progress bars and sample scoring summaries inside terminals. |
| Desktop GUI | None | No standalone desktop app; inspects transcripts via browser UI or VS Code. |
| IDE | Full | Official VS Code extension for running, viewing, and debugging evaluation tasks. |
| Web | Full | Local `inspect view` web app exploring recorded trajectories, tokens, and tool calls. |
| Mobile | None | No mobile client. |
| Tablet | None | No tablet client. |
| TV | None | No TV surface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Sandbox backend selection:** `--sandbox docker|k8s|proxmox` isolates dangerous evaluation tasks without altering task logic.
* **Model target flags:** `--model <provider/model>` swaps between cloud APIs and local `vllm/` or `ollama/` endpoints reproducibly.
* **Pinning discipline:** Avoid floating `uvx inspect-ai`; pin exact `0.3.x` versions inside CI lockfiles to meet Sharbh SBOM hygiene.
* **Log output:** Writes structured `.eval` transcript archives consumed by `inspect view` and CI gate scripts.

---

## Architecture

```mermaid
flowchart LR
  Task["Inspect Task (Dataset + Solver + Scorer)"] --> CLI["inspect eval (Python 3.11+, MIT)"]
  CLI --> LLM["Cloud APIs or Local vLLM / Ollama"]
  CLI --> Sand["Sandbox (Docker / K8s / Proxmox)"]
  Sand --> Tools["Bash / Python / MCP Tools / Multi-Agent"]
  CLI --> Logs[".eval Transcript Archives"]
  Logs --> View["inspect view (Web UI / VS Code)"]
```

* Separating `Datasets`, `Solvers`, and `Scorers` with swappable sandboxes turns safety and capability suites into reproducible CI gates.

---

## Empirical Metrics & Benchmarks

* **Repository snapshot:** `3,586` GitHub stars, release `0.3.298`, pushed `2026-12-19`, license `MIT`.
* **Catalog breadth:** Companion `inspect_evals` hosts 200+ prebuilt benchmark implementations.
* **Benchmark note:** Sharbh contains no committed `inspect eval` run table grading `srx-agent` inside this repository.

---

## Architectural Trade-offs, Security & User Pain Points

* **Python `3.11+` runtime boundary:** Requires Python, `uv`, and optional `Docker`/`Kubernetes`/`Proxmox` backends—unsuitable for embedding in pure-Rust `srxd`.
* **Batch eval orientation:** Designed for offline CI scoring rather than `<16 ms` interactive ADE editing, PTY persistence, or live worktree orchestration.
* **Floating `uvx` supply-chain risk:** Unpinned PyPI execution violates Sharbh's reproducible SBOM and lockfile pinning rules.
* **Raw holdout trace visibility:** Showing raw `.eval` failure transcripts directly to authoring agents risks overfitting and reward hacking.
* **API spend amplification:** Running 200+ `inspect_evals` tasks across frontier models incurs high token bills without strict sample caps.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Mature, `MIT`-licensed benchmark catalog (`inspect_evals`, 200+ tasks) with reproducible solver/scorer semantics and `MCP` support.
* Flexible `Docker`/`Kubernetes`/`Proxmox` sandboxing for high-risk cyber and code evals.
* Local `inspect view` transcript UI works completely offline against local model servers.

### How Sharbh Outperforms or Uses It
* **Optional out-of-process `Interop` only:** Runs version-pinned `inspect eval` strictly inside external CI/benchmark runners aimed at local zero-egress endpoints or isolated sandboxes—zero Python in `srxd`.
* **Native blind-holdout verification inside ADE:** Everyday coding verification runs in pure-Rust `srx-oracle` using `#[serde(deny_unknown_fields)]` `AuthorView` vs `AuditorView` structs, `EvidenceTier` subordination, and `VerificationEnvelope` requirement-ID summaries.
* **Sandboxed mounts and policy gates:** Isolates optional Inspect AI runs behind CLI boundaries, `Cedar` authorization, and read-only host mounts.

### Structural Weaknesses Sharbh Refuses to Inherit
* No Python `3.11+` or `uv` runtime bundled inside Sharbh core binaries.
* No floating `uvx` installs bypassing pinned lockfiles and SBOM checks.
* No exposure of raw holdout failure traces to authoring agent loops.

---

## Primary Sources

* [UKGovernmentBEIS/inspect_ai GitHub repository](https://github.com/UKGovernmentBEIS/inspect_ai)
* [Inspect AI official documentation](https://inspect.aisi.org.uk/)
* [UK AISI inspect_evals benchmark catalog](https://github.com/UKGovernmentBEIS/inspect_evals)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 9)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
