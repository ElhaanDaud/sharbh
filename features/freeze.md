# Sharbh Full Feature Freeze Ledger (ORCA + RSCode + OpenCode)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Feature Freeze Candidate (pending cold `/egm-review`)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Features Index](./README.md) | [Feature Matrix](./matrix.md) | [Unified Tracker](./unified.md) | [Normative Specs](../specs/README.md) | [Release Roadmap](../design/roadmap.md)

This ledger locks the complete Sharbh feature scope across `ORCA`, `RSCode`, and `OpenCode v2.6.4`.
All items map onto the `44`-crate roadmap (`25 + 9 + 2 + 8 = 44`) without adding a `45`th crate.
Every row records its source lineage, owning crate, release milestone, reuse posture, and security invariant.
This document stays at `VERSION 0.0.1` until a cold Goldfish `/egm-review` approves the freeze.

```mermaid
flowchart LR
    O["ORCA (MIT, 1.4.214)"] --> F["features/freeze.md (FF-001..FF-120)"]
    R["RSCode (Apache-2.0, 1.151.0.4)"] --> F
    C["OpenCode v2.6.4 (MIT)"] --> F
    F --> W1["v0.1.0: 25 crates (0A-0E)"]
    F --> W2["v0.2.0: 9 crates"]
    F --> W3["v0.3.0: 2 crates"]
    F --> W4["v0.4.0: 8 crates"]
    F --> X["Section 10: Cut Anti-Features"]
```

---

## 1. Workspace, Multi-Repo, Projects, Profiles, and Storage

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-001` | Project groups and multi-repo projects (nested repo discovery) | ORCA `src/main/project-groups`, `src/cli/projects` | `srx-kernel`, `srx-store`, `srx-ui` | `v0.1.0` | Supersede. Persist in `project_groups` and `multi_repo_projects` (`STRICT` SQLite). Reject symlink escapes outside configured roots. |
| `FF-002` | Strict `srx.yaml` and `.worktreeinclude` project config loader | ORCA `orca.yaml`, `.worktreeinclude`, `src/main/workspace-hooks` | `srx-kernel`, `srx-policy` | `v0.1.0` | Supersede. Enforce strict YAML size, depth, and key caps. Never let untrusted repo config raise sandbox tiers or run hooks without trust. |
| `FF-003` | Workspace port scanner and paired local forwards | ORCA `src/main/ports`, `src/cli/workspace-ports` | `srx-sys`, `srx-kernel`, `srx-ui` | `v0.1.0` | Supersede. Bind loopback only by default. Require explicit grant before LAN exposure. |
| `FF-004` | Worktree checkpoints and two-phase shadow-Git `stage`/`commit` undo/redo | ORCA `src/main/workspaces`, `src/main/git`; OpenCode `packages/core` | `srx-vcs`, `srx-kernel` | `v0.1.0` | Supersede. Store checkpoints in isolated shadow Git refs. Verify hash before rollback. Never overwrite uncommitted user edits silently. |
| `FF-005` | Multi-CLI session history (`ai-vault`, `20+` CLIs) and FTS5 search | ORCA `src/main/ai-vault`, `src/main/ai-vault-search`, `src/cli/session-search` | `srx-store`, `srx-agent` | `v0.1.0` | Supersede. Read local transcripts read-only after explicit consent. Never read browser cookies or foreign credential databases. |
| `FF-006` | Activity Center with cross-device read and clear sync | ORCA `src/main/notifications`, `src/main/persistence` | `srx-store`, `srx-relay`, `srx-ui` | `v0.1.0` | Supersede. Persist events in `activity_events` with monotonic sequence IDs. Sync state over authenticated daemon/relay channels. |
| `FF-007` | Tab reference UUID resolution and workspace selection | ORCA `src/cli/tab-reference`, `src/cli/workspace-selection` | `srx-kernel`, `srx-proto` | `v0.1.0` | Supersede. Resolve references through typed UUIDv7 IDs. Reject stale or cross-workspace target IDs. |
| `FF-008` | SSRF-guarded link previews | ORCA `src/main/link-preview` | `srx-sys`, `srx-ui` | `v0.1.0` | Supersede. Block loopback, link-local, RFC1918, and cloud metadata IPs after DNS resolution. Cap response body size and timeout. |
| `FF-009` | Repository icon auto-detection | ORCA `src/main/repository-icons` | `srx-icons`, `srx-ui` | `v0.1.0` | Supersede. Parse SVG and raster headers with strict byte caps. Reject external resource fetches inside SVGs. |
| `FF-010` | Deterministic USTAR/PAX tar archive writer | ORCA `src/main/archive` | `srx-sys`, `srx-vcs` | `v0.1.0` | Supersede. Normalize timestamps, UID/GID, and entry order. Block path traversal, absolute paths, and symlink escapes on extract. |
| `FF-011` | Fail-closed OS MDM policy loader | ORCA `src/main/remote-policies`; OpenCode `packages/core` | `srx-policy`, `srx-kernel` | `v0.1.0` | Supersede. Merge policy layers as `repo -> user -> org` closed lattice. Any parse error fails closed to strict deny. |
| `FF-012` | Per-workspace OS-keychain env injection (optional `aws`/`op` refs) | ORCA `src/main/credentials`, `macos-keychain`, `linux-secret-service`, `windows-dpapi` | `srx-store`, `srx-sandbox` | `v0.1.0` | Supersede. Store only secret references in `workspace_env_refs`. Resolve values at spawn time in memory and redact logs. |
| `FF-013` | Isolated profile roots and workspace switcher | ORCA `src/main/orca-profiles`, `src/cli/profiles` | `srx-kernel`, `srx-store`, `srx-ui` | `v0.1.0` | Supersede. Isolate SQLite DBs, auth profiles, and caches per profile directory. Reject profile path traversal. |
| `FF-014` | Preflight checks and environment doctor | ORCA `src/main/preflight`, `src/main/environment-doctor`, `src/cli/diagnostics` | `srx-sys`, `srx` | `v0.1.0` | Supersede. Report OS sandbox availability, daemon health, toolchain versions, and disk space without mutating host state. |
| `FF-015` | Native OS Copy-on-Write worktree clones | ORCA `native/worktree-cow-clone` | `srx-vcs`, `srx-sys` | `v0.1.0` | Supersede. Use APFS `clonefile`, Linux `FICLONE`, and Windows Dev Drive ReFS CoW with fallback copy. Never hardlink writable files. |
| `FF-016` | Durable crash-safe SQLite storage with hash-chained audit DB | ORCA `src/main/sqlite`; OpenCode `packages/effect-drizzle-sqlite` | `srx-store` | `v0.1.0` | Foundation (`rusqlite` + `WAL` + `STRICT`). Separate mutable `srx-kernel.db` from `7`-table append-only `srx-audit.db`. |
| `FF-017` | Trigram and hybrid semantic code indexing | RSCode `docs/files-and-search.md`; ORCA `src/main/ripgrep` | `srx-index`, `srx-index-sys`, `srx-onnx` | `v0.2.0` | Supersede + Foundation (`ort = "=2.0.0-rc.15"`). Respect `.gitignore` and cap index memory. Never index secrets or `.env` files. |
| `FF-018` | Ephemeral artifact store and structured export | ORCA `src/main/artifacts`, `src/cli/artifacts`, `src/cli/screenshots` | `srx-store`, `srx-kernel` | `v0.1.0` | Supersede. Content-address artifacts with BLAKE3 and enforce quota eviction per workspace. |

---

## 2. Agents, Accounts, Usage, Rate Limits, Tools, and Orchestration

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-019` | Built-in `Build`, `Plan`, `General`, and `Explore` agent modes | OpenCode `packages/core` | `srx-agent`, `srx-policy` | `v0.1.0` | Supersede. `Plan` and `Explore` enforce read-only tool allowlists at policy layer. Mode switches log audit events. |
| `FF-020` | Three-value `Tool.make` result model (`ephemeral`, `durable`, `metadata`) | OpenCode `packages/core` | `srx-agent`, `srx-proto` | `v0.1.0` | Supersede. Keep oversized ephemeral output out of prompt history. Persist durable summaries with size caps. |
| `FF-021` | `deny > ask > allow` permission lattice with closed precedence | OpenCode `packages/core`; ORCA `src/main/agent-hooks` | `srx-policy`, `srx-sandbox` | `v0.1.0` | Supersede (`cedar-policy`). Evaluate `repo -> user -> org`. Lower-trust scopes can only narrow permissions. |
| `FF-022` | Durable SQLite `steer` versus `queue` inbox and SHA-256 `instruction_blob` CAS | OpenCode `packages/core` | `srx-store`, `srx-agent` | `v0.1.0` | Supersede. Persist inbox entries in `session_inbox` and deduplicate instructions in `instruction_blobs`. Survive daemon restarts cleanly. |
| `FF-023` | `/goal` autonomous loop (`MAX_ROUNDS=50`, `MAX_STALLS=3`) | OpenCode `packages/core` | `srx-agent`, `srx-kernel` | `v0.1.0` | Supersede. Require explicit user start. Halt automatically on stall cap, budget cap, or policy denial. |
| `FF-024` | `btw` side questions without mutating main conversation state | OpenCode `packages/core`, `packages/tui` | `srx-agent`, `srx-tui`, `srx-ui` | `v0.1.0` | Supersede. Run on read-only snapshot of context. Never invoke write tools or append to main transcript. |
| `FF-025` | Session `fork`, `move`, `export --sanitize`, `import`, and `stats` | OpenCode `packages/core`, `packages/cli` | `srx-store`, `srx-agent`, `srx` | `v0.1.0` | Supersede. `export --sanitize` strips secrets, auth headers, and local user paths before write. |
| `FF-026` | `60k`-lead background compaction precompute and overflow retries | OpenCode `packages/core` | `srx-agent`, `srx-llm` | `v0.1.0` | Supersede. Retry ladder uses `[0.85, 0.7, 0.5, 0.35]` context ratios. Never discard pinned system or policy rules. |
| `FF-027` | Three-tier `ByoExecutionTier` for external CLI agents | ORCA `src/main/agent-launch`, `src/main/acp`, `native/provider-exec` | `srx-sandbox`, `srx-agent` | `v0.1.0` | Supersede. Default to fail-closed sandbox tier. Record every tier escalation and user consent in `srx-audit.db`. |
| `FF-028` | `FencedSessionPivot` across workspace and trust transitions | ORCA `src/main/agent-launch`, `src/main/providers` | `srx-sandbox`, `srx-pty`, `srx-agent` | `v0.1.0` | Supersede. Terminate inherited descriptors and revoke old tokens before pivoting a session across trust zones. |
| `FF-029` | `ProviderRelay` daemon-hosted agent multiplex | ORCA `src/main/provider-relay`, `src/main/provider-process` | `srxd`, `srx-kernel`, `srx-agent` | `v0.1.0` | Supersede. Host child agent transports inside `srxd` with typed IPC handles. Reattach clients after UI restart without killing runs. |
| `FF-030` | Multi-account managers and hot-swap (`claude`, `codex`, `agy`, `opencode`, `devin`, RO `cursor`/`grok`) | ORCA `src/main/claude-accounts`, `codex-accounts`, `cursor-accounts`, `grok-accounts`, `managed-data-accounts` | `srx-store`, `srx-agent`, `srx-ui` | `v0.1.0` | Supersede. Store tokens strictly in OS keychain or DPAPI. Never write account secrets into SQLite tables. |
| `FF-031` | `13`-provider rate-limit and quota tracker plus reset-credit support | ORCA `src/main/rate-limits`, `src/cli/accounts` | `srx-llm`, `srx-agent`, `srx-ui` | `v0.1.0` | Supersede. Track rolling windows and headers locally. Pause or prompt fallback before exhausting quota. |
| `FF-032` | Local usage parsers (`claude`, `codex`, `opencode`, `muse`, cost/tokens) | ORCA `src/main/claude-usage`, `codex-usage`, `opencode-usage`, `muse-usage`, `usage`, `stats` | `srx-store`, `srx-agent`, `srx-ui` | `v0.1.0` | Supersede. Parse local logs read-only with bounded memory. Keep usage telemetry local unless user exports it. |
| `FF-033` | Unified Run, Task, Dispatch, Mailbox, and DecisionGate orchestration | ORCA `src/cli/orchestration`, `src/cli/dispatch`; OpenCode `packages/core` | `srx-kernel`, `srx-store`, `srx-agent` | `v0.1.0` | Supersede. Use `orchestration_runs`, `task_leases`, `run_mailbox`, and `decision_gates`. Enforce lease epochs and single-writer ownership. |
| `FF-034` | Local cron and event automations (`local_automations`) | ORCA `src/main/automations`, `src/cli/automations` | `srx-kernel`, `srx-store`, `srx-agent` | `v0.1.0` | Supersede. Execute inside workspace sandbox tier. Apply explicit rate limits and audit every trigger fire. |
| `FF-035` | Centralized shared-process MCP manager and MCP Skills (`2026-07-28`) | ORCA `src/main/mcp-servers`, `src/main/mcp-skills`, `src/cli/mcp` | `srx-mcp`, `srx-sandbox` | `v0.1.0` | Foundation (MCP spec) + Supersede host. Isolate stdio MCP servers in OS sandboxes. Pin server commands and require grant per tool. |
| `FF-036` | Transactional `SKILL.md` installer and verifier | ORCA `src/main/skills`, `src/cli/skills` | `srx-mcp`, `srx-policy` | `v0.1.0` | Supersede. Stage installs in temp dirs, validate schema and digests, and swap atomically. Never run scripts during install. |
| `FF-037` | Managed CLI registry and npm age-gated updater | ORCA `src/main/managed-agent-cli`, `src/main/agent-cli-update` | `srx-agent`, `srx-sys` | `v0.2.0` | Supersede. Enforce minimum release-age delay, SHA-256 verification, and explicit user opt-in before updates. |
| `FF-038` | Native pure-Rust LLM router and OpenAI/Anthropic/local adapters | OpenCode `packages/ai-rs`, `packages/ai`; ORCA `src/main/text-generation` | `srx-llm` | `v0.1.0` | Supersede + Foundation (`llguidance`, `mistral.rs` optional). Enforce TLS via `rustls` and stream cancellation tokens. |
| `FF-039` | Codemode sandboxed tool chaining | OpenCode `packages/codemode` | `srx-agent`, `srx-wasm`, `srx-wit` | `v0.4.0` | Supersede. Run chained scripts inside `wasmtime` with fuel limits and typed WIT capabilities, never raw Node or JS eval. |
| `FF-040` | Formal verification and self-refining oracle pipeline | Sharbh core (`research/verification.md`) | `srx-verify`, `srx-oracle`, `srx-dream` | `v0.2.0` | Supersede + Interop (`cvc5`, Lean 4, Kani). Keep verifier output deterministic and separate from model prompts. |

---

## 3. Editor, Code Intelligence, Diff Review, Notebooks, and Test Explorer

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-041` | Rope text buffer and zero-dependency line/word diff engine | RSCode `port/ledger` (`diff`); Sharbh `adr/buffer.md` | `srx-editor` | `v0.1.0` | Foundation (`ropey`) + Apache-2.0 clean-room `diff` port. Keep allocations bounded on multi-megabyte diffs. |
| `FF-042` | Native compiled `tree-sitter` `TokenStore` (`min_quality`, `MirrorText`, `1 ms` slice) | RSCode `docs/tree-sitter.md` | `srx-editor` | `v0.1.0` | Foundation (`tree-sitter`) + Apache-2.0 design port. Native compiled grammars only. Zero `wasmtime` inside editor syntax path. |
| `FF-043` | Two-pass `!`-exclude `WorkspaceSearch` with bounded concurrency | RSCode `docs/files-and-search.md`; ORCA `src/main/ripgrep` | `srx-editor`, `srx-sys` | `v0.1.0` | Supersede + Apache-2.0 pattern port. Respect `.gitignore`, skip binary files, and enforce per-query byte caps. |
| `FF-044` | `75 ms` file-event coalescing watcher (`EventCoalescer`) and glob matcher | RSCode `docs/files-and-search.md` | `srx-sys`, `srx-editor` | `v0.1.0` | Supersede + Apache-2.0 pattern port. Collapse burst events from builds and checkouts before notifying UI. |
| `FF-045` | Pure-Rust JSON and JSONC comment-preserving editor (`json_edit`) | RSCode `docs/settings-and-storage.md` | `srx-editor`, `srx-store` | `v0.1.0` | Supersede + Apache-2.0 pattern port. Validate edits against strict schema before atomic write. |
| `FF-046` | SCM swimlane history graph and `3`-way merge view | RSCode `docs/scm.md`; ORCA `src/main/source-control` | `srx-editor`, `srx-vcs`, `srx-ui` | `v0.1.0` | Supersede + Foundation (`gix`). Never execute untrusted Git hooks or external diff helpers without consent. |
| `FF-047` | Diff review, image diff (side-by-side, swipe, onion-skin), and `HashAnchoredAnnotation` | ORCA `src/main/editor`, `src/main/source-control` | `srx-editor`, `srx-store`, `srx-ui` | `v0.1.0` | Supersede. Anchor comments to content hashes in `diff_annotations`. Reject image bombs with pixel dimension caps. |
| `FF-048` | AI blame spans linked to run and dispatch provenance | Sharbh `specs/kernel.md` | `srx-store`, `srx-editor`, `srx-vcs` | `v0.1.0` | Supersede. Persist `ai_blame_spans` tied to verified commit and run IDs. |
| `FF-049` | CSV and TSV tabular previewer | ORCA `src/main/editor` | `srx-editor`, `srx-ui` | `v0.1.0` | Supersede. Stream rows lazily with bounded viewport memory. Disable spreadsheet formula execution. |
| `FF-050` | `26` built-in auto-formatters runner | OpenCode `packages/core` | `srx-editor`, `srx-sandbox` | `v0.1.0` | Supersede + Interop. Run external formatter binaries through workspace sandbox with strict timeout and stdin/stdout pipes. |
| `FF-051` | WYSIWYG Markdown (`600 KB` auto-raw guard), `merman` diagrams, and `latex` math | ORCA `src/main/editor`; OpenCode `packages/merman`, `packages/latex` | `srx-editor`, `srx-kit`, `srx-ui` | `v0.1.0` | Supersede. Drop to raw editor above `600 KB`. Render diagrams and math natively without raw HTML injection or JS eval. |
| `FF-052` | Capability-grant `srx-media://` byte-range streaming protocol | ORCA `src/main/media` | `srx-ui`, `srx-kit`, `srx-policy` | `v0.1.0` | Supersede. Require scoped per-file capability tokens. Block arbitrary filesystem paths and validate byte-range headers. |
| `FF-053` | Visual pixel-diff engine for headless UI verification | RSCode `port/tools` (`pixeldiff`) | `srx-drive` | `v0.1.0` | Apache-2.0 clean-room port into dev/CI crate `srx-drive`. Not linked into production desktop binaries. |
| `FF-054` | Jupyter Python notebook viewer and executor with explicit trust gate | RSCode `docs/notebooks.md`; ORCA `src/main/notebook` | `srx-editor`, `srx-sandbox`, `srx-ui` | `v0.2.0` | Supersede. Open untrusted notebooks read-only with cell outputs sanitized. Require explicit trust grant before kernel spawn. |
| `FF-055` | Test Explorer with coverage prefix tree | RSCode `docs/test-explorer.md` | `srx-editor`, `srx-ui`, `srx-kernel` | `v0.2.0` | Supersede + Apache-2.0 prefix-tree design. Parse `lcov`/LLVM JSON coverage without executing arbitrary scripts. |
| `FF-056` | DAP debugger, disassembly view, and ANSI debug console | RSCode `docs/debug.md`; Sharbh `specs/kernel.md` | `srx-debug`, `srx-editor`, `srx-ui` | `v0.4.0` | Foundation (DAP) + Supersede. Store `debug_hypotheses` and `debug_probes`. Sandbox local debug adapters. |
| `FF-057` | ASD-STE100 Issue 9 linter and terminology checker | Sharbh `AGENTS.md` | `srx-lint` | `v0.1.0` | Supersede (`harper-core` optional). Load user-supplied ASD dictionary at runtime only. Never bundle copyrighted dictionary files. |
| `FF-058` | `PartView` isolated workbench region rendering | RSCode `docs/workbench.md` | `srx-kit`, `srx-ui` | `v0.1.0` | Supersede + Apache-2.0 architecture pattern. Guarantee `0` uninvolved part redraws during editor or terminal updates. |

---

## 4. Terminal (`srx-pty`), CLI (`srx`), and TUI (`srx-tui`)

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-059` | Native PTY host with `FlowControl` (`100 KB`/`5 KB`, `2 ms` slice, `4 MiB` reply cap) | RSCode `docs/terminal.md`; ORCA `native/orca-terminal-host` | `srx-pty`, `srx-pty-sys`, `srxd` | `v0.1.0` | Foundation (`alacritty_terminal`) + Apache-2.0 flow-control pattern. Enforce backpressure and cap terminal query replies at `4 MiB`. |
| `FF-060` | Full `OSC 133/633/7501/7577/1337/7/52/99` sequence handling | ORCA `src/main/pty`, `src/main/ghostty`; OpenCode `packages/tui` | `srx-pty`, `srx-ui`, `srx-tui` | `v0.1.0` | Supersede. Gate `OSC 52` clipboard reads behind explicit user grant. Sanitize `OSC 7` URIs and `OSC 99` notification text. |
| `FF-061` | Windows ConPTY, Job Objects, and `CVE-2024-24576` arg escaping | ORCA `native/windows-agent-hook`, `windows-cli-launcher`; Sharbh `specs/pty.md` | `srx-pty-sys`, `srx-sandbox-sys` | `v0.1.0` | Supersede. Spawn executables directly with typed arg arrays. Never pass untrusted input through `cmd.exe /c`. |
| `FF-062` | Full `srx` CLI subcommand parity (`workspaces`, `agents`, `orchestration`, `accounts`, `mcp`, `skills`, `bots`, `browser`, `computer`, `emulator`, `hosts`, `linear`, `jira`, `slack`) | ORCA `src/cli/*`; OpenCode `packages/cli`, `packages/cli-rs` | `srx` | `v0.1.0` | Supersede. Ship JSON and human output modes. Commands for `v0.2.0`/`v0.4.0` crates return structured unsupported-feature exit codes until enabled. |
| `FF-063` | Compact `srx mini` TUI mode and full TUI workspace | OpenCode `packages/tui` | `srx-tui` | `v0.1.0` | Supersede. Keep TUI responsive over SSH and `80x24` terminals. Share daemon protocol with desktop and mobile. |
| `FF-064` | `33+` JSON themes and timed `<leader>` key chord dispatch | OpenCode `packages/theme`, `packages/tui`; ORCA `src/main/theme`, `keybindings` | `srx-kit`, `srx-tui`, `srx-ui` | `v0.1.0` | Supersede. Validate theme files as strict data JSON with zero script execution. Map leader timeout deterministically. |
| `FF-065` | `Single-Encode SSE` event fanout with byte-bounded backpressure | OpenCode `packages/server` | `srxd`, `srx-relay` | `v0.1.0` | Supersede. Encode each frame once for all subscribers. Drop or disconnect slow consumers by byte ceiling, not frame count only. |
| `FF-066` | Optional `ghostty-vt` feature flag (non-default) | RSCode `docs/terminal.md`; ORCA `src/main/ghostty` | `srx-pty` | `v0.1.0` | Foundation default is `alacritty_terminal`. Keep `ghostty-vt` opt-in behind `--features ghostty-vt` only. |

---

## 5. Desktop Workbench, Accessibility, OS Shell, and Performance Gates

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-067` | Frame and latency gates (`<8 ms` scroll, `<16 ms` `50k`-line typing/echo, `<150 ms` `100k`-file quick-open, `0` uninvolved redraws) | RSCode `docs/performance.md`, `port/budgets.json` | `srx-editor`, `srx-pty`, `srx-ui`, `srx-drive` | `v0.1.0` | Supersede. Enforce CI regression gates with isolated benchmark runs and explicit hardware tier metadata. |
| `FF-068` | `AccessKit` tree, `38` accessibility signals, `F6` landmark nav, roving tabindex, counter-keyed live region, high-contrast unset-border | RSCode `docs/accessibility.md` | `srx-kit`, `srx-ui` | `v0.1.0` | Foundation (`accesskit`) + Apache-2.0 patterns. No `NSApplication` Objective-C swizzling. |
| `FF-069` | `Os`-as-value deterministic testing harness | RSCode `docs/testing.md` | `srx-sys`, `srx-drive` | `v0.1.0` | Supersede + Apache-2.0 design pattern. Inject fake clock, filesystem, clipboard, and OS notification backends in tests. |
| `FF-070` | Narrow `<768 px` drawer/sheet layout and `64` i18n locales (RTL support) | OpenCode `packages/locale`, `packages/desktop`; ORCA `src/main/i18n` | `srx-kit`, `srx-ui`, `srx-mobile` | `v0.1.0` | Supersede. Use unified breakpoint tokens across desktop, web, and mobile. Validate locale catalogs as static key-value data. |
| `FF-071` | System tray, macOS menu bar, dock/Linux launcher unread badges, dynamic menus | ORCA `src/main/tray`, `menu`, `dock`, `native/menu-bar-macos`, `native/linux-launcher-badge` | `srx-ui`, `srx-sys` | `v0.1.0` | Supersede. Use documented OS APIs only. Never inject AppKit swizzles or private symbols. |
| `FF-072` | DND-aware notifications and keep-awake power assertions | ORCA `src/main/notifications`, `power`, `native/notification-status-macos`, `windows-notifications`, `windows-power` | `srx-sys`, `srx-ui` | `v0.1.0` | Supersede. Release sleep assertions immediately on cancel, exit, or idle timeout. Redact secrets from notification bodies. |
| `FF-073` | Hang watchdog, GPU crash circuit breaker, and disk-space perf notices | ORCA `src/main/hang-watchdog`, `crash-reporting`, `perf-notices` | `srx-ui`, `srxd`, `srx-sys` | `v0.1.0` | Supersede. Fall back cleanly to CPU-boot render tier after repeated GPU crashes. Keep crash dumps local by default. |
| `FF-074` | Guided uninstall with `UnverifiedTerminalDaemonError` guard | ORCA `src/main/uninstall` | `srx`, `srx-sys`, `srx-ui` | `v0.1.0` | Supersede. Verify daemon ownership via `SocketOwnershipProbe` before terminating processes or deleting sockets. |
| `FF-075` | Config importers (`Ghostty`, `Kitty`, `Warp`, `Conductor`) and external editor launcher | ORCA `src/main/terminal-config-import`, `warp-themes`, `kitty`, `configuration-import`, `external-editors` | `srx-kit`, `srx-ui`, `srx` | `v0.1.0` | Supersede. Parse imported configs as passive data only. Never import shell-execution hooks or run foreign binaries automatically. |
| `FF-076` | Windows thin-exe plus DLL split and `MADV_NOHUGEPAGE` tuning | OpenCode `packages/desktop` (`rune`) | `srx-ui`, `srx-sys` | `v0.1.0` | Supersede. Reduce cold-start and RSS footprint without unsafe process patching. |
| `FF-077` | Native generative UI cards (`rune-parts` pattern) | OpenCode `packages/desktop` (`rune`), `packages/ui` | `srx-kit`, `srx-ui` | `v0.1.0` | Supersede. Render typed declarative card schemas only. Zero embedded arbitrary JS execution. |
| `FF-078` | `ocpatch-v1` Zstd delta auto-updater (opt-in, signed) | OpenCode `packages/desktop`; ORCA `src/main/updater` | `srx-sys`, `srx-ui` | `v0.4.0` | Supersede. Verify Ed25519 signature over base and target hashes before applying patch. Disabled until user opts in. |
| `FF-079` | Wayland clipboard helper and macOS keyboard-layout/dead-key fixes | ORCA `native/wayland-clipboard`, `native/keyboard-layout-macos`, `native/macos-history-swipe` | `srx-kit`, `srx-sys` | `v0.1.0` | Supersede. Use safe documented platform bindings and keep X11/Wayland clipboard access scoped to focus. |
| `FF-080` | `TV` 10-foot directional focus profile | Sharbh `specs/surfaces.md` | `srx-kit` | `v0.1.0` | Supersede. Reuse `srx-kit::tv` breakpoint module with no separate TV crate. |

---

## 6. Unified 5-Forge and Issue Tracker Matrix

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-081` | GitHub `ForgeProvider`: PRs, Stacks "Merge through", Actions, Projects v2 | ORCA `src/main/github`, `src/main/source-control` | `srx-vcs`, `srx-agent` | `v0.1.0` | Supersede. Use OS-keychain tokens and `rustls`. Enforce explicit confirmation on destructive merges and force pushes. |
| `FF-082` | Read-only Linear and Jira context fetch | ORCA `src/main/linear`, `src/main/jira`, `src/cli/linear`, `src/cli/jira` | `srx-agent`, `srx-vcs` | `v0.1.0` | Supersede. Scope `v0.1.0` tokens to read-only GraphQL/REST queries. Treat ticket text as untrusted tainted input. |
| `FF-083` | GitLab `ForgeProvider`: MRs, child pipelines, `GITLAB_HOST` self-managed | ORCA `src/main/gitlab` | `srx-vcs`, `srx-agent` | `v0.2.0` | Supersede. Pin tokens strictly to configured `GITLAB_HOST` origin. Never follow cross-origin auth redirects. |
| `FF-084` | Bitbucket Cloud `ForgeProvider`: PRs, pipelines, comments | ORCA `src/main/bitbucket` | `srx-vcs`, `srx-agent` | `v0.2.0` | Supersede. Keep app passwords/tokens in OS keychain and redact all request logs. |
| `FF-085` | Azure DevOps `ForgeProvider` (`7.1 -> 6.1 -> 5.1` API auto-negotiate) | ORCA `src/main/azure-devops` | `srx-vcs`, `srx-agent` | `v0.2.0` | Supersede. Downgrade only on explicit unsupported-version status codes and cache negotiated version per org origin. |
| `FF-086` | Gitea `ForgeProvider` with origin-pinned token guard | ORCA `src/main/gitea` | `srx-vcs`, `srx-agent` | `v0.2.0` | Supersede. Reject token send when redirect host, scheme, or port differs from pinned Gitea origin. |
| `FF-087` | Bidirectional Linear GraphQL and Jira Cloud/DC (`ADF <-> Markdown`) | ORCA `src/main/linear`, `src/main/jira` | `srx-agent`, `srx-vcs` | `v0.2.0` | Supersede. Convert ADF deterministically without raw HTML pass-through. Require user approval for issue mutations. |

---

## 7. Mobile Companion (`srx-mobile`) and Self-Hosted Relay (`srx-relay`)

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-088` | Shared Rust mobile core (`libsrx_mobile.{a,so}`) for iOS and Android | ORCA `mobile/`; OpenCode `packages/desktop` | `srx-mobile` | `v0.1.0` | Supersede. Ship zero un-signed dynamic web shells. Expose typed UniFFI/C ABI surface only. |
| `FF-089` | Self-hosted `srx-relay serve` and lazy `bridge` transport | ORCA `cloud/`, `src/main/provider-relay`; OpenCode `packages/server` | `srx-relay` | `v0.1.0` | Supersede (`iroh` + `rustls`). Replace private `onorca.dev` and Cloudflare Worker lock-in with self-hosted binary. |
| `FF-090` | `<=2,600 B` E2E-encrypted push boxes (`Permission`, `Form`, `Turn`, `Plugin`, `Clear`) | OpenCode `packages/server`, `packages/protocol` | `srx-relay`, `srx-mobile`, `srx-proto` | `v0.1.0` | Supersede. Encrypt payload with X25519 + AEAD before leaving daemon. Relay sees opaque ciphertext and routing ID only. |
| `FF-091` | X25519 challenge auth, inline reply routes, and cross-device dismissal | OpenCode `packages/server`; ORCA `mobile/` | `srx-relay`, `srx-mobile`, `srxd` | `v0.1.0` | Supersede. Verify short-lived replay-protected nonces per reply. Broadcast `Clear` events to dismiss resolved prompts across devices. |
| `FF-092` | Mobile terminal predictive echo and modifier latches (`Ctrl`/`Alt`/`Meta`) | ORCA `mobile/` | `srx-mobile`, `srx-pty` | `v0.1.0` | Supersede. Visually distinguish speculative echo and roll back immediately on server mismatch. |
| `FF-093` | Offline outbound draft queue and reconnect replay | ORCA `mobile/` | `srx-mobile`, `srx-store` | `v0.1.0` | Supersede. Persist encrypted drafts locally with idempotency keys. Never auto-execute dangerous approvals on reconnect. |
| `FF-094` | Peer pairing via QR/short code without CT-log secret leaks | OpenCode `packages/identity`; Sharbh `specs/collab.md` | `srx-relay`, `srx-mobile`, `srx-kernel` | `v0.1.0` | Supersede. Never put bearer tokens or private keys in TLS hostnames or query logs. |

---

## 8. Browser, Design Mode, and Self-Hosted Bots (`v0.2.0`)

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-095` | Out-of-process browser engine with isolated profiles and UA switching | ORCA `src/main/browser`, `src/cli/browser`; RSCode `docs/webviews.md` | `srx-webview` | `v0.2.0` | Supersede. Never run untrusted web content in the main UI process. Partition cookies, cache, and storage per profile. |
| `FF-096` | Fail-closed browser password vault | ORCA `src/main/browser-passwords` | `srx-webview`, `srx-store` | `v0.2.0` | Supersede. Store entries in OS keychain only. Never harvest Chrome/Safari/Firefox SQLite cookie or password databases. |
| `FF-097` | `agent-browser` `@eN` accessibility-ref CLI automation protocol | ORCA `src/cli/browser`, `src/main/browser` | `srx-webview`, `srx` | `v0.2.0` | Supersede. Bind element handles `@eN` to frame epochs. Require user approval for cross-origin form submit or file upload. |
| `FF-098` | Design Mode overlays (`A`/`G`/`D`) and source-map inspection | ORCA `src/main/browser` | `srx-design`, `srx-webview`, `srx-editor` | `v0.2.0` | Supersede. Validate source-map paths inside workspace root. Block path traversal from malicious map files. |
| `FF-099` | `srx-bots` runtime with `24` templates and cross-host `@mention` group rooms | ORCA `src/main/bots`, `src/cli/bots` | `srx-bots`, `srx-relay` | `v0.2.0` | Supersede. Assign explicit taint ranks to bot inputs. Require signed sender IDs across hosts. |
| `FF-100` | `SOUL.md` and `MEMORY.md` (`Look Around` read-only, zero-tool nightly `Memory Upkeep`) | ORCA `src/main/bots`, `src/main/memory` | `srx-bots`, `srx-store` | `v0.2.0` | Supersede. `Look Around` uses read-only tools only. Nightly `Memory Upkeep` runs with zero tools and strict token/size caps. |
| `FF-101` | OpenClaw, Hermes, and OpenBot secret-scrubbing importer | ORCA `src/main/hermes`, `src/main/bots` | `srx-bots`, `srx-policy` | `v0.2.0` | Supersede. Refuse database and private-key files. Scrub detected secrets before writing imported definitions. |
| `FF-102` | Local-direct connectors (Telegram, Feishu/Lark, iMessage, Google Workspace) | ORCA `src/main/telegram`, `lark`, `imessage`, `google`, `composio` | `srx-bots`, `srx-store` | `v0.2.0` | Supersede. Authenticate directly from user host using OS-keychain credentials. No mandatory third-party cloud broker. |
| `FF-103` | Self-hosted Slack, Discord, GitHub, and Linear bot bridges | ORCA `src/main/connector-cloud`, `src/cli/slack` | `srx-bots`, `srx-relay` | `v0.2.0` | Supersede. Replace private `stablyai/orca-cloud` with self-hosted `srx-relay bridge` endpoints. |
| `FF-104` | HMAC-signed webhooks and offline `bot-eval` harness | ORCA `src/main/webhooks`, `src/cli/webhooks`, `src/cli/bot-automation-eval`, `bot-orchestration-eval` | `srx-bots`, `srx` | `v0.2.0` | Supersede. Verify HMAC signatures in constant time (`subtle`) with replay window. Run `bot-eval` offline with recorded fixtures. |

---

## 9. Team Collab, Web (`v0.3.0`), Voice, Computer Use, Remote, Cluster, and WASM (`v0.4.0`)

| ID | Capability | Source Lineage (ORCA / RSCode / OpenCode) | Owner Crate(s) | Milestone | Reuse Posture & Security Rule |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FF-105` | `loro` CRDT workspaces, `SSHSIG` COBs, `BEP 52/27` sync, WebRTC/P2P | Sharbh `specs/collab.md` | `srx-collab` | `v0.3.0` | Foundation (`loro`, `iroh`, `str0m`). Authenticate every peer delta with Ed25519/SSHSIG before merge. |
| `FF-106` | Web/PWA `wasm32` client with DOM+Canvas2D PTY (`<8 MB` gzip) | OpenCode `packages/desktop/apps` (`wasm32`/WebGPU); Sharbh `specs/surfaces.md` | `srx-web` | `v0.3.0` | Supersede. Serve with strict CSP and connect exclusively to authenticated `srxd`/`srx-relay` endpoints. |
| `FF-107` | Native local voice dictation and TTS | ORCA `src/main/speech`, `src/cli/speech`; Sharbh `features/voice.md` | `srx-voice` | `v0.4.0` | Supersede. Permit only allowlisted permissive model weights (`MIT`, `Apache-2.0`, `CC-BY-4.0` with attribution). Never bundle non-permissive STT weights. |
| `FF-108` | Three-OS Computer Use with blocked destructive chords (`Cmd+Q`, `Alt+F4`, `Win+L`) | ORCA `src/main/computer`, `native/computer-use-{macos,linux,windows}`, `src/cli/computer` | `srx-computer`, `srx-policy` | `v0.4.0` | Supersede. Default disabled behind explicit grant. Hard-block destructive OS chords and provide instant hardware kill hotkey. |
| `FF-109` | iOS Simulator (`simctl`) and Android emulator (`scrcpy`) control | ORCA `src/main/emulator`, `src/cli/emulator` | `srx-computer`, `srx-sys` | `v0.4.0` | Interop. Pin every `scrcpy`/helper download to verified SHA-256 digests and HTTPS mirrors. Refuse unverified downloads. |
| `FF-110` | WSL 2 hosts and guest relay integration | ORCA `src/main/wsl`, `src/cli/hosts` | `srx-remote`, `srx-sys` | `v0.4.0` | Supersede. Verify guest relay binary hash and bind over `vsock` or authenticated loopback IPC. |
| `FF-111` | Managed remote `srxd` server (transactional SSH activation and rollback) | ORCA `src/main/orcad`, `src/main/managed-server`, `src/main/ssh`, `src/cli/server` | `srx-remote`, `srxd` | `v0.4.0` | Supersede. Stage upload, verify SHA-256 + Ed25519 signature, smoke-test health check, and roll back automatically on failure. |
| `FF-112` | Ephemeral cloud VMs (`srx.yaml` `environmentRecipes`) | ORCA `src/main/ephemeral-vm`, `src/main/environment-providers` | `srx-remote`, `srx-kernel` | `v0.4.0` | Supersede + Interop. Track leases in `cloud_leases` with TTL auto-teardown and cost-budget ceiling. |
| `FF-113` | Remote layout snapshot and cross-host session restore | ORCA `src/main/remote-layout-snapshot`, `src/main/host-repo-catalog-snapshot` | `srx-remote`, `srx-ui` | `v0.4.0` | Supersede. Restore only declarative pane layouts, never embedded commands or secrets. |
| `FF-114` | Multi-node cluster scheduler and worker pool | Sharbh `specs/compute.md` | `srx-cluster` | `v0.4.0` | Supersede + Interop (Kubernetes/CNCF). Authenticate workers with mTLS/Ed25519 and isolate tenant caches. |
| `FF-115` | OTLP local telemetry and SARIF diagnostics | Sharbh `specs/compute.md` | `srx-telemetry` | `v0.4.0` | Foundation (OTLP, SARIF). Local-first by default. Zero phone-home telemetry enabled out of box. |
| `FF-116` | Sandboxed WASM plugin host and WIT contracts (`WASI 0.3`) | OpenCode `packages/plugin`, `packages/plugins`; ORCA `src/main/plugins` | `srx-wasm`, `srx-wit` | `v0.4.0` | Foundation (`wasmtime`) + Supersede. Enforce capability-based host imports, fuel caps, and signed manifests. |
| `FF-117` | `srx-relay` push payload and stream hardening audit suite | OpenCode `packages/http-recorder`, `packages/simulation` | `srx-drive`, `srx-relay` | `v0.1.0` | Supersede. Deterministic replay tests cover frame size limits, replay nonces, and slow-client disconnects. |
| `FF-118` | Cross-host `host-oauth` broker using PKCE and loopback ephemeral port | ORCA `src/main/host-oauth` | `srx-store`, `srx-relay`, `srx-ui` | `v0.1.0` | Supersede. Use PKCE `S256`, random state nonce, and short-lived loopback listener. Never expose client secrets on disk. |
| `FF-119` | External conversation import adapter (read-only transcript views) | ORCA `src/main/external-conversations` | `srx-store`, `srx-agent` | `v0.1.0` | Supersede. Import only user-selected files with secret redaction and provenance tags. |
| `FF-120` | Deterministic `cache_ledger` and `ptc_checkpoints` persistence | Sharbh `specs/kernel.md` | `srx-store`, `srx-kernel` | `v0.1.0` | Supersede. Track cache invalidation digests and replay checkpoints in `srx-kernel.db` (`user_version=4`). |

---

## 10. Explicitly Cut and Refused Anti-Features

Sharbh excludes every item below for security, licensing, reliability, or architectural cleanliness.

| Refused Item | Source Repo and Path | Reason for Exclusion |
| :--- | :--- | :--- |
| `star-nag` prompts and PostHog analytics | ORCA `src/main/star-nag`, `src/main/telemetry` | Sharbh ships zero telemetry phone-home and zero growth nags. |
| Private `onorca.dev` and `orca-cloud` dependency | ORCA `src/main/connector-cloud`, `cloud/` | Sharbh replaces private cloud brokers with self-hosted `srx-relay`. |
| `foreign-sqlite-readers` cookie/DB harvesting | ORCA `src/main/foreign-sqlite-readers` | Harvesting browser cookies or external app SQLite databases violates user trust boundaries. |
| Un-signed dynamic mobile web shell | ORCA `mobile/` | Mobile binaries must ship compiled, signed code (`libsrx_mobile.{a,so}`), never hot-loaded unsigned JS bundles. |
| Default `Full access` execution mode | ORCA `src/main/agent-launch` | Violates fail-closed defaults. Sharbh defaults to sandboxed tier with explicit consent for escalation. |
| Non-permissive STT model weights (`NVIDIA Open Model`, `FunASR`, `OpenMDW-1.1`) | ORCA `src/main/speech` | Excluded by Sharbh license allowlist (`MIT`, `Apache-2.0`, `BSD`, `ISC`, `CC-BY-4.0` with attribution). |
| AppKit/KVO Objective-C runtime swizzles | ORCA `native/macos-*`; RSCode `accessibility.rs`, `touch_bar.rs` | Brittle across OS updates and incompatible with memory-safe native Rust guarantees. |
| Unverified JAR and `scrcpy` binary downloads | ORCA `src/main/emulator` | Supply-chain risk. Sharbh mandates SHA-256 digest pinning and HTTPS mirrors. |
| Electron, Node.js runtime, and `32` npm patches | ORCA root runtime | Violates pure-Rust low-RSS, low-latency architecture (`ADR-0001`). |
| Six-language native helper sprawl | ORCA `native/*` | Sharbh consolidates OS adapters into typed Rust `-sys` crates (`srx-sys`, `srx-sandbox-sys`, `srx-pty-sys`). |
| VS Code `exthost` (Bun runtime) | RSCode `docs/extension-host.md` | Replaced by capability-sandboxed `WASI 0.3` plugins (`srx-wasm`, `srx-wit`). |
| `textmate` and C `onig` regex engine | RSCode `docs/tree-sitter.md` | Replaced by native compiled `tree-sitter` grammars without C Oniguruma surface. |
| `treesitter` `wasmtime` fallback inside editor loop | RSCode `docs/tree-sitter.md` | Adds JIT complexity and latency inside typing loop. Native compiled grammars only. |
| Legacy `state.vscdb` and `.vscode` precedence | RSCode `docs/settings-and-storage.md` | Replaced by `STRICT` SQLite (`srx-store`) and closed `repo -> user -> org` policy. |
| Vendored `OFL-1.1` fonts inside UI crate | RSCode `gpui-fast` | Excluded from Cargo/core allowlist. Load system fonts or separately licensed assets with notice. |
| In-process OS WebViews | RSCode `docs/webviews.md` | Security isolation failure and Wayland instability. Use out-of-process `srx-webview` (`v0.2.0`). |
| Unpinned `sign.rs` and uncapped `zip.rs` | RSCode `port/tools` | Risk of signature bypass and zip-bomb DoS. Sharbh enforces Ed25519 pins and extraction caps. |
| `ghostty_vt` as default VT backend | RSCode `docs/terminal.md`; ORCA `src/main/ghostty` | Keep `alacritty_terminal` default; `ghostty-vt` stays opt-in feature flag only. |
| Plaintext SQLite secrets (`AccountTable`, `CredentialTable`, `EnvSecretTable`) | OpenCode `packages/core`, `packages/effect-drizzle-sqlite` | Security defect. Sharbh stores secrets in OS keychain/DPAPI and references only in SQLite. |
| OpenTunnel plaintext `token`/`private-key.pem` and CT-log hostname leak | OpenCode `packages/server`, `packages/identity` | Leaks credentials into Certificate Transparency logs and local plaintext files. |
| External Cloudflare Workers push-relay lock-in | OpenCode `packages/server` | Replaced by self-hosted `srx-relay` (`v0.1.0` `0E`). |
| Zero-tests desktop policy (`arch-check.sh` Rule 7) | OpenCode `packages/desktop` | Sharbh requires deterministic unit, integration, and `srx-drive` visual/perf gates. |
| `--yolo` and `--dangerously-skip-permissions` flags | OpenCode `packages/cli` | Violates fail-closed security posture. No global bypass flag exists in `srx`. |
| Bundled TypeScript/Bun backend (`opencode-ai`) | OpenCode `packages/opencode` legacy / `packages/core` | Replaced by pure-Rust `srxd` and `srx-agent`. |
| `psychoscript` embedded scripting VM | OpenCode `packages/core` | Unnecessary attack surface. Replaced by declarative templates and `srx-wasm` (`v0.4.0`). |
| Un-sandboxed stdio MCP servers | OpenCode `packages/core` | Every stdio MCP process runs inside `srx-sandbox` with explicit tool grants. |
