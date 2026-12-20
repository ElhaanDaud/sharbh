# Warp (`warpdotdev/warp`)

* **Category:** Section 1. Agentic Terminals, Multiplexers & Persistent Session Daemons
* **Source / Distribution:** [warpdotdev/warp](https://github.com/warpdotdev/warp) | [warp.dev](https://www.warp.dev)
* **Access & License:** Split (Apr 2026): `warpui` / `warpui_core` **MIT**; rest of client **AGPL-3.0**; backend (`Oz`, Warp AI, Warp Drive) **Proprietary**
* **Language / Stack:** **Rust** (`warpui`, `wgpu`, `Pathfinder`, `Tokio`, `SQLite` + `Diesel`)
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `warpdotdev/warp` | SPDX `AGPL-3.0` | release `v0.2026.06.03.09.49.stable_00` | stars `66,366` | pushed `2026-12-19` | verified `2026-12-20` (`github-api`)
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

```mermaid
flowchart LR
    Shell["PTY / Shell / SSH"] --> Tokio["Tokio Async Core"]
    Tokio --> Tree["SumTree Height Index (BlockHeightItem)"]
    Tokio --> Db["SQLite + Diesel (History / State)"]
    Tree --> Gpu["warpui (MIT) + wgpu + Pathfinder"]
    Agent["Agent Mode / MCP / Oz (WARP_API_KEY)"] --> Tokio
```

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
* **Shell-string construction hazard:** Five 2026 CVEs demonstrate the systemic risk of interpolating branch names, URLs, paths, or grep patterns into shell strings instead of using `execve` argv arrays.
* **No crash-surviving daemon or full IDE:** Omits a persistent multiplexer daemon outliving UI crashes, native `ropey` code editor, local CoW worktrees, and blind `srx-oracle` verification.
* **Account-gated cloud sync:** Lacks zero-SaaS `iroh` P2P cross-device sync.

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
* [ADE Landscape Matrix](../landscape.md) (Section 1)
* [Sharbh Modular Rust ADE Concept Brief](../sharbh.md)
* [Design Directory Index](../INDEX.md)
