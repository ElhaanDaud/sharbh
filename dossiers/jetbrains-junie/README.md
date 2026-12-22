# JetBrains Junie / AI Assistant

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [JetBrains Junie](https://www.jetbrains.com/junie/) | [JetBrains Mellum](https://www.jetbrains.com/mellum/) | [JetBrains ACP Guide](https://www.jetbrains.com/help/)
* **Access & License:** **Proprietary** commercial products (Junie plugin/CLI, JetBrains Air, CI runner, AI Assistant); open-weight **Mellum** code-focused MoE models (Mellum 2 / 2.1, `12B` MoE) are **`Apache-2.0`**
* **Language / Stack:** **JVM / Kotlin** (IntelliJ Platform); standalone LLM-agnostic `Junie CLI` with ACP server mode (`junie --acp true`); local/cloud `Apache-2.0` Mellum weights
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **JetBrains Junie / AI Assistant**
<!-- srx:research:start -->
* **Verified Snapshot:** source `jetbrains.com/junie` (`junie --acp true`, JetBrains Air, `Mellum` 12B MoE `Apache-2.0`) | plugin/CLI `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone `Junie CLI` supports BYOK LLMs, headless CI runners, `Junie Lite`, and `junie --acp true`. |
| **TUI** | Partial | Interactive terminal streaming during CLI sessions. |
| **Desktop GUI** | Full | **JetBrains Air** coordinates parallel ACP/MCP agents with visual diffs and reviews. |
| **IDE** | Full | Deep IntelliJ Platform plugin (IntelliJ IDEA, RustRover, PyCharm, GoLand, Rider) with semantic refactor bridge. |
| **Web** | None | Desktop/IDE/CI product suite rather than a hosted browser IDE. |
| **Mobile** | None | Not applicable. |
| **Tablet** | None | Not applicable. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **ACP server mode (`junie --acp true`):** Speaks the open Agent Client Protocol (`ACP`), reusing `MCP` JSON framing with coding-specific inline diffs and Markdown blocks so external editors drive Junie cleanly.
* **Live IDE-to-CLI semantic bridge:** Lets headless `Junie CLI` call into an active IntelliJ index and refactoring engine for type-safe renames and inspections.
* **Multi-agent cockpit (`JetBrains Air`):** Coordinates concurrent `ACP` and `MCP` agents alongside visual diff review panels.
* **Open-weight `Mellum` MoE (`Apache-2.0`):** `12B` parameter Mixture-of-Experts model tuned for low-latency completion, `FIM`, `RAG`, and sub-agent routing offline (via `Ollama`/`vLLM`/etc.).

---

## Core Concepts & Technical Mechanisms

JetBrains pairs proprietary `JVM`/`Kotlin` IDE agent products (`Junie`, `AI Assistant`, `JetBrains Air`) with open `ACP` interoperability (`junie --acp true`) and permissive `Apache-2.0` `Mellum` `12B` `MoE` open-weight code models.

* **Hybrid proprietary/open strategy:** Keeps IDE/CLI orchestration proprietary while co-stewarding open `ACP` and releasing `Apache-2.0` `Mellum` weights.
* **Semantic refactor bridge:** Grounds autonomous edits in mature `IntelliJ` `PSI` `AST` indexes instead of raw `grep`/`regex` patches.
* **LLM-agnostic `BYOK` CLI:** Lets `Junie CLI` target `OpenAI`, `Anthropic`, `Google`, or local models independently of JetBrains AI cloud quotas.
* **Open `ACP` stdio framing (`junie --acp true`):** Reuses `MCP` JSON framing with inline diffs and Markdown blocks for external ADE attachment.
* **Multi-agent cockpit (`JetBrains Air`):** Coordinates concurrent `ACP` and `MCP` agents with visual diff review panels.
* **Headless `CI` runner (`Junie Lite`):** Executes scoped automated coding tasks outside interactive desktop windows.
* **Open-weight `Mellum 2 / 2.1` (`12B` `MoE`):** `Apache-2.0` code-focused model tuned for low-latency `FIM`, completion, `RAG`, and sub-agent routing.
* **Full `IntelliJ` family reach:** Integrates into `IntelliJ IDEA`, `RustRover`, `PyCharm`, `GoLand`, and `Rider`.
* **Proprietary binary boundary:** Keeps plugin/CLI source closed, limiting Sharbh integration strictly to out-of-process `ACP` `Interop`.
* **`JVM` resource footprint:** Running full `IntelliJ` indexes alongside local models pressures `16–32 GB` developer laptops.

```mermaid
flowchart LR
    Editor["ACP Host / Sharbh (Interop)"] --> Acp["junie --acp true (ACP Stdio)"]
    Acp --> Cli["Junie CLI (Proprietary, BYOK)"]
    Cli --> Bridge["IDE-to-CLI Semantic Bridge (IntelliJ PSI)"]
    Cli --> Mel["Mellum 2/2.1 (12B MoE, Apache-2.0)"]
    Air["JetBrains Air"] --> Acp
```

---

## Release Notes and Feature Evolution

* **`Junie CLI` + `ACP` (`junie --acp true`):** Added standalone `BYOK` CLI, `Junie Lite`, and open `ACP` stdio server mode for third-party hosts.
* **`JetBrains Air`:** Launched multi-agent desktop cockpit coordinating concurrent `ACP`/`MCP` agents with visual diffs.
* **`Mellum 2 / 2.1` (`12B` `MoE`, `Apache-2.0`, verified `2026-12-20`):** Released open-weight code-focused `MoE` models usable offline in `srx-llm`.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Product | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `junie --acp true` | `ACP` mode | Stdio `ACP` agent server | Out-of-process `Interop` behind `Cedar` |
| `BYOK` provider config | `Junie CLI` | `OpenAI`/`Anthropic`/`Google`/local | Native `srx-llm` multi-provider router |
| `Mellum 2 / 2.1` | Weights | `12B` `MoE` (`Apache-2.0`) | Optional local `FIM` in `srx-llm` |
| `IntelliJ PSI` bridge | IDE | Semantic rename/inspection hooks | `tree-sitter` + `SCIP` + `LSP` (`srx-index`) |
| `JetBrains Air` | Cockpit | Multi-agent `ACP`/`MCP` desktop UI | Native `<50 MB` `srxd` + `srx-ui` |

---

## Developer Workflow Analysis

1. **Optional BYO attach:** User with an existing JetBrains license runs `junie --acp true` out-of-process behind `srx-sandbox` and `AgentPolicyGate`.
2. **Optional local `Mellum`:** Developer loads `Apache-2.0` `Mellum` `12B` `MoE` weights locally inside `srx-llm` for low-latency `FIM`/routing (tracked in non-Cargo SBOM checks).
3. **Core pure-Rust loop:** Standard Sharbh sessions use `tree-sitter` + `SCIP` + `LSP` inside `<50 MB` `srxd` with zero `JVM` memory tax.
4. **Cross-surface continuity:** Agents survive UI restarts across `CLI`, `TUI`, desktop, web, and mobile without requiring an open `IntelliJ` window.

---

## Empirical Metrics and Benchmarks

* **JVM memory footprint:** Running IntelliJ Platform IDEs alongside `Junie` and builds consumes substantial workstation RAM (`Unmeasured` exact peak RSS vs. `srxd` `<50 MB` target).
* **Mellum `12B` MoE footprint:** Compact active-parameter design targets fast laptop/server `FIM` and completion (`Unmeasured` exact tok/s inside Sharbh `srx-llm`).
* **Junie SWE pass rate:** Independent standardized December 2026 scores vary by configured `BYOK` model (`Unmeasured` inside Sharbh CI).

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary plugin/CLI binaries:** Closed IntelliJ/Junie internals prevent source auditing or bundling inside `MIT` Sharbh packages.
* **Heavy `JVM` resource contention (pain point):** Full IntelliJ IDEs plus compilers and local LLMs pressure `16–32 GB` laptops heavily.
* **Subscription and licensing complexity (pain point):** Separate commercial plans cover AI Assistant, Junie, Air, and enterprise seat management.
* **IDE-dependent semantic bridge:** Headless CI runners lose deep `PSI` refactor hooks when no IntelliJ GUI instance is running.
* **CVEs and advisories:** Proprietary closed binaries limit source audit (`Undisclosed` internal advisory details).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Strong open `ACP` stewardship (`junie --acp true`); mature `IntelliJ` `PSI` refactoring; permissive `Apache-2.0` `Mellum` `12B` `MoE` weights; `BYOK` CLI. |
| **Weaknesses** | Proprietary closed plugin/CLI/Air binaries; heavy `JVM` RAM contention (`16–32 GB` laptops); complex commercial seat tiers; GUI-tied `PSI` bridge. |
| **Opportunities** | Supporting `junie --acp true` strictly as optional out-of-process `Interop` and reusing `Apache-2.0` `Mellum` weights inside `srx-llm`. |
| **Threats** | Seat-tier licensing drift and high workstation RAM pressure if `JVM` IDEs run concurrently with local inference. |

### Strategic Takeaways

* **SO:** Invoke user-installed `junie --acp true` strictly out-of-process behind `srx-sandbox`, `AgentPolicyGate`, and pinned egress allowlists (`FF-AGT-003`).
* **WO:** Track `Apache-2.0` `Mellum` `12B` `MoE` weights inside Section 17.2 non-Cargo SBOM checks for optional local `FIM`/routing in `srx-llm`.
* **ST:** Never embed a `JVM`/`IntelliJ` runtime inside Sharbh's `MIT` desktop or CLI binaries (`ADR-0001`, `ADR-0006`).
* **WT:** Keep pure-Rust `tree-sitter` + `SCIP` + `LSP` intelligence self-contained inside `<50 MB` `srxd`.

---

## Competitive Positioning and TCO

| Dimension | `JetBrains Junie` (`Interop`) | `Mellum 12B MoE` (`Apache-2.0`) | `Sharbh` (`srxd` + `srx-llm`) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | Proprietary paid seats | `Apache-2.0` open weights | `MIT` core (`$0` + `BYOK`) | Zero mandatory seat |
| **Idle Footprint** | Heavy `JVM` / `IntelliJ` RAM | Active-param `MoE` | `<50 MB` local `srxd` | Zero `JVM` tax |
| **Offline / Air-Gap** | With `BYOK`/local endpoint | Fully offline local | Full `AirgapLocal` default | Local-first |
| **Open Protocol** | `junie --acp true` (`ACP`) | `Ollama`/`vLLM`/local | Native `ACP v2` + `MCP` | Standards-based |
| **Sharbh Status** | Optional `Interop` | Optional weight | Built-in default | Clean-room `MIT` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **IntelliJ / RustRover User** | Reuse paid `Junie` inside Sharbh. | Wants `ACP` parity without rewriting. | Zero via `junie --acp true`. | Sandboxed `ACP` `Interop` slot. |
| **Local Inference Eng** | Run fast open-weight `FIM` offline. | Heavy closed IDE cloud quotas. | Low; swap `.gguf`/weights cleanly. | `Apache-2.0` `Mellum` in `srx-llm`. |
| **Low-RAM Laptop Dev** | Edit & run agents without `JVM` swap. | `IntelliJ` + build + LLM hit `32 GB`. | Low; standard `LSP`/`SCIP` repo. | `<50 MB` `srxd` + `tree-sitter`. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Rogue binary impersonates `junie` on `PATH`. | Explicit binary path config. | Verify binary path/hash before spawn. |
| **Tampering** | `ACP` tool call edits outside task scope. | `AgentPolicyGate` + `Cedar`. | CoW worktree + `srx-sandbox` jail. |
| **Repudiation** | Disputed edit made by closed `Junie` proc. | `ACP` stdio transcript. | Hash-chained `srx-audit.db` receipts. |
| **Information Disclosure** | Closed CLI sends code to external cloud. | Pinned egress allowlist. | `AirgapLocal` + `srx-redact` proxy. |
| **Denial of Service** | `JVM` + local LLM thrash laptop RAM. | Separate opt-in process. | Broker memory limits + `<50 MB` core. |
| **Elevation of Privilege** | Closed binary runs unrestricted host shell. | Out-of-process `Interop`. | Mandatory `srx-sandbox` confinement. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **`JVM` RAM exhaustion on `16–32 GB` laptop** | High | High | Severe swap / slow builds | RSS alert | Use `<50 MB` pure-Rust `srxd` core. |
| **Closed CLI update breaks `ACP` framing** | Medium | Medium | `Interop` attach failure | Protocol error | Fall back to native `srx-agent`. |
| **Commercial seat/auth expiry halts CLI** | Medium | Medium | Blocked `Junie` task | HTTP `401`/`403` | Switch to `BYOK` / local `Mellum`. |
| **Headless CI loses `PSI` refactor hooks** | Medium | High | Degraded edits in CI | Missing bridge | Use `SCIP` + `LSP` headless index. |
| **Unverified `Mellum` weight download** | High | Low | Tampered model artifact | SBOM/digest check | Pin weight digests in non-Cargo SBOM. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Commercial JetBrains IDE organizations (`IntelliJ IDEA`, `RustRover`, `PyCharm`, `GoLand`, `Rider`) and teams that adopt open `Mellum` weights for fast code tasks. |
| **Positioning & Messaging** | Semantic `IntelliJ PSI`-grounded coding agent across IDE, `BYOK` `Junie CLI` (`junie --acp true`), headless `Junie Lite` CI, and `Apache-2.0` `Mellum 2 / 2.1` (`12B` `MoE`). |
| **Distribution & Acquisition Channels** | JetBrains Marketplace plugins, standalone `Junie CLI` distribution, `JetBrains Air` desktop cockpit, and open-weight `Mellum` downloads for `Ollama`/`vLLM`. |
| **Pricing, Packaging & Monetization** | Proprietary paid seats for `Junie` and `AI Assistant` (`Undisclosed` exact seat rates). `BYOK` CLI uses external keys; `Mellum` weights ship free under `Apache-2.0`. |
| **Sales Motion & Adoption Loop** | Hybrid top-down and developer-led motion: convert paid JetBrains seat holders into `Junie` users, and draw open-ecosystem hosts via `junie --acp true` and `Mellum`. |
| **Ecosystem, Partnerships & Moats** | Deep `IntelliJ PSI` AST refactoring bridge, `ACP` standard stewardship, and permissive `12B` `MoE` weights tuned for `FIM`, completion, and routing. |
| **Retention, Expansion & Risks** | Semantic refactors and enterprise billing lock in IntelliJ shops. Risks include heavy `JVM` RAM pressure (`16–32 GB` laptops), closed binaries, and GUI-tied `PSI` loss in CI. |

### Sharbh Counter-GTM Playbook

* Position `junie --acp true` as an optional, user-installed `BYO` `Interop` target so paying JetBrains subscribers keep their existing licenses inside Sharbh without friction (`FF-AGT-003`).
* Convert teams gradually with `Apache-2.0` `Mellum` `12B` `MoE` weights inside `srx-llm` (tracked in Section 17.2 non-Cargo SBOM checks, `ADR-0005`). Pair that with `<50 MB` `srxd` and `tree-sitter` + `SCIP` + `LSP` (`srx-index`) to drop the `JVM` RAM tax (`ADR-0001`, `ADR-0002`, `ADR-0003`).
* Keep `Junie` strictly out-of-process behind `srx-sandbox`, `AgentPolicyGate`, `srx-redact`, and `srx-audit.db` (`ADR-0004`, `ADR-0006`, `ADR-0007`, `ADR-0008`). Closed `JVM` IDE plugins remain optional rather than required for Sharbh core.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Strong ACP protocol stewardship (`junie --acp true`) decoupling agent loops from editor shells.
* Mature IntelliJ PSI semantic refactoring paired with permissive `Apache-2.0` `Mellum` 12B MoE open weights.

### How Sharbh Outperforms or Uses It

* **Optional BYO `Interop` via ACP:** Invokes user-installed `junie --acp true` out-of-process behind `srx-sandbox`, `AgentPolicyGate`, and pinned egress allowlists (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Open-weight `Mellum` option (`srx-llm`):** Tracks `Apache-2.0` Mellum weights cleanly inside Section 17.2 non-Cargo SBOM checks for optional local FIM/routing (`ADR-0005`).
* **Low-RSS pure-Rust alternative:** Delivers `tree-sitter` + `SCIP` + `LSP` intelligence inside `<50 MB` `srxd` with zero JVM overhead (`ADR-0002`, `ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed a JVM/IntelliJ runtime inside Sharbh's core `MIT` desktop or CLI binaries.
* Never require paid proprietary IDE plugins for open `ACP` or `LSP` workflows.
* Never bind local code refactoring to a closed GUI-only indexing server.

---

## Primary Sources

* [JetBrains Junie Official Page](https://www.jetbrains.com/junie/)
* [JetBrains Mellum Open-Weight Model](https://www.jetbrains.com/mellum/)
* [JetBrains ACP & IDE Documentation](https://www.jetbrains.com/help/)
* [Agent Client Protocol (ACP) Dossier](../mcp/README.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 3, 4, 19)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
