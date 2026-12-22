# lean-ctx

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [yvgude/lean-ctx](https://github.com/yvgude/lean-ctx)
* **Access & License:** Open-source, **Apache-2.0**
* **Language / Stack:** **Rust** context gateway, **tree-sitter** AST engine (up to `27` languages), **MCP** tool suite (`ctx_*`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **`lean-ctx`** (`yvgude/lean-ctx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `yvgude/lean-ctx` | SPDX `Apache-2.0` | release `v3.12.25` | stars `3,996` | pushed `2026-12-19` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `lean-ctx session`, `lean-ctx gain`, `lean-ctx cockpit`, and shell hooks. |
| **TUI** | Partial | `lean-ctx cockpit` renders local token savings and context activity summaries. |
| **Desktop GUI** | None | No native desktop workspace ships upstream. |
| **IDE** | None | Connects through `MCP` tools (`ctx_*`) instead of a native code editor. |
| **Web** | None | No standalone browser workspace exists. |
| **Mobile** | None | No iOS or Android companion app exists. |
| **Tablet** | None | No tablet dashboard exists. |
| **TV** | None | No 10-foot wallboard display exists. |

### Hidden Flags, Environment Variables, and Wrappers

* **Locked Cargo install:** Distributed through `cargo install lean-ctx --locked` for reproducible dependency resolution.
* **Shell command filtering:** Filters `80–95` common CLI commands to trim boilerplate output before model insertion.
* **PathJail guard:** Restricts file-reading MCP calls inside configured root paths to stop traversal leaks.
* **Evidence receipts:** Records compression runs, fetched sources, and token savings inside a local session ledger.

---

## Core Concepts & Technical Mechanisms

`lean-ctx` (`yvgude/lean-ctx`) is an `Apache-2.0` Rust context gateway (`3,994` stars) that compresses file reads, shell output, and web fetches before they enter LLM context windows. It exposes `tree-sitter` AST extraction, `PathJail` guards, and `ctx_*` MCP tools.

* **Pre-prompt context gateway:** Intercepts file reads, command outputs, and web fetches before tokens reach the model provider.
* **AST signature extraction:** Uses `tree-sitter` across up to `27` languages to keep type signatures and omit verbose bodies.
* **Shell output filtering:** Compresses output from `80–95` noisy developer commands before returning results to agents.
* **Shannon entropy compression:** Removes repetitive log lines and low-information text blocks automatically.
* **Context budgets:** Applies explicit byte and token limits per response so large files cannot blow out context windows.
* **MD5 session file cache:** Keys cached reads by MD5 digest to skip re-sending unchanged files in one session.
* **PathJail boundary:** Confines tool reads to permitted workspace roots to block arbitrary host file reads.
* **Content and SSRF filters:** Screens web fetch responses for unsafe targets and unwanted payload noise before model injection.
* **Evidence ledger:** Logs receipts capturing what content entered context, which transform ran, and how many tokens were saved.
* **Opt-in bypass gap:** External agents can still invoke raw shell reads instead of `ctx_*` tools, bypassing accounting and guards.

```mermaid
flowchart LR
    Agent["Coding Agent"] --> MCP["ctx_* MCP Server (PathJail + Budgets)"]
    MCP --> AST["tree-sitter AST (up to 27 langs)"]
    MCP --> Shell["Shell Filter (80-95 commands) + Entropy"]
    MCP --> Cache["MD5 Session Cache + Content/SSRF Filters"]
    AST --> Ledger["Evidence Ledger (Receipts)"]
    Shell --> Ledger
    Cache --> Ledger
    Sharbh["Sharbh srx-ctx (BLAKE3 + Zero-Bypass srxd)"] -.supersedes.-> MCP
```

---

## Release Notes and Feature Evolution

* **`v3.12.25` (verified `2026-12-20`, `3,994` stars):** Mature `Apache-2.0` Rust release offering `tree-sitter` compression, shell filters, `PathJail`, budgets, and `lean-ctx cockpit`.
* **Active cadence:** Updated `2026-12-19` with rapid patch releases across the `v3.12.x` line.
* **Packaging:** Installable via `cargo install lean-ctx --locked` alongside MCP configuration snippets.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Command | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `cargo install lean-ctx --locked` | Install | Builds pure-Rust CLI and MCP binary | Integrated natively inside `srxd` |
| `lean-ctx session` | CLI | Tracks active session context history | `srx-ctx` bound to `ChangeId` snapshots |
| `lean-ctx gain` | CLI | Reports token savings summary | `srx-llm` live token savings ledger |
| `lean-ctx cockpit` | TUI | Displays savings and activity overview | Unified panel inside `srx-tui` and `srx-ui` |
| `ctx_*` tools | MCP | Exposes filtered read/search/fetch tools | Native zero-bypass `srx-ctx` tool routing |
| `PathJail` | Policy | Scopes reads to configured roots | `srx-policy` `Cedar` path rules |

---

## Developer Workflow Analysis

1. **Binary install:** A developer installs `lean-ctx` with `cargo install lean-ctx --locked` and wires `ctx_*` into an agent MCP config.
2. **Filtered agent loop:** The agent calls `ctx_*` tools, receiving `tree-sitter` signatures, filtered shell logs, and budgeted slices.
3. **Savings review:** The developer opens `lean-ctx gain` or `lean-ctx cockpit` to audit token savings and session receipts.
4. **Sharbh upgrade:** `srx-ctx` runs inside `srxd` with BLAKE3 hashing, zero raw-shell bypasses, and automatic lossless expansion when proofs fail.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `3,994` GitHub stars on `yvgude/lean-ctx`, release `v3.12.25`, pushed `2026-12-19`, SPDX `Apache-2.0`.
* **Language and command coverage:** Up to `27` `tree-sitter` languages and `80–95` filtered shell commands.
* **Task-accuracy delta after compression:** Independent end-to-end pass-rate impact after lossy AST/entropy cuts remains `Unmeasured`.
* **Gateway CPU and RSS:** Steady-state latency per compressed read remains `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Defense-in-depth guards:** `PathJail`, SSRF checks, and content filters reduce accidental data leaks inside web fetch and read tools.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `yvgude/lean-ctx` `v3.12.25` as of `2026-12-20`.
* **MD5 collision weakness (pain point):** MD5 keys suffice for rough cache hits, not cryptographic provenance or tamper-proof audit logs.
* **Lossy truncation risk (pain point):** Aggressive AST or entropy cuts can drop subtle invariants, comments, or error lines needed to fix bugs.
* **Opt-in bypass friction (pain point):** External agents calling raw `cat` or shell redirects skip `ctx_*` filters and leave gaps in receipts.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Fast `Apache-2.0` Rust binary (`3,994` stars, `v3.12.25`); `tree-sitter` compression across up to `27` languages; `80–95` shell filters; `PathJail`, SSRF checks, and explicit evidence receipts. |
| **Weaknesses** | MD5 cache keys lack cryptographic strength; opt-in sidecar MCP path can be bypassed; lossy cuts risk dropping critical invariants; lacks Desktop/IDE/Web/Mobile/TV surfaces. |
| **Opportunities** | Combining BLAKE3 content-addressed slices with proof-triggered lossless expansion directly inside `srxd` with zero bypass paths. |
| **Threats** | Native context-management layers built directly into agent ADEs making standalone opt-in MCP proxies redundant. |

### Strategic Takeaways

* **SO:** Ship `srx-ctx` directly inside `srxd` with `tree-sitter` signature views, shell filters, and BLAKE3 provenance receipts.
* **WO:** Add automatic lossless expansion whenever `srx-oracle` tests or compiler checks fail after a compressed read.
* **ST:** Close raw-shell bypass gaps by applying `srx-ctx` inside the PTY and tool-routing boundary itself.
* **WT:** Never store MD5 digests inside security audit or evidence provenance ledgers.

---

## Competitive Positioning and TCO

| Dimension | `lean-ctx` (`v3.12.25`) | `RTK` (CLI Filter) | `srx-ctx` (Native) | Sharbh Target |
| :--- | :--- | :--- | :--- | :--- |
| **License / Cost** | `Apache-2.0` (`$0`) | Open-source (`$0`) | `MIT` core (`$0`) | Zero sidecar install |
| **Hashing / Receipts** | MD5 cache + ledger | Command stats | BLAKE3 + `ChangeId` | Cryptographic provenance |
| **Bypass Resistance** | Opt-in `ctx_*` MCP | Shell hook | Mandatory `srxd` route | Zero bypass paths |
| **Lossy Recovery** | Manual re-read | Re-run raw cmd | Proof-triggered expand | Lossless on failure |
| **Surfaces** | CLI + partial TUI | CLI only | All six surfaces | Unified receipt view |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Token-Conscious Engineer** | Cut redundant file and test noise from agent prompts. | Agents bypass `ctx_*` tools via raw shell commands. | Low; standalone CLI binary. | Zero-bypass `srx-ctx` inside `srxd`. |
| **Security Reviewer** | Audit exactly what code or web text reached an LLM. | MD5 receipts lack cryptographic binding to commits. | Low; ledger format maps cleanly. | BLAKE3 receipts linked to `ChangeId`. |
| **Polyglot Maintainer** | Keep signatures across mixed-language repos compact. | Lossy truncation drops invariants without warning. | Low; `tree-sitter` grammar parity. | Automatic expansion on test failure. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Agent supplies forged cached response ID. | Local session cache scope. | Bind cache entries to BLAKE3 hashes and `srxd` IPC. |
| **Tampering** | MD5 collision swaps stale file text into prompt. | Low accidental collision rate. | Replace MD5 with BLAKE3 cryptographic hashing. |
| **Repudiation** | Disputed source of injected prompt text. | Evidence ledger records receipts. | Sign receipts inside `srx-audit.db` hash chain. |
| **Information Disclosure** | Path traversal or SSRF reads host/internal secrets. | `PathJail` and SSRF checks. | Enforce `Cedar` rules at OS sandbox boundary. |
| **Denial of Service** | Massive binary/log stalls `tree-sitter` or entropy pass. | Context byte/token budgets. | Add bounded parse timeouts and worker memory caps. |
| **Elevation of Privilege** | Web content triggers prompt injection via `ctx_*`. | Content filtering guards. | Tag web output as `TrustRank::UntrustedExternal`. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **AST cut drops critical safety invariant** | High | Medium | Agent writes subtle bug | `srx-oracle` test failure | Auto-expand full original span on retry. |
| **Agent calls raw shell bypassing `ctx_*`** | Medium | High | Uncompressed tokens + receipt gap | PTY command trace | Route tool and shell outputs through `srx-ctx`. |
| **MD5 cache collision serves wrong slice** | Medium | Low | Stale code fed to model | Hash check | Replace MD5 with BLAKE3 digests everywhere. |
| **New CLI format breaks shell filter rule** | Low | Medium | Verbose output leaks into context | Budget alert | Fall back to safe tail/head truncation + raw link. |
| **Untrusted web page slips past content filter** | High | Low | Prompt injection into agent turn | Taint tag alert | Isolate web text with `Cedar` taint rules. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Token-conscious coding-agent users and polyglot maintainers who pay per API token and want smaller file, shell, and web-fetch payloads. |
| **Positioning & Messaging** | Markets instant context compression via `tree-sitter` signatures (up to `27` languages), `80-95` shell output filters, Shannon entropy cuts, `PathJail`, and `lean-ctx gain` receipts. |
| **Distribution & Acquisition Channels** | Acquires developers through `3,996` GitHub stars on `yvgude/lean-ctx` (`v3.12.25`), `cargo install lean-ctx --locked`, and drop-in `ctx_*` MCP configuration snippets. |
| **Pricing, Packaging & Monetization** | Free open-source `Apache-2.0` Rust binary; commercial tiers, hosted services, or paid support are `Undisclosed` (none documented). |
| **Sales Motion & Adoption Loop** | Single Cargo install drops `ctx_*` tools into existing coding agents, then hooks developers via visible token-savings counters in `lean-ctx gain` and `lean-ctx cockpit`. |
| **Ecosystem, Partnerships & Moats** | Multi-language `tree-sitter` parser coverage (`27` languages) and `80-95` built-in CLI filters, though standalone MCP wrappers face native ADE context engines. |
| **Retention, Expansion & Risks** | Opt-in `ctx_*` tools get bypassed by raw shell reads (`cat`), MD5 cache keys fail cryptographic audit needs, and lossy cuts can hide safety invariants without auto-expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge and trigger:** Win `lean-ctx` users frustrated when agents bypass `ctx_*` MCP tools via raw shell commands. Target teams hurt by lossy truncation regressions and weak MD5 receipts.
* **Migration and proof-of-value motion:** Ship native `srx-ctx` inside `srxd` (`ADR-0001`) at the PTY boundary with BLAKE3 `ChangeId` receipts in `srx-audit.db`. Enforce `srx-policy` `Cedar` rules, `TrustRank::UntrustedExternal` tags, and lossless expansion on `srx-oracle` failure.
* **Counter-messaging:** Eliminate separate sidecar installs and bypassable MCP wrappers. Unite token compression, cryptographic provenance, and proof-triggered recovery across all six `MIT` Sharbh surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes lean-ctx Effective Today

* Shows that a fast `Apache-2.0` Rust gateway (`3,994` stars) cuts token waste before model calls.
* Combines `tree-sitter` signatures (up to `27` languages), `80–95` shell filters, `PathJail`, and context budgets.
* Ships an explicit evidence ledger so engineers audit what content reached an agent.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Zero-bypass `srx-ctx` gateway:** Embeds compression, `PathJail`-style scoping, and evidence receipts directly inside `srxd` with no opt-in bypass path (`ADR-0001`).
* **BLAKE3 provenance:** Replaces MD5 cache keys with BLAKE3 hashes tied to exact `ChangeId` snapshots inside `srx-audit.db`.
* **Proof-triggered lossless fallback:** Expands omitted lines automatically whenever compiler checks or blind `srx-oracle` tests fail.

### Structural Weaknesses Sharbh Refuses to Inherit

* Non-cryptographic MD5 digests inside cache or audit records.
* Sidecar `MCP` wrappers that external agents bypass via raw file reads.
* Unverifiable lossy truncation with no automatic failure-triggered expansion.

---

## Primary Sources

* [yvgude/lean-ctx GitHub repository](https://github.com/yvgude/lean-ctx)
* [lean-ctx Releases (`v3.12.25`)](https://github.com/yvgude/lean-ctx/releases)
* [lean-ctx on crates.io](https://crates.io/crates/lean-ctx)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
