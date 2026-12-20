# Android Studio Gemini

* **Category:** Section 11. Design-to-Code, Frontend, Mobile & Game-Engine Surfaces (Domain C)
* **Source / Distribution:** [Android Studio Gemini](https://developer.android.com/studio/preview/features)
* **Access & License:** Mixed — Android Studio base (IntelliJ IDEA Community Edition) is **Apache-2.0**; Gemini plugin and Agent Mode are **Proprietary** closed-source Google components (free tier permits training on prompts/context; paid Code Assist Standard/Enterprise excludes training). Standalone Gemini CLI is a separate `Apache-2.0` tool.
* **Language / Stack:** Java/Kotlin (IntelliJ Platform), cloud Gemini backend, `.gemini/mcp.json`, repository `AGENTS.md` rules
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Android Studio Gemini**

---

## Core Concepts & Technical Mechanisms

Android Studio Gemini embeds Google's cloud coding agent directly inside the IntelliJ-based Android IDE with direct access to Android SDK tooling.

* **Agent Mode Execution Loop:** Performs multi-file planning and editing coupled to Gradle build/test invocations, emulator/device deployment, Logcat log reading, and UI screenshot inspection.
* **Parallel Threads & Sandboxing:** Supports parallel agent threads and Linux Agent Shell Sandboxing for safer build/test shell execution.
* **Workspace Config Conventions:** Reads repository `AGENTS.md` instruction files and `.gemini/mcp.json` MCP server definitions.

---

## Architectural Trade-offs & Limitations

* **Proprietary Cloud Tether & Training Exposure:** The Gemini Agent Mode plugin is closed-source and requires Google's cloud backend. On the free tier, Google's terms permit training on user prompts and repository context; offline local-first operation is unsupported.
* **Heavy JVM IDE Footprint:** Routing agent workflows through IntelliJ Platform incurs gigabytes of resident JVM memory and slow cold starts, even when headless Gradle/ADB loops are all that is needed.
* **Fragmented MCP Transport Matrix:** MCP support initially shipped as `stdio`-only, with HTTP/OAuth transport parity varying by release channel (exact December 2026 stable-channel HTTP/OAuth matrix unverified).
* **Single-Vendor Model Lock-In:** Agent Mode binds Android tooling loops to Gemini rather than supporting local models or user-selected providers.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today
* Closes the edit-build-deploy-inspect loop for Android by combining Gradle builds, ADB device deployment, Logcat streaming, and emulator screenshot inspection inside one agent harness.
* Adopts `AGENTS.md` workspace guidance and pairs Linux shell sandboxing with parallel agent threads.

### How Sharbh Outperforms or Uses It
* **Direct pure-Rust Android CLI orchestration:** Instead of routing through IntelliJ or a proprietary Gemini plugin, Sharbh invokes `gradle`/`gradlew`, `adb`, `emulator`, and `logcat` directly as explicit, sandboxed subprocesses inside `srx-verify` and disposable worker panes — zero JVM IDE overhead required in the control plane.
* **Zero-egress & provider independence:** Prompts and Android source/log context never enter a free-tier cloud training pool. Sharbh enforces host egress proxy controls, local model routing (or explicit BYO providers), and Z3-analyzable `Cedar` policies over device commands and APK installs.
* **Unified verification & visual inspection:** Captures emulator screenshots (`adb exec-out screencap`), structured Logcat crash filters, and JUnit XML Gradle test reports into Sharbh's standard `VerificationEnvelope` alongside every other language track.
* **Clean `AGENTS.md` & MCP compatibility:** Preserves repository `AGENTS.md` rules and cross-platform `stdio`/HTTP MCP support inside the `<50 MB` idle `srxd` with consistent transport behavior on macOS and Linux.

### Structural Weaknesses Sharbh Refuses to Inherit
* Proprietary agent plugins tied to a single cloud vendor with free-tier context training clauses.
* Multi-gigabyte IntelliJ/JVM host processes solely to orchestrate standard Android SDK CLI tools.
* Release-channel drift in MCP transport capabilities (`stdio` vs HTTP/OAuth).
* Sharbh never bundles or routes through Google's proprietary Gemini plugin.

---

## Cross-References

* [ADE Landscape Matrix](../landscape.md) (Section 11)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
