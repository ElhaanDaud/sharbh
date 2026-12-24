# Repomix (`yamadashy/repomix`)

* **Category:** Track 7 — Agent Skills, Spec-Driven Methodologies, and Planning Harnesses
* **Source / Distribution:** [yamadashy/repomix](https://github.com/yamadashy/repomix)
* **Access & License:** Open-source, **`MIT`**
* **Language / Stack:** **TypeScript / Node.js CLI** + **`tree-sitter`** `--compress` + **`Secretlint`** + **MCP server (SDK v2)**
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Repomix** (`yamadashy/repomix`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `yamadashy/repomix` | SPDX `MIT` | release `v1.19.0` | stars `30,047` | pushed `2026-12-20` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Core Concepts & Technical Mechanisms

Repomix (`yamadashy/repomix`, `v1.19.0`) is a widely adopted Node.js CLI and MCP server that packs an entire repository into one AI-ready `XML`, `Markdown`, `JSON`, or plain-text file with **`tree-sitter`** signature compression and **`Secretlint`** checks.

* **Multi-format bundle output (`--style`):** Emits structured `XML`, `Markdown`, `JSON`, or plain-text single-file packs optimized for pasting into frontier chat UIs.
* **`tree-sitter` `--compress` mode:** Strips implementation bodies while keeping signatures, types, and module skeletons to cut tokens; `v1.19.0` fixed leaked bodies and dropped declarations across languages.
* **`Secretlint` security guard:** Automatically scans output files for hardcoded API keys, private keys, and tokens—flagging or excluding suspect files (opt-out via `--no-security-check`).
* **MCP server migrated to SDK v2 (`v1.19.0`):** Supports the `2026-07-28` MCP protocol with cleaner `stdio` lifecycle cleanup and live progress/cancellation hooks for long packing runs.
* **Direct remote packing (`--remote`):** Clones and packs remote GitHub URLs or `owner/repo` shorthands in a single command without manual local checkouts.
* **Filtering & `.gitignore` awareness:** Skips binary assets, honors `.gitignore` plus `.repomixignore`, and applies custom include/exclude glob patterns.
* **Per-file token accounting:** Reports exact token totals per packed file and overall bundle so developers spot context hogs immediately.
* **Reusable config (`repomix.config.json`):** Commits per-project packing presets, output style, ignore rules, and security toggles.
* **Ecosystem Rust port (`repomix-rs`):** Community ports explore replicating Repomix's CLI ergonomics in Rust for faster traversal.
* **One-shot snapshot orientation:** Built primarily for manual whole-repo exports or static MCP reads rather than stateful incremental editing loops.

---

## Surface Audit

| Surface | Status | Implementation & Notes |
| --- | --- | --- |
| CLI | Primary | Node.js CLI (`repomix`, `npx repomix`, `--compress`, `--style`, `--remote`). |
| TUI | Not shipped | Interactive progress/init prompts; no full-screen terminal UI. |
| Desktop GUI | Not shipped | No native desktop app. |
| IDE | MCP target | Connects to Claude Desktop and MCP clients via SDK v2 `stdio` MCP server. |
| Web | Companion site | Public packing site (`repomix.com`); no hosted ADE workspace. |
| Mobile | Not shipped | No iOS or Android client. |
| Tablet | Not shipped | No tablet interface. |
| TV | Not shipped | No TV interface. |

### Hidden Flags, Environment Variables & Community Wrappers

* **Core CLI flags:** `--compress` (`tree-sitter` skeletons), `--style <xml|markdown|json|plain>`, `--remote <owner/repo>`, `--include`, `--ignore`, and `--no-security-check`.
* **MCP protocol (`v1.19.0`):** Upgraded to MCP SDK v2 (`2026-07-28` spec) with progress notifications and cancellation hooks.
* **Config file:** Reads `repomix.config.json` and `.repomixignore` at repository root.

---

## Architecture

```mermaid
flowchart LR
    Repo["Local Repo or --remote GitHub URL"] --> Filter["Glob + .gitignore / .repomixignore"]
    Filter --> Sec["Secretlint Scanner (Default On)"]
    Sec --> Comp["tree-sitter --compress (Skeletons)"]
    Comp --> Pack["XML / Markdown / JSON / Plain Bundle"]
    Pack --> MCP["MCP Server (SDK v2 / Progress + Cancel)"]
    MCP --> LLM["LLM Client Context Window"]
```

---

## Release Notes and Feature Evolution

* **`v1.19.0` (`pushed 2026-12-20`, `30,024` stars, `MIT`):** Migrates the MCP server to SDK v2 (`2026-07-28` spec) with progress notifications and cancellation hooks, and fixes `--compress` `tree-sitter` signature skeleton leaks across languages.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / File / Protocol | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Skeleton compression** | `--compress` | Strips bodies via `tree-sitter` | Incremental `srx-index` AST cache |
| **Output style** | `--style <xml\|markdown\|json\|plain>` | Formats single-file repo pack | `CAS` span slices (preserves KV cache) |
| **Remote packing** | `--remote <owner/repo>` | Clones and packs remote GitHub repos | Trust-gated local checkout |
| **Path filters** | `--include`, `--ignore`, `.repomixignore` | Honors `.gitignore` plus globs | `.srx/` scoped index filters |
| **Security toggle** | `--no-security-check` (`Secretlint` default on) | Disables secret regex scan | Mandatory host credential isolation |
| **Preset config** | `repomix.config.json` | Stores style, ignores, and checks | Typed `.srx/config.toml` |
| **MCP server** | SDK v2 `stdio` (`2026-07-28`) | Progress and cancellation hooks | Native pure-Rust `srx-mcp` |

---

## Developer Workflow Analysis

1. **Configure ignores:** Developer writes `repomix.config.json` and `.repomixignore` to exclude binaries and build artifacts.
2. **Pack repo snapshot:** Developer runs `repomix --compress --style xml` or `--remote owner/repo` to emit a structured bundle.
3. **Inspect tokens & secrets:** CLI reports per-file token totals and runs `Secretlint` flags by default.
4. **Serve via MCP or index:** Clients connect to the SDK v2 `stdio` MCP server, while iterative loops prefer live `srx-index` to preserve KV caches.

---

## Empirical Metrics & Benchmarks

* **Adoption baseline:** Release `v1.19.0` holds `30,024` GitHub stars with daily-active commits pushed `2026-12-20`.
* **MCP protocol target:** `v1.19.0` aligns with the `2026-07-28` MCP specification via SDK v2.
* **Measured runtime benchmarks:** Upstream notes significant token drops under `--compress`, though standardized cross-language speed/RSS comparisons against pure-Rust `srx-index` remain unpublished (`unmeasured` exact Node.js heap on 50k-file monorepos).

---

## Architectural Trade-offs, Security & User Pain Points

* **Monolithic snapshot inefficiency:** Repacking unchanged repository files wastes tokens and invalidates provider KV-cache prefixes during iterative multi-turn edits.
* **Node.js startup & memory cost:** Runs JavaScript + WASM `tree-sitter` out-of-process instead of sharing a persistent native Rust AST cache.
* **Instant point-in-time staleness:** Static bundles drift out of date the moment an agent saves an edit.
* **Heuristic-only secret protection:** `Secretlint` catches common token regexes as defense-in-depth, yet cannot replace host-side credential isolation or egress scanning (and `--no-security-check` disables it).
* **Duplicate `tree-sitter` runtime:** Adds another parser/tokenizer runtime beside `srx-index`.

---

## SWOT Analysis

| Dimension | Grounded Assessment |
| :--- | :--- |
| **Strengths** | Open-source `MIT` (`v1.19.0`, `30,024` stars), `XML`/`Markdown`/`JSON`/plain exports, `tree-sitter` `--compress` skeletons, `Secretlint` default-on guard, `--remote` packing, and MCP SDK v2 (`2026-07-28`). |
| **Weaknesses** | Monolithic snapshots invalidate provider KV caches on every turn, Node.js + WASM `tree-sitter` duplicates `srx-index`, static dumps go stale after edits, and `Secretlint` is heuristic-only. |
| **Opportunities** | Replace whole-repo dumps with incremental `srx-index` AST/SCIP lookups, exact `models.dev` budgets, and zero-secret host proxy isolation. |
| **Threats** | Passing `--no-security-check` disables secret regex scanning; stale bundles cause hallucinated edits on refactored files. |

---

## Competitive Positioning and TCO

| Option | License / Cost | Primary Fit | Operational Trade-off |
| :--- | :--- | :--- | :--- |
| **`Repomix` (`v1.19.0`)** | `MIT` (`$0` OSS Node.js CLI) | One-shot repo packs for chat UIs and SDK v2 `stdio` MCP reads. | Re-packs unchanged files and invalidates KV-cache prefixes. |
| **`Sharbh srx-index`** | `MIT` (`$0` core software) | Live incremental `tree-sitter`, `SCIP`, SQLite FTS5, and `CAS` spans. | Integrated inside `srxd` rather than standalone `npx` CLI. |
| **`repomix-rs` (community)** | Community Rust port (`Undisclosed` parity in dossier) | Faster CLI traversal mirroring Repomix ergonomics. | Still snapshot-oriented rather than stateful ADE indexing. |

* **Operational TCO:** Software is free (`MIT`); primary hidden cost is repeated token spend from monolithic snapshots breaking prompt KV caches. Exact Node.js heap on 50k-file monorepos remains `Unmeasured`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Ad-Hoc Chat User Persona:** Packs a GitHub repo quickly with `--remote owner/repo --compress --style xml` for one-shot review.
* **MCP Client Engineer:** Connects Claude Desktop or compatible hosts via SDK v2 `stdio` with progress and cancellation hooks.
* **Iterative Multi-Turn Team:** Replaces stale whole-repo dumps with live `srx-index` AST skeletons preserving KV caches.
* **Switching costs:** Low because `.gitignore`, `.repomixignore`, and glob presets map cleanly into `.srx/` scoped index filters.

---

## STRIDE Threat Model

| Threat | Mechanism in `Repomix` | Sharbh Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | `--remote owner/repo` pulls an unexpected or typosquatted GitHub repository. | Apply trust-gated local checkouts before indexing external sources. |
| **Tampering** | Crafted repo files or `--ignore` overrides hide malicious payloads or break `--compress`. | Run native `srx-index` parsers inside read-only worker limits. |
| **Repudiation** | Static exported bundles lose exact commit/worktree provenance once edited. | Anchor `CAS` span slices to exact `ChangeId` and file digests. |
| **Information Disclosure** | `--no-security-check` or missed regexes export hardcoded keys inside packed bundles. | Rely on mandatory zero-secret child environments and host proxy isolation, not regex alone. |
| **Denial of Service** | Packing 50k-file monorepos spikes Node.js + WASM `tree-sitter` heap. | Use incremental pure-Rust `srx-index` caching inside bounded memory limits. |
| **Elevation of Privilege** | Prompt injection hidden inside packed remote files steers downstream MCP clients. | Tag external `--remote` inputs with untrusted `TrustRank` metadata. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| **Prompt KV-cache bust on every edit turn** | Medium | High | High input-token billing spike | Serve changed `CAS` skeletons from incremental `srx-index`. |
| **Hardcoded secret leaks despite `Secretlint`** | High | Medium | Egress scan / audit | Keep credentials strictly out of worker trees via host proxy isolation. |
| **Stale bundle misleads coding agent** | Medium | High | Patch apply failure | Query live `tree-sitter`/`SCIP` state inside `srx-index` instead of static exports. |
| **Node.js OOM on large monorepo** | Medium | Medium | Process exit / heap cap | Replace JS + WASM traversal with native pure-Rust `srx-index`. |
| **Accidental `--no-security-check` override** | High | Low | CLI flag policy check | Block opt-out security bypasses inside default Sharbh policy. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual developers and MCP client users who pack local or remote repositories into `XML`, `Markdown`, or `JSON` files for frontier chat prompts. |
| **Positioning & Messaging** | Zero-friction repo-to-prompt packer with `--compress` `tree-sitter` skeletons, `Secretlint` default-on checks, `--remote` GitHub clone support, and MCP SDK v2. |
| **Distribution & Acquisition Channels** | High-velocity `npm`/`npx repomix` installs, `30,047` GitHub stars (`yamadashy/repomix`, `v1.19.0`), `repomix.com` companion web packer, and Claude Desktop MCP setups. |
| **Pricing, Packaging & Monetization** | Free `MIT` open-source CLI and companion web tool with zero commercial paid tiers or SaaS seat billing. |
| **Sales Motion & Adoption Loop** | Viral bottom-up `npx repomix --remote owner/repo` usage spreads via `repomix.config.json` and `.repomixignore` commits plus MCP `stdio` adoption. |
| **Ecosystem, Partnerships & Moats** | Early category mindshare, clean `tree-sitter` signature compression (`v1.19.0`), and MCP `2026-07-28` progress/cancellation hooks, though replicable by `repomix-rs`. |
| **Retention, Expansion & Risks** | Whole-repo dumps go stale on the first edit, break provider KV-cache prefixes across turns, add Node.js/WASM `tree-sitter` heap overhead, and rely on regex-only `Secretlint`. |

### Sharbh Counter-GTM Playbook

* **KV-cache and staleness wedge:** Target multi-turn teams hit by high token bills when monolithic Repomix packs go stale on edits and bust prompt KV-cache prefixes.
* **Migration and PoV path:** Import `.gitignore` and `.repomixignore` rules directly into `.srx/` scoped index filters. Serve live `srx-index` (`tree-sitter`, `SCIP`, SQLite FTS5) `CAS` span slices through `srx-agent` (`models.dev` budgets) and `srx-mcp`.
* **Counter-messaging:** Replace duplicate Node.js CLI packing and opt-out `--no-security-check` regex scans with incremental pure-Rust `MIT` indexing and mandatory zero-secret host proxy isolation.

---

## How Sharbh Surpasses or Uses This

### What Makes It Effective Today

* Simple, `MIT`-licensed combo of `.gitignore` filtering, per-file token accounting, `--compress` `tree-sitter` skeletons, `Secretlint`, and MCP SDK v2 progress/cancellation hooks.

### How Sharbh Outperforms or Uses It

* **Incremental pure-Rust `srx-index` (`Supersede`):** Maintains live `tree-sitter` ASTs, `SCIP` symbol graphs, and SQLite FTS5 indexes inside Sharbh's `Apache-2.0` core—fetching only changed or relevant skeletons instead of whole-repo dumps.
* **Exact `models.dev`-backed budgets:** Computes token budgets directly inside `srx-agent` against the active model's real window and cost tiers.
* **Native export + CAS + zero-secret host proxy:** Ships an optional pure-Rust bundle exporter backed by `CAS` spans and strict host-side credential isolation rather than post-hoc regex scans alone.

### Structural Weaknesses Sharbh Refuses to Inherit

* Static whole-repo dumps that invalidate prompt KV caches on every turn.
* Duplicate Node.js CLI runtimes parsing source files outside `srx-index`.
* Treating post-hoc `Secretlint` scans as a substitute for zero-secret child worker environments.

---

## Primary Sources

* [yamadashy/repomix GitHub repository](https://github.com/yamadashy/repomix)
* [Repomix official website and docs](https://repomix.com)
* [Repomix v1.19.0 release notes](https://github.com/yamadashy/repomix/releases/tag/v1.19.0)

## Cross-References

* [Token Optimization Feature Spec](../../features/tokens.md)
* [Feature Matrix](../../features/matrix.md)
* [Code2Prompt Dossier](../code2prompt/README.md)
* [Headroom Dossier](../headroom/README.md)
* [Design Directory Index](../README.md)
