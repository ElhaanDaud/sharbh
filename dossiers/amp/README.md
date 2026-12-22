# Amp (Amp Frontier Corporation)

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [Amp Code](https://ampcode.com) | [Amp Docs](https://ampcode.com/manual)
* **Access & License:** **Proprietary** commercial license (spun out of Sourcegraph; free Hobby/BYOK tier plus paid subscription tiers for hosted resources and team Spaces)
* **Language / Stack:** Rust binary wrapping an **embedded Bun JavaScript runtime** (`@ampcode/cli`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Amp**
<!-- srx:research:start -->
* **Verified Snapshot:** source `ampcode.com` (`@ampcode/cli`, Oracle/Librarian subagents + Orbs) | license `Proprietary` | verified `2026-12-20` (`manual`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `@ampcode/cli` serves as the primary local interface for interactive sessions and scripting. |
| **TUI** | Full | Terminal UI renders tool calls, read-only subagent delegations, and thread navigation. |
| **Desktop GUI** | None | CLI-first posture avoids heavy standalone Electron IDE forks. |
| **IDE** | Partial | Thin VS Code and Neovim bridges connect editors directly to `@ampcode/cli`. |
| **Web** | Full | Persistent cross-device web thread viewer and team Spaces collaboration portal. |
| **Mobile** | Indirect | Browser-based thread monitoring via web UI. |
| **Tablet** | Indirect | Same web thread access. |
| **TV** | None | Not applicable. |

### Hidden Flags, Environment Variables, and Wrappers

* **Read-only specialist subagents (`Oracle` / `Librarian`):** Delegates deep debugging/review reasoning to `Oracle` and external docs/repo search to `Librarian` without bloating main-thread context windows.
* **Orbs execution runners:** Executes isolated workloads on Amp-managed local or remote VM runners (**Orbs**).
* **Native MCP integration:** Connects directly to external MCP tools, including Sourcegraph code-search MCP endpoints.
* **CLI-first pivot:** Replaced thick IDE sidebar extensions with thin CLI bridges for VS Code and Neovim.

---

## Core Concepts and Technical Mechanisms

* **Context-preserving delegation:** Keeps the primary editing loop compact by spawning isolated read-only subagents (`Oracle`, `Librarian`) that return distilled conclusions.
* **Cross-device thread sync:** Mirrors active session transcripts into Amp web Spaces for team review and continuation across devices.
* **Hybrid Rust + Bun packaging:** Ships a single executable wrapper combining native Rust shell plumbing with an embedded Bun JS agent loop.
* **User and workspace settings:** Reads `~/.config/amp/settings.json` (`$schema` URL) and upward `.amp/settings.json` with `amp.showCosts` prefs.
* **Config helper command:** Opens active configuration directly via `amp config edit` beside `CLI`-first `VS Code` and `Neovim` bridges.
* **Specialist subagents:** Separates deep debugging (`Oracle`) from external docs/repo search (`Librarian`) in read-only contexts.
* **Isolated `Orbs` runners:** Dispatches heavy or untrusted workloads onto managed local or remote VM execution environments.
* **MCP tool wiring:** Connects `Sourcegraph` code-search and external `MCP` endpoints without thick IDE sidebar extensions.
* **Pure-Rust `srx-agent` parity:** Replaces embedded `Bun` and proprietary `Spaces` with `MIT` Rust subagents and `iroh` + `MLS` sync (`ADR-0002`, `ADR-0003`, `ADR-0005`).

```mermaid
flowchart LR
    Editor["VS Code / Neovim Bridge / CLI"] --> Cli["@ampcode/cli (Rust + Embedded Bun, Proprietary)"]
    Cli --> Ora["Oracle Subagent (Read-Only Deep Reasoning)"]
    Cli --> Lib["Librarian Subagent (Read-Only Docs / Search)"]
    Cli --> Mcp["MCP Servers (Sourcegraph Search)"]
    Cli --> Orb["Orbs Runner (Local / Remote VM)"]
    Cli --> Web["Amp Web Threads / Spaces"]
```

---

## Release Notes and Feature Evolution

* **CLI-first pivot (Amp Frontier Corporation):** Spun out of Sourcegraph and replaced thick IDE sidebar extensions with `@ampcode/cli` (Rust wrapper embedding Bun) plus thin VS Code and Neovim bridges.
* **Subagents, Orbs, and Spaces:** Added read-only `Oracle` (deep reasoning) and `Librarian` (docs and repo search) subagents, isolated `Orbs` VM runners, and cross-device web Spaces.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Command | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **User config** | `~/.config/amp/settings.json` (`settings.jsonc`; Windows: `%USERPROFILE%\.config\amp\settings.json`) | Uses `$schema`: `https://ampcode.com/cli-settings.schema.json` | Typed `.srx/config.toml` |
| **Workspace config** | `.amp/settings.json` | Walked upward from CWD to Git root | Repo-scoped `.srx/config.toml` |
| **Settings namespace** | `amp.` keys (for example `amp.showCosts`) | Controls display, cost visibility, and preferences | `srx-ui` cost meter & prefs |
| **Edit helper** | `amp config edit` | Opens active settings file directly | `srx config edit` |
| **MCP servers** | Sourcegraph search / MCP config | Connects read-only search and external tools | `srx-mcp` lazy registry |

---

## Developer Workflow Analysis

1. **CLI or thin-bridge launch:** Developer opens `@ampcode/cli` directly or attaches from VS Code or Neovim while reading `.amp/settings.json`.
2. **Context-preserving delegation:** Main agent routes deep debugging to read-only `Oracle` and external doc lookups to `Librarian` to protect context budget.
3. **Isolated Orb execution:** Heavy or untrusted workloads run inside `Orbs` local or remote VM runners.
4. **Cross-device continuation:** Transcripts sync into Amp web Spaces for team review and continuation across devices.

---

## Empirical Metrics and Benchmarks

* **Embedded Bun RSS overhead:** Bundling Bun inside a Rust wrapper keeps startup quick but carries higher idle memory than pure-Rust `srx-agent` (`<40 MB` target; `Unmeasured` head-to-head).
* **Context-window savings:** Offloading research to read-only `Librarian`/`Oracle` subagents cuts main-thread token bloat (`Unmeasured` exact ratio inside Sharbh CI).
* **First-party ACP status:** Exact native first-party ACP flag support remains unverified beyond community bridge references.

---

## Security Posture, CVEs, and User Pain Points

* **Closed commercial runtime:** Proprietary terms block source auditing, crate reuse, or redistribution inside `MIT` Sharbh.
* **Cloud-coupled thread sync:** Web thread syncing and team Spaces transmit conversation transcripts and code snippets through Amp-hosted servers.
* **Opaque compaction/cache internals:** Closed edit format, prompt caching, and compaction algorithms cannot be tuned or verified offline.
* **Runtime JS dependency layer:** Embedding Bun enlarges the binary attack surface relative to pure-Rust `srx-agent`.

---

## Architectural Trade-offs and Limitations

* **Proprietary lock-in:** Cannot fork or self-host Amp's thread sync or Orb runner infrastructure offline.
* **No local Task DAG or Refinery:** Lacks open sequential merge-queue integration and blind holdout verification (`srx-oracle`).
* **Single-vendor UX stack:** Team Spaces tie collaboration history to Amp accounts rather than Git-portable `ChangeId` provenance.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | CLI-first `@ampcode/cli`, clean read-only `Oracle` and `Librarian` subagent separation, isolated `Orbs` VM runners, native `MCP` (`Sourcegraph`), and cross-device web `Spaces`. |
| **Weaknesses** | Proprietary commercial license, embedded `Bun` JS runtime inside Rust wrapper, cloud-coupled thread sync, and opaque compaction/cache internals. |
| **Opportunities** | Connect externally as optional BYO `Interop` (`FF-AGT-003`) while shipping native pure-Rust `Oracle`/`Librarian` subagents and `iroh` + `MLS` sync under `MIT`. |
| **Threats** | Closed source prevents offline auditing of edit/caching logic; hosted `Spaces` transmit transcripts and code snippets off-device to Amp servers. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Amp` (`@ampcode/cli`)** | Proprietary (free Hobby/BYOK; paid hosted/Spaces tiers `Undisclosed` exact prices) | CLI-first coding agent with `Oracle`/`Librarian` subagents and `Orbs`. | Embedded `Bun` runtime and proprietary cloud thread sync. |
| **`Sharbh srx-agent`** | `MIT` (`$0` core software) | Pure-Rust `<40 MB` idle subagents, `iroh` + `MLS` sync, and auditable compaction. | Zero embedded JS runtime or vendor cloud custody. |
| **Thin OSS CLI Agents** | Permissive OSS (`$0` software) | Self-hosted terminal agent workflows. | Vary in subagent isolation and P2P thread sync. |

* **Operational TCO:** Paid tier prices remain `Undisclosed` in the dossier. Head-to-head embedded `Bun` RSS vs. `<40 MB` `srx-agent` and context-saving ratios remain `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **CLI-First Developer Persona:** Uses thin `VS Code`/`Neovim` bridges over `@ampcode/cli` and monitors cost via `amp.showCosts`.
* **Context-Budget Engineer:** Delegates deep reasoning to read-only `Oracle` and docs lookups to `Librarian` without polluting the main thread.
* **Privacy-Focused Team:** Moves off cloud-hosted `Spaces` to `MIT` `srx-collab` (`iroh` + `MLS`) with zero vendor transcript custody.
* **Switching costs:** Low for `MCP` configs and BYOK keys; moderate when migrating team `Spaces` threads and `.amp/settings.json` prefs.

---

## STRIDE Threat Model

| Threat | Mechanism in `Amp` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Stale bridge token connects an unintended client to `@ampcode/cli` or `Spaces`. | Isolate BYO `Interop` behind `srx-sandbox` and `AgentPolicyGate` (`ADR-0004`, `ADR-0006`). |
| **Tampering** | Closed edit/compaction engine alters patches without auditable rules. | Keep compaction and edit primitives open and auditable under `MIT`. |
| **Repudiation** | Cloud-only `Spaces` threads detach review history from local Git `ChangeId`s. | Tie transcripts and tasks directly to `ChangeId` provenance (`ADR-0008`). |
| **Information Disclosure** | Web `Spaces` sync transmits private code snippets through Amp-hosted servers. | Use local-first `iroh` + `MLS` E2E sync inside `srx-collab` (`ADR-0003`). |
| **Denial of Service** | Embedded `Bun` runtime adds idle RAM overhead across parallel panes. | Run pure-Rust `srx-agent` (`<40 MB` target) with zero embedded JS. |
| **Elevation of Privilege** | Vulnerable `Bun` layer or local tool bypasses host egress limits. | Apply pinned egress allowlists and `srx-sandbox` confinement (`ADR-0001`). |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Transcript leak via hosted `Spaces` sync** | High | Medium | Egress policy audit | Default to P2P `iroh` + `MLS` (`srx-collab`) with zero cloud custody. |
| **Opaque compaction drops critical context** | Medium | Medium | Repeated retry loop | Use auditable pure-Rust `CAS` compaction in `srx-agent`. |
| **Embedded `Bun` memory bloat on multi-agent runs** | Low | Medium | OS RSS check | Replace with pure-Rust `<40 MB` `srx-agent` (`ADR-0002`). |
| **Proprietary cloud outage breaks thread sync** | Medium | Low | Sync timeout | Keep local-first thread state independent of vendor clouds. |
| **Missing native `ACP` flag compatibility** | Low | Medium | Bridge startup check | Treat `@ampcode/cli` strictly as optional BYO `Interop`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CLI-oriented software engineers and team leads who want deep subagent delegation (`Oracle`, `Librarian`) and shared web thread collaboration. |
| **Positioning & Messaging** | Markets a lean CLI-first agent (`@ampcode/cli`) spun out of Sourcegraph that drops thick IDE forks for thin `VS Code`/`Neovim` bridges and managed `Orbs`. |
| **Distribution & Acquisition Channels** | Distributes via `ampcode.com`, `@ampcode/cli` installers, thin `VS Code`/`Neovim` bridges, Sourcegraph code-search MCP ties, and cross-device web `Spaces`. |
| **Pricing, Packaging & Monetization** | Proprietary commercial model that offers a free Hobby/BYOK tier alongside paid subscription tiers for hosted compute (`Orbs`) and team `Spaces` (`Undisclosed` exact prices). |
| **Sales Motion & Adoption Loop** | Self-serve CLI adoption: install `@ampcode/cli`, customize `~/.config/amp/settings.json` (`amp.showCosts`), offload `Orbs` runs, and share `Spaces` links with teammates. |
| **Ecosystem, Partnerships & Moats** | Builds on Sourcegraph search heritage, specialized read-only `Oracle`/`Librarian` context isolation, and cloud `Spaces` persistence across devices. |
| **Retention, Expansion & Risks** | Proprietary terms block auditing, embedded `Bun` JS adds idle RAM, hosted `Spaces` upload code snippets off-device, and native `ACP` flag parity stays unverified. |

### Sharbh Counter-GTM Playbook

* Position `@ampcode/cli` as an optional BYO `Interop` bridge (`FF-AGT-003`) behind `srx-sandbox`, `AgentPolicyGate`, and pinned egress allowlists with zero bundled binaries (`ADR-0001`, `ADR-0006`).
* Migrate `.amp/settings.json` and `MCP` configs into pure-Rust `srx-agent` (`<40 MB` target) and P2P `srx-collab` (`iroh` + `MLS`) with zero cloud custody (`ADR-0002`, `ADR-0003`).
* Keep `Amp` optional for users with existing subscriptions, and default Sharbh workspaces to auditable `MIT` compaction and `ChangeId` provenance (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Sharp role separation via read-only `Oracle` and `Librarian` subagents keeps main editing contexts focused.
* Thin CLI-first editor bridges avoid bloated IDE extension forks.

### How Sharbh Outperforms or Uses It

* **Optional BYO `Interop` only:** Connects externally behind `srx-sandbox`, `AgentPolicyGate`, and pinned egress allowlists — zero proprietary binaries bundled (`ADR-0001`, `ADR-0004`, `ADR-0006`, `FF-AGT-003`).
* **Pure-Rust specialist subagents (`srx-agent`):** Implements read-only `Oracle` / `Librarian`-style subagent delegation natively in `MIT` Rust with zero embedded Bun runtime (`ADR-0002`, `ADR-0005`).
* **Local-first thread sync (`srx-collab`):** Shares session threads P2P via `iroh` + MLS encryption with zero vendor cloud custody (`ADR-0003`, `ADR-0007`, `ADR-0008`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Never embed a Bun/JavaScript runtime inside Sharbh's pure-Rust core agent binary.
* Never require proprietary hosted thread sync for cross-device continuity.
* Never ship opaque edit, caching, or compaction engines that users cannot audit.

---

## Primary Sources

* [Amp Code Official Site](https://ampcode.com)
* [Amp Manual / Documentation](https://ampcode.com/manual)
* [Sourcegraph Official Site](https://sourcegraph.com)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
