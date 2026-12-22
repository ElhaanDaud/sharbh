# RSCode (`rokartur/rscode`)

* **Category:** Track 3 — Code Editors & Full IDEs
* **Source / Distribution:** [rokartur/rscode](https://github.com/rokartur/rscode)
* **Source Repository:** Local checkout `./rscode/` (`git@github.com:rokartur/rscode.git`, `main`, commit `e34b3d0c3cb`, targeting VS Code `1.151.0`, release `1.151.0.4`)
* **Access & License:** Open-source, **Apache-2.0** (`LICENSE.txt`, `native/Cargo.toml`); derived from Visual Studio Code (`MIT` preserved in `NOTICE.txt`, along with `site/` MIT credit). Vendored crate licenses (`native/vendor/README.md`): `gpui-fast` Apache-2.0 (fonts OFL), `onig` 6.5.3 MIT, `notify` 9.0.0 CC0-1.0.
* **Language / Stack:** Rust Edition `2024` (pinned toolchain `1.100.0`, 11 workspace crates, 1,023 `.rs` files), `gpui-fast` Retained Mode fork, `libghostty-vt` `1.0.2` (Zig `0.17`), `wasmtime` `48.0.12`, OS-native webviews (`WKWebView`/`WebKitGTK`/`WebView2`), external Bun `1.4.5` (or Node.js `24`) VS Code extension host.
* **Sharbh Verdict:** **Supersede** — **IMPORTANT: RSCode is NOT an ADE** (it explicitly deleted all AI/chat/agent/MCP/remote features); Sharbh supersedes it with a native Rust GPU editor *plus* the full 16-track Agentic Development Environment (selectively studying RSCode's pure Apache-2.0 crates)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rokartur/rscode` | SPDX `Apache-2.0` | release `v1.151.0.5` | stars `14,340` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Launcher binary and build tooling (`port/tools/build/build-exthost`); no headless agent runner. |
| **TUI** | None | Native desktop GPU editor only; zero SSH or headless terminal UI. |
| **Desktop GUI** | Native (`gpui-fast`) | macOS, Linux, and Windows (Windows CI manual-only); no Electron/Chromium shell. |
| **IDE** | Full (No AI) | Classic VS Code `1.151.0` workbench with unmodified Bun extension host; AI/MCP/remote removed. |
| **Web** | None | No `wasm32` browser target shipped. |
| **Mobile** | None | No iOS or Android client. |
| **Tablet** | None | No tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Upstream build variable:** `VSCODE_SRC` points to an external compiled `microsoft/vscode` `1.151.0` checkout used at build and unpackaged runtime.
* **Extension telemetry stubbing:** `port/patches/src-extHostInertModules.patch` replaces `@vscode/extension-telemetry` and `vscode-tas-client` with inert no-op modules.
* **Multi-store config:** `extensions.stores` defaults to Open VSX (`port/product.json`) and supports custom VSIX stores.

---

## Core Concepts and Technical Mechanisms

> **Not an ADE:** RSCode explicitly removed **AI chat, coding agents, MCP, Copilot, language models, settings sync, and remote/SSH/WSL** by product decision. It is a native GPU replacement for VS Code's classic editor shell — not an Agentic Development Environment.

### Workspace Layering & `#![forbid(unsafe_code)]` Discipline
* `native/Cargo.toml` splits the codebase into 11 crates (`members = ["crates/*"]`, `exclude = ["vendor"]`).
* Nine crates enforce `#![forbid(unsafe_code)]`: `config` (22 `.rs` files), `diff` (11), `files` (12), `ghostty_vt` (3), `pixeldiff` (2), `search` (9), `storage` (5), `textmate` (8), and `treesitter` (13).
* `unsafe` is confined to OS platform glue inside `app` (891 `.rs` files) and `exthost` (47 `.rs` files), audited by a checked inventory in `docs/memory-safety.md` with `unsafe_op_in_unsafe_fn = "deny"` and `clippy::undocumented_unsafe_blocks = "deny"`.

### Single-Entity `Workbench` & Retained-Mode `PartView`
* `app/src/workbench.rs::Workbench` holds window state as one GPUI entity extended across `app/src/workbench/*.rs`, keeping non-UI models free of GPUI imports for headless unit testing.
* `app/src/workbench/part_view.rs::PartView` caches major layout regions (title bar, activity bar, side bar, editor, panel, auxiliary bar, status bar) on `longbridge/gpui-fast` Retained Mode. Targeted invalidation (`notify_editor_view`, `notify_parts`, `redraw_root`) avoids full-window repaints; `app/src/workbench/part_view/tests.rs` enforces render-count assertions.
* Keystrokes bypass GPUI's default action routing through `app/src/workbench/keyboard.rs::dispatch_key` -> `keybindings.rs::Resolver` + `contextkey.rs` -> `commands.rs::execute_command`.

### Unmodified VS Code Extension Host on Bun
* `port/tools/build/build-exthost` applies 11 patch files from `port/patches/` to an external `microsoft/vscode` `1.151.0` checkout (`upstream/` / `VSCODE_SRC`) and bundles `out-exthost/bootstrap-exthost.js` with `Bun.build`.
* Matches upstream's 13-byte `PersistentProtocol` wire framing (`exthost/src/frame.rs`), RPC proxy IDs (`exthost/src/proxy_ids.rs`), and Unix-socket / named-pipe transport (`exthost/src/pipe.rs`).
* Routes `MainThread*` requests across three paths (`app/src/main_thread_commands.rs::route`, `exthost/src/session.rs`): direct session-thread execution (files, watchers, config, storage, secrets, search), `Path::Blocking` (open document, edits, selections, clipboard), and `Path::Forwarded` (commands, languages, webviews, debug, SCM, terminals).
* Flushes `HostSync` (`app/src/host_sync.rs`) before every reply so edits arrive before dependent responses. Character-to-UTF-16 index conversion happens at this RPC boundary.
* `port/patches/src-extHostInertModules.patch` stubs `@vscode/extension-telemetry` and `vscode-tas-client` to no-op modules.

### Syntax, Diff, Terminal & Multi-Store Extensions
* **Text buffer & tokenization:** `app/src/editor.rs::TextDocument` stores lines as `Vec<String>`. TextMate (`textmate/src/grammar.rs` over patched `onig`) tokenizes visible lines on-frame and remaining lines in 1 ms slices. Tree-sitter (`treesitter/src/`) executes WASM grammars on `wasmtime 48.0.12` (caching compiled modules under `CachedData/tree-sitter`) and stores results in a 2-3 tree (`TokenStore`) with `min_quality` subtree pruning. Documents over 20 MB or 300,000 lines disable both syntax engines (`docs/tree-sitter.md`).
* **Terminal (`ghostty_vt` + Rust PTY):** Wraps `libghostty-vt 1.0.2` via `rokartur/libghostty-rs`. `grid.rs::paint` fetches visible rows in one `viewport_rows` call with no intermediate cell buffer. Three worker threads (`pty-read`, `pty-write`, `pty-wait`) enforce `FlowControl` backpressure (pause >100,000 bytes, resume <5,000 bytes), a 2 ms foreground parse budget (`pty_turn.rs`), and a 4 MiB automatic reply cap (`docs/terminal.md`).
* **Open VSX & Ed25519 VSIX verification:** Defaults to Open VSX (`port/product.json`) and supports multi-store `extensions.stores`. `exthost/src/sign.rs::verify` validates Ed25519 signatures against the public key URL returned by the store response over TLS (no pinned root key or certificate chain).

### Measured M1 Max Benchmarks (`port/results/project/benchmark.md`, `1.151.0.4`, median of 5)

```mermaid
flowchart LR
    Wb["Workbench (Single GPUI Entity)"] --> Pv["PartView Retained Regions"]
    Wb --> Ed["TextDocument (Vec String) + TokenStore"]
    Wb --> Term["ghostty_vt (libghostty-vt 1.0.2)"]
    Wb --> Eh["Bun 1.4.5 Extension Host (13-byte Frame)"]
    Eh --> Vsx["Open VSX / VSIX (Ed25519 TLS)"]
```

---

## Release Notes and Feature Evolution

* **Local audited `main` (`e34b3d0c3cb`, `v1.151.0.4`, `pushed 2026-12-19`, `13,912` stars):** Targets VS Code `1.151.0` under `Apache-2.0` across `11` Rust Edition `2024` crates (`1.100.0`, nine crates enforcing `#![forbid(unsafe_code)]`).
* **Intentional AI/remote removal:** Stripped AI chat, coding agents, MCP, Copilot, settings sync, and SSH/WSL to focus on a native GPU editor shell over `gpui-fast`, `libghostty-vt 1.0.2`, and Bun `1.4.5`.
* **Patch-driven upstream tracking:** Carries `11` patch files against `microsoft/vscode` (`port/patches/`) including inert telemetry stubs.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | File / Env / Symbol | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Upstream build source** | `VSCODE_SRC`, `port/tools/build/build-exthost` | Points to external VS Code `1.151.0` checkout | Self-contained Cargo workspace |
| **Extension stores** | `extensions.stores` (`port/product.json`) | Defaults to Open VSX; Ed25519 check over store TLS URL | Pinned Sigstore/OIDC roots + zip caps |
| **Telemetry stubs** | `port/patches/src-extHostInertModules.patch` | Replaces telemetry packages with no-op modules | Off-by-default local OTLP only |
| **Keybinding pipeline** | `dispatch_key` -> `keybindings.rs::Resolver` + `contextkey.rs` -> `commands.rs::execute_command` | Bypasses default GPUI action routing | Shared `srx-kit` contextkey resolver |
| **Syntax size cutoffs** | `docs/tree-sitter.md`, `CachedData/tree-sitter` | Disables TextMate and Tree-sitter above `20 MB` or `300,000` lines | `ropey` + native `tree-sitter` (`TokenStore`) |
| **Terminal flow control** | `pty_turn.rs`, `FlowControl` | Pause `>100,000` B, resume `<5,000` B, `2 ms` parse slice, `4 MiB` reply cap | `srx-pty` bounded backpressure |

---

## Developer Workflow Analysis

1. **Fast native launch:** Developer opens RSCode (`0.65 s` window, `1.79 s` ready on M1 Max) into Retained-Mode `PartView` regions with minimal idle footprint (`234 MiB`).
2. **Classic keybinding edit loop:** Keystrokes pass through `contextkey.rs` and `Resolver` into `TextDocument` (`Vec<String>`) backed by background TextMate and WASM `TokenStore` highlighting.
3. **Extension-hosted SCM and LSP:** Bun `1.4.5` boots over 13-byte `PersistentProtocol` frames to supply Git, LSP, and Open VSX extensions with telemetry stubbed out.
4. **Local terminal execution:** Embedded `ghostty_vt` pane runs local shells with bounded `FlowControl` backpressure and replays serialized history on reload without AI or remote features.

---

## Empirical Metrics and Benchmarks

Measured M1 Max medians (`port/results/project/benchmark.md`, `1.151.0.4`, median of 5 runs):
* `window_s`: RSCode `0.65 s` vs VS Code `0.87 s` vs Zed `0.61 s`
* `ready_s`: RSCode `1.79 s` vs VS Code `11.99 s` vs Zed `2.36 s`
* `cpu_s`: RSCode `1.41 s` vs VS Code `9.21 s` vs Zed `1.98 s`
* `quit_s`: RSCode `0.12 s` vs VS Code `0.69 s` vs Zed `0.29 s`
* `footprint_mib` at 90 s: RSCode `234 MiB` (`81 MiB` exthost) vs VS Code `741 MiB` (`107 MiB` exthost) vs Zed `176 MiB` (`0 MiB` exthost)
* `rss_mib` at 90 s: RSCode `353 MiB` vs VS Code `1674 MiB` vs Zed `228 MiB`

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Extensions execute inside an unsandboxed Bun `1.4.5` extension host with full host user privileges. Nine of eleven Rust crates enforce `#![forbid(unsafe_code)]`; `unsafe` OS glue is inventoried inside `docs/memory-safety.md`.
* **CVEs and advisories:** No standalone NVD CVE assigned directly to `rokartur/rscode` as of `2026-12-20`. Direct source audit flagged three hardening gaps: `exthost/src/sign.rs` trusts store-returned Ed25519 key URLs over TLS without pinned roots, `exthost/src/zip.rs` omits uncompressed zip-bomb byte caps, and `app/src/main.rs` calls `std::env::set_var` after thread spawn.
* **User and builder pain points:** Coupling builds to external `VSCODE_SRC` (`1.151.0`), Bun `1.4.5`, Node `24`, and Zig `0.17` adds heavy uplift debt across `11` patches; `Vec<String>` disables syntax engines above `20 MB` / `300,000` lines; Windows CI remains manual-only.

---

## Architectural Trade-offs & Limitations

1. **Hard coupling to upstream VS Code & Bun:** Building requires cloning/compiling `microsoft/vscode` `1.151.0` with `pnpm`, plus Bun `1.4.5`, Node.js `24`, and Zig `0.17`. Unpackaged binaries read `upstream/` at runtime for `product.json`, built-in extensions, icons, shell scripts, and webview `pre/index.html`. Each VS Code release demands an uplift across 11 patches and 442 ledger rows.
2. **Zero native Git or LSP in Rust:** `native/crates/*/Cargo.toml` contains no `gix`/`git2` or LSP client. SCM and language intelligence fail completely unless the Bun extension host starts.
3. **Unsandboxed Bun extension host & runtime quirks:** Extensions run with full OS user permissions (`~81 MiB` baseline footprint). Bun lacks `@vscode/native-watchdog` (stuck hosts can outlive the app on macOS), ignores `Error.prepareStackTrace` (`oven-sh/bun#50026`), and lacks `module.registerHooks`, forcing source/loader rewriting shims.
4. **Security hardening gaps:** `exthost/src/sign.rs` relies on TLS to the store without a pinned root key/cert chain; `exthost/src/zip.rs` does not cap total uncompressed bytes against zip bombs; `docs/memory-safety.md` documents `std::env::set_var` after thread spawn (`app/src/main.rs`), uncaught Objective-C selectors (`accessibility.rs`), and KVO swizzling (`touch_bar.rs`).
5. **`Vec<String>` buffer & terminal lifetime:** `Vec<String>` avoids a rope dependency but contributes to the 20 MB / 300k-line syntax cutoff. Terminals spawn inside the app process and do not survive window close/reload (history replays via serialized escapes only).
6. **Removed AI/remote capabilities:** By explicit product decision, RSCode deletes AI chat, agents, MCP, Copilot, language models, and remote/SSH/WSL — the opposite of Sharbh's core ADE scope.
7. **Vendored forks & platform gaps:** Maintains patched copies of `gpui-fast` (5 crates), `libghostty-rs`, `onig`, and `notify`. Uncomposited native webviews require manual `covered` hiding beneath GPUI overlays. Windows CI is manual-only. `docs/webviews.md` has internal inconsistency on Linux Wayland webview support (`supported` returns false despite describing offscreen GTK textures).

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Measured M1 Max efficiency (`234 MiB` footprint vs VS Code `741 MiB`, `1.79 s` ready vs `11.99 s`); `9` of `11` Rust Edition `2024` crates enforce `#![forbid(unsafe_code)]`; Retained-Mode `PartView` caching with render-count tests; `ghostty_vt` `FlowControl` (`100 KB`/`5 KB`, `2 ms` parse slice, `4 MiB` reply cap); telemetry packages stubbed inert. |
| **Weaknesses** | Not an ADE (removed AI chat, agents, MCP, Copilot, settings sync, SSH/WSL); hard build/runtime coupling to external `VSCODE_SRC` (`1.151.0`), Bun `1.4.5`, Node `24`, and Zig `0.17`; zero native Rust Git or LSP; unsandboxed `~81 MiB` Bun extension host; `Vec<String>` buffer hits `20 MB`/`300k`-line syntax cutoff; Windows CI manual-only. |
| **Opportunities** | Developers seeking a fast, zero-AI, zero-telemetry native VS Code shell; selective `Apache-2.0` crate/pattern reuse (`diff`, `TokenStore`, `search`, `pixeldiff`, `PartView`) inside Sharbh with `NOTICE` attribution. |
| **Threats** | Permanent `442`-row uplift burden on every VS Code upstream release; Bun runtime gaps (missing `@vscode/native-watchdog`, `oven-sh/bun#50026`); four vendored forks (`gpui-fast`, `libghostty-rs`, `onig`, `notify`); `exthost` Ed25519 key URLs without pinned roots and missing zip-bomb byte caps. |

### Strategic Takeaways

* **SO:** Adopt RSCode's `PartView` invalidation discipline, `#![forbid(unsafe_code)]` leaf layout, and `FlowControl` limits inside Sharbh's native `srx-kit` and `srx-pty`.
* **WO:** Eliminate the `81 MiB` Bun host and `VSCODE_SRC` uplift debt by shipping native Rust Git 3.0, LSP, and DAP inside `srx-vcs` and `srx-index`.
* **ST:** Replace `Vec<String>` with `ropey` typed offsets and enforce pinned Sigstore/OIDC roots plus zip-bomb caps for extensions.
* **WT:** Keep Sharbh focused on full 16-track ADE workflows rather than maintaining a patched classic VS Code shell.

---

## Competitive Positioning and TCO

| Dimension | RSCode (`rokartur/rscode`) | Direct Category Rivals (`VS Code`, `Zed`, `Cursor`) | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `Apache-2.0` OSS; zero AI inference cost | VS Code free OSS core; Cursor commercial tiers (`Undisclosed`) | `MIT` free core; BYOK or local weights only |
| **Idle Footprint** | `234 MiB` footprint / `353 MiB` RSS (90 s M1 Max) | VS Code `741 MiB` / `1,674 MiB`; Zed `176 MiB` / `228 MiB` | `<50 MB` `srxd` + `<=250 MiB` `srx-ui` target |
| **Offline / Air-Gap** | Local editing works offline; zero AI/remote features | VS Code local; Cursor cloud-coupled | `AirgapLocal` default with full local ADE |
| **Extensibility** | Unmodified VS Code extensions via Open VSX / Bun `1.4.5` | VS Code Marketplace; Zed WASM extensions | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | `Apache-2.0` (+ VS Code `MIT` notice); 4 vendored forks | VS Code `MIT` binary wrapper; Zed `GPL`/`AGPL` parts; Cursor proprietary | `MIT` core + clean `deny.toml` allowlist |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Performance-Focused Developer** | Open familiar VS Code workspaces quickly without Electron RAM bloat. | Zero AI/agents, zero SSH/WSL, `20 MB` syntax cutoff, manual Windows builds. | Existing VS Code extensions, themes, and keybinding JSON habits. | Native `gpui` + `ropey` editor with `PartView` speed and full ADE workflows. |
| **Telemetry-Averse Engineer** | Run classic extensions locally with telemetry stubbed out. | Still trusts Open VSX extensions inside an unsandboxed Bun host. | Open VSX extension reliance and `extensions.stores` settings. | Pinned `sigstore` verification, `WASI 0.3` sandbox, and off-by-default OTLP. |
| **Rust Systems Builder** | Study clean `#![forbid(unsafe_code)]` GPUI workbench patterns. | `VSCODE_SRC` and 4-language toolchain (`Rust`, `Bun`, `Node`, `Zig`) slow builds. | Fork maintenance across `11` VS Code patches and `442` rows. | Single self-contained Rust workspace (`Edition 2024`, zero Bun/Node core). |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Compromised extension store serves spoofed Ed25519 key URL over valid TLS. | `exthost/src/sign.rs::verify` checks Ed25519 signatures via TLS URL. | No pinned root key or certificate chain. |
| **Tampering** | Malicious VSIX archive unpacks zip bomb or modifies local workspace files. | `9` of `11` Rust crates enforce `#![forbid(unsafe_code)]`; inventory in `docs/memory-safety.md`. | `exthost/src/zip.rs` lacks total uncompressed byte cap; unsandboxed Bun host. |
| **Repudiation** | Extension performs silent filesystem or secret-store writes without audit trail. | Telemetry packages replaced with inert no-op modules. | Zero append-only extension action audit ledger. |
| **Information Disclosure** | Untrusted extension exfiltrates files or environment variables. | Removed cloud settings sync and telemetry modules. | Bun extension host runs with full host OS user privileges. |
| **Denial of Service** | Giant file (`>20 MB`) or PTY flood stalls UI rendering. | Syntax disables past `20 MB` / `300k` lines; PTY `FlowControl` + `2 ms` parse slice + `4 MiB` reply cap. | Stuck Bun host lacks `@vscode/native-watchdog` on macOS and can linger. |
| **Elevation of Privilege** | Unsafe memory/env race or malicious extension executes host commands. | `unsafe_op_in_unsafe_fn = "deny"` and documented unsafe inventory. | `std::env::set_var` after thread spawn (`app/src/main.rs`); uncaught Obj-C selectors. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Bun extension host crash or hang** | High | Medium | All Git, LSP, and extension features | IPC pipe EOF on 13-byte `PersistentProtocol` | Manual reload; macOS lacks `@vscode/native-watchdog` cleanup. |
| **Window close or reload** | Medium | High | All active embedded terminals | Process exit event | Replays serialized escape history only; live PTYs die. |
| **Large file syntax cutoff** | Low | Medium | Files `>20 MB` or `>300,000` lines | Size/line guard (`docs/tree-sitter.md`) | Plain unhighlighted view fallback. |
| **Upstream VS Code release drift** | Medium | High | Build compatibility across `11` patches | Manual uplift audit (`442` ledger rows) | Re-apply patches and rebuild `out-exthost/bootstrap-exthost.js`. |
| **Uncomposited webview z-order leak** | Low | Medium | Overlays under native OS webviews | Manual `covered` visibility checks | Hide OS webview beneath active GPUI overlay. |
| **Windows platform regression** | Medium | Medium | Windows desktop users | Manual-only Windows CI | Patch release after manual reproduction. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Performance-focused VS Code users and telemetry-averse engineers who explicitly reject AI chat, agents, MCP, and cloud sync. Appeals to Rust builders studying clean `#![forbid(unsafe_code)]` GPUI architecture. |
| **Positioning & Messaging** | Frames RSCode as a native GPU replacement for classic VS Code `1.151.0` without Electron bloat or telemetry. Highlights M1 Max medians (`234 MiB` footprint vs. VS Code `741 MiB`, `1.79 s` ready vs. `11.99 s`). |
| **Distribution & Acquisition Channels** | Spreads through `14,340` GitHub stars (`rokartur/rscode`, `v1.151.0.5`) and native macOS/Linux/Windows builds (Windows CI manual-only). Benchmarks against VS Code and Zed drive developer shares. |
| **Pricing, Packaging & Monetization** | Ships completely free under `Apache-2.0` (preserving VS Code `MIT` credit in `NOTICE.txt`). No commercial tier, hosted cloud, or paid support offering is disclosed (`Undisclosed`). |
| **Sales Motion & Adoption Loop** | Zero-friction adoption for classic VS Code users via Open VSX (`extensions.stores`) and familiar `contextkey` keybindings. Inert telemetry patches reinforce trust during initial evaluation. |
| **Ecosystem, Partnerships & Moats** | Compatibility with unmodified VS Code extensions through Bun `1.4.5` (`13-byte` `PersistentProtocol`) preserves marketplace value. Vendored forks (`gpui-fast`, `libghostty-rs`, `onig`, `notify`) carry maintenance weight. |
| **Retention, Expansion & Risks** | Fast startup and lower RAM retain minimalist editors. Hard `VSCODE_SRC` build coupling (`442` ledger rows), missing AI/SSH/WSL, `20 MB`/`300,000`-line syntax cutoffs, and unsandboxed Bun hosts limit long-term enterprise fit. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Target engineers who outgrow a zero-AI, zero-SSH shell or resist maintaining `11` VS Code patches across `VSCODE_SRC`, Bun `1.4.5`, Node `24`, and Zig `0.17`. Win teams that need native Git, LSP, and remote devboxes.
* **Migration & proof-of-value:** Study RSCode's `Apache-2.0` leaf crates (`diff` -> `srx-editor::diff`, `TokenStore`, `WorkspaceSearch`, `pixeldiff` -> `srx-drive`) and `PartView` patterns in `srx-kit` (`ADR-0001`, `ADR-0002`, `FF-014`). Prove fast startup inside `srx-ui` alongside `srx-vcs` and `srx-index`.
* **Counter-messaging:** Offer `PartView`-class GPU responsiveness without deleting AI, MCP, or SSH/WSL workflows. Keep a single self-contained `MIT` Rust workspace with `ropey` buffers, pinned extension signatures, and `WASI 0.3` sandboxing.

---

## How Sharbh Surpasses or Uses This

### What Makes RSCode Effective Today
* Records lower memory footprint and startup latency than VS Code on M1 Max hardware (median 90 s footprint `234 MiB` vs VS Code `741 MiB`, startup ready `1.79 s` vs `11.99 s`).
* Crate isolation: 9 of 11 crates enforce `#![forbid(unsafe_code)]`, with `unsafe` OS glue tracked in a checked inventory (`docs/memory-safety.md`).
* Retained-mode `PartView` caching with render-count regression tests, `ghostty_vt` terminal `FlowControl` (100 KB/5 KB + 2 ms parse slice + 4 MiB reply cap), and background WASM `TokenStore` 2-3 tree caching.

### How Sharbh Outperforms and Replaces It in Pure Rust
* **Full 16-track ADE, not just an editor:** Sharbh ships native multi-agent worktree orchestration, GPU mux/PTY persistence (`srx-pty`), built-in text/audio/video/CRDT collaboration, blind-holdout Software Factory verification, local LLM routing, voice dictation, and CNCF/K8s scale-out.
* **Native Rust Git 3.0 & LSP/DAP with zero Bun overhead:** Eliminates the `81 MiB` Bun extension host entirely for core coding workflows; Git/LSP/DAP run natively without waiting for JS extensions to activate.
* **Rope/SumTree text buffer instead of `Vec<String>`:** Targets files larger than RSCode's 20 MB / 300k-line syntax cutoff by replacing `Vec<String>` with `ropey` (unbenchmarked target) using typed `ByteOffset`/`CharOffset`/`Utf16UnitOffset` conversions.
* **Crash-surviving PTYs & stronger supply-chain signing:** `srx-pty` outlives UI/daemon restarts; extension signing uses pinned Sigstore/OIDC roots and zip-bomb inflated-byte caps.
* **Selective Apache-2.0 crate/pattern study:** `v0.1.0` ports `diff` (0 deps -> `srx-editor::diff` over `ropey`), `treesitter` `TokenStore` (native compiled `tree-sitter` only, zero `wasmtime`), `search` matchers (`WorkspaceSearch`), `pixeldiff` (dev/CI `srx-drive`), and `PartView`/keybinding/contextkey patterns (`srx-kit` over upstream `gpui`, `ADR-0001`, `ADR-0002`, `FF-014`) with `NOTICE` attribution. Core Sharbh code stays `MIT`. Sharbh bans porting `textmate`/C `onig`, `gpui-fast` `OFL-1.1` fonts, `exthost`, `storage`, `config` precedence, and `treesitter`'s `wasmtime` path.

### Structural Weaknesses Sharbh Refuses to Inherit
* Zero AI, agent, MCP, or remote/SSH capabilities.
* Build/runtime coupling to an external compiled `microsoft/vscode` checkout (`VSCODE_SRC`) and permanent 442-unit upstream uplift debt.
* Unsandboxed Bun `1.4.5` extension host (`~81 MiB`, no macOS watchdog, `Error.prepareStackTrace` bug) and zero native Git/LSP in Rust.
* `Vec<String>` editor storage, single-struct monolithic `Workbench`, four vendored forks, and OS-view webviews requiring manual `covered` hiding.

---

## Primary Sources

* [RSCode GitHub Repository](https://github.com/rokartur/rscode)
* [RSCode Releases (`v1.151.0.4`)](https://github.com/rokartur/rscode/releases)
* [RSCode Source Checkout (`port/results/project/benchmark.md`)](https://github.com/rokartur/rscode/blob/main/port/results/project/benchmark.md)
* [RSCode Memory Safety Inventory](https://github.com/rokartur/rscode/blob/main/docs/memory-safety.md)

---

## Cross-References

* [ADE Landscape Matrix](../../design/landscape.md) (Sections 3, 17.1)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
