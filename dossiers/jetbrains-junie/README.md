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

* **ACP server mode (`junie --acp true`):** Speaks the open Agent Client Protocol (`ACP`), reusing MCP JSON framing with coding-specific inline diffs and Markdown blocks so external editors drive Junie cleanly.
* **Live IDE-to-CLI semantic bridge:** Lets headless `Junie CLI` call into an active IntelliJ index and refactoring engine for type-safe renames and inspections.
* **Multi-agent cockpit (`JetBrains Air`):** Coordinates concurrent ACP and MCP agents alongside visual diff review panels.
* **Open-weight `Mellum` MoE (`Apache-2.0`):** `12B` parameter Mixture-of-Experts model tuned for low-latency completion, FIM, RAG, and sub-agent routing offline (via Ollama/vLLM/etc.).

---

## Core Concepts and Technical Mechanisms

* **Hybrid proprietary/open strategy:** Keeps IDE/CLI orchestration proprietary while co-stewarding open `ACP` and releasing permissive `Apache-2.0` Mellum code models.
* **Semantic refactor bridge:** Grounds autonomous edits in mature IntelliJ PSI AST indexes instead of raw grep/regex patches.
* **LLM-agnostic BYOK CLI:** Allows `Junie CLI` to target OpenAI, Anthropic, Google, or local models independently of JetBrains AI cloud quotas.

```mermaid
flowchart LR
    Editor["ACP Host / Sharbh (Interop)"] --> Acp["junie --acp true (ACP Stdio)"]
    Acp --> Cli["Junie CLI (Proprietary, BYOK)"]
    Cli --> Bridge["IDE-to-CLI Semantic Bridge (IntelliJ PSI)"]
    Cli --> Mel["Mellum 2/2.1 (12B MoE, Apache-2.0)"]
    Air["JetBrains Air"] --> Acp
```

---

## Empirical Metrics and Benchmarks

* **JVM memory footprint:** Running IntelliJ Platform IDEs alongside `Junie` and builds consumes substantial workstation RAM (`Unmeasured` exact peak RSS vs. `srxd` `<50 MB` target).
* **Mellum `12B` MoE footprint:** Compact active-parameter design targets fast laptop/server FIM and completion (`Unmeasured` exact tok/s inside Sharbh `srx-llm`).
* **Junie SWE pass rate:** Independent standardized December 2026 scores vary by configured BYOK model (`Unmeasured` inside Sharbh CI).

---

## Security Posture, CVEs, and User Pain Points

* **Proprietary plugin/CLI binaries:** Closed IntelliJ/Junie internals prevent source auditing or bundling inside `MIT` Sharbh packages.
* **Heavy JVM resource contention:** Full IntelliJ IDEs plus compilers and local LLMs pressure 16–32 GB laptops heavily.
* **Subscription and licensing complexity:** Separate commercial plans cover AI Assistant, Junie, Air, and enterprise seat management.
* **IDE-dependent semantic bridge:** Headless CI runners lose deep PSI refactor hooks when no IntelliJ GUI instance is running.

---

## Architectural Trade-offs and Limitations

* **Closed commercial core:** Unavailable as a permissive open-source ADE foundation.
* **Heavyweight JVM stack:** Unsuitable for sub-16 ms lightweight single-binary editing across SSH/mobile/tablet/TV.
* **No unified cross-surface PTY mux:** Lacks decoupled `srx-pty` daemons or `iroh` P2P rooms.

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
