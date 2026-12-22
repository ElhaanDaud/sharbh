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
| **CLI** | Partial | Delegates `Gradle`, `adb`, and emulator commands underneath; standalone `Gemini CLI` is separate. |
| **TUI** | None | Plugin requires the graphical `IntelliJ`/`Android Studio` desktop host. |
| **Desktop GUI** | Full | Native side panel, inline diff review, `Compose` preview, and `Logcat` integration inside Android Studio. |
| **IDE** | Full | Primary surface: `Agent Mode` plans multi-file edits, builds, runs emulator tests, and inspects `Logcat` errors. |
| **Web** | None | Desktop IDE plugin only. |
| **Mobile** | Partial | Targets Android device and emulator builds rather than running as a mobile authoring ADE. |
| **Tablet** | None | No tablet authoring IDE ships. |
| **TV** | None | No TV surface ships. |

### Hidden Flags, Environment Variables, and Wrappers

* **Agent Mode autonomous loop:** Edits multiple files (such as XML-to-Compose migrations), triggers `Gradle` builds, deploys to emulators, reads `Logcat`, and repairs failures before diff approval.
* **Local model option (`Gemma 4`):** Pairs Android Studio with local on-device `Gemma 4` weights to avoid uploading private code.
* **MCP configuration (`.gemini/mcp.json`):** Connects external MCP servers alongside project `AGENTS.md` instruction files.
* **Tiered data-training boundary:** Free individual tier permits training on prompts and context; paid `Code Assist` Standard/Enterprise disables training.

---

## Core Concepts & Technical Mechanisms

* **Build-emulator-`Logcat` repair loop:** Connects the agent directly to `Gradle` build output, live Android emulators, and `Logcat` crash traces.
* **`Jetpack Compose` awareness:** Assists `XML`-to-`Compose` migration, layout previews, and accessibility checks inside `IntelliJ` `PSI` AST indexes.
* **Multi-file diff staging:** Presents proposed edits inside the standard `IntelliJ` diff viewer for human approval before keeping changes.
* **Rule and MCP extensibility:** Reads repo-local `AGENTS.md` rules and `.gemini/mcp.json` tool specs to customize project conventions.
* **Local `Gemma 4` fallback:** Runs quantized on-device `Gemma 4` weights for privacy-sensitive Android projects.
* **Free vs. enterprise training tiers:** Separates free individual prompt training from paid `Code Assist` Standard/Enterprise non-training guarantees.
* **`adb` & emulator orchestration:** Deploys APKs and pulls runtime logs via `adb` without leaving the IDE side panel.
* **Polyglot boundary:** Optimizes strictly for `Android`/`Kotlin`/`Gradle`, leaving `Rust`, `Go`, `Web`, and systems monorepos outside scope.
* **Heavy `JVM` footprint:** Stacks `IntelliJ` IDE, `Gradle` daemon, emulator VM, and optional local model RAM concurrently.
* **Direct-checkout mutation:** Edits the active workspace directly instead of spawning isolated CoW worktrees gated by `Refinery`.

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

## Release Notes and Feature Evolution

| Milestone | Observed Change | Architectural Impact |
| :--- | :--- | :--- |
| **Android Studio Gemini panel** | Embedded chat and inline code assistance on `IntelliJ`/`Apache-2.0` base. | Brought cloud Gemini coding workflows to Android developers. |
| **Agent Mode launch** | Added multi-file edits tied to `Gradle`, emulator runs, and `Logcat` auto-repair. | Shifted mobile AI assistance from snippets to closed build-test loops. |
| **Local `Gemma 4` + `.gemini/mcp.json`** | Added optional offline weights and repository MCP configuration. | Gave privacy-minded teams an opt-in non-training local path. |

* **Release cadence:** Exact plugin build tags and benchmark deltas remain `Undisclosed` outside official release previews.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Artifact | Scope | Behavior & Notes |
| :--- | :--- | :--- |
| `.gemini/mcp.json` | Repo-local | Declares external MCP servers loaded by the IDE plugin. |
| `AGENTS.md` | Repo-local | Provides repository instructions and conventions to Agent Mode. |
| `Gemma 4` local provider | IDE settings | Switches inference away from cloud Gemini to local weights. |
| `Code Assist` tier | Account | Controls whether prompts and context may be used for model training. |

---

## Developer Workflow Analysis

1. **Assign mobile goal:** Developer asks Agent Mode to fix a crash or migrate XML layouts to Jetpack Compose.
2. **Edit active tree:** Agent proposes multi-file Kotlin/XML edits directly inside the active checkout.
3. **Build and deploy:** Plugin runs `Gradle` and installs the build onto a connected device or emulator.
4. **Inspect `Logcat` traces:** On failure, agent reads `Logcat` output and iterates fixes automatically.
5. **Approve diff:** Developer reviews staged changes inside the IntelliJ diff viewer before committing.

---

## Empirical Metrics and Benchmarks

* **JVM/IDE baseline memory:** Android Studio plus `Gradle` daemon and emulator VM consume heavy RAM; exact peak RSS with Agent Mode remains `Unmeasured`.
* **Build-repair pass rate:** Independent success rates for XML-to-Compose migrations and `Logcat` auto-fixes remain `Undisclosed`.
* **Local `Gemma 4` decode throughput:** On-device tok/s vs. `srx-llm` (`mistral.rs`) remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Free-tier prompt training:** Default free tier permits Google training on submitted code and prompts unless upgraded or switched local.
* **Proprietary plugin opacity:** Closed Google plugin binaries block independent auditing of context gathering and telemetry egress.
* **Heavy workstation pressure:** Concurrent JVM IDE, `Gradle` daemon, emulator VM, and local LLM strain `16–32 GB` laptops.
* **Untrusted `.gemini/mcp.json` risk:** Repo-checked MCP configs can spawn arbitrary local servers without explicit trust gates.
* **Single-ecosystem lock-in:** Tightly tied to Android/Kotlin/Gradle rather than polyglot monorepos.
* **CVE record:** No verified plugin CVE advisory appeared in this snapshot (`Undisclosed`).

---

## SWOT Analysis

| Dimension | Analysis |
| :--- | :--- |
| **Strengths** | Tight `Gradle` + emulator + `Logcat` repair loop; Jetpack Compose PSI awareness; optional local `Gemma 4` offline weights. |
| **Weaknesses** | Free-tier prompt training; proprietary closed plugin; heavy JVM/Gradle/emulator RAM; single-ecosystem lock-in; no CoW worktree DAG. |
| **Opportunities** | Mobile engineers value closed build-emulator-log loops paired with strict zero-training privacy defaults. |
| **Threats** | Low-RSS polyglot Rust ADEs (`srx-ui` + `srxd`) drive `cargo`, `gradle`, `xcodebuild`, and `adb` inside isolated worktrees with zero training. |

### Strategic Takeaways

* Replicate closed build-emulator-`Logcat` verification loops cleanly inside `srx-verify` across both Android and iOS.
* Default strictly to zero-training privacy (`Airgap-Local` or BYOK) and fail-closed repo MCP approval.

---

## Competitive Positioning and TCO

| Option | License & Runtime | Footprint & Air-Gap | Total Cost / Lock-In |
| :--- | :--- | :--- | :--- |
| **Android Studio Gemini** | `Apache-2.0` base + Proprietary plugin | Heavy JVM + `Gradle` + emulator (`Unmeasured` RSS); offline via `Gemma 4` | Free tier trains on code; paid `Code Assist` seats required for privacy |
| **Xcode MCP Bridge (`xcode-mcpbridge`)** | Proprietary Apple toolchain | macOS-only `xcodebuild` bridge | Tied to Apple ecosystem & hardware |
| **Sharbh (`srx-ui` + `srxd` + `srx-verify`)** | Pure-Rust **`MIT`** polyglot ADE | `<50 MB` idle `srxd`; VRAM lease broker; full `Airgap-Local` | Zero license cost; zero-training default across all languages |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Switching Friction & Migration Path |
| :--- | :--- | :--- |
| **Android developer** | Repair `Gradle`/`Logcat` crashes and migrate XML to Compose quickly. | Moderate friction leaving IntelliJ Compose previews; keep Android Studio for visual layout checks while running `srx` loops. |
| **Privacy-sensitive mobile team** | Ship mobile fixes without training cloud models on private code. | Strong pull off default free-tier training toward `srx-llm` local weights / BYOK. |
| **Polyglot staff engineer** | Run uniform agent loops across Rust backend, web, iOS, and Android. | High incentive to consolidate on one low-RSS `srx-verify` control plane. |

---

## STRIDE Threat Model

| Threat | Mechanism in Android Studio Gemini | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Repo-checked `.gemini/mcp.json` can point to spoofed local binaries. | Require explicit user trust + `AgentPolicyGate` before running repo MCPs. |
| **Tampering** | Direct edits mutate the active checkout before emulator tests pass. | Isolate multi-file edits inside CoW worktrees gated by `Refinery`. |
| **Repudiation** | Diff approvals lack signed `ChangeId` and `VerificationEnvelope` receipts. | Store build/Logcat verification receipts in `srx-audit.db` + `ChangeId`. |
| **Information Disclosure** | Free tier allows model training on submitted prompts and code. | Default to zero-egress `Airgap-Local` and never train on user code. |
| **Denial of Service** | JVM IDE + `Gradle` + emulator + local model exhaust `16–32 GB` RAM. | Arbitrate RAM/VRAM via Sharbh Resource Lease Broker inside `<50 MB` `srxd`. |
| **Elevation of Privilege** | Repo MCP configs inherit IDE user privileges if auto-started. | Block untrusted repo configs from weakening `srx-sandbox` or `Cedar`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Private code trains vendor model** | High | High | Tier policy check | Default to `Airgap-Local` (`mistral.rs`) or zero-training BYOK. |
| **OOM under IDE + emulator + local LLM** | High | High | Lease / RAM monitor | Use `<50 MB` `srxd` and Resource Lease Broker for VRAM/RAM caps. |
| **Untrusted `.gemini/mcp.json` runs shell** | Critical | Medium | Policy gate alert | Fail closed on repo-local MCP configs in `srx-sandbox`. |
| **Agent leaves broken active checkout** | Medium | Medium | Build failure | Isolate agent runs in CoW worktrees with `HolisticCheckpoint`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Android and Kotlin mobile developers inside `Android Studio` plus enterprise mobile organizations that standardize on Google `Code Assist`. |
| **Positioning & Messaging** | Markets native `Jetpack Compose` fluency and closed `Gradle`-emulator-`Logcat` `Agent Mode` loops, paired with optional on-device `Gemma 4` privacy. |
| **Distribution & Acquisition Channels** | Ships directly inside the official `Android Studio` IDE channel (`developer.android.com`) with zero separate install friction for millions of Android devs. |
| **Pricing, Packaging & Monetization** | Mixed model: `Apache-2.0` IDE base plus proprietary Gemini plugin; free tier trains on prompts/context, while paid `Code Assist` Standard/Enterprise disables training (`Undisclosed` prices). |
| **Sales Motion & Adoption Loop** | Built-in IDE onboarding: enable Gemini side panel, run `Agent Mode` on XML-to-Compose migrations, and upgrade orgs to `Code Assist` to remove training. |
| **Ecosystem, Partnerships & Moats** | Deep ownership of `Android Studio`, `IntelliJ` `PSI` indexes, `Compose` previews, `adb`, `Logcat`, and `.gemini/mcp.json` / `AGENTS.md` integration. |
| **Retention, Expansion & Risks** | Free-tier prompt training alienates privacy teams, stacked JVM + `Gradle` + emulator + LLM RAM strains `16–32 GB` laptops, and Android-only scope excludes backend/iOS repos. |

### Sharbh Counter-GTM Playbook

* Displace `Android Studio Gemini` when mobile or polyglot teams reject free-tier prompt training, `16–32 GB` laptop OOM pressure, or Android-only silo lock-in.
* Keep `Android Studio` for `Compose` previews, and move multi-file `Gradle`, `adb`, `xcodebuild`, and `Logcat` loops into `<50 MB` `srxd` + `srx-verify` (`FF-MOB-001`, `ADR-0001`, `ADR-0002`).
* Counter Google's paid-privacy paywall with default `Airgap-Local` (`srx-llm` / `mistral.rs`), CoW worktrees (`HolisticCheckpoint`), and fail-closed `.gemini/mcp.json` `srx-sandbox` gates (`ADR-0005`, `ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Tight closed-loop integration connecting multi-file edits to `Gradle` builds, live emulators, and `Logcat` crash output.
* Optional local model pairing (`Gemma 4`) gives privacy-conscious mobile teams an offline path.

### How Sharbh Outperforms or Uses It

* **Low-RSS polyglot ADE (`srx-ui` + `srxd`):** Replaces JVM-bound plugin lock-in with a `<50 MB` pure-Rust daemon running parallel `cargo`, `gradle`, `xcodebuild`, and `adb` loops inside isolated worktrees (`ADR-0001`, `ADR-0002`, `FF-MOB-001`).
* **Local-first zero-training default (`srx-llm`):** Defaults to zero-egress privacy with local weights (`mistral.rs` / `Gemma` GGUF) or user-supplied BYOK keys—never training on prompts (`ADR-0005`, `ADR-0006`).
* **Untrusted-repo fail-closed MCP:** Blocks repo-local `.gemini/mcp.json` or `.srx/` configs from weakening `srx-sandbox` or `Cedar` policies (`ADR-0004`, `ADR-0007`).
* **Native build/log capture (`srx-verify`):** Streams compiler, emulator, and `Logcat` traces into `VerificationEnvelope` loops across mobile, desktop, and backend repos (`ADR-0003`, `ADR-0008`).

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
