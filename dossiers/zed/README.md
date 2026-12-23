# Zed (`zed-industries/zed`)

* **Category:** Section 3. Code Editors & Full IDEs
* **Source / Distribution:** [zed-industries/zed](https://github.com/zed-industries/zed) | [zed-industries/gpui](https://github.com/zed-industries/gpui) | [zed.dev](https://zed.dev)
* **Access & License:** Split: standalone **`gpui` Apache-2.0**; editor/rope/`sum_tree` **GPL-3.0-or-later**; server/collab (`crates/collab`) **AGPL-3.0-or-later** *(classifier reports `NOASSERTION`)*
* **Language / Stack:** **Rust**, **`gpui`** (Metal / DirectX 11 / Vulkan / WebGPU + `wasm32`, Taffy flexbox), custom `Rope`/`SumTree` CRDT buffers, `Zeta2` edit prediction, `ACP` host
* **Sharbh Verdict:** **Foundation** *(standalone `Apache-2.0` `gpui` UI framework only; zero copyleft editor/collab crates)*
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zed-industries/zed` | SPDX `NOASSERTION` | release `v1.33.0` | stars `97,490` | pushed `2026-12-23` | verified `2026-12-23` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | `zed` CLI opens workspaces, pipes stdin, and attaches SSH/remote projects. |
| **TUI** | None | GPU desktop editor only; no SSH or headless TUI frontend. |
| **Desktop GUI** | Native (`gpui`) | macOS, Linux, FreeBSD, and Windows targeting `120 fps` (`8.33 ms` frame budget). |
| **IDE** | Full | Integrated `DAP` debugger, LSP client, `AgentPanel`, `ACP v2` host, and multiplayer channels. |
| **Web** | Framework | Standalone `gpui` compiles to `wasm32-unknown-unknown` (WebGPU), powering companion apps like Delta. |
| **Mobile** | None | No native mobile editor app. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Standalone `gpui` spin-off:** Extracted into `zed-industries/gpui` (`Apache-2.0`) with independent `crates.io` releases and companion `gpui_platform` packages.
* **Agent subsystem (`AgentPanel` / `AcpThread` / `AgentTool`):** Drives native models and external `ACP` CLIs (`claude-agent-acp`, `gemini-cli`, `agy acp`) inside one shared pane.
* **`Zeta2` edit prediction:** Delivers open-weight multi-line next-edit suggestions inside the viewport.
* **Integrated `DAP` debugger:** Runs step control and breakpoint inspection natively inside editor buffers.

---

## Core Concepts and Technical Mechanisms

* **Single-process multithreaded core (vs. `xi-editor`):** Keeps text buffer, selections, layout tree, and GPU renderer in one address space to hit atomic `8.33 ms` (`120 fps`) commits and avoid `xi-editor`'s async RPC drift, split grapheme clusters, and OT-like plugin cache tax.
* **Game-engine `gpui` pipeline (`Apache-2.0`):** Combines Tailwind-style Rust method chains with a retained entity tree (Taffy flexbox) and explicit invalidation (`cx.notify()`) on plain Rust structs — zero virtual DOM, zero Electron/Chromium. Renders directly via Metal, DirectX 11, Vulkan, and WebGPU (`wasm32`).
* **Custom `Rope`/`SumTree` + CRDT buffers (`GPL-3.0-or-later`):** Tracks buffer text, display maps, and collaborative edits using B-tree ropes paired with Lamport/CRDT IDs for multiplayer channels.
* **Native `ACP` host:** Isolates external coding agents across `stdio` JSON-RPC 2.0 while keeping keystroke editing synchronous in-process.
* **Standalone `gpui` cross-platform maturity:** Supports desktop (macOS, Windows, Linux, FreeBSD) and browser `wasm32` targets under permissive `Apache-2.0`.
* **Agent profiles and permissions schema:** `~/.config/zed/settings.json` and `.zed/settings.json` define `agent.profiles` (`write`, `ask`, `minimal`), `default_model`, `context_servers`, and `agent.tool_permissions.default = "confirm"`.
* **Integrated `DAP` and `Zeta2` loop:** Runs native breakpoint debugging inside buffers alongside `Zeta2` open-weight multi-line edit prediction and LSP diagnostics.
* **Keymap and command palette:** Uses configurable `keymap.json` supporting Vim motions, `agent: open settings`, and split `AgentPanel` / `AcpThread` panes.
* **Allowlist and security boundaries:** Replaces blunt `agent.always_allow_tool_actions` with rule-based `tool_permissions` while keeping host shell privileges on local execution.

```mermaid
flowchart LR
    Edit["Synchronous Buffer Edits (Rope / SumTree GPL)"] --> Layout["GPUI Retained Tree (Taffy + cx.notify)"]
    Layout --> Gpu["Metal / DX11 / Vulkan / WebGPU (120 fps)"]
    Panel["AgentPanel / AcpThread"] --> Acp["External ACP Agents (stdio)"]
    Lsp["LSP / DAP / Zeta2 Prediction"] --> Edit
    Collab["CRDT Sync (crates/collab AGPL)"] --> Edit
```

---

## Release Notes and Feature Evolution

* **`v1.33.0` (Dec 2026) and Weekly Releases:** Shipped standalone `gpui` (`Apache-2.0`) ecosystem extraction, integrated `DAP` debugging, `Zeta2` open-weight edit prediction, native `ACP` thread hosting, Git panel, and replacement of the blunt global `agent.always_allow_tool_actions` boolean with granular rule-based `agent.tool_permissions` after community reports that blanket auto-allow exposed terminal execution unintentionally.

---

## Application Settings, Keybindings, and Configuration Schema

* **Config file:** `~/.config/zed/settings.json` (plus project `.zed/settings.json` overrides and `agent: open settings` UI editor).
* **Agent profiles (`agent.profiles`):** Declares named profiles (`write`, `ask`, `minimal`, or custom) controlling which tools (`read_file`, `grep`, `terminal`, `edit_file`) and `MCP` context servers (`enable_all_context_servers`, `context_servers`) exist for a mode, plus `default_model` (`provider`, `model`).
* **Tool permissions (`agent.tool_permissions.default`):** Defaults to `"confirm"` (prompts before tool or MCP calls); also supports `"allow"` and `"deny"` plus pattern-based rules per tool category, superseding legacy `agent.always_allow_tool_actions`.
* **Keymap layers:** Configurable `keymap.json` supporting Vim mode, command palette (`agent: open settings`), and editor/agent panel splits.

---

## Developer Workflow Analysis

1. **Instant native open:** Developer opens a project via `zed` CLI or desktop (`0.61 s` window, `2.36 s` ready on M1 Max) with zero Electron warmup.
2. **Fast code & edit prediction:** Developer edits directly in `120 fps` buffers assisted by `Zeta2` multi-line edit prediction and LSP diagnostics.
3. **Profile-scoped agent thread:** Developer switches between `ask` (read-only tools, terminal disabled) and `write` profiles or attaches external `ACP` agents inside `AgentPanel`.
4. **Granular tool confirmation:** Under `tool_permissions.default = "confirm"`, read-only tools can auto-allow while terminal commands pause for approval.
5. **Debug & collaborate:** Developer steps through breakpoints in the native `DAP` debugger and shares live buffers over multiplayer channels.

---

## Empirical Metrics and Benchmarks

* **Frame budget target:** Targets `120 fps` (`8.33 ms` frame budget) on desktop displays.
* **M1 Max comparison (from RSCode `1.151.0.4` benchmark, median of 5):** `window_s 0.61 s`, `ready_s 2.36 s`, `cpu_s 1.98 s`, `quit_s 0.29 s`, `footprint_mib 176 MiB` (`0 MiB` exthost), `rss_mib 228 MiB` — compared to VS Code `741 MiB` footprint / `1,674 MiB` RSS.
* **Adoption and release pace:** `97,277` GitHub stars (`zed-industries/zed`, `v1.33.0`, pushed `2026-12-19`).

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Local editor buffers and terminal/agent tools run with host user privileges unless externally confined. External ACP tools rely on command allowlists and interactive confirmation.
* **Disclosed CVEs (2026):**
  * **`CVE-2026-27976` (Extension tar symlink RCE):** Insecure `async_tar::Archive::unpack` extraction failed to guard Unix symlinks during extension installs, enabling arbitrary file writes.
  * **`CVE-2026-44465` (`.git/config` `core.fsmonitor` RCE):** Opening untrusted folders containing malicious `.git/config` files triggered code execution even in untrusted mode.
  * **`CVE-2026-44461` (SSH/WSL `exec env` injection):** Unvalidated env keys inside remote shell command strings permitted injection.
  * **Terminal allowlist bypasses (mid-2026):** Bash arithmetic expansion (`$((...))`), variable expansion (`${var@P}`), and prepended env vars (`PAGER=...`) bypassed terminal tool allowlists.
* **Copyleft split friction (pain point):** Commercial or permissive Rust forks must quarantine `GPL-3.0`/`AGPL-3.0` editor/collab crates away from `Apache-2.0` `gpui`.
* **Extension catalog gap (pain point):** Narrower extension catalog than Open VSX / VS Code Marketplace.

---

## Architectural Trade-offs and Limitations

* **Copyleft core inside `zed-industries/zed`:** `crates/rope`, `sum_tree` (`GPL-3.0-or-later`), and `crates/collab` (`AGPL-3.0-or-later`) cannot enter Sharbh's `MIT` workspace.
* **Shell allowlist fragility:** Regex/prefix command allowlists cannot defeat POSIX shell expansion (`$((...))`, `${var@P}`, `PAGER`) — real isolation demands OS sandboxing (`Landlock`/`Seatbelt`/microVM) + `Cedar`.
* **No headless SSH TUI:** Native GPU desktop focus excludes terminal-only SSH workflows.
* **Vendor cloud coupling:** Official binaries tie hosted AI/collaboration services to Zed Industries Terms of Service.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Single-process Rust GPU editor hitting `120 fps` (`8.33 ms` budget); measured M1 Max footprint `176 MiB` (`228 MiB` RSS vs VS Code `1,674 MiB`); standalone `Apache-2.0` `gpui` with Metal, DX11, Vulkan, and `wasm32` WebGPU; native `DAP`, `LSP`, `Zeta2`, and `ACP` host; `97,277` GitHub stars (`v1.33.0`). |
| **Weaknesses** | Copyleft split inside `zed-industries/zed` (`GPL-3.0` editor/`rope`/`sum_tree`, `AGPL-3.0` `crates/collab`); zero headless SSH TUI; severe 2026 CVEs (`CVE-2026-27976` tar symlink, `CVE-2026-44465` `.git/config` `core.fsmonitor`, `CVE-2026-44461` SSH/WSL env injection); shell allowlist bypasses (`$((...))`, `${var@P}`, `PAGER`); narrower extension catalog than Open VSX. |
| **Opportunities** | Growing ecosystem adoption of standalone `Apache-2.0` `gpui` across Rust desktop and `wasm32` apps; open `ACP` ecosystem connecting `claude-agent-acp`, `gemini-cli`, and `agy acp` inside fast native editors. |
| **Threats** | Permissive `MIT`/`Apache-2.0` Rust ADEs (Sharbh, RSCode) delivering equal GPU speed without `GPL`/`AGPL` contamination; shell-expansion attacks eroding trust in regex command allowlists; hosted collab/AI terms creating lock-in concerns. |

### Strategic Takeaways

* **SO:** Reuse standalone `Apache-2.0` `gpui` behind Sharbh's `StranglerSeam` (`ADR-0001`) to get `120 fps` GPU speed without Electron.
* **WO:** Pair `gpui` desktop with a native `Ratatui` `srx-tui` to close Zed's headless SSH gap.
* **ST:** Quarantine all `GPL-3.0`/`AGPL-3.0` crates and build `srx-editor` (`ropey`) and `srx-collab` (`iroh` + `Loro`) strictly under `MIT`.
* **WT:** Replace fragile shell allowlists with `srx-sandbox` kernel isolation, typed `argv` execution, symlink-safe tar unpacking, and fail-closed `.git/config` trust gates.

---

## Competitive Positioning and TCO

| Dimension | Zed (`zed-industries/zed`) | Direct Category Rivals (`Cursor`, `RSCode`, `VS Code`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free OSS editor; hosted AI/collab tiers (`Undisclosed`) | RSCode/VS Code free OSS; Cursor commercial (`Undisclosed`) | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `176 MiB` footprint / `228 MiB` RSS (90 s M1 Max) | RSCode `234 MiB` / `353 MiB`; VS Code `741 MiB` / `1,674 MiB` | `<50 MB` `srxd` + `<=250 MiB` `srx-ui` target |
| **Offline / Air-Gap** | Local editor works offline; hosted AI/collab cloud-bound | RSCode offline (no AI); Cursor cloud-coupled | `AirgapLocal` default + `iroh` P2P collab |
| **Extensibility** | WASM extensions, `MCP`, `ACP v2` agents, `agent.profiles` | VS Code extensions / Open VSX | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | Split: `gpui` `Apache-2.0`; editor `GPL-3.0`; collab `AGPL-3.0` | RSCode `Apache-2.0`; Cursor proprietary | `MIT` core + `Cedar` + `srx-audit.db` |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Latency-Sensitive Rust Dev** | Edit code at `120 fps` with `DAP`, `LSP`, and `ACP` agents in one native app. | No SSH TUI; shell-allowlist bypasses; smaller extension catalog. | `settings.json`, `keymap.json`, Vim mode, and `agent.profiles` habits. | `gpui` speed + `srx-tui` SSH parity + `Cedar` kernel confinement. |
| **Permissive-License Builder** | Embed fast Rust UI without `GPL-3.0`/`AGPL-3.0` obligations. | Must strip `crates/rope`, `sum_tree`, and `crates/collab` completely. | Upstream `gpui` API drift and Taffy styling conventions. | `MIT` `srx-kit` + `StranglerSeam` over standalone `Apache-2.0` `gpui`. |
| **Remote / Multiplayer Team** | Share live buffers and run `ACP` agents across SSH/WSL workspaces. | `CVE-2026-44461` (`exec env`) and Zed Industries Terms for hosted collab. | Team multiplayer channels and Zed Cloud account setup. | Self-hosted `iroh` + `Loro` CRDT collab with typed `argv` SSH execution. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Spoofed `SSH`/`WSL` remote env injection (`CVE-2026-44461`). | Patched env-key validation in remote command builder. | Ambient user trust over remote endpoints. |
| **Tampering** | Extension tar symlink writes arbitrary host files (`CVE-2026-27976`). | Patched `async_tar::Archive::unpack` symlink handling. | Local buffer/agent tools run with host user privileges. |
| **Repudiation** | Auto-allowed agent tool executes commands without signed receipt. | `agent.tool_permissions.default = "confirm"` replaces global allow. | No hash-chained local audit ledger (`srx-audit.db`). |
| **Information Disclosure** | Crafted `.git/config` runs commands or reads secrets in untrusted folder (`CVE-2026-44465`). | Security patches and folder trust hardening. | Hosted AI/collab traffic bound to Zed cloud services. |
| **Denial of Service** | Heavy extension/LSP load or large buffer contends with main thread. | Multithreaded core with explicit `cx.notify()` invalidation. | No host-wide Resource Lease Broker for VRAM/RSS eviction. |
| **Elevation of Privilege** | Bash `$((...))`, `${var@P}`, or `PAGER=...` bypasses terminal allowlist. | Granular rule-based `agent.tool_permissions`. | Regex/prefix allowlists cannot defeat POSIX shell expansion. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Untrusted `.git/config` RCE** | Critical | Low | Host user code execution | Security advisory / trust gate | Patch past `CVE-2026-44465`; inspect `.git/config` before open. |
| **Extension tar symlink escape** | Critical | Low | Arbitrary host file overwrite | Advisory / unpack error | Patch past `CVE-2026-27976`; remove compromised extension. |
| **Shell allowlist expansion bypass** | High | Medium | Unintended command execution | Manual diff/command review | Disable auto-allow; run inside OS sandbox manually. |
| **Standalone `gpui` API break** | Medium | Medium | Downstream UI crates | Cargo compile failure | Pin version behind `StranglerSeam` trait adapter. |
| **Headless SSH workflow gap** | Low | High | Remote terminal-only users | Feature absence | Use external TUI (`Neovim`/`srx-tui`) over SSH. |
| **Hosted collab service outage** | Medium | Low | Live multiplayer channels | Network disconnect banner | Continue editing locally offline. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Latency-sensitive systems developers, Rust builders, and multiplayer teams seek `120 fps` native editing with integrated `ACP` agents. Individual developers adopt the free editor; teams buy hosted AI and collaboration tiers. |
| **Positioning & Messaging** | Zed positions as a high-performance Rust GPU editor (`176 MiB` footprint vs. VS Code `741 MiB` on M1 Max) with native `Zeta2` edit prediction and multiplayer channels. Messaging separates the permissive `Apache-2.0` `gpui` framework from the copyleft editor. |
| **Distribution & Acquisition Channels** | Primary channels are GitHub (`zed-industries/zed`, `97,340` stars, `v1.33.0`; `zed-industries/gpui`), `zed.dev`, weekly releases, and `crates.io` packages (`gpui`, `gpui_platform`). Native `ACP` hosting pulls users from `claude-agent-acp`, `gemini-cli`, and `agy acp`. |
| **Pricing, Packaging & Monetization** | The desktop editor is free open source under a split license (`gpui` `Apache-2.0`, editor/`rope`/`sum_tree` `GPL-3.0-or-later`, `crates/collab` `AGPL-3.0-or-later`). Hosted AI and collaboration pricing is `Undisclosed` in this dossier. |
| **Sales Motion & Adoption Loop** | Bottom-up adoption starts with the `zed` CLI (`0.61 s` window open on M1 Max) and `keymap.json` Vim mode. Users expand into `AgentPanel`, `DAP` debugging, WASM extensions, and Zed Cloud multiplayer channels. |
| **Ecosystem, Partnerships & Moats** | Moats are single-process `gpui` (`Metal`, `DX11`, `Vulkan`, `WebGPU`/`wasm32`), `97,340` stars, `Zeta2` open-weight prediction, and independent `crates.io` `gpui` adoption. `ACP` host support bridges rival agent CLIs without vendor lock-in. |
| **Retention, Expansion & Risks** | Native speed, `agent.profiles`, and multiplayer habits drive strong retention. Risks include `GPL-3.0`/`AGPL-3.0` adoption blockers for permissive forks, zero headless SSH TUI, narrower extensions than Open VSX, and 2026 CVEs (`CVE-2026-27976`, `CVE-2026-44465`, `CVE-2026-44461`). |

### Sharbh Counter-GTM Playbook

* **Upstream trust and attribution:** Wrap standalone `zed-industries/gpui` (`Apache-2.0`) as a `Foundation` crate behind `StranglerSeam` (`ADR-0001`, `ADR-0002`, `FF-014`). Quarantine all `GPL-3.0` editor and `AGPL-3.0` collab crates completely.
* **Fallback hedge and supply-chain governance:** Pin `gpui` behind trait adapters to absorb API drift and pair with `Ratatui` (`srx-tui`) for SSH. Enforce symlink-safe extraction and `.git/config` trust gates in `srx-sandbox`.
* **Boundary messaging:** Wrap `gpui` instead of forking prematurely to keep `120 fps` upstream GPU fixes. Build `srx-editor` (`ropey`, `tree-sitter`) and `srx-collab` (`iroh`, `Loro`) cleanly under `MIT`.

---

## How Sharbh Surpasses or Uses This

### What Makes Zed Effective Today

* Proves a single-process Rust GPU editor hits `120 fps` (`176 MiB` footprint vs. VS Code `741 MiB`) with zero Electron overhead.
* Ships standalone `Apache-2.0` `gpui` (`zed-industries/gpui`) with native Metal, Vulkan, DX11, and WebGPU/`wasm32` backends.

### How Sharbh Outperforms or Uses It

* **`Foundation` UI framework (`srx-ui`):** Uses standalone `Apache-2.0` `gpui` behind Sharbh's `StranglerSeam` (`ADR-0001`, `ADR-0002`, `FF-014`), paired with `Ratatui` (`srx-tui`) for SSH/headless Parity.
* **Clean-room `MIT` core and `v0.1.0` full parity (zero GPL/AGPL crates):** Sharbh `v0.1.0` (`36` crates, Checkpoint `0H`, `FF-155`–`FF-166`) targets complete clean-room `MIT` feature parity with Zed Editor, including `srx-debug`, `srx-collab`, `srx-remote`, `srx-wasm`, and `srx-wit`. It builds `srx-editor` on permissive `ropey` + `tree-sitter` with `BufferRev` CAS, and builds `srx-collab` on `iroh` + MLS + `Loro` CRDTs with zero Zed Cloud lock-in.
* **Eliminates shell-allowlist & tar-symlink CVEs:** Replaces shell allowlists with OS `srx-sandbox` confinement, typed `argv` execution, symlink-safe extraction, and fail-closed repo `.git/config` trust gates (blocking `CVE-2026-27976`, `CVE-2026-44465`, and `CVE-2026-44461`).

### Structural Weaknesses Sharbh Refuses to Inherit

* `GPL-3.0` / `AGPL-3.0` copyleft crates inside core editor buffers or collaboration servers.
* Shell-string command allowlists vulnerable to Bash expansion bypasses.
* GPU-only desktop lock-in lacking a native SSH `Ratatui` TUI.

---

## Primary Sources

* [Zed GitHub Repository](https://github.com/zed-industries/zed)
* [Standalone GPUI Repository (`Apache-2.0`)](https://github.com/zed-industries/gpui)
* [Zed Official Blog — GPUI & Architecture](https://zed.dev/blog)
* [NVD — Zed 2026 CVEs (`CVE-2026-27976` / `44461` / `44465`)](https://nvd.nist.gov)

---

## Cross-References

* [Cursor Dossier](../cursor/README.md)
* [RSCode Dossier](../rscode/README.md)
* [ACP Dossier](../acp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 3)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
