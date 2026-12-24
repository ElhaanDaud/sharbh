# OpenHuman

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [tinyhumansai/openhuman](https://github.com/tinyhumansai/openhuman)
* **Access & License:** Open-source copyleft, **GPL-3.0** (clean-room reference only; excluded from code, prompt, and schema reuse)
* **Language / Stack:** **Rust** core harness, **Tauri** + **React 19** desktop app, local **SQLite**, Obsidian-compatible Markdown vault
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`openhuman`** (`tinyhumansai/openhuman`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tinyhumansai/openhuman` | SPDX `GPL-3.0` | release `v0.64.15` | stars `43,271` | pushed `2026-12-15` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Rust library and headless runner support local agent execution. |
| **TUI** | None | No dedicated terminal UI ships upstream. |
| **Desktop GUI** | Native | Tauri + React 19 desktop app wrapping the Rust harness core. |
| **IDE** | None | No code editor or IDE extension exists. |
| **Web** | None | No standalone browser client exists. |
| **Mobile** | None | No native iOS or Android app exists. |
| **Tablet** | None | No native tablet layout exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Obsidian-compatible vault:** Persists notes and local memory as human-readable Markdown alongside local SQLite indices.
* **`TokenJuice` compression:** Compresses prompt payloads locally before sending turns to model providers.
* **`Medulla` orchestrator:** Coordinates multi-step personal workflows and tool routing inside the Rust core.
* **Composio connector catalog:** Integrates `100+` external SaaS and app connectors via Composio.

---

## Core Concepts & Technical Mechanisms

OpenHuman (`tinyhumansai/openhuman`) is a widely starred (`43,249` stars) `GPL-3.0` personal agent harness combining a Rust core with a Tauri + React 19 desktop shell. It bundles local SQLite and Markdown vault memory, `TokenJuice` compression, `100+` Composio connectors, and the `Medulla` orchestrator.

* **Rust harness core:** Packages memory, token compression, orchestration, and tool discovery inside one local library.
* **Local SQLite plus Markdown vault:** Combines structured SQLite storage with an Obsidian-compatible Markdown vault for transparent personal memory.
* **`TokenJuice` prompt compression:** Shrinks verbose history and context payloads locally prior to calling model APIs.
* **Instant tool search:** Discovers relevant tool schemas dynamically rather than injecting every tool definition into base prompts.
* **`100+` Composio connectors:** Reaches third-party SaaS apps through Composio-hosted connector integrations.
* **`Medulla` orchestrator:** Routes tasks across tools, memory lookups, and agent steps inside the desktop harness.
* **Tauri + React 19 UI:** Renders the personal desktop assistant on top of the Rust library via WebView IPC.
* **`GPL-3.0` copyleft boundary:** Blocks any reuse of source code, prompts, or schemas inside Sharbh `Apache-2.0` core crates.
* **Personal-agent scope gap:** Focuses on general personal tasks rather than hardened multi-worktree software engineering and blind proof gates.
* **Missing sandbox and diff kernel:** Lacks `Cedar` default-deny policies, disposable OS/microVM sandboxes, `ChangeId` diffs, and `srx-oracle` holdout tests.

```mermaid
flowchart LR
    UI["OpenHuman Desktop (Tauri + React 19)"] --> Medulla["Medulla Orchestrator (Rust Core, GPL-3.0)"]
    Medulla --> Mem["SQLite + Obsidian Markdown Vault"]
    Medulla --> TJ["TokenJuice Compression + Tool Search"]
    Medulla --> Comp["100+ Composio SaaS Connectors"]
    Sharbh["Sharbh MIT Kernel (srxd + srxcfg + srx-sandbox + srx-oracle)"] -.supersedes.-> Medulla
```

---

## Release Notes and Feature Evolution

* **`v0.64.15` (verified `2026-12-20`, `43,249` stars):** Mature `GPL-3.0` release reflecting very broad community adoption for local-first Rust agent harnesses.
* **Active cadence:** Pushed `2026-12-15` with frequent releases across the `v0.64.x` series.
* **Architecture stability:** Pairs stable Tauri + React 19 desktop UX with local SQLite and Markdown storage.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Subsystem | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| Local SQLite store | Memory | Structured agent index on disk | `srx-memory` + BLAKE3 `CAS` store |
| Markdown vault | Memory | Obsidian-compatible local notes | Local-first `srx-collab` Markdown + CRDT |
| `TokenJuice` | Context | Local prompt shrinking before API call | `srx-ctx` + Zone 0 `<1,000`-token prompt |
| Tool search | Discovery | Loads tool schemas on demand | Lazy `MCP` + `WASI 0.3` stub search |
| Composio connectors | Integrations | `100+` external SaaS connectors | Tainted `srx-bots` / scoped `MCP` workers |
| `Medulla` | Orchestrator | Coordinates steps inside core app | `srxd` + `8` lazy isolated workers |

---

## Developer Workflow Analysis

1. **Desktop onboarding:** A user opens the Tauri + React 19 desktop app and links a local Markdown vault plus SQLite database.
2. **Connector setup:** Users authorize external SaaS tools from the `100+` Composio catalog.
3. **Orchestrated turns:** `Medulla` runs tool search, applies `TokenJuice` compression, and executes steps against local memory and connectors.
4. **Sharbh upgrade:** Engineers work inside pure-`MIT` CoW worktrees with `Cedar`-gated sandboxes, `ChangeId` stacked diffs, and blind `srx-oracle` verification across all six surfaces.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `43,249` GitHub stars on `tinyhumansai/openhuman`, release `v0.64.15`, pushed `2026-12-15`, SPDX `GPL-3.0`.
* **Connector breadth:** `100+` external Composio connectors referenced.
* **`TokenJuice` savings ratio:** Verified benchmark reduction on software-engineering tasks remains `Unmeasured`.
* **Desktop idle RSS:** Exact Tauri + React 19 resident memory usage remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Local-first memory advantage:** Keeping Markdown notes and SQLite on disk avoids forced cloud note lock-in.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `tinyhumansai/openhuman` `v0.64.15` as of `2026-12-20`.
* **`GPL-3.0` copyleft license (pain point):** Prevents permissive `MIT` embedding, linking, or direct prompt reuse.
* **Connector blast radius (pain point):** Linking `100+` SaaS connectors alongside local execution widens prompt-injection and exfiltration paths.
* **Not hardened for repo CI (pain point):** Omits worktree isolation, `Cedar` taint checks, and blind `srx-oracle` verification gates.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Massive adoption (`43,249` stars, `v0.64.15`); Rust core speed; local SQLite + Obsidian Markdown vault; `TokenJuice` compression; lazy tool search; `100+` Composio connectors. |
| **Weaknesses** | `GPL-3.0` copyleft license; broad personal-agent scope rather than hardened ADE engineering; Tauri WebView overhead; lacks TUI, Web, Mobile, Tablet, and TV surfaces. |
| **Opportunities** | Applying clean-room lazy tool search, Markdown-transparent memory, and `<1,000`-token Zone 0 prompts inside pure-`MIT` Sharbh crates. |
| **Threats** | Supply-chain or OAuth token compromise across large third-party SaaS connector catalogs. |

### Strategic Takeaways

* **SO:** Ship pure-`MIT` lazy `MCP` stub search and Zone 0 `<1,000`-token prompts so base context stays tiny even with many tools.
* **WO:** Keep human-readable Markdown memory decoupled from untrusted code execution sandboxes.
* **ST:** Gate every external SaaS connector behind `TrustRank::UntrustedExternal` and explicit `Cedar` taint approvals.
* **WT:** Never link or copy code, prompts, or schemas from `GPL-3.0` personal-agent repos.

---

## Competitive Positioning and TCO

| Dimension | `OpenHuman` (`v0.64.15`) | `Sharbh` (`srxd` + `srx-ui`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **License / Cost** | `GPL-3.0` (`$0`) | `MIT` core (`$0`) | Clean permissive license |
| **Primary Focus** | General personal assistant | Hardened software-engineering ADE | Engineering proof kernel |
| **Memory Format** | SQLite + Markdown vault | `CAS` + `loro` CRDT Markdown | Transparent + tamper-evident |
| **Tool Scaling** | Instant search + Composio | Lazy `MCP` + `WASI 0.3` stubs | Default-deny taint checks |
| **Surfaces** | Desktop GUI + partial CLI | CLI, TUI, Desktop, IDE, Web, Mobile, Tablet, TV | Full six-surface parity |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Power User / Builder** | Keep local Markdown memory across agent turns. | Broad personal tool surface risks accidental repo edits. | Low; plain Markdown vault imports cleanly. | Strict separation between notes and sandboxed repos. |
| **Security-Focused Team** | Scale to dozens of tools without prompt bloat. | `GPL-3.0` and un-gated SaaS connectors fail audits. | Low; open `MCP` tool specs. | Lazy `MCP` stubs + `Cedar` taint rules. |
| **Software Engineer** | Run parallel repo changes with verifiable diffs. | No CoW worktrees, `ChangeId`, or blind tests. | Zero; native Git/JJ workflows. | `srx-vcs` + `srx-oracle` proof loop. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious SaaS payload impersonates user instruction. | Local desktop confirmation flow. | Tag external connector input as `UntrustedExternal`. |
| **Tampering** | Prompt injection alters local Markdown vault or code. | Local disk permissions. | Isolate code edits inside CoW worktrees + `Cedar`. |
| **Repudiation** | Unclear which connector call changed local state. | Local SQLite records. | Emit signed `DSSE` receipts in `srx-audit.db`. |
| **Information Disclosure** | Over-scoped Composio OAuth leaks private notes. | Scoped connector setup. | Apply per-tool egress allowlists and secret scrubbing. |
| **Denial of Service** | Unbounded tool catalog floods prompt budget. | Instant dynamic tool search. | Keep Zone 0 `<1,000` tokens with hard caps. |
| **Elevation of Privilege** | Personal assistant memory shares rights with shell tool. | Desktop app host boundary. | Split `srxd` from `8` lazy sandboxed workers. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **SaaS connector injects hostile prompt** | High | High | Unauthorized tool action | Taint tag alert | Block privileged calls without human biometric approval. |
| **Copyleft `GPL-3.0` code leaks into `MIT`** | Critical | Low | License compliance breach | CI license scanner | Strict clean-room research only. |
| **Vault bloat slows local search** | Low | Medium | Higher turn latency | Query latency alarm | Indexed BLAKE3 `CAS` + bounded retrieval budgets. |
| **WebView crash drops active run** | Medium | Low | Lost UI session state | Process watchdog | Headless `srxd` daemon keeps runs alive across UI restarts. |
| **Compression drops exact error text** | Medium | Medium | Wrong fix attempted | Test failure retry | Auto-expand original lossless `CAS` span. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Power users, builders, and privacy-minded individuals wanting a local-first desktop AI assistant with transparent Markdown vault memory. |
| **Positioning & Messaging** | `GPL-3.0` Rust + Tauri + React 19 personal agent harness (`v0.64.15`, `43,271` stars) combining `Medulla`, `TokenJuice`, SQLite, and `100+` Composio connectors. |
| **Distribution & Acquisition Channels** | GitHub (`tinyhumansai/openhuman`), Tauri desktop builds, Obsidian-compatible Markdown vault workflows, and Composio connector integrations. |
| **Pricing, Packaging & Monetization** | `$0` `GPL-3.0` open-source distribution; downstream SaaS connector or enterprise monetization remains `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Users connect an Obsidian Markdown vault, enable Composio SaaS integrations, and run `Medulla` orchestration with dynamic tool search. |
| **Ecosystem, Partnerships & Moats** | Large `43,271`-star community, `100+` Composio SaaS connectors, and human-readable Markdown notes build strong personal-assistant adoption. |
| **Retention, Expansion & Risks** | `GPL-3.0` copyleft blocks permissive `MIT` embedding, `100+` SaaS connectors widen prompt-injection blast radius, and `TokenJuice` savings plus Tauri RSS stay `Unmeasured`. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Target software engineers outgrowing personal-assistant harnesses who need `MIT` licensing, CoW worktree isolation, and verifiable repository CI gates.
* **Migration and proof-of-value:** Import local Markdown notes into `srx-collab` (`loro` CRDT) + `srx-memory` BLAKE3 `CAS`, replacing `TokenJuice` and `Medulla` with Zone 0 `<1,000`-token prompts, lazy `MCP` stubs, `srx-vcs`, `srx-sandbox` (`Cedar`), and `srx-oracle` (`ADR-0001`).
* **Counter-messaging:** Keep local-first Rust speed and transparent Markdown memory while adding hardened worktree proofs and six-surface parity under a clean `MIT` license.

---

## How Sharbh Surpasses or Uses This

### What Makes OpenHuman Effective Today

* Massive adoption (`43,249` stars) validating demand for fast, local-first Rust agent harnesses.
* Combines SQLite + Obsidian-compatible Markdown memory, `TokenJuice` compression, and instant tool search.
* Keeps large connector catalogs (`100+` Composio integrations) out of the base prompt until needed.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Pure-`MIT` clean-room stack:** Ships Zone 0 `<1,000`-token prompts, `CAS` log spans, and lazy `MCP` stub search under `MIT` (`ADR-0001`).
* **Hardened engineering isolation:** Splits `srxd`, `srx-pty`, `srx-sandbox`, and `8` lazy workers behind OS sandboxes and `Cedar` taint invariants.
* **Worktrees, proofs, and six surfaces:** Adds CoW worktrees (`srx-vcs`), `ChangeId` stacked diffs, blind `srx-oracle` checks, and CLI/TUI/`gpui` Desktop/`wasm32` Web/Mobile/Tablet/TV parity.

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` copyleft licensing inside core runtime libraries.
* Mixing broad personal-agent SaaS connectors with unisolated repository code execution.
* Clean-room boundary: Sharbh copies zero source code, prompts, or templates from OpenHuman.

---

## Primary Sources

* [tinyhumansai/openhuman GitHub repository](https://github.com/tinyhumansai/openhuman)
* [OpenHuman Releases (`v0.64.15`)](https://github.com/tinyhumansai/openhuman/releases)
* [Model Context Protocol Specification](https://modelcontextprotocol.io/)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
