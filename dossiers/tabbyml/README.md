# TabbyML (`TabbyML/tabby`)

* **Category:** Section 7. Agent Skills, Spec-Driven Methodologies & Planning Harnesses
* **Source / Distribution:** [TabbyML/tabby](https://github.com/TabbyML/tabby)
* **Access & License:** **Open-core (archived)** — core **`Apache-2.0`**; `ee/` directory **Proprietary Enterprise License** (GitHub SPDX `NOASSERTION`; repo archived in 2026)
* **Language / Stack:** **Rust** (`Tokio`, SQLite, `tree-sitter`, `tantivy`) + TypeScript web UI + IDE extensions
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **TabbyML** (`TabbyML/tabby`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `TabbyML/tabby` | SPDX `NOASSERTION` | release `v0.32.0` | stars `33,920` | pushed `2026-06-30` | status `ARCHIVED` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

TabbyML (`TabbyML/tabby`) was a self-hosted Rust coding assistant pairing Fill-in-the-Middle (`FIM`) inline completions with repository context indexing via `tree-sitter` and `tantivy` until its 2026 archive (`v0.32.0`).

* **Self-hosted Rust server (`tabby`):** Serves completion, chat, and repository indexing APIs over `Tokio` with Docker, CUDA, Metal, and CPU runtime builds.
* **Fill-in-the-Middle (`FIM`) pipeline:** Formats prefix/suffix AST windows into model-specific FIM prompts to predict low-latency inline ghost text.
* **`tree-sitter` + `tantivy` indexing:** Splits indexed Git repositories into syntax-aware chunks stored inside `tantivy` full-text indexes for retrieval-augmented completion.
* **SQLite metadata layer:** Tracks user accounts, synced repository state, job history, and configuration metadata alongside the search index.
* **Multi-IDE extensions:** Distributed plugins for VS Code, IntelliJ/JetBrains, Neovim, and Eclipse connecting over local/team HTTP APIs.
* **OpenAI-compatible backend adapters:** Supported serving local weights (`llama.cpp`-based runners) or proxying external OpenAI-compatible inference servers.
* **Built-in TypeScript web portal:** Exposed answer-engine chat, repository indexing logs, and admin configuration panels over HTTP.
* **Open-core `ee/` separation:** Isolated SSO, team audit logs, RBAC, and governance controls inside the proprietary `ee/` directory (`Tabby Enterprise`).
* **Scheduler & incremental sync:** Periodically cloned/pulled configured Git remotes and updated chunk indexes asynchronously.
* **2026 archival freeze:** Marked read-only after final major release `v0.32.0` (last pushed `2026-06-30`), ending upstream security and model-adapter updates.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary (archived) | `tabby serve` and `tabby scheduler` Rust daemon subcommands. |
| TUI | Not shipped | No interactive terminal UI. |
| Desktop GUI | Not shipped | No native desktop IDE app. |
| IDE | Supported (archived) | Extensions for VS Code, JetBrains, Neovim, and Eclipse. |
| Web | Supported (archived) | Built-in TypeScript web console and answer-engine chat UI. |
| Mobile | Not shipped | No mobile client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Core subcommands:** `tabby serve --model <id> --device <cpu|cuda|metal>` and `tabby scheduler` drive serving and background repo sync.
* **Storage path:** Uses `~/.tabby` (config TOML, SQLite DB, `tantivy` index segments, and downloaded model artifacts).
* **Open-core build gate:** Enterprise features under `ee/` require separate proprietary license terms excluded from `Apache-2.0` builds.

---

## Architecture

```mermaid
flowchart LR
    IDE["VS Code / JetBrains / Neovim Extensions"] --> Server["tabby serve (Rust / Tokio, Archived)"]
    Web["TypeScript Web Console"] --> Server
    Server --> FIM["FIM Prompt Builder"]
    Server --> Index["tree-sitter + tantivy Index (mmap)"]
    Server --> Meta["SQLite Metadata DB"]
    FIM --> Model["Local llama.cpp / External OpenAI API"]
    EE["ee/ Proprietary Enterprise Modules"] -. "Excluded from OSS" .-> Server
```

---

## Release Notes and Feature Evolution

* **`v0.32.0` (`pushed 2026-06-30`, `33,922` stars, `ARCHIVED`):** Final release of the `Apache-2.0` Rust FIM server (`Tokio`, `tree-sitter`, `tantivy`, SQLite), multi-IDE extensions (VS Code, JetBrains, Neovim, Eclipse), and proprietary `ee/` enterprise modules before read-only archival.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Command / Flag | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **State directory** | `~/.tabby` | Config TOML, SQLite DB, `tantivy` segments, models | `XDG_DATA_HOME` / `.srx/` |
| **Serve command** | `tabby serve --model <id> --device <cpu\|cuda\|metal>` | Runs completion, chat, and repo indexing APIs | `srx-llm` local router |
| **Sync scheduler** | `tabby scheduler` | Periodically clones/pulls Git repos and updates indexes | Incremental `srx-index` watcher |
| **Model backends** | `llama.cpp`, OpenAI-compatible HTTP | Serves local weights or proxies external endpoints | `mistral.rs` / Candle / BYOK |
| **Enterprise split** | `ee/` directory | Proprietary SSO, RBAC, and audit modules | All `MIT` inside Sharbh |

---

## Developer Workflow Analysis

1. **Start local server:** Admin runs `tabby serve --model <id> --device <cpu|cuda|metal>` storing config and models under `~/.tabby`.
2. **Index repositories:** `tabby scheduler` pulls Git remotes and chunks code via `tree-sitter` into `tantivy` full-text indexes.
3. **IDE inline completion:** Developers install VS Code, JetBrains, Neovim, or Eclipse extensions to receive low-latency FIM ghost text.
4. **Web Q&A console:** Teams inspect indexing logs and query the answer-engine chat UI over HTTP.

---

## Empirical Metrics & Benchmarks

* **Adoption & archival baseline:** Reached `33,922` GitHub stars before archiving (`v0.32.0`, final push `2026-06-30`).
* **Measured runtime benchmarks:** No maintained post-`v0.32.0` p95 FIM latency or idle-RSS benchmarks exist against current `mistral.rs` / `llama.cpp` builds (`unmeasured` current overhead).
* **Maintenance status:** `0` active upstream releases or security patches after archival.

---

## Architectural Trade-offs, Security & User Pain Points

* **Archived codebase:** Read-only repository freezes model templates, IDE plugins, and Rust/TypeScript dependencies without security fixes.
* **Open-core `ee/` license trap:** Repository aggregates `Apache-2.0` core code with proprietary `ee/` enterprise modules (`SPDX NOASSERTION`).
* **`tantivy` `unsafe mmap` hazard:** Deleting or truncating `tantivy` memory-mapped index files externally can trigger unrecoverable `SIGBUS` crashes inside daemon processes.
* **Standalone team-server overhead:** Requires running a dedicated Tabby server + scheduler beside the editor instead of sharing one local ADE daemon and index.
* **No agentic worktree orchestration:** Focused on inline FIM completion and Q&A rather than verified parallel multi-agent edits.

---

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` Rust `Tokio` FIM server, `tree-sitter` repo chunking, multi-IDE extensions (VS Code, JetBrains, Neovim, Eclipse), and `33,922` stars (`v0.32.0`).
* **Weaknesses:** **Repository `ARCHIVED` `2026-06-30`**; **SPDX `NOASSERTION` watch-item** (proprietary `ee/` enterprise modules); `tantivy` `unsafe mmap` `SIGBUS` crash risk; standalone server overhead.
* **Opportunities:** Embedded `tree-sitter` + `SCIP` + SQLite `FTS5` FIM routing removes both duplicate servers and proprietary `ee/` walls ([ADR-0004](../../adr/0004-buffer.md), [ADR-0011](../../adr/0011-inference.md)).
* **Threats:** Frozen dependencies and unpatched security defects accumulate on read-only archived servers after `2026-06-30`.

---

## Competitive Positioning and TCO

| Dimension | TabbyML (`v0.32.0`, `ARCHIVED`) | Sharbh `srx-llm` + `srx-index` |
| --- | --- | --- |
| Primary license | `Apache-2.0` + proprietary `ee/` (`NOASSERTION`) | Clean-room `MIT` core |
| Idle footprint | Separate `tabby serve` + `scheduler` | Shared `srxd` daemon (`<50 MB`) |
| Index crash safety | `tantivy` `unsafe mmap` (`SIGBUS`) | SQLite `FTS5` (`srx-index.db`) |
| Maintenance status | `ARCHIVED` `2026-06-30` | Active `MIT` development |
| Enterprise RBAC | Proprietary `ee/` wall | Built-in `MIT` `Cedar` engine |
| Inference coupling | Standalone `llama.cpp` runner | Lease-brokered `srx-llm` (`ADR-0011`) |

* **Compliance and ops TCO:** Replacing an archived open-core server with embedded `MIT` indexing cuts legal review and server-ops maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Self-hosted engineer:** Wants low-latency local FIM inline completions backed by repository AST context.
* **Enterprise security team:** Wants active security patches, RBAC, and audit trails without proprietary `ee/` lock-in.
* **Reliability engineer:** Wants crash-safe indexes that cannot trigger `SIGBUS` when files change on disk.
* **Switching costs:** Low; migrating off archived `v0.32.0` requires no proprietary export because local Git repos and `FIM` models stay reusable.

---

## STRIDE Threat Model

| Category | Risk in TabbyML (`v0.32.0`) | Mitigation in Sharbh (`srx-index` / `ADR-0011`) |
| --- | --- | --- |
| **Spoofing** | Stale archived HTTP API lacks modern cap auth | Partitioned UDS + OS peer creds + cap token |
| **Tampering** | External truncation of `tantivy` `mmap` crashes daemon | Safe SQLite `FTS5` storage in `srx-index.db` |
| **Repudiation** | Audit logs gated behind proprietary `ee/` | Always-on `MIT` `srx-audit.db` |
| **Information Disclosure** | Unpatched archived server CVEs leak repo data | Active maintained `srx-llm` + `AirgapLocal` |
| **Denial of Service** | `SIGBUS` kills daemon; unbrokered VRAM OOM | SQLite `FTS5` + Resource Lease Broker |
| **Elevation of Privilege** | Mixed `Apache-2.0`/`ee/` boundary confusion | Pure `MIT` core with `Cedar` policies |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| `tantivy` `mmap` deleted externally | Fatal `SIGBUS` daemon crash | High | Process crash / signal 7 | Use SQLite `FTS5` inside `srx-index.db` |
| Archived dependency CVE | Unpatched security exposure | High | `ARCHIVED` repo / audit alert | Use active `srx-llm` (`ADR-0011`) |
| Proprietary `ee/` leak into core | `MIT` license allowlist breach | High | SPDX `NOASSERTION` scan | Zero code reuse; clean-room `MIT` |
| Duplicate completion server | Excess VRAM / RAM usage | Medium | Resource meter alert | Share one Resource Lease Broker |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets self-hosted engineering teams and privacy-conscious developers seeking local `FIM` inline completions and repository Q&A across `VS Code`, `JetBrains`, `Neovim`, and `Eclipse`. |
| **Positioning & Messaging** | Positioned as a self-hosted `Rust` (`Tokio`, `tree-sitter`, `tantivy`) AI coding assistant (`v0.32.0`, `33,920` stars) offering local `FIM` without external cloud lock-in. |
| **Distribution & Acquisition Channels** | Distributed via `TabbyML/tabby` on `GitHub`, `Docker`/CUDA/Metal/CPU builds, `tabbyml.com`, and official `VS Code`, `JetBrains`, `Neovim`, and `Eclipse` marketplaces. |
| **Pricing, Packaging & Monetization** | Used open-core packaging combining an `Apache-2.0` server with a proprietary `ee/` directory gating enterprise SSO, RBAC, and audit logs (`Undisclosed` commercial seat pricing). |
| **Sales Motion & Adoption Loop** | Teams deployed `tabby serve` and `tabby scheduler` with `~/.tabby`, connected IDE plugins, and upgraded to `ee/` for enterprise RBAC and audit compliance. |
| **Ecosystem, Partnerships & Moats** | Built on `tree-sitter` plus `tantivy` repository indexing, SQLite metadata, `llama.cpp` local inference, and broad 4-IDE extension reach. |
| **Retention, Expansion & Risks** | **Repository `ARCHIVED` `2026-06-30`**; `0` upstream security patches, `SPDX NOASSERTION` `ee/` boundary, and `tantivy` `unsafe mmap` `SIGBUS` crashes block continued adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Trigger immediate migration off archived `TabbyML/tabby` (`v0.32.0`, frozen `2026-06-30`) by flagging unpatched dependency CVEs, `SPDX NOASSERTION` `ee/` walls, and `tantivy` `unsafe mmap` `SIGBUS` crashes.
* **Migration & proof-of-value:** Replace standalone `tabby serve` and `tabby scheduler` daemons with shared `<50 MB` `srxd`. Pair SQLite `FTS5` `srx-index.db` (`ADR-0004`) with lease-brokered `srx-llm` (`mistral.rs`/BYOK, `ADR-0011`).
* **Counter-messaging:** Deliver full `Cedar` RBAC and `srx-audit.db` compliance natively under clean-room `MIT` with zero proprietary `ee/` tiers and integrated multi-agent CoW worktree orchestration.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Clean historical `Apache-2.0` Rust reference showing `tree-sitter` repository chunking tied directly into low-latency `FIM` inline completions.

### How Sharbh Outperforms or Uses It

* **Embedded pure-Rust FIM + `srx-index` (`Supersede`):** Integrates `tree-sitter` + `SCIP` indexing, SQLite FTS5 / `sqlite-vec` retrieval, and FIM routing (`srx-llm`) directly inside Sharbh's `MIT` daemon/worker topology ([ADR-0004](../../adr/0004-buffer.md), [ADR-0011](../../adr/0011-inference.md)).
* **Zero `ee/` proprietary code:** Ships full RBAC, `Cedar` policies, and audit trails cleanly under `MIT` with zero open-core enterprise walls.
* **No `unsafe mmap` crash surface:** Uses SQLite FTS5 defaults inside `srx-index.db` instead of `tantivy` `mmap` inside `srxd`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Depending on an archived open-core server containing proprietary `ee/` modules.
* Exposing the core daemon to `unsafe mmap` `SIGBUS` crashes via unguarded index files.
* Running duplicate standalone Copilot servers disconnected from the Resource Lease Broker.

---

## Primary Sources

* [TabbyML/tabby GitHub repository (archived)](https://github.com/TabbyML/tabby)
* [TabbyML official website](https://www.tabbyml.com)
* [TabbyML v0.32.0 release page](https://github.com/TabbyML/tabby/releases/tag/v0.32.0)

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Section 7, Section 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
