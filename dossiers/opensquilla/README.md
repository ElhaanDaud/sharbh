# OpenSquilla

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [TokenRhythm/opensquilla](https://github.com/TokenRhythm/opensquilla) | [opensquilla.ai](https://opensquilla.ai) *(renamed from `opensquilla/opensquilla`)*
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Python** microkernel runtime with Vue control console and prebuilt desktop installers (`Formula/`, `Dockerfile`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **OpenSquilla** (`TokenRhythm/opensquilla`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `TokenRhythm/opensquilla` | SPDX `Apache-2.0` | release `v0.5.8` | stars `7,104` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships quick terminal install and unified microkernel command loop. |
| **TUI** | Partial | Terminal execution routed through the same loop as Web and chat channels. |
| **Desktop GUI** | Full | Publishes prebuilt desktop installers for Windows, macOS, and Linux (`v0.5.8`). |
| **IDE** | None | Focuses on agent routing and control console rather than a code editor. |
| **Web** | Full | Bundles a Vue control console driving the shared microkernel loop. |
| **Mobile** | Partial | Connects external chat channels through the unified dispatch loop. |
| **Tablet** | None | No dedicated tablet app documented in the root README. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install paths:** Ships prebuilt Windows/macOS/Linux desktop installers, versioned Python wheels (validated by installer checksums), Homebrew `Formula`, and `Dockerfile`.
* **Source build requirement:** Building from Git requires `git clone` with `Git LFS` to compile the Vue control console.
* **Provider breadth:** Connects `TokenRhythm`, `OpenRouter`, `OpenAI`, `Anthropic`, `Ollama`, `DeepSeek`, `Gemini`, `Qwen/DashScope`, and `20+` other providers with zero config restructuring.

---

## Core Concepts and Technical Mechanisms

* **Local cost-aware model router:** Scores each turn locally and sends it to the cheapest capable model across `20+` configured providers.
* **Unified `Python` microkernel loop:** Routes `CLI`, `Vue` console, and chat-channel inputs through one `Python` execution loop with shared retries and decision logs.
* **Zero-code provider routing:** Connects `TokenRhythm`, `OpenRouter`, `OpenAI`, `Anthropic`, `Ollama`, `DeepSeek`, `Gemini`, and `Qwen/DashScope` via `.env.example` without code edits.
* **Layered sandbox execution:** Isolates agent tool runs behind layered runtime sandbox checks inside the microkernel dispatch path.
* **Persistent cross-session memory:** Stores structured context across sessions so workflows avoid full transcript replays on every turn.
* **Built-in web search tool:** Integrates live web lookup directly inside the unified microkernel tool loop.
* **Prebuilt desktop installers:** Distributes signed Windows, macOS, and Linux desktop binaries alongside checksum-verified `Python` wheels.
* **Container and Homebrew packaging:** Maintains a Homebrew `Formula/`, container `Dockerfile`, and `.python-version` pin for reproducible host setups.
* **Source build with `Git LFS`:** Requires `git clone` with `Git LFS` assets to compile the bundled `Vue` control console from source.
* **Localized documentation and governance:** Publishes `PRIVACY.md`, `MIGRATION.md`, and translated READMEs (`de`, `es`, `fr`, `ja`) alongside `opensquilla.ai` under `Apache-2.0`.

```mermaid
flowchart LR
    Cli["CLI Entry"] --> Loop["Unified Microkernel Loop (Python)"]
    Web["Vue Control Console"] --> Loop
    Chat["Chat Channels"] --> Loop
    Loop --> Router["Local Cost-Aware Model Router (20+ Providers)"]
    Loop --> Mem["Persistent Memory + Web Search"]
    Loop --> Sbx["Layered Sandbox + Decision Logging"]
```

---

## Release Notes and Feature Evolution

* **`v0.5.8` (`2026-11-06`, pushed `2026-12-20`, `7,104` stars, `596` forks, `Apache-2.0`):** Renamed from `opensquilla/opensquilla` to `TokenRhythm/opensquilla`. Shipped Windows/macOS/Linux prebuilt desktop installers, versioned wheel verification, local cost-aware routing across `20+` providers, unified CLI/Web/chat microkernel loop, Vue control console, and layered sandboxing.

---

## Application Settings, Keybindings, and Configuration Schema

* **Environment template:** Ships `.env.example` alongside `MIGRATION.md` and `PRIVACY.md`.
* **Zero-code provider swaps:** Switches between `TokenRhythm`, `OpenRouter`, `OpenAI`, `Anthropic`, `Ollama`, `DeepSeek`, `Gemini`, and `Qwen/DashScope` without altering workflow code.
* **Versioned wheel validation:** Installers verify exact versioned Python wheel filenames during release setup.
* **Packaging files:** Maintains Homebrew `Formula/`, `Dockerfile`, `.python-version`, and Git LFS assets.

---

## Developer Workflow Analysis

1. **Install package:** Operator downloads a prebuilt Windows/macOS/Linux desktop installer or runs the versioned Python wheel installer.
2. **Configure providers:** Operator adds API keys or local `Ollama` endpoints across `20+` supported providers.
3. **Run tasks on any surface:** User triggers requests from CLI, Vue Web UI, or chat channels through one shared microkernel loop.
4. **Route turns by budget:** Local router dispatches simple turns to low-cost models and harder turns to stronger models.
5. **Inspect decisions:** Operator reviews consistent retry and decision logs produced by the microkernel.

---

## Empirical Metrics and Benchmarks

* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python runtime plus Vue control console).
* **GitHub traction:** `7,104` stars and `596` forks on `TokenRhythm/opensquilla` (`Apache-2.0`), release `v0.5.8`.

---

## Security Posture, CVEs, and User Pain Points

* **Hosted router incentive tension:** Organization name `TokenRhythm` ties to a hosted provider alongside the open-source router; operators must verify default routing destinations remain explicit and local.
* **Multi-channel ingress risk:** Connecting chat channels into the same tool-dispatch loop expands prompt-injection reach without strict capability boundaries.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** `301` open issues, Python + `Git LFS` + Vue source build weight, and no CoW Git worktree or native code editor surface.

---

## Architectural Trade-offs and Limitations

* **Python + Vue weight:** Heavier install and runtime footprint than one pure-Rust daemon (`srxd`) and native GUI.
* **General agent vs coding ADE:** Prioritizes token routing and chat channels over code AST indexing (`Tree-sitter`/`SCIP`), CoW worktrees, and `Refinery` merge queues.
* **No formal OS-kernel spec:** Layered sandbox lacks a uniform documented `Landlock`/`Seatbelt`/`Cedar` contract in the root README.

---

## SWOT Analysis

* **Strengths:** Active `Apache-2.0` project (`7,104` stars), compelling local cost-aware model routing, single unified microkernel loop across CLI/Web/chat, cross-OS desktop installers, and `20+` provider support.
* **Weaknesses:** Heavy Python + Vue + `Git LFS` source stack, `301` open issues, potential default-router vendor bias, and missing CoW worktree/editor ADE features.
* **Opportunities:** Validates local turn-by-turn cost routing and unified single-loop dispatch semantics inside `srx-llm` and `srxd` (`ADR-0001`, `ADR-0006`).
* **Threats:** Multi-channel chat bridges expand attack surface if channel messages trigger privileged tools without `Cedar` approval gates.

---

## Competitive Positioning and TCO

| Dimension | OpenSquilla (`v0.5.8`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `Apache-2.0` | Clean-room `MIT` core |
| Runtime stack | Python + Vue console | Pure Rust (`srxd` target `<15 MB` RSS) |
| Model routing | Local turn-by-turn cost router | Verified local `srx-router` (no hidden default) |
| Loop parity | CLI, Web, chat channels | CLI, TUI, Desktop, IDE, Web, Mobile |
| Sandbox contract | Layered sandbox | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |
| Code workflows | General agent focus | CoW worktrees + `srx-index` + `Refinery` |

* **Operational TCO:** Pure-Rust binaries eliminate Python wheel and `Git LFS` build churn while explicit local routing prevents surprise token spend.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Budget-focused engineer:** Wants automatic per-turn routing to the cheapest capable model without manual switching.
* **Multi-channel operator:** Wants identical tool dispatch, retry rules, and decision logs across CLI, Web, and chat.
* **Platform security team:** Needs unambiguous routing defaults, OS sandboxing, and audited chat-ingress permissions.
* **Switching costs:** Low; `OpenRouter`, `Ollama`, and standard API provider keys transfer directly into Sharbh.

---

## STRIDE Threat Model

| Category | Risk in OpenSquilla (`v0.5.8`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Forged chat-channel sender triggers tools | Signed pairing + mutual Ed25519 identity |
| **Tampering** | Prompt injection via built-in web search | Untrusted context tags + `Cedar` gates |
| **Repudiation** | Decision logs lack cryptographic integrity | Append-only `srx-audit.db` wave receipts |
| **Information Disclosure** | Env-var keys exposed across provider hops | Host-side `ByoProxyInjected` keyring proxy |
| **Denial of Service** | Router mis-routes loop to expensive model | Hard cost/token caps inside `srxd` |
| **Elevation of Privilege** | Chat message invokes host shell tool | Default-deny per-channel capability scopes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| Cheap router picks weak model repeatedly | Extra retries erase token savings | Medium | Retry-cost ratio alert | Escalate automatically after bounded failure |
| Chat bridge accepts unverified user | Unauthorized tool execution | High | Sender identity check | Fail-closed allowlist + mobile approval card |
| Source build fails without `Git LFS` | Broken Vue console build | Low | Preflight build check | Ship zero-LFS pure-Rust builds |
| Hidden vendor fallback route | Unexpected external API egress | High | Egress audit log | Require explicit opt-in for every route |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and small AI teams that want automatic turn-by-turn model cost savings across CLI, Web, and chat channels. |
| **Positioning & Messaging** | Positions as one unified Python microkernel plus Vue control console with local cost-aware routing across 20+ LLM providers. |
| **Distribution & Acquisition Channels** | Distributes open-source `Apache-2.0` releases (`v0.5.8`, 7,104 stars) via GitHub, `opensquilla.ai`, Homebrew `Formula`, `Dockerfile`, and OS installers. |
| **Pricing, Packaging & Monetization** | Ships the open-source client free under `Apache-2.0`; commercial pricing and revenue for the affiliated `TokenRhythm` hosted router stay `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Product-led self-serve funnel: install a prebuilt desktop binary or checksum-verified Python wheel, add keys in `.env.example`, and route turns. |
| **Ecosystem, Partnerships & Moats** | Connects `TokenRhythm`, `OpenRouter`, `OpenAI`, `Anthropic`, `Ollama`, `DeepSeek`, `Gemini`, and `Qwen/DashScope`, plus localized docs (`de`, `es`, `fr`, `ja`). |
| **Retention, Expansion & Risks** | Cross-session memory creates stickiness, while `301` open issues, Python + `Git LFS` build weight, and hosted router vendor bias risk trust. |

### Sharbh Counter-GTM Playbook

* Target OpenSquilla users hit by Python + Vue + `Git LFS` build friction, `301` open issues, or worries over `TokenRhythm` default routing bias.
* Migrate provider keys (`OpenRouter`, `Ollama`, `OpenAI`, `Anthropic`) into `srx-router` inside `srxd` (`ADR-0001`, `ADR-0006`) with CoW worktrees, `srx-index`, and `Refinery` (`ADR-0005`, `ADR-0007`).
* Counter with zero-hidden-egress local routing, `Landlock`/`Seatbelt`/`Cedar` chat-ingress gates, append-only `srx-audit.db` receipts, and a pure-Rust `MIT` core.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenSquilla Effective Today

* Proves high demand (`7,104` stars) for a local cost-aware model router paired with one unified microkernel loop across CLI, Web UI, and chat channels.
* Ships polished Windows, macOS, and Linux installers with versioned wheel validation (`v0.5.8`).

### How Sharbh Outperforms or Uses It

* **Pure-Rust single daemon (`srxd`):** Keeps identical dispatch, retry, and logging semantics across CLI, TUI, Desktop, IDE, Web, and Mobile without Python, Vue, or `Git LFS` build weight (`ADR-0001`).
* **Transparent local cost router:** Adopts per-turn cheap-first routing with automatic escalation and explicit zero-hidden-egress policy inside `srx-router`.
* **CoW worktrees and `Refinery`:** Extends microkernel task loops with `Tree-sitter`/`SCIP` code indexing, `Landlock`/`Seatbelt`/`Cedar` sandboxing, and deterministic merge validation (`ADR-0005`, `ADR-0007`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Heavy Python + Vue + `Git LFS` multi-toolchain builds.
* Unbounded trust between external chat channels and host tool execution.
* Vendor-affiliated default routing without fail-closed egress transparency.

---

## Primary Sources

* [TokenRhythm/opensquilla Repository (Apache-2.0)](https://github.com/TokenRhythm/opensquilla)
* [OpenSquilla Official Site](https://opensquilla.ai)
* [TokenRhythm/opensquilla Releases](https://github.com/TokenRhythm/opensquilla/releases)

---

## Cross-References

* [OpenBitFun Dossier](../openbitfun/README.md)
* [Moltis Dossier](../moltis/README.md)
* [MiMo Code Dossier](../mimo-code/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
