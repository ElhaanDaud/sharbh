# LSP 3.18 and DAP (Language Server & Debug Adapter Protocols)

* **Category:** Section 16A. Collaboration, Native VCS/Git 3.0, Indexing & Open Protocols
* **Source / Distribution:** [LSP 3.18 Specification](https://microsoft.github.io/language-server-protocol/) | [DAP Specification](https://microsoft.github.io/debug-adapter-protocol/) | [microsoft/language-server-protocol](https://github.com/microsoft/language-server-protocol)
* **Access & License:** Open specifications, **MIT** / **CC-BY-4.0** docs *(protocol specs only; individual language servers carry their own licenses)*
* **Language / Stack:** JSON-RPC 2.0 over `stdio` / sockets (`Content-Length` framed); capability-negotiated client/server contracts
* **Sharbh Verdict:** **Foundation**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/language-server-protocol` | SPDX `CC-BY-4.0` | release `release/3.15.0` | stars `13,121` | pushed `2026-12-16` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Headless agents invoke LSP diagnostics and DAP stepping over `stdio` JSON-RPC 2.0. |
| **TUI** | Full | Powers Neovim, Helix, Emacs, and Sharbh `srx-tui` code intelligence and debugging. |
| **Desktop GUI** | Full | Standard backbone across VS Code, Zed, RSCode, and Sharbh `srx-ui`. |
| **IDE** | Full | Universal decoupling between editor buffers and language/runtime analyzers. |
| **Web** | Partial | Bridged over WebSockets for browser IDEs and remote workspaces. |
| **Mobile** | Indirect | Accessed via remote host daemons (`srxd`). |
| **Tablet** | Indirect | Same remote host path. |
| **TV** | None | Protocol layer only. |

### Hidden Flags, Environment Variables, and Wrappers

* **LSP `3.18` headline capabilities:** Formalizes `inlineCompletionProvider` (ghost text / AI edits), dynamic text document content, folding range refreshes, multi-range formatting, and snippets inside workspace edits.
* **Capability negotiation (`initialize`):** Both sides advertise exact `ClientCapabilities` and `ServerCapabilities` during handshake; unsupported requests degrade cleanly.
* **Headless agent DAP usage:** Autonomous coding agents increasingly drive DAP (`scopes`, `variables`, conditional breakpoints, `restartFrame`) headlessly to verify runtime behavior beyond static compiler checks.

---

## Core Concepts and Technical Mechanisms

* **LSP static intelligence (`3.18`):** Decouples editors from compilers via JSON-RPC 2.0 (`textDocument/didChange`, `definition`, `references`, `diagnostic`, `codeAction`, `inlineCompletion`). Supports UTF-8/UTF-16/UTF-32 position encodings negotiated at startup.
* **DAP runtime debugging:** Decouples debug UIs from debuggers (`launch`, `attach`, `setBreakpoints`, `stackTrace`, `scopes`, `variables`, `evaluate`) so one client controls `lldb-dap`, `codelldb`, `delve`, `debugpy`, and `js-debug`.
* **Document version tracking:** Monotonic document `version` counters keep asynchronous language-server diagnostics synchronized with fast local buffer edits.
* **Push + pull diagnostics:** Supports both server-pushed `publishDiagnostics` and client-pulled `textDocument/diagnostic` to avoid stale diagnostic storms.
* **Synergy with AI agents:** Static LSP checks catch type/borrow errors immediately after edits; headless DAP sessions inspect live runtime stack state to test competing root-cause hypotheses.

```mermaid
flowchart LR
    Ed["srx-editor / srx-agent"] --> Lsp["LSP 3.18 Client (stdio JSON-RPC)"]
    Ed --> Dap["DAP Client (stdio JSON-RPC)"]
    Lsp --> Ls["rust-analyzer / tsserver / pyright / harper-ls"]
    Dap --> Da["lldb-dap / delve / debugpy"]
    Ls --> Diag["Diagnostics / Inline Completions / Edits"]
    Da --> State["Breakpoints / Stacks / Runtime Scopes"]
```

---

## Release Notes and Feature Evolution

* **`LSP 3.18` / `DAP` (verified `2026-12-20`):** Standardizes `inlineCompletionProvider`, dynamic text-document content, multi-range formatting, folding-range refreshes, and snippet workspace edits.
* **Capability-negotiated handshake:** Exchanges `ClientCapabilities` and `ServerCapabilities` during `initialize` so clients degrade cleanly on older servers.
* **Push + pull diagnostics:** Pairs server-pushed `publishDiagnostics` with client-pulled `textDocument/diagnostic` to curb stale diagnostic storms.
* **Headless agent DAP adoption:** Coding agents drive `scopes`, `variables`, conditional breakpoints, and `restartFrame` over `stdio` JSON-RPC 2.0.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `positionEncoding: "utf-8"` | `initialize` | Avoids UTF-16 surrogate conversion overhead | Typed `ByteOffset`/`CharOffset`/`Utf16UnitOffset` |
| `textDocument/diagnostic` | Pull mode | Requests fresh diagnostics on demand | Gated by monotonic `BufferRev` counter |
| `inlineCompletionProvider` | `LSP 3.18` | Serves ghost-text and AI edit predictions | Wired into `srx-editor` micro-loop |
| `DAP` `launch` / `attach` / `scopes` | Debug RPC | Drives `lldb-dap`, `codelldb`, `delve`, `debugpy` | Exposed to `srx-agent` via `srx-debug` (`W-08`) |
| Server lease cap & idle hibernate | Worktree policy | Limits concurrent `rust-analyzer`/`tsserver` RAM | Managed by `ResourceLeaseBroker` |

---

## Developer Workflow Analysis

1. **Instant edit-time diagnostics:** `srx-editor` syncs monotonic `BufferRev` versions with `LSP 3.18` servers for borrow, type, and prose (`harper-ls`) checks.
2. **Parallel worktree throttling:** Across 10 worktrees, `ResourceLeaseBroker` hibernates idle language servers so laptop RAM stays bounded.
3. **Headless bug verification:** When tests fail, `srx-agent` attaches `DAP` probes (`scopes`, `variables`, breakpoints) inside `srx-sandbox` to test hypotheses.
4. **Trust-gated server spawn:** Repo configs requesting custom `serverPath` binaries block until user trust approval and sandbox wrapping succeed.

---

## Empirical Metrics and Benchmarks

* **Adoption:** Universal IDE standard across VS Code, Zed, Helix, Neovim, JetBrains (partial/ACP), and Emacs.
* **Position-encoding cost:** Negotiating `positionEncoding: "utf-8"` avoids repeated `UTF-16` surrogate-pair conversion overhead on large Rust `ropey` buffers.
* **Sharbh RPC latency:** Exact `srx-index` LSP/DAP multiplexing latency and per-worktree RSS remain `Unmeasured` until Checkpoint `0B`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** LSP servers and DAP adapters execute repository build scripts, proc-macros, and target binaries with caller privileges. Never launch untrusted repo language servers outside `srx-sandbox`.
* **CVEs and advisories:** Protocol specs carry zero standalone CVEs; real exploits target malicious repo configs (for example `.vscode/settings.json` pointing `serverPath` at attacker binaries) or unconfined proc-macros/debuggers.
* **Heavy per-worktree RAM (pain point):** Spawning separate `rust-analyzer` or `tsserver` instances across 10 parallel Git worktrees exhausts laptop RAM quickly unless managed by a `ResourceLeaseBroker`.
* **UTF-16 offset mismatch (pain point):** Legacy servers assuming UTF-16 code units cause off-by-one/panic bugs when editors pass raw Rust UTF-8 byte offsets.
* **Missing LSP in OpenCode `v2.6.4` (pain point):** Many lightweight CLI agents omit real LSP runtimes entirely, forcing blind grep/edit retry loops.

---

## Architectural Trade-offs and Limitations

* **Memory-heavy per-worktree servers:** Needs lazy spawn, idle hibernation, and shared lease caps for parallel multi-agent worktrees.
* **Asynchronous drift:** Background diagnostics lag rapid keystrokes unless gated by monotonic `BufferRev` / document version checks.
* **Untrusted build execution:** Proc-macros and debug launches require full `srx-sandbox` confinement.
* **JSON-RPC framing verbosity:** Fine for external peer boundaries (`stdio`), unsuitable as Sharbh's high-frequency internal daemon-to-UI bus (`srx-proto` uses binary `postcard`).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Universal `MIT` / `CC-BY-4.0` specs across IDEs; `LSP 3.18` adds `inlineCompletionProvider` and UTF-8 negotiation; `DAP` unifies `lldb-dap`, `delve`, `debugpy`, and `js-debug`. |
| **Weaknesses** | Heavy per-worktree RAM across parallel agents; legacy UTF-16 offset assumptions cause panics; untrusted servers execute repo build scripts and proc-macros. |
| **Opportunities** | Sets Sharbh apart from CLI agents like OpenCode `v2.6.4` (no real LSP runtime) by pairing native LSP and headless agent DAP. |
| **Threats** | Malicious repo configs redirecting `serverPath` to attacker binaries; diagnostic storms lagging keystrokes; JSON-RPC verbosity if misused internally. |

### Strategic Takeaways

* **SO:** Ship first-class `LSP 3.18` and `DAP` (`srx-index`, `srx-debug`, `ADR-0002`, `ADR-0004`, `FF-014`) behind `ResourceLeaseBroker` caps.
* **WO:** Keep JSON-RPC 2.0 strictly on external `stdio` edges while internal `srx-proto` IPC uses compact binary `postcard`.
* **ST:** Spawn every repo language server and debug adapter inside `srx-sandbox` and block untrusted `serverPath` overrides.
* **WT:** Enforce `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` newtypes across `srx-editor` to stop off-by-one panics.

---

## Competitive Positioning and TCO

| Dimension | `LSP 3.18` / `DAP` | Alternatives (No-LSP CLI agents, bespoke IDE plugins) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free open specs (`MIT` / `CC-BY-4.0`) | Bespoke plugins cost high upkeep; no-LSP wastes tokens | Zero fee; reuses ecosystem servers |
| **Idle Footprint** | Heavy if 1 server spawns per worktree | CLI-only tiny RAM, blind edits | Lazy spawn + idle hibernation |
| **Offline / Air-Gap** | `100%` local `stdio` JSON-RPC 2.0 | Same if servers installed locally | `AirgapLocal` default |
| **Extensibility** | Covers compilers, `harper-ls`, debuggers | Closed vendor plugin ecosystems | Native `LSP 3.18` + headless `DAP` |
| **Governance / License** | Open specs (`MIT` / `CC-BY-4.0`) | Per-server licenses vary | `MIT` core + sandboxed servers |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Polyglot Developer** | Keep identical diagnostics across editors | Fragmented plugins and missing CLI LSPs | Low; standard `LSP 3.18` / `DAP` | Native `srx-editor` + `srx-tui` parity |
| **Autonomous Agent Operator** | Confirm root causes with live runtime state | Blind `grep` edits miss runtime bugs | Low; standard `DAP` JSON-RPC | Headless agent `DAP` probes (`W-08`) |
| **Laptop Swarm User** | Run 5–10 worktrees without OOM | One `rust-analyzer` per worktree fills RAM | Low via automatic hibernation | `ResourceLeaseBroker` RAM caps |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Repo `.vscode/settings.json` hijacks `serverPath` | Trust gate + allowlisted server resolution | User approves malicious repo |
| **Tampering** | Server sends invalid edit ranges corrupting UTF-8 | `BufferRev` check + typed offset newtypes | Logic bug in server quick fix |
| **Repudiation** | Unrecorded agent debug evals mutate target state | Audit `DAP` tool calls in `srx-audit.db` | Interactive user session bypass |
| **Information Disclosure** | Language server reads env secrets via proc-macro | Strip secrets inside `srx-sandbox` | Repo files readable by compiler |
| **Denial of Service** | 10 parallel LSPs or diagnostic storms stall host | `ResourceLeaseBroker` + pull diagnostics | Slow first cold index |
| **Elevation of Privilege** | Malicious proc-macro or debugger binary RCE | Confine server/adapter in `srx-sandbox` | OS sandbox escape zero-day |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Parallel LSPs exhaust laptop RAM** | High | High | Host responsiveness | `ResourceLeaseBroker` ceiling | Hibernate oldest idle worktree server |
| **UTF-16 vs. UTF-8 range panic** | High | Medium | Corrupted edit apply | Typed offset newtypes + tests | Reject out-of-bounds edit cleanly |
| **Stale diagnostic overwrites buffer** | Low | High | Wrong inline squiggles | Monotonic `BufferRev` check | Drop stale response; re-pull |
| **Untrusted repo `serverPath` RCE** | Critical | Low | Host user account | Pre-trust gate + `srx-sandbox` | Refuse launch until approved |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ADE builders, polyglot IDE maintainers, and headless coding-agent teams needing universal compiler diagnostics and live runtime debugging without bespoke language plugins. |
| **Positioning & Messaging** | Microsoft's `LSP 3.18` (`13,121` stars on `microsoft/language-server-protocol`) and `DAP` establish the `M x N` JSON-RPC 2.0 decoupling standard, adding `inlineCompletionProvider` and UTF-8 negotiation. |
| **Distribution & Acquisition Channels** | Adopts organically via open GitHub specifications, official JSON schemas, and ubiquitous compiler/debugger support (`rust-analyzer`, `harper-ls`, `lldb-dap`, `codelldb`, `delve`, `debugpy`). |
| **Pricing, Packaging & Monetization** | Open specifications ship at `$0` under `MIT` / `CC-BY-4.0` docs; individual language servers carry their own licenses and commercial support terms (`Undisclosed` aggregate ecosystem spend). |
| **Sales Motion & Adoption Loop** | Client negotiates `ClientCapabilities` and `positionEncoding: "utf-8"` over `stdio`, streams `publishDiagnostics` or `textDocument/diagnostic`, and attaches `DAP` probes (`scopes`, `variables`, `evaluate`). |
| **Ecosystem, Partnerships & Moats** | Universal cross-editor adoption across VS Code, Zed, Helix, Neovim, and Emacs creates an insurmountable specification network effect against proprietary editor APIs. |
| **Retention, Expansion & Risks** | Parallel worktrees exhaust laptop RAM (`10` `rust-analyzer` instances), UTF-16 assumptions trigger Rust buffer panics, and untrusted `serverPath` or proc-macros expose RCE (`Undisclosed` failure rate). |

### Sharbh Counter-GTM Playbook

* Adopt open `LSP 3.18` and `DAP` specifications with attribution natively inside `srx-index` and `srx-debug` (`W-08`, `ADR-0002`, `ADR-0004`, `FF-014`), overtaking no-LSP CLI agents such as OpenCode `v2.6.4`.
* Keep JSON-RPC 2.0 on external `stdio` edges while `srx-proto` uses binary `postcard`. Throttle parallel servers via `ResourceLeaseBroker`, gate `serverPath` trust, and confine servers in `srx-sandbox`.
* Explain why Sharbh wraps open standards rather than building a bespoke bus: `LSP 3.18` + `DAP` unlock compilers immediately. `BufferRev` and typed offset newtypes stop UTF-16 panics.

---

## How Sharbh Surpasses or Uses This

### What Makes LSP 3.18 and DAP Effective Today

* Universal `MIT` specs giving one ADE access to every compiler, linter (`harper-ls`), and debugger (`lldb-dap`, `delve`, `debugpy`) without writing bespoke language plugins.
* `LSP 3.18` `inlineCompletionProvider` and UTF-8 position negotiation align directly with Rust `ropey` editors and AI coding flows.

### How Sharbh Outperforms or Uses It

* **Native first-class LSP 3.18 + DAP (`srx-index` + `srx-debug`):** Unlike OpenCode `v2.6.4` (schema-only LSP stubs), Sharbh binds real LSP/DAP sessions per worktree behind `ResourceLeaseBroker` RAM limits and idle hibernation (`ADR-0002`, `ADR-0004`, `FF-014`).
* **Typed offset conversions (`srx-editor`):** Enforces explicit `ByteOffset`, `CharOffset`, and `Utf16UnitOffset` newtypes to eliminate UTF-16 panics permanently.
* **Sandboxed servers & headless agent DAP:** Confines every spawned language server and debug adapter inside `srx-sandbox` (blocking malicious repo `serverPath`/proc-macro RCE) and exposes structured DAP probes (`W-08`) to `srx-agent`. Core Sharbh code stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unbounded parallel LSP instances exhausting host RAM across worktrees.
* Launching repo-configured LSP/DAP binaries outside OS sandboxes.
* Mixing raw UTF-8 byte offsets with UTF-16 LSP column coordinates.

---

## Primary Sources

* [LSP 3.18 Official Specification](https://microsoft.github.io/language-server-protocol/)
* [LSP GitHub Repository](https://github.com/microsoft/language-server-protocol)
* [DAP Official Specification](https://microsoft.github.io/debug-adapter-protocol/)
* [DAP GitHub Repository](https://github.com/microsoft/debug-adapter-protocol)

---

## Cross-References

* [SCIP Dossier](../scip/README.md)
* [Tree-sitter Dossier](../tree-sitter/README.md)
* [Harper Dossier](../harper-core/README.md)
* [OpenCode Dossier](../opencode/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16A)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
