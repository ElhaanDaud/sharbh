# Trae (ByteDance)

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [Trae (ByteDance)](https://www.trae.ai) | [Trae Pricing](https://www.trae.ai/pricing)
* **Access & License:** **Proprietary** commercial product by ByteDance (`Code - OSS` / Electron fork; token/usage-based tiers: Free `$0`, Lite `$3`/mo regional, Pro `$20`/mo, Pro+ `$60`/mo, Ultra `$200`/mo)
* **Language / Stack:** TypeScript / Electron VS Code fork (`Code - OSS`); closed cloud routing across frontier models (`GPT`, `Gemini`, `DeepSeek`) and ByteDance `Seed` models
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Trae**
<!-- srx:research:start -->
* **Verified Snapshot:** source `trae.ai` (IDE + SOLO mode; Free/Pro `$20`/Pro+ `$60`/Ultra `$200`) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Ships primarily as a desktop Electron IDE without standalone open-source headless CLI. |
| **TUI** | None | No native terminal UI ships. |
| **Desktop GUI** | Full | Primary Electron desktop shell (`IDE Mode` + autonomous `SOLO Mode`) on macOS and Windows. |
| **IDE** | Full | Fork of `Code - OSS` inheriting VS Code extensions, terminals, and debugging views. |
| **Web** | Partial | Cloud task queue executes background jobs linked to desktop accounts. |
| **Mobile** | None | No native mobile IDE ships. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Dual morphing modes (`IDE` vs. `SOLO`):** Switches between traditional editor-first layouts (`IDE Mode`) and autonomous planning/execution layouts (`SOLO Mode`) targeting end-to-end multi-file tasks.
* **Usage-based concurrent cloud limits:** Free allows `5,000` autocompletions/mo and `2` concurrent cloud tasks (Auto model only); Pro (`$20`/mo) unlocks `10` concurrent tasks and full model access; Pro+ (`$60`/mo) allows `15`; Ultra (`$200`/mo) allows `20`.
* **Multi-model cloud proxy:** Routes completions and agent turns through ByteDance-operated cloud endpoints across third-party frontier and `Seed` models.
* **SOLO quota burn:** Heavy multi-step autonomous runs require Pro tier or higher to avoid exhausting free token limits rapidly.

---

## Core Concepts and Technical Mechanisms

* **Morphing autonomy UX:** Adapts pane chrome dynamically between hands-on editing and hands-off agent orchestration so developers monitor specs, diffs, and previews cleanly.
* **Bundled VS Code extension compatibility:** Reuses `Code - OSS` ecosystem tooling, LSP extensions, and debuggers without rebuilding language support from scratch.
* **Cloud-pooled model billing:** Abstracts multi-vendor API keys behind monthly credit allotments (`$20`/`$60`/`$200`) and fast queues.

```mermaid
flowchart LR
    User["Developer (macOS / Windows Electron)"] --> Mode{"Workspace Mode"}
    Mode --> Ide["IDE Mode (Code - OSS Editor)"]
    Mode --> Solo["SOLO Mode (Autonomous Agent)"]
    Ide --> Cloud["ByteDance Closed Cloud Proxy"]
    Solo --> Cloud
    Cloud --> Models["Frontier + ByteDance Seed Models"]
    Cloud --> Tasks["Concurrent Cloud Tasks (2 - 20)"]
```

---

## Release Notes and Feature Evolution

* **Dual morphing `IDE` and `SOLO` modes:** Built atop `Code - OSS` / Electron to switch workspace chrome between hands-on editing and autonomous multi-file feature execution.
* **Cloud model proxy and quota tiers:** Added multi-provider routing (`GPT`, `Gemini`, `DeepSeek`, ByteDance `Seed`) with concurrent cloud task limits across Free (`2`), Pro (`10`, `$20`/mo), Pro+ (`15`, `$60`/mo), and Ultra (`20`, `$200`/mo).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Mode / Setting / Tier | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Workspace mode** | `IDE Mode` / `SOLO Mode` | Switches editor-first vs. autonomous task layout | `srx-ui` progressive-disclosure views |
| **Extension compat** | `Code - OSS` settings & extensions | Inherits VS Code editor, LSP, and debugger configs | Native `srx-editor` + LSP/DAP |
| **Model routing** | `Auto` (Free) or multi-provider selector (Pro+) | Routes via closed ByteDance cloud proxy | Direct `srx-llm` local / BYOK |
| **Quotas & concurrency** | `5,000` completions/mo (Free), `2`–`20` concurrent cloud tasks | Monthly allowance and parallel ceiling | Local Resource Lease Broker caps |

---

## Developer Workflow Analysis

1. **Editor-first start:** Developer works in `IDE Mode` on macOS or Windows reusing existing `Code - OSS` extensions and debuggers.
2. **Switch to `SOLO Mode`:** For multi-file tasks, developer toggles into `SOLO Mode` so the layout highlights specs, diffs, and previews.
3. **Concurrent cloud dispatch:** Developer queues background tasks up to the active plan cap (`2`–`20` parallel jobs).
4. **Diff review and merge:** Developer reviews cloud-generated diffs inside the Electron desktop shell and applies accepted changes.

---

## Empirical Metrics and Benchmarks

* **Pricing baseline (`trae.ai/pricing`):** Free (`$0`, `5k` completions, `2` tasks), Lite (`$3`/mo regional), Pro (`$20`/mo, `10` tasks), Pro+ (`$60`/mo, `15` tasks), Ultra (`$200`/mo, `20` tasks).
* **Electron idle RSS vs. `srx-ui`:** Chromium plus VS Code extension host memory overhead remains `Unmeasured` inside Sharbh CI; Sharbh targets `<50 MB` daemon idle RSS.
* **SOLO task pass rate:** Independent standardized SWE-bench scores for SOLO mode remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Closed cloud source-code egress:** Prompts, repo snippets, and SOLO context route through ByteDance-operated cloud servers, raising enterprise data-residency concerns.
* **Opaque proprietary fork:** Closed agent orchestration, telemetry hooks, and cloud routing prevent independent security auditing.
* **Electron memory bloat:** Heavy Chromium plus extension-host RAM competes with local compilers, Docker stacks, and local LLM inference.
* **Vendor lock-in and pricing churn:** Bundled credit pricing creates unpredictability when heavy SOLO sessions burn monthly allowances quickly.

---

## Architectural Trade-offs and Limitations

* **Zero offline local-first mode:** Core AI features depend on closed cloud infrastructure.
* **Electron fork maintenance tax:** Mirrors VS Code upstream churn while shipping zero pure-Rust primitives.
* **No formal `Cedar` or blind-holdout kernel:** Lacks local `Landlock`/`seccomp` sandboxing, `ChangeId` provenance, and sequential Refinery merge queues.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean UX transition between hands-on editing (`IDE Mode`) and higher-autonomy task execution (`SOLO Mode`).
* Aggressive entry pricing and broad model selection inside a familiar VS Code layout.

### How Sharbh Outperforms or Uses It

* **Pure-Rust dual-mode shell (`srx-ui` + `srx-editor`):** Delivers smooth progressive-disclosure layouts bridging direct editing (`<16 ms` keystroke budget) and autonomous Task DAG supervision with zero Electron wrapper (`ADR-0001`, `ADR-0002`, `FF-UI-001`).
* **Local-first zero-egress privacy (`srx-llm`):** Runs local weights (`mistral.rs`) or direct user-supplied BYOK keys through `srx-sandbox` egress proxies — zero proprietary third-party cloud proxy (`ADR-0004`, `ADR-0005`, `ADR-0006`).
* **Bounded concurrency + Refinery:** Enforces SQLite circuit breakers, host Resource Lease Broker caps, and `srx-oracle` blind holdouts across parallel local worktrees (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never route private developer code through a closed third-party cloud proxy by default.
* Never wrap `Code - OSS` / Electron when pure Rust delivers lower idle RSS and faster latency.
* Never lock autonomous multi-file workflows behind opaque monthly credit tiers.

---

## Primary Sources

* [Trae Official Site](https://www.trae.ai)
* [Trae Pricing](https://www.trae.ai/pricing)
* [Trae SOLO Mode Overview](https://www.trae.ai/solo)

---

## Cross-References

* [Cursor Dossier](../cursor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
