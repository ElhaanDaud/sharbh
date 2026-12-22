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
* **Dual `IDE` and `SOLO` mode switching:** Adapts pane chrome between hands-on editing (`IDE Mode`) and higher-autonomy multi-file execution (`SOLO Mode`).
* **Tiered concurrent cloud caps:** Limits parallel cloud tasks across Free (`2`), Pro (`10`), Pro+ (`15`), and Ultra (`20`) tiers alongside `5,000` Free monthly autocompletions.
* **Multi-provider closed routing:** Proxies completions and `SOLO Mode` turns across `GPT`, `Gemini`, `DeepSeek`, and ByteDance `Seed` models through ByteDance cloud servers.
* **VS Code fork reuse (`Code - OSS`):** Inherits existing VS Code extensions, LSP servers, terminals, and debuggers on macOS and Windows while omitting any open headless CLI.
* **Regional entry pricing (`Lite`):** Pairs a regional `$3`/mo `Lite` tier with Pro (`$20`/mo), Pro+ (`$60`/mo), and Ultra (`$200`/mo) subscriptions.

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

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean UX morphing between hands-on `IDE Mode` and autonomous `SOLO Mode` task supervision. | Closed-source proprietary ByteDance cloud proxy blocks independent security and telemetry audits. |
| Aggressive entry pricing (Free `$0`, Lite `$3`/mo regional, Pro `$20`, Pro+ `$60`, Ultra `$200`/mo). | Prompts, repo snippets, and `SOLO Mode` context route off-machine to ByteDance cloud servers. |
| Bundles `Code - OSS` extensions, terminals, and debuggers across `GPT`, `Gemini`, `DeepSeek`, and `Seed`. | Zero offline local-first mode and zero standalone headless CLI or SSH TUI surface. |
| Scales concurrent cloud tasks cleanly (`2` on Free up to `20` on Ultra). | Heavy `Electron`/Chromium RAM overhead and no `Cedar`, OS sandbox, or blind oracle. |

| Opportunities | Threats |
| :--- | :--- |
| Replicate progressive-disclosure `IDE` <-> `SOLO` morphing inside pure-Rust `srx-ui` + `srx-editor`. | Enterprise data-residency policies block source-code egress through third-party closed proxies. |
| Offer local-first zero-egress privacy (`srx-llm` + BYOK) beating bundled monthly credit lock-in. | Heavy `SOLO Mode` runs exhaust monthly credit allowances fast, triggering pricing churn. |
| Deliver Linux, SSH TUI, Web, Mobile, Tablet, and TV parity beyond Trae's macOS/Windows desktop. | `Code - OSS` fork maintenance tax grows as upstream VS Code evolves rapidly. |
| Add local `Resource Lease Broker`, SQLite circuit breakers, `Refinery`, and `srx-oracle` holdouts. | Proprietary cloud outages or regional policy restrictions disrupt active engineering teams. |

### Strategic Takeaways

* **SO (Strengths + Opportunities):** Build smooth progressive-disclosure editing-to-DAG morphing inside `MIT` pure-Rust `srx-ui` without `Electron` bloat.
* **WO (Weaknesses + Opportunities):** Replace closed ByteDance cloud proxying and monthly credit caps with local `srx-llm` weights, BYOK keys, and hard SQLite breakers.
* **ST (Strengths + Threats):** Deliver transparent multi-provider routing directly to user-configured endpoints to satisfy enterprise data-residency reviews.
* **WT (Weaknesses + Threats):** Never route private developer code through closed third-party proxies or wrap `Code - OSS`/`Electron` for core ADE surfaces.

## Competitive Positioning and TCO

| Dimension | Trae (ByteDance) | Direct Rivals (`cursor` / `windsurf`) | Sharbh (`srx` Target) |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `$0` (`5k` comp, `2` tasks), Lite `$3`, Pro `$20` (`10`), Pro+ `$60` (`15`), Ultra `$200` (`20`). | `cursor`/`windsurf`: proprietary seat + usage tiers. | `MIT` pure-Rust core; \$0 IDE license with local `srx-llm` or BYOK. |
| **Idle Footprint** | `Electron` + extension-host RSS `Unmeasured` inside Sharbh CI. | Both ship Electron / VS Code-derived desktop shells. | `<50 MB` idle `srxd` + `<16 ms` keystroke budget (`srx-ui`). |
| **Offline / Air-Gap** | Zero offline local-first mode; core AI requires cloud proxy. | Cloud-bound primary inference loops. | 100% air-gapped local `srx-llm`, `srx-index`, and CoW worktrees. |
| **Extensibility** | `Code - OSS` extensions, LSPs, debuggers; no open headless CLI. | `.cursor/` or Windsurf rules, `MCP`, extensions. | `.agents/`, `SKILL.md`, `MCP`, `ACP` v2, and `WASI 0.3`. |
| **Governance / License** | Proprietary closed ByteDance product (`trae.ai`). | Both proprietary closed-source products. | `MIT` core repo with zero third-party cloud proxy lock-in. |

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Budget-Sensitive Builder** | Access multi-model completions and autonomous tasks cheaply inside a familiar VS Code UI. | Heavy `SOLO Mode` runs burn credit tiers fast; no local model routing. | Low: standard `Code - OSS` configs and Git repos port cleanly. | \$0 `MIT` core + local `srx-llm` models + transparent BYOK billing. |
| **Regulated Enterprise Team** | Adopt multi-file AI editing without sending private code through third-party proxies. | Data-residency concerns over closed ByteDance cloud routing and telemetry. | Low: zero proprietary agent config files locking repos to Trae. | Default `AirgapLocal` mode + auditable `MIT` Rust egress proxy. |
| **Linux / SSH Engineer** | Run dual editing-and-autonomy workflows across Linux laptops and remote devboxes. | Trae targets macOS/Windows desktop only with no TUI or headless CLI. | Low: standard Git and LSP toolchains migrate effortlessly. | Native six-surface parity across macOS, Linux, Windows, TUI, Web, Mobile. |

## STRIDE Threat Model

| Threat Category | Attack Vector in Trae | Current Mitigation | Sharbh Architectural Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Closed cloud proxy or extension update alters endpoint identity silently. | Proprietary desktop packaging (`Undisclosed` internals). | Pinned TLS / Ed25519 certs and explicit direct BYOK endpoint configs. |
| **Tampering** | Autonomous `SOLO Mode` applies unreviewed multi-file edits inside repo. | Diff review inside Electron desktop shell before apply. | Isolated CoW worktrees + `Refinery` merge queue + blind `srx-oracle`. |
| **Repudiation** | Closed telemetry and cloud task logs hide exact prompt-to-diff lineage. | Account-level cloud task history (`Undisclosed` schema). | Local hash-chained `srx-audit` WAL binding prompts, diffs, and receipts. |
| **Information Disclosure** | Prompts, repo snippets, and `SOLO Mode` context transit closed third-party proxy. | Commercial privacy policy only; closed client telemetry. | Zero third-party cloud proxy; default `AirgapLocal` + secret redaction. |
| **Denial of Service** | Cloud queue limits (`2`–`20` tasks) or exhausted credits stall active work. | Tiered monthly quotas (`$0`–`$200`/mo). | Local `ResourceLeaseBroker` concurrency caps + `5` SQLite cost breakers. |
| **Elevation of Privilege** | Unsandboxed `Code - OSS` extensions or `SOLO Mode` commands run as host user. | Standard VS Code extension host; no `Cedar`/microVM wall. | Mandatory `Tier2OsSandbox` (`Landlock`/`Seatbelt`) + `Cedar` rules. |

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Enterprise blocks Trae cloud egress** | High | High | Entire team barred from AI features due to residency rules. | Corporate firewall/compliance review rejection. | Run local `AirgapLocal` `srx-llm` or direct approved enterprise BYOK. |
| **Heavy `SOLO Mode` exhausts monthly credits** | Medium | High | Autonomous tasks throttle midway through sprint. | Monthly allowance alert inside desktop UI. | Route routine steps to local `srx-llm` + hard SQLite cost breakers. |
| **Cloud outage halts all AI editing** | Medium | Medium | Zero offline fallback when cloud proxy goes down. | Timeout / HTTP error on cloud task queue. | Keep local `srx-llm` + `srx-index` 100% functional offline. |
| **Electron RAM starves compilers and Docker** | Medium | High | Sluggish builds and swapping during active tasks. | OS memory pressure across renderer processes. | Native `gpui` desktop + `<50 MB` idle `srxd` with zero Electron. |
| **Benchmark opacity hides weak task quality** | Medium | Medium | Unverified `SOLO Mode` edits introduce subtle bugs. | `Unmeasured` SWE-bench; failed tests after apply. | Require blind `srx-oracle` holdout tests before any merge lands. |
| **Closed fork delays upstream VS Code fixes** | Low | Medium | Security/LSP updates lag upstream releases. | Version lag vs. `Code - OSS` releases. | Maintain pure-Rust `srx-editor` independent of Electron forks. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets cost-sensitive individual builders and macOS/Windows `VS Code` users wanting multi-model completions and autonomous `SOLO Mode` tasks at low entry prices. |
| **Positioning & Messaging** | Positions as a low-price `Code - OSS` IDE (`trae.ai`) switching between `IDE Mode` and `SOLO Mode` across `GPT`, `Gemini`, `DeepSeek`, and `Seed`. |
| **Distribution & Acquisition Channels** | Distributes directly via `trae.ai` desktop downloads for `macOS` and `Windows` alongside ByteDance regional developer marketing (`Lite` `$3`/mo tier). |
| **Pricing, Packaging & Monetization** | Offers Free (`$0`, `5,000` completions, `2` cloud tasks) and Lite (`$3`/mo regional). Paid tiers span Pro (`$20`/mo, `10` tasks), Pro+ (`$60`/mo, `15`), and Ultra (`$200`/mo, `20`). |
| **Sales Motion & Adoption Loop** | Developers start on Free (`$0`) with `Code - OSS` extensions, hit `2`-task or `5,000`-completion caps in `SOLO Mode`, and upgrade to Pro through Ultra tiers. |
| **Ecosystem, Partnerships & Moats** | Built on `VS Code` extension/LSP reuse, ByteDance `Seed` plus frontier model pooling, and cloud task queues scaling up to `20` concurrent runs. |
| **Retention, Expansion & Risks** | Expands via monthly credit tiers; risks include enterprise data-residency blocks on ByteDance cloud egress, `SOLO Mode` credit burn, closed telemetry, and missing `Linux`/CLI/TUI support. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Win `Trae` users hit by ByteDance cloud-egress blocks, `SOLO Mode` credit burn, `Electron` RAM bloat, or missing `Linux`, `TUI`, and CLI support.
* **Migration & proof-of-value:** Port Git repos and `LSP`/`DAP` configs onto `gpui` `srx-ui` + `srx-editor` (`ADR-0001`, `ADR-0002`, `FF-UI-001`). Run `srx-llm` (`ADR-0004`–`ADR-0006`), `ResourceLeaseBroker`, `Refinery`, and `srx-oracle` (`ADR-0007`, `ADR-0008`).
* **Counter-messaging:** Match `IDE Mode` to `SOLO Mode` morphing inside a `$0` `MIT` pure-Rust ADE (`<50 MB` idle `srxd`). Keep `100%` `AirgapLocal` privacy with zero third-party proxies or monthly credit lock-in.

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
