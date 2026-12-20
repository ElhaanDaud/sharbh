# Android Studio Gemini

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Android Studio Gemini](https://developer.android.com/studio/preview/features)
* **Access & License:** Mixed — Android Studio base (IntelliJ IDEA Community Edition) **Apache-2.0**; Gemini plugin and Agent Mode **Proprietary** closed-source Google components (free tier allows training on prompts/context; paid Code Assist Standard/Enterprise excludes training). Standalone Gemini CLI tracked separately (`Apache-2.0`).
* **Language / Stack:** Java / Kotlin (IntelliJ Platform), cloud Gemini backend, optional local Gemma 4 models, `.gemini/mcp.json`, and repository `AGENTS.md` rules
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Android Studio Gemini**
<!-- srx:research:start -->
* **Verified Snapshot:** source `developer.android.com` (Gemini Agent Mode + local Gemma 4 option) | plugin `Proprietary` (IDE base `Apache-2.0`) | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Indirect | Delegates Gradle, `adb`, and emulator commands underneath; standalone Gemini CLI is separate. |
| **TUI** | None | Plugin requires the graphical IntelliJ/Android Studio desktop host. |
| **Desktop GUI** | Full | Native side panel, inline diff review, Compose preview, and Logcat integration inside Android Studio. |
| **IDE** | Full | Primary surface: Agent Mode plans multi-file edits, builds, runs emulator tests, and inspects Logcat errors. |
| **Web** | None | Desktop IDE plugin only. |
| **Mobile** | Indirect | Targets Android device/emulator builds rather than running as a mobile authoring ADE. |
| **Tablet** | None | No tablet authoring IDE ships. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent Mode autonomous loop:** Accepts high-level goals (such as migrating XML screens to Jetpack Compose), edits multiple files, triggers Gradle builds, deploys to devices/emulators, reads Logcat, and iteratively repairs failures before diff approval.
* **Local model option (`Gemma 4`):** Developers can pair Android Studio with local on-device Gemma 4 weights to avoid uploading private source code on sensitive projects.
* **MCP configuration (`.gemini/mcp.json`):** Connects external MCP servers alongside project `AGENTS.md` instruction files.
* **Tiered data-training boundary:** Free individual tier permits Google training on prompts and context; paid Code Assist Standard/Enterprise tiers disable training.

---

## Core Concepts and Technical Mechanisms

* **Build-emulator-Logcat repair loop:** Connects the coding agent directly to Gradle build output, live Android emulators, and Logcat crash traces instead of text-only code generation.
* **Jetpack Compose awareness:** Assists UI migration, layout previews, and accessibility checks natively inside IntelliJ PSI AST indexes.
* **Multi-file diff staging:** Presents proposed agent changes inside the standard IntelliJ diff viewer for human approval before keeping edits.
* **Rule and MCP extensibility:** Reads repository `AGENTS.md` rules and `.gemini/mcp.json` tool definitions to customize project conventions.

```mermaid
flowchart LR
    Goal["High-Level Task (Compose / Fix)"] --> Agent["Gemini Agent Mode (Proprietary)"]
    Agent --> Model["Cloud Gemini or Local Gemma 4"]
    Agent --> Files["Multi-File Kotlin / XML Edits"]
    Files --> Gradle["Gradle Build + Emulator Run"]
    Gradle --> Logcat["Logcat Error Inspection"]
    Logcat --> Agent
    Files --> Diff["IDE Diff Review Gate"]
```

---

## Empirical Metrics and Benchmarks

* **JVM/IDE baseline memory:** Android Studio plus Gradle daemon and Android Emulator routinely require large RAM footprints; exact standardized peak RSS with Agent Mode active remains `Unmeasured`.
* **Build-repair pass rate:** Independent benchmark success rates for XML-to-Compose migrations and Logcat auto-fix loops remain `Undisclosed`.
* **Local Gemma 4 decode throughput:** Model tok/s inside Android Studio versus `srx-llm` (`mistral.rs`) remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Free-tier prompt training:** Default free individual access allows training on submitted code and prompts unless upgraded to paid enterprise tiers or switched to local weights.
* **Proprietary plugin opacity:** Closed-source Google plugin binaries prevent independent auditing of context gathering and telemetry egress.
* **Heavy workstation footprint:** Concurrent JVM IDE, Gradle daemon, emulator VM, and local model inference pressure 16–32 GB developer laptops.
* **Untrusted `.gemini/mcp.json` risk:** Repository-checked MCP configs require explicit trust gates before spawning local tool servers.
* **Single-ecosystem scope:** Tightly bound to Android/Kotlin/Gradle; unsuitable for polyglot Rust, Go, web, or systems monorepos.

---

## Architectural Trade-offs and Limitations

* **IntelliJ JVM dependency:** Cannot deliver sub-16 ms lightweight native startup or `<50 MB` idle RSS.
* **Single-vendor cloud default:** Locks Agent Mode cloud routing to Google Gemini APIs rather than open multi-provider routing.
* **No isolated worktree DAG:** Edits the active checkout directly instead of running concurrent CoW worktrees gated by Refinery.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Tight closed-loop integration connecting multi-file edits to Gradle builds, live emulators, and Logcat crash output.
* Optional local model pairing (`Gemma 4`) gives privacy-conscious mobile teams an offline path.

### How Sharbh Outperforms or Uses It

* **Low-RSS polyglot ADE (`srx-ui` + `srxd`):** Replaces JVM-bound plugin lock-in with a `<50 MB` pure-Rust daemon that runs parallel `cargo`, `gradle`, `xcodebuild`, and `adb` build-test-log loops inside isolated worktrees (`ADR-0001`, `ADR-0002`, `FF-MOB-001`).
* **Local-first zero-training default (`srx-llm`):** Defaults to zero-egress privacy with local weights (`mistral.rs` / `Gemma` GGUF) or user-supplied BYOK keys — never training on prompts by default (`ADR-0005`, `ADR-0006`).
* **Untrusted-repo fail-closed MCP:** Blocks repository-local `.gemini/mcp.json` or `.srx/` configs from weakening `srx-sandbox` or `Cedar` policies (`ADR-0004`, `ADR-0007`).
* **Native build/log capture (`srx-verify`):** Streams compiler, emulator, and Logcat traces into `VerificationEnvelope` loops across Android, iOS, desktop, and backend repos alike (`ADR-0003`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never enable training on user code or prompts on a default free tier.
* Never couple core agent-build-test loops exclusively to one JVM IDE or one vendor model.
* Never trust repository-checked MCP configs without explicit user approval and OS sandboxing.

---

## Primary Sources

* [Android Studio Features & Gemini Docs](https://developer.android.com/studio/preview/features)
* [Android Studio Gemini Agent Mode Docs](https://developer.android.com/studio/gemini/agent-mode)
* [Google Code Assist Privacy Terms](https://developers.google.com/gemini-code-assist/resources/privacy-notices)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 11)
* [Xcode MCP Bridge Dossier](../xcode-mcpbridge/README.md)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
