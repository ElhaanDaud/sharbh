# xibe

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [xibe-ai/xibe](https://github.com/xibe-ai/xibe) | [xibe.ai](https://xibe.ai) *(renamed from `1ay1/agentty`)*
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **C++26** single static binary (`~23 MB`, `CMakeLists.txt`, `CMakePresets.json`, zero Node/Python/Electron)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **xibe** (`xibe-ai/xibe`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `xibe-ai/xibe` | SPDX `MIT` | release `v0.9.83` | stars `579` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships single static `xibe` binary (~`23 MB`) via `install.sh` and `install.ps1`. |
| **TUI** | Full | Terminal agent harness with mid-thread model switching (`^P` and `^/`). |
| **Desktop GUI** | None | Terminal-first harness; integrates with external editors via `ACP`. |
| **IDE** | Partial | Runs inside Zed and JetBrains over **ACP** and acts as an **MCP** server. |
| **Web** | None | Static site at `xibe.ai` serves docs and installers. |
| **Mobile** | None | No mobile companion app documented in the root README. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Legacy `agentty` migration:** Automatically moves `~/.agentty` to `~/.xibe` on first run (keeping a symlink), still reads `$AGENTTY_*` env vars and `.agentty/` project folders, and keeps the `agentty` command working.
* **Mid-thread switching shortcuts:** Uses `^P` and `^/` to switch models or providers inside an active conversation.
* **Default OS masking:** Sandbox masks `~/.ssh`, `~/.aws`, and `.env` files from shell commands automatically.

---

## Core Concepts and Technical Mechanisms

* **Single static `C++26` binary:** `xibe` compiles without Node.js, Python, or Electron to a `~23 MB` executable with self-reported `47 ms` startup and `21 MB` idle RSS.
* **OS-enforced default sandbox:** Every shell command runs inside an OS sandbox that masks `~/.ssh`, `~/.aws`, and `.env` files automatically.
* **Subscription and API-key parity:** Operators authenticate with `Claude Pro/Max`, `ChatGPT`, `GitHub Copilot`, or `Kimi` plans alongside API keys and local `Ollama`.
* **Multi-provider API route map:** Direct API backends cover `OpenAI`, `DeepSeek`, `Gemini`, `Grok`, `Mistral`, `Groq`, and `OpenRouter` inside one harness.
* **Mid-thread model switch:** Interactive `TUI` shortcuts `^P` and `^/` switch models or providers and keep conversation context intact.
* **Bidirectional editor protocols:** `xibe` integrates into `Zed` and `JetBrains` as an `ACP` agent and also exposes tools in `MCP` server mode.
* **Zero-breakage rename migration:** First launch moves `~/.agentty` to `~/.xibe` with a compatibility symlink after the `1ay1/agentty` rename.
* **Legacy alias preservation:** The `xibe` binary reads `$AGENTTY_*` environment variables, recognizes `.agentty/` project folders, and keeps the `agentty` command active.
* **Cross-platform installer scripts:** Teams install `v0.9.83` through `install.sh` from `xibe.ai` on Unix shells or `install.ps1` on Windows.
* **CMake native build toolchain:** Source builds rely on `CMakeLists.txt`, `CMakePresets.json`, `cmake/` modules, `ccache`, and `packaging/` recipes.
* **Repository governance baseline:** Root documentation includes `AGENTS.md`, `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`, and `CODE_OF_CONDUCT.md`.

```mermaid
flowchart LR
    Tui["xibe TUI (^P / ^/ Model Switch)"] --> Core["xibe Harness (C++26 Static ~23 MB)"]
    Ide["Zed / JetBrains (ACP)"] --> Core
    Core --> Sbx["Default OS Sandbox (Masks ~/.ssh, ~/.aws, .env)"]
    Core --> Mcp["MCP Server Mode"]
    Core --> Prov["Plans + API Keys + Local Ollama"]
```

---

## Release Notes and Feature Evolution

* **`v0.9.83` (`2026-12-21`, pushed `2026-12-21`, `579` stars, `36` forks, `MIT`):** High-cadence `C++26` harness formerly named `agentty` (`1ay1/agentty`). Reports `47 ms` startup, `21 MB` idle RSS, `~23 MB` static binary, default OS sandboxing masking `~/.ssh`/`~/.aws`/`.env`, `ACP`, `MCP` server mode, and seamless `agentty` migration.

---

## Application Settings, Keybindings, and Configuration Schema

* **State migration path:** Moves `~/.agentty` to `~/.xibe` with backwards-compatible symlink while reading `$AGENTTY_*` variables and `.agentty/` folders.
* **Mid-thread bindings:** Binds `^P` and `^/` for fast model and provider switching without dropping thread state.
* **Build system:** Uses `CMakeLists.txt`, `CMakePresets.json`, `cmake/`, `ccache`, and `packaging/`.
* **Governance docs:** Ships `AGENTS.md`, `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md`, and `CODE_OF_CONDUCT.md`.

---

## Developer Workflow Analysis

1. **Install single binary:** Engineer runs `curl -fsSL https://xibe.ai/install.sh | sh` (or `install.ps1` on Windows).
2. **Auto-migrate legacy config:** Existing `agentty` users run `xibe` once and retain old env vars, symlinks, and command aliases.
3. **Authenticate or run local:** Operator signs in with an existing plan, API key, or local `Ollama` endpoint.
4. **Run sandboxed loop:** Developer steers tasks in the TUI (switching models with `^P`/`^/`), Zed/JetBrains via `ACP`, or external clients via `MCP`.

---

## Empirical Metrics and Benchmarks

* **Self-reported startup and RSS (README claims; `Unmeasured` inside Sharbh's harness):** `47 ms` ready-to-type startup, `21 MB` idle RSS, and `~23 MB` single static binary.
* **GitHub traction:** `579` stars and `36` forks on `xibe-ai/xibe` (`MIT`), release `v0.9.83`.

---

## Security Posture, CVEs, and User Pain Points

* **Strong default sandbox posture:** Masks `~/.ssh`, `~/.aws`, and `.env` inside an OS-enforced shell boundary rather than relying only on prompt warnings.
* **C++26 memory-safety exposure:** Unlike pure Rust, `C++26` carries manual memory-safety risks (use-after-free, buffer overflows) across network, JSON, and terminal parsers.
* **Third-party subscription OAuth risk:** Accepting Claude Pro/Max or other consumer plan logins risks vendor ToS changes or revocations.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.

---

## Architectural Trade-offs and Limitations

* **C++26 vs pure Rust memory safety:** Matches native performance yet lacks Rust's compile-time borrow checker and ecosystem supply-chain tools (`cargo deny`).
* **Single terminal harness:** Lacks native GPU editor, CoW Git worktrees, `Refinery` merge queues, Web portal, and Mobile approvals.
* **Self-reported benchmarks:** Published `47 ms` / `21 MB` figures need independent reproducible harness verification (for example, `ADEMark`).

---

## SWOT Analysis

* **Strengths:** Ultra-fast native static binary (self-reported `47 ms`, `21 MB` RSS, `~23 MB`), `MIT` license, default OS sandbox masking `~/.ssh`/`~/.aws`/`.env`, `ACP` + `MCP` server mode, and seamless `agentty` migration (`v0.9.83`).
* **Weaknesses:** **`C++26` lacks memory safety**, potential consumer-plan OAuth ToS risk, small contributor pool (`579` stars), and no CoW worktree/GUI/Mobile ADE surfaces.
* **Opportunities:** Sets a crisp native performance benchmark peer for Sharbh's `<15 MB` idle `srxd` target and proves zero-breakage rename migration UX (`ADR-0001`, `ADR-0007`).
* **Threats:** A single memory-corruption bug in a `C++26` network/parser path can undermine the OS sandbox boundary.

---

## Competitive Positioning and TCO

| Dimension | xibe (`v0.9.83`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Language safety | `C++26` (manual memory safety) | Pure Rust (memory-safe core) |
| Idle RSS | `21 MB` *(self-reported)* | Target `<15 MB` `srxd` base RSS |
| Startup latency | `47 ms` *(self-reported)* | Sub-`50 ms` verified benchmark gate |
| Default sandbox | OS sandbox masking `.ssh`/`.aws`/`.env` | `Landlock`/`Seatbelt`/`Cedar` (`ADR-0007`) |
| Protocols & VCS | `ACP` + `MCP` server (single loop) | `ACP v2`, `MCP`, CoW worktrees + `Refinery` |

* **Operational TCO:** Rust eliminates C++ memory-safety CVEs while hitting even tighter idle RSS and adding full six-surface ADE workflows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Speed-obsessed engineer:** Wants sub-`50 ms` startup and `<25 MB` idle RSS with zero Node/Python bloat.
* **Security operator:** Wants `~/.ssh`, `~/.aws`, and `.env` masked by an OS sandbox on the very first run.
* **Multi-editor team:** Wants one harness usable in the terminal, Zed/JetBrains (`ACP`), and as an `MCP` server.
* **Switching costs:** Low; `ACP`, `MCP`, and zero-breakage migration patterns translate directly to Sharbh.

---

## STRIDE Threat Model

| Category | Risk in xibe (`v0.9.83`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Old `agentty` path confusion during rename | Signed canonical `srx` binary & symlink audit |
| **Tampering** | Memory-corruption bug in `C++26` parser | Memory-safe pure Rust + Miri CI checks |
| **Repudiation** | Mid-thread switches lack signed audit trail | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Unmasked alternate secret path outside `.ssh`/`.aws` | Default-deny `Landlock`/`Seatbelt` allowlist |
| **Denial of Service** | `C++` crash takes down active terminal session | Persistent `srxd` daemon + bounded worker crash isolation |
| **Elevation of Privilege** | `MCP` server mode exposes local tools | Fail-closed `Cedar` capability policies |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `C++26` memory bug in parser | Crash or RCE | High | Fuzzing / sanitizer | Build core runtime in memory-safe Rust |
| Secret stored outside `.ssh`/`.aws`/`.env` | Credential leak to shell tool | High | Policy deny test | Use default-deny filesystem allowlist |
| Consumer-plan OAuth revoked | Sudden auth outage | Medium | Auth error log | Prioritize API keys, local models, and `ACP` |
| Unverified benchmark claim drifts | Regression missed | Low | Automated CI bench | Track cold start/RSS via `srx-verify` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first developers and multi-editor engineers (`Zed`, `JetBrains`) who reject Node.js, Python, and Electron bloat and demand fast local CLI agents. |
| **Positioning & Messaging** | Markets `xibe` (`v0.9.83`, renamed from `agentty`) as a `~23 MB` single static `C++26` binary with self-reported `47 ms` startup, `21 MB` RSS, and default `.ssh`/`.aws`/`.env` masking. |
| **Distribution & Acquisition Channels** | `xibe.ai` curl and PowerShell installers (`install.sh`, `install.ps1`), GitHub releases (`xibe-ai/xibe`, `579` stars, `36` forks), `ACP` editor integrations, and `MCP` server mode. |
| **Pricing, Packaging & Monetization** | `$0` `MIT` open-source binary; monetizes zero vendor subscription directly and passes through user API keys, `Ollama`, or consumer plans (`Claude Pro/Max`, `ChatGPT`, `Copilot`, `Kimi`). |
| **Sales Motion & Adoption Loop** | Zero-friction one-line install auto-migrates `~/.agentty` to `~/.xibe`, preserves `$AGENTTY_*` variables, and connects to existing plans or keys with `^P`/`^/` model switches. |
| **Ecosystem, Partnerships & Moats** | Bidirectional `ACP` and `MCP` protocol support pairs with native `CMake` static builds and low-overhead `C++26` terminal UX. |
| **Retention, Expansion & Risks** | Seamless `agentty` migration preserves users, while manual `C++26` memory safety, denylist-only sandboxing, consumer OAuth ToS risk, and absent worktree/GUI/Mobile ADE workflows cap growth. |

### Sharbh Counter-GTM Playbook

* **Memory-safe replacement wedge:** Target terminal users exposed to `C++26` parser risks, denylist gaps outside `.ssh`/`.aws`/`.env`, or consumer OAuth revocations on single-loop CLI harnesses.
* **Concrete `MIT` migration motion:** Move `xibe` `ACP` and `MCP` workflows onto `srx` and `srxd` (`<15 MB` base RSS target, `ADR-0001`). Replace path denylists with `Landlock`/`Seatbelt`/`Cedar` allowlists, `ByoProxyInjected` auth (`ADR-0007`), `CoW` worktrees, and `Refinery` queues verified by `srx-verify`.
* **Crisp counter-messaging:** Native speed does not require `C++26` memory risk or single-pane limits. Sharbh matches sub-`50 ms` startup in pure Rust across six surfaces under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes xibe Effective Today

* Proves a single native binary (`~23 MB`) can hit self-reported `47 ms` startup and `21 MB` idle RSS with zero Node/Python/Electron dependencies (`MIT`, `v0.9.83`).
* Ships fail-closed defaults masking `~/.ssh`, `~/.aws`, and `.env` inside an OS sandbox alongside `ACP`, `MCP` server mode, and zero-friction rename migration.

### How Sharbh Outperforms or Uses It

* **Memory-safe Rust matching/beating C++26 RSS:** Targets `<15 MB` `srxd` base RSS without manual C++ memory-safety exposure, verified continuously in CI (`ADR-0001`).
* **Default-deny allowlist instead of path blocklist:** Upgrades `.ssh`/`.aws`/`.env` masking to default-deny `Landlock`/`Seatbelt`/`Cedar` allowlists and host-side `ByoProxyInjected` auth (`ADR-0007`).
* **Full six-surface ADE:** Adds CoW worktrees, `Refinery` merge queues, native GUI editor, Web, and Mobile pairing under `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* `C++26` manual memory management in internet-facing protocol and JSON parsers.
* Relying on denylisting specific secret paths instead of default-deny allowlists.
* Risking consumer-subscription OAuth fragility as a primary auth path.

---

## Primary Sources

* [xibe-ai/xibe Repository (MIT)](https://github.com/xibe-ai/xibe)
* [xibe Official Site](https://xibe.ai)
* [xibe-ai/xibe Releases](https://github.com/xibe-ai/xibe/releases)

---

## Cross-References

* [Maki Dossier](../maki/README.md)
* [AIChat Dossier](../aichat/README.md)
* [rpi (pi-rust) Dossier](../pi-rust/README.md)
* [ADEMark Dossier](../ademark/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
