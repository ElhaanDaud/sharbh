# Cosine (Genie / Lumen / `CosineAI/cli`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [CosineAI/cli](https://github.com/CosineAI/cli)
* **Access & License:** **Proprietary** commercial software (closed-source `cos` CLI, desktop app, cloud platform, and custom **Lumen** / **Genie** models)
* **Language / Stack:** Closed proprietary CLI / Desktop / Cloud stack
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **Cosine** (`CosineAI/cli`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `CosineAI/cli` | release `latest` | stars `0` | pushed `2026-12-17` | verified `2026-12-20` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Cosine pairs custom fine-tuned software-engineering models (`Lumen`, evolved from `Genie`) with a closed-source terminal coding CLI (`cos`), desktop client, and enterprise air-gapped deployment offering.

* **Three autonomous execution modes:** Switches `cos` between `Plan` (read-only architecture mapping), `Auto` (autonomous code edits), and `Swarm` (parallel subagent orchestration).
* **Lumen Scout model:** Handles lightweight codebase mapping, utility queries, and retrieval steps to reduce flagship inference cost.
* **Lumen Outpost model:** Serves as Cosine's flagship coding model tuned for clean patches and legacy languages including `COBOL`, `ABAP`, `Fortran`, and `Verilog`.
* **Lumen Sovereign model:** Targets regulated defense, finance, and government teams with private localized deployment options.
* **Model-agnostic routing layer:** Routes requests through third-party frontier models (Claude, GPT, Gemini, Kimi) via credit multipliers or personal API credentials.
* **MCP compiler-grade tooling:** Connects external MCP servers for symbol resolution, type diagnostics, and exact file/line references plus browser/computer-use drivers.
* **Git commit checkpointing:** Saves every agent edit as a local `git` commit automatically so developers roll back faulty steps immediately.
* **Persistent project memory:** Stores repository conventions and session rules inside `AGENTS.md` alongside persistent session history.
* **Cross-platform binary install:** Distributes `cos` via Homebrew (`brew install CosineAI/tap/cos`), `winget`, and a shell installer (`https://cosine.sh/install`).
* **Air-gapped enterprise tier:** Offers on-premises installations with zero outbound internet connectivity, dedicated tenants, and enterprise audit logs.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary (proprietary) | Closed-source `cos` terminal agent with `Plan`, `Auto`, and `Swarm` modes. |
| TUI | Supported (proprietary) | Interactive terminal session interface inside `cos`. |
| Desktop GUI | Supported (proprietary) | Closed desktop application tied to Cosine cloud/enterprise accounts. |
| IDE | Not shipped (standalone) | Operates primarily outside VS Code/JetBrains; uses `AGENTS.md` and `git`. |
| Web | Supported (SaaS) | Hosted workspace and cloud sandbox platform (`cosine.sh`). |
| Mobile | Not shipped | No native iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Install channels:** Homebrew tap `CosineAI/tap/cos`, Windows `winget`, and Linux shell bootstrapper (`cosine.sh/install`).
* **Mode & model controls:** Switches between `Plan`, `Auto`, and `Swarm` execution modes and overrides between `Lumen` tiers or third-party provider keys.
* **Community wrappers:** Public GitHub mirror `CosineAI/cli` carries `0` stars and minimal source transparency; no major open-source wrapper ecosystem exists.

---

## Architecture

```mermaid
flowchart LR
    Dev["Developer / Enterprise"] --> Cos["Closed cos CLI (Plan / Auto / Swarm)"]
    Cos --> Ctx["AGENTS.md + MCP + Browser Drivers"]
    Cos --> Router["Model Router (Credit / BYO Key)"]
    Router --> Lumen["Lumen Scout / Outpost / Sovereign"]
    Router --> External["Claude / GPT / Gemini / Kimi"]
    Cos --> Git["Auto Git Commit Checkpoints"]
```

---

## Empirical Metrics & Benchmarks

* **Published pricing tiers:** Public plans list Starter at `$19/mo`, Team at `$199/mo`, and Enterprise at `$999/mo` (credit-based billing); air-gapped deployments require custom contracts.
* **Runtime benchmarks:** Upstream publishes no independent CLI cold-start latency, idle-RSS, or open reproducible SWE benchmark harnesses (`unmeasured` runtime overhead).
* **Repository snapshot:** Mirror repo `CosineAI/cli` shows `0` stars with release tag `latest` and push timestamp `2026-12-17`.

---

## Architectural Trade-offs, Security & User Pain Points

* **Fully closed runtime and weights:** Proprietary `cos` binary, cloud control plane, and `Lumen` weights block source auditing, local forks, and `MIT` redistribution.
* **Credit-multiplier opacity:** Mixing native `Lumen` quotas with multiplier-priced third-party models makes overnight batch cost harder to predict than direct API billing.
* **Commercial air-gap paywall:** On-premises offline operation requires custom enterprise sales contracts rather than shipping as a zero-config local binary.
* **Opaque mirror repository:** Public `CosineAI/cli` distributes installers without inspectable runtime source code.
* **No public CVE history:** Closed-source distribution limits external security auditing and independent vulnerability disclosure tracking.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Aligns specialized coding models (`Lumen Scout` / `Outpost` / `Sovereign`) with legacy-language support (`COBOL`, `ABAP`, `Fortran`, `Verilog`) and automatic `git` commit checkpoints.
* Addresses real regulated-enterprise demand for zero-egress air-gapped coding agents.

### How Sharbh Outperforms or Uses It

* **Verdict: `Disqualified`:** Sharbh excludes Cosine completely from its `MIT` workspace, runtime dependencies, and interop defaults.
* **Open air-gapped default:** Every Sharbh installation supports `Airgap-Local` OS egress policy enforcement, local open-weight inference (`srx-llm` / `llama-server` / `mlx-lm`), and zero-cost `git` worktree checkpoints.
* **Native `Swarm` and `AGENTS.md`:** Sharbh executes parallel worktree DAGs, canonical `.agents/` rules, and sanitized JSONL distillation traces for teams training custom LoRA adapters without vendor lock-in.

### Structural Weaknesses Sharbh Refuses to Inherit

* Shipping opaque closed-source CLI binaries distributed via curl-to-shell installers.
* Paywalling air-gapped local execution behind custom enterprise contracts.
* Tying automated rollback checkpoints to vendor-specific credit-metered cloud sandboxes.

---

## Primary Sources

* [CosineAI/cli GitHub repository](https://github.com/CosineAI/cli)
* [Cosine official website](https://cosine.sh)
* [Cosine pricing tiers](https://cosine.sh/pricing)
* [Cosine CLI installation documentation](https://docs.cosine.sh)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
