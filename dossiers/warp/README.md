# Warp (`warpdotdev/warp`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [warpdotdev/warp](https://github.com/warpdotdev/warp) | [warp.dev](https://www.warp.dev)
* **Access & License:** Split (Apr 2026): `warpui` / `warpui_core` **MIT**; rest of client **AGPL-3.0**; backend (`Oz`, Warp AI, Warp Drive) **Proprietary**
* **Language / Stack:** **Rust** (`warpui`, `wgpu`, `Pathfinder`, `Tokio`, `SQLite` + `Diesel`)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `warpdotdev/warp` | SPDX `AGPL-3.0` | release `v0.2026.06.03.09.49.stable_00` | stars `66,413` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone `warp` agent CLI runs inside Ghostty, iTerm2, and VS Code; `oz` CLI drives cloud/CI agents. |
| **TUI** | Partial | `warp` CLI adds terminal agent REPL; core UI requires desktop GPU window. |
| **Desktop GUI** | Native (`wgpu`) | macOS, Linux, and Windows single-binary Rust GPU block terminal. |
| **IDE** | Partial | Integrated Agent Mode side pane, file pickers, and MCP support; no full LSP editor. |
| **Web** | Companion | Proprietary cloud orchestration (`Oz`, Warp Factories, Warp Drive) runs hosted workflows. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Headless cloud key:** `WARP_API_KEY` drives `oz` headless cloud/CI agents across pipelines, VMs, and Codespaces.
* **Linux/Windows GPU override:** `WGPU_BACKEND` forces Vulkan/OpenGL/DX12 fallback when host graphics drivers fail.
* **Workspace crate split:** `app/` composes modular libraries under `crates/`, isolating `MIT` `warpui` / `warpui_core` from `AGPL-3.0` application code.

---

## Core Concepts and Technical Mechanisms

* **Block-structured command output:** Groups each command prompt, metadata, and stdout/stderr stream inside discrete collapsible blocks that support filtering, hiding, copying, and bookmarking without disturbing adjacent history.
* **`SumTree` height index (`BlockHeightItem`):** Stores per-block heights in a self-balancing prefix-sum tree aggregating interior sums. Scrollbar geometry, hit-testing, and viewport row range queries resolve in `O(log n)` time even across thousands of dynamic blocks.
* **Custom GPU UI framework (`warpui` + `wgpu` + `Pathfinder`):** Renders terminal grids and chrome inside one Rust binary across macOS, Linux, and Windows with `Pathfinder` vector rendering over `wgpu`.
* **Async runtime & local storage:** Uses **`Tokio`** for PTY/network/agent concurrency and **`SQLite` + `Diesel`** for local history, config, and session state.
* **Agent Mode, MCP & third-party CLIs:** Embeds multi-turn Agent Mode side panes, `MCP` servers, and external CLI agents (`Claude Code`, `Gemini CLI`) beside command blocks.
* **Warp Factories (`Oz`):** Orchestrates automated issue triage, PR review, and spec workflows across proprietary cloud/local hybrid infrastructure.
* **Execution profiles and safety floor:** `warp agent profile list` governs `always_allow`, `always_ask`, and `agent_decides` per action, defaulting live-process typing and child spawns to `always_ask` with global/team denylists.
* **Repo rules and CLI inspection:** Loads `WARP.md` and `AGENTS.md`, exposing `warp integration list`, `warp mcp list`, and `warp environment list` with plain or JSON stdout.
* **Prompt UX and backend controls:** Provides `Cmd + E` inline prompt editor, `Cmd + R` prompt refine, `/conversations` history palette, `WGPU_BACKEND` override, and `WARP_API_KEY` headless auth.

```mermaid
flowchart LR
    Shell["PTY / Shell / SSH"] --> Tokio["Tokio Async Core"]
    Tokio --> Tree["SumTree Height Index (BlockHeightItem)"]
    Tokio --> Db["SQLite + Diesel (History / State)"]
    Tree --> Gpu["warpui (MIT) + wgpu + Pathfinder"]
    Agent["Agent Mode / MCP / Oz (WARP_API_KEY)"] --> Tokio
```

---

## Release Notes and Feature Evolution

* **Warp 2.0 and Oz platform shift:** Added the **Oz** cloud agent platform and Warp Factories for hosted issue triage, PR review, and CI runs via `WARP_API_KEY`.
* **April 2026 license split:** Open-sourced `warpui` and `warpui_core` under `MIT` and the desktop client under `AGPL-3.0`, while keeping Oz, Warp AI, and Warp Drive proprietary.
* **`v0.2026.05.06.15.42.stable_01+` security hardening:** Patched five shell-string command injection CVEs (`CVE-2026-48703`, `CVE-2026-48719`, `CVE-2026-54699`, `CVE-2026-48732`, `CVE-2026-48731`).
* **`v0.2026.06.03.09.49.stable_00` baseline:** Maintains the single-binary Rust GPU block terminal across macOS, Linux, and Windows (`pushed 2026-12-19`, `66,366` stars).

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Path / Flag / Key | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Execution profiles** | `warp agent profile list` | `always_allow`, `always_ask`, `agent_decides` per action (shell, read, edit, MCP) | `Cedar` capability policies (`srx-policy`) |
| **High-risk defaults** | Execution profile safety floor | Live-process typing and child-agent spawn default to `always_ask` | Fail-closed `Cedar` approval gates |
| **Command denylist** | Global / team denylist | Overrides `always_allow`; `Auto-Approve` bypasses prompts | Non-overridable repo-safe `Cedar` floor |
| **Repo instructions** | `WARP.md`, `AGENTS.md` | Project context loaded by Warp Agent | Canonical `.agents/rules/` + `AGENTS.md` |
| **CLI inspection** | `warp integration list`, `warp mcp list`, `warp environment list` | Plain or JSON stdout for automation | `srx status --json` and `srx mcp list` |
| **Input & editor chords** | `Settings > Agents > Warp Agent > Input`, `Cmd + E`, `Cmd + R`, `/conversations` | Inline prompt editor, prompt refine, and history palette | `srx-ui` command palette and prompt rail |
| **GPU / cloud overrides** | `WGPU_BACKEND`, `WARP_API_KEY` | Selects Vulkan/OpenGL/DX12 backend; authenticates `oz` | `srx-ui` backend selector + BYO key vault |

---

## Developer Workflow Analysis

1. **Block-scoped command loop:** Developer runs builds or tests inside discrete blocks, copies or filters stdout without losing prior history, and invokes `Cmd + E` or `Cmd + R` to refine follow-up agent prompts.
2. **Profile-gated agent delegation:** Developer sets action-level rules (`always_allow` reads, `always_ask` live-process input and child spawns) and checks `warp mcp list` or `warp agent profile list` before starting Agent Mode.
3. **Hybrid local-to-Oz handoff:** Developer iterates locally inside the `SumTree`-indexed block view, then dispatches long-running triage or review tasks to hosted Oz agents with `WARP_API_KEY`.
4. **History recall:** Developer opens `/conversations` to revisit earlier agent turns beside their exact terminal output blocks.

---

## Empirical Metrics and Benchmarks

* **Viewport complexity:** `SumTree` over `BlockHeightItem` bounds block lookup and scroll queries to `O(log n)`.
* **Adoption and cadence:** `66,366` GitHub stars (`warpdotdev/warp`, `v0.2026.06.03.09.49.stable_00`, pushed `2026-12-19`).
* **Idle RSS and cold start:** Exact idle RSS vs. Sharbh `srxd` (`<50 MB`) + `srx-pty` (`<15 MB`) remains `Unmeasured` inside Sharbh's CI harness.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Local client runs shells and agents with user privileges; open-sourcing the client in April 2026 exposed high-severity shell-string command injection vectors across agent helpers, Git branch UI, SSH, and WSL.
* **Disclosed CVEs (2026 — patched in `0.2026.05.06.15.42.stable_01+`):**
  * **`CVE-2026-48703` (CVSS 7.8, High):** Command-policy bypass in agent grep/glob tools building dynamic shell strings from agent-controlled inputs.
  * **`CVE-2026-48719` (CVSS 8.0, High):** Arbitrary command injection via crafted Git branch names selected in the prompt branch picker.
  * **`CVE-2026-54699`:** OS command injection in the WSL URL-opening fallback when `wslview` failed.
  * **`CVE-2026-48732` / `GHSA-qqpc-wvvw-4269`:** SSH helper command injection from remote host, repo, or directory names (fixed via strict single-quote escaping).
  * **`CVE-2026-48731`:** Command injection in Linux external editor / system default file-open flows.
* **GPU driver friction (pain point):** Linux/Windows `wgpu` driver bugs periodically require manual `WGPU_BACKEND` overrides.
* **Cloud account coupling (pain point):** Sync, Warp Drive, and `Oz` require proprietary vendor accounts.

---

## Architectural Trade-offs and Limitations

* **Split `AGPL-3.0` + proprietary licensing:** Only `warpui`/`warpui_core` are `MIT`; remaining client crates are `AGPL-3.0` and backend services are closed-source.
* **Shell-string construction hazard:** Five 2026 CVEs show the systemic risk of interpolating branch names, URLs, paths, or grep patterns into shell strings instead of using `execve` argv arrays.
* **No crash-surviving daemon or full IDE:** Omits a persistent multiplexer daemon outliving UI crashes, native `ropey` code editor, local CoW worktrees, and blind `srx-oracle` verification.
* **Account-gated cloud sync:** Lacks zero-SaaS `iroh` P2P cross-device sync.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Fast single-binary Rust GPU terminal (`warpui`, `wgpu`, `Pathfinder`, `Tokio`, `SQLite`+`Diesel`); `O(log n)` `SumTree` block height index (`BlockHeightItem`); standalone `warp` agent CLI working inside Ghostty/iTerm2/VS Code; action-level execution profiles; `66,366` GitHub stars (`v0.2026.06.03.09.49.stable_00`). |
| **Weaknesses** | Split April 2026 licensing (`warpui`/`warpui_core` `MIT`, client `AGPL-3.0`, `Oz`/Drive proprietary); five 2026 shell-string injection CVEs (`CVE-2026-48703`..`54699`); no crash-surviving multiplexer daemon or full LSP code editor; `WGPU_BACKEND` driver friction on Linux/Windows; account-gated sync and `Oz`. |
| **Opportunities** | Strong developer appetite for block-structured terminals paired with side-pane agent prompts; clean-room adoption of `O(log n)` `SumTree` blocks (`OSC 133`/`7501`/`7577`) inside permissive `MIT` ADEs. |
| **Threats** | Enterprise rejection of `AGPL-3.0` client copyleft and vendor account lock-in; security fallout from shell-string interpolation CVEs; competition from `MIT` terminals (`Ghostty`, `WezTerm`, Sharbh `srx-pty`). |

### Strategic Takeaways

* **SO:** Clean-room build Warp's `O(log n)` `SumTree` block model over `OSC 133`/`7501`/`7577` inside `MIT` `srx-ui` + `srx-pty`.
* **WO:** Add crash-surviving session persistence (`<15 MB` `srx-pty`), native `ropey` editor, and CoW worktrees above the block terminal.
* **ST:** Pass every subprocess argument via typed `argv` arrays (never shell-string interpolation) to eliminate all five Warp 2026 CVE classes.
* **WT:** Ship zero-SaaS `iroh` P2P sync and `AirgapLocal` defaults with zero `AGPL-3.0` contamination.

---

## Competitive Positioning and TCO

| Dimension | Warp (`warpdotdev/warp`) | Direct Category Rivals (`Ghostty`, `WezTerm`, `Zellij`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `AGPL-3.0` client; `Oz`/AI/Drive proprietary (`Undisclosed`) | Ghostty/WezTerm/Zellij free OSS | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `Unmeasured` (Rust `wgpu` + `Tokio` + `SQLite`) | `Unmeasured` in Sharbh CI | `<50 MB` `srxd` + `<15 MB` `srx-pty` target |
| **Offline / Air-Gap** | Local shell offline; sync, Drive, and `Oz` require cloud | Ghostty/WezTerm/Zellij full offline | `AirgapLocal` default + `iroh` P2P |
| **Extensibility** | `WARP.md`, `AGENTS.md`, `MCP`, external CLIs, `Oz` | Ghostty C ABI; WezTerm Lua; Zellij WASI | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | Split: `warpui` `MIT`, client `AGPL-3.0`, backend proprietary | Ghostty/WezTerm/Zellij `MIT` | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Terminal-First Developer** | Run commands as collapsible blocks with fast inline AI refinement. | Window-bound PTYs die on crash; Linux/Windows `wgpu` driver quirks. | Block UX habit, `Cmd + E`/`Cmd + R` muscle memory, `WARP.md`. | `srx-ui` `HeightIndex` blocks + crash-surviving `srx-pty`. |
| **CI / Factory Operator** | Dispatch headless agent triage and review pipelines via `WARP_API_KEY`. | Proprietary `Oz` lock-in and account-gated Warp Drive workflows. | Hosted `Oz` recipes and team denylist configs. | Local/cluster `srx-kernel` DAG + `Refinery` + `MIT` licensing. |
| **Security-Focused Org** | Approve agent actions safely without shell-injection exposure. | `AGPL-3.0` compliance review plus five 2026 shell-string CVEs. | Team execution profile configs and SSO rollout. | Typed `argv` execution + `Cedar`+Z3 + `srx-sandbox` confinement. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Crafted SSH host/repo/directory string injects remote shell commands (`CVE-2026-48732`). | Fixed via strict single-quote escaping in `0.2026.05.06+`. | Quoting regressions remain riskier than typed `argv` / SSH exec APIs. |
| **Tampering** | Crafted Git branch name triggers command injection (`CVE-2026-48719`, CVSS `8.0`). | Patched in `0.2026.05.06.15.42.stable_01+`. | Dynamic shell-string assembly across UI helpers. |
| **Repudiation** | `Auto-Approve` bypasses prompts without cryptographic audit log. | `/conversations` history and `SQLite` local session state. | No hash-chained append-only `srx-audit.db`. |
| **Information Disclosure** | Agent grep/glob bypasses command policy (`CVE-2026-48703`, CVSS `7.8`). | Global/team denylist overrides `always_allow`; patched `0.2026.05.06+`. | Local shells run with ambient host user privileges. |
| **Denial of Service** | Massive command block output or `wgpu` driver crash disrupts session. | `O(log n)` `SumTree` bounds geometry/scroll lookups. | Driver bugs require manual `WGPU_BACKEND` fallback; PTYs die with window. |
| **Elevation of Privilege** | WSL `wslview` fallback (`CVE-2026-54699`) or Linux file-open (`CVE-2026-48731`) injection. | Patched in `0.2026.05.06+`; `always_ask` floor for live input/spawns. | No OS kernel sandbox (`Landlock`/`Seatbelt`/microVM) around client. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Shell-string command injection CVE** | Critical | Medium | Host user RCE via picker/URL/grep | Advisory / static scan | Upgrade past `0.2026.05.06+`; avoid shell interpolation. |
| **Desktop window crash** | High | Low | All active terminal sessions | Process exit event | Shells lost; no persistent multiplexer daemon. |
| **Linux/Windows `wgpu` driver failure** | Medium | Medium | Blank or stalled GPU window | Render panic / blank screen | Retry with manual `WGPU_BACKEND` env var override. |
| **Warp Drive / `Oz` cloud outage** | Medium | Low | Cloud sync and CI agent runs | API error / timeout | Keep running local shell commands offline. |
| **`AGPL-3.0` legal block** | High | Medium | Commercial embedding or forks | License compliance scan | Quarantine client; use clean-room `MIT` replacement. |
| **`Auto-Approve` unintended command** | High | Low | Host workspace or files | Manual review / denylist | Manual Git restore; no two-phase `HolisticCheckpoint`. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal-first developers seeking block-structured output and inline AI prompts, plus engineering leaders automating CI triage via `Oz` and `WARP_API_KEY`. Enterprises evaluate execution profiles and team denylists. |
| **Positioning & Messaging** | Markets Warp as a fast single-binary Rust GPU agentic terminal with `O(log n)` `SumTree` blocks (`BlockHeightItem`) and integrated Agent Mode. April 2026 split pairs open client trust with hosted `Oz` Warp Factories. |
| **Distribution & Acquisition Channels** | Driven by `66,379` GitHub stars (`warpdotdev/warp`, `v0.2026.06.03.09.49.stable_00`), `warp.dev`, and cross-platform macOS/Linux/Windows installers. Standalone `warp` agent CLI also installs inside Ghostty, iTerm2, and VS Code. |
| **Pricing, Packaging & Monetization** | Split license: `warpui`/`warpui_core` are `MIT`, client is `AGPL-3.0`, and `Oz`, Warp AI, and Warp Drive are proprietary. Exact commercial tier pricing remains `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Product-led growth begins with free desktop block editing (`Cmd + E`, `Cmd + R`) and `WARP.md`/`AGENTS.md` context. Expansion converts teams into vendor-account sync, team denylists, and `oz` headless CI runs. |
| **Ecosystem, Partnerships & Moats** | Proprietary `Oz` workflows, Warp Drive sharing, and `MCP` plus external CLI panes (`Claude Code`, `Gemini CLI`) deepen stickiness. Custom `warpui`/`wgpu`/`Pathfinder` graphics differentiate native UX. |
| **Retention, Expansion & Risks** | Block history and `/conversations` recall hold individuals. `AGPL-3.0` compliance blocks, five 2026 shell-string CVEs (`CVE-2026-48703` through `CVE-2026-54699`), `WGPU_BACKEND` quirks, and window-bound PTYs threaten enterprise retention. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target security-conscious or commercial-embedding teams blocked by `AGPL-3.0` client copyleft, account-gated `Oz`/Drive lock-in, or the five 2026 shell-string command injection CVEs. Trigger migration during annual security or license audits.
* **Migration & proof-of-value:** Replace block workflows with `srx-ui` `HeightIndex` (`OSC 133`/`7501`/`7577`), `srx-pty` (`<15 MB` base target), and `srxd` (`<50 MB` target, `ADR-0001`, `ADR-0002`, `FF-004`). Run headless CI tasks through `srx-kernel` DAGs and `Refinery`.
* **Counter-messaging:** Deliver Warp-class GPU blocks and inline agent prompts under strict `MIT` licensing with zero mandatory cloud accounts. Pass every subprocess argument via typed `argv` arrays inside `srx-sandbox` and Z3-checked `srx-policy` (`Cedar`).

---

## How Sharbh Surpasses or Uses This

### What Makes Warp Effective Today

* Proves block-structured command output indexed by a `SumTree` (`O(log n)`) delivers fast scrolling and filtering inside a single native Rust GPU binary.
* Integrates agent prompts directly beside terminal blocks instead of isolating them in a separate chat app.

### How Sharbh Outperforms or Uses It

* **Zero-shell-string pure-Rust `HeightIndex` (`srx-ui` + `srx-pty`):** Clean-room implements prefix-sum B-tree blocks atop `OSC 133`/`7501`/`7577`, and passes *every* subprocess argument via typed `argv` arrays (never shell-string interpolation — eliminating all five `Warp` 2026 CVE classes).
* **Crash-isolated daemon & local-first `MIT` stack:** Separates `srx-pty` (`<15 MB` base RSS, surviving UI/daemon restarts) from `srxd` (`<50 MB` idle RSS) and lazy `srx-llm` local inference (`ADR-0001`, `ADR-0002`, `FF-004`). Core Sharbh code stays `MIT`.
* **Uniform `Cedar` + `srx-sandbox`:** Enforces offline `AirgapLocal` defaults, Z3-verifiable `Cedar` policies, CoW worktrees, and blind `srx-oracle` verification with zero mandatory cloud account.

### Structural Weaknesses Sharbh Refuses to Inherit

* `AGPL-3.0` client copyleft obligations or proprietary backend lock-in (`Oz`, Warp Drive).
* Constructing shell command strings from untrusted branch names, URLs, paths, or agent inputs (`CVE-2026-48703`..`54699`).
* Window-bound PTY lifetime lacking crash-isolated session persistence.

---

## Primary Sources

* [Warp GitHub Repository](https://github.com/warpdotdev/warp)
* [Warp Official Releases & Blog](https://www.warp.dev/blog)
* [NVD — CVE-2026-48703](https://nvd.nist.gov/vuln/detail/CVE-2026-48703)
* [NVD — CVE-2026-48719](https://nvd.nist.gov/vuln/detail/CVE-2026-48719)

---

## Cross-References

* [Ghostty Dossier](../ghostty/README.md)
* [WezTerm Dossier](../wezterm/README.md)
* [Zellij Dossier](../zellij/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
