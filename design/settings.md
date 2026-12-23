# Cross-ADE Application Settings, Defaults, and Keybindings Matrix

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Active Synthesis Reference
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Cross-References:** [Design Directory Index](../dossiers/README.md) | [Developer Journeys](./journeys.md) | [Sharbh Concept Brief](./sharbh.md) | [Sensible Defaults](../features/defaults.md) | [Security Spec](../specs/sandbox.md) | [Kernel Spec](../specs/kernel.md)

This document synthesizes live-verified application settings, configuration precedence orders, fail-closed defaults, trust scopes, and keybindings across Tier-1 ADE rivals, terminals, editors, orchestrators, foundation protocols, and the expanded multi-wave dossier catalog (`dossiers/README.md`). It maps each proven setting category to Sharbh's canonical `.srx/config.toml` contract.

---

## Configuration Precedence Architecture

```mermaid
flowchart LR
    Managed["1. Managed Enterprise Lock (read-only)"] --> Cli["2. CLI Flags (--config / --mode)"]
    Cli --> Env["3. Allowlisted Env Vars"]
    Env --> User["4. User Global (~/.srx/config.toml)"]
    User --> RepoLocal["5. Repo Local (.srx/config.local.toml, trusted)"]
    RepoLocal --> RepoShared["6. Repo Shared (.srx/config.toml, trusted)"]
    RepoShared --> Defaults["7. Built-In Fail-Closed Defaults"]
```

Untrusted repository files never relax sandbox boundaries, never execute hooks, and never redirect provider base URLs before explicit cryptographic trust approval.

### Precedence Comparison Across ADEs

| Tool | Config Files & Format | Precedence (Highest to Lowest) | Inspection Command | Repo Trust Gate |
| :--- | :--- | :--- | :--- | :--- |
| **Cursor** | `.cursor/mcp.json`, `~/.cursor/mcp.json`, `CURSOR_CONFIG_DIR` | Org Dashboard -> User -> Repo | UI Settings | Partial (historical `CVE-2025-54135` dotfile write) |
| **Claude Code** | `managed-settings.json`, `.claude/settings.local.json`, `.claude/settings.json`, `~/.claude/settings.json` | Managed -> CLI -> Repo Local -> Repo Shared -> User | `claude doctor` | Prompt (`CVE-2025-59536` pre-trust regression patched) |
| **Codex CLI / App** | `~/.codex/config.toml`, `.codex/config.toml` | Managed -> CLI -> User -> Trusted Repo | CLI flags + validation | Explicit trust or `--trust` (`CVE-2026-19592`) |
| **Windsurf / Devin** | `.windsurfrules`, `.windsurf/rules/`, `.devin/rules/` | Org -> User -> Repo Rules (`Always On`/`Glob`/`Model`/`Manual`) | `Settings -> AI Rules` | Partial |
| **Antigravity 2.0** | `.agents/` (`rules`, `skills`, `hooks.json`) | Enterprise Policy -> User -> Repo | Settings Search | Preset (`Request Review` default) |
| **Zed** | `~/.config/zed/settings.json`, `.zed/settings.json`, `keymap.json` | User/Project Settings + `agent.profiles` | `agent: open settings` | Profile + `tool_permissions.default = "confirm"` |
| **Ghostty** | `~/.config/ghostty/config.ghostty` (`key = value`) | CLI -> User Config -> Defaults | `ghostty +show-config --default --docs` | N/A (terminal emulator) |
| **Conductor** | `~/conductor/workspaces/...`, `conductor.json` | Local App Settings -> Repo `conductor.json` | Settings UI | Weak (setup scripts run on create) |
| **Superset / Paradev** | `.superset/config.json` / `.paradev/config.json` | App Settings -> Repo Lifecycle Hooks | Settings UI | Weak (`setup`/`run`/`teardown` scripts) |
| **OpenCode v2.6** | `~/.config/opencode/opencode.json`, `opencode.json`, `cli.json` | Org `policies` -> Repo -> User -> Defaults | JSON Schema (`$schema`) | Ordered `permissions[]` (`last match wins`) |
| **Grok Build** | `~/.grok/config.toml` | CLI -> Env -> User -> Managed Defaults | `grok inspect` | Inline modal prompts |
| **Kiro** | `.kiro/specs/`, `.kiro/steering/`, `.kiro/hooks/` | Workspace -> User `~/.kiro/` -> Defaults | UI + `kiro` CLI V3+ | `Autopilot` vs. `Supervised` + allow/deny rules |
| **Cline** | `.clinerules`, `cline_mcp_settings.json`, `AGENTS.md` | CLI Flags -> Workspace -> Global -> Defaults | IDE Settings UI | IDE toggles default off; CLI auto-approves unless `--auto-approve false` |
| **Gemini CLI** | `~/.gemini/settings.json`, `.gemini/settings.json`, `GEMINI.md` | `-s` Flag -> `GEMINI_SANDBOX` -> Workspace -> User | `/settings` | `tools.sandbox` + `BeforeTool` exit `2` hard-block |
| **Goose** | `~/.config/goose/config.yaml`, `permission.yaml`, `secrets.yaml` | `GOOSE_MODE` / CLI -> User YAML -> Defaults | `goose recipe validate` | Default `auto` (`approve` / `smart_approve` opt-in) |
| **Aider** | `~/.aider.conf.yml`, `<repo>/.aider.conf.yml`, `<cwd>/.aider.conf.yml` | CLI -> CWD -> Repo Root -> User -> Defaults | CLI flags | No OS sandbox; auto-commits each turn |
| **Warp** | `WARP.md`, `AGENTS.md`, execution profiles | Denylist -> Profile -> User -> Defaults | `warp agent profile list` | `always_ask` for live-process typing & child spawns |
| **Zellij** | `config.kdl`, KDL layouts | CLI `--layout-string` -> `config.kdl` -> Defaults | `Ctrl+o` then `c` wizard | WASM manifest permission prompts |
| **GitButler** | Tauri UI lanes, `but` CLI, forge settings | CLI -> Repo Lane State -> App Settings | `but oplog` | `FSL-1.1-MIT`; local user privileges |
| **Gas Town / Beads** | Per-rig `settings/config.json`, Dolt DB, `.claude/settings.json`, `.github/hooks/gastown.json` | CLI (`gt`/`bd`) -> Rig Config -> Hook Defaults | `gt agents`, `bd show <id>` | None (host user privileges across `20`–`30` CLIs) |
| **Hermes Agent** | `~/.hermes/config.yaml`, `MEMORY.md`, `USER.md` | CLI Flags -> Profile `-p` -> `config.yaml` -> Defaults | `hermes config show` | `--safe-mode`, `allow_admin_from` gateway guard |
| **Alacritty** | `alacritty.toml`, `/etc/alacritty/alacritty.toml` | CLI `-o` -> User TOML -> System TOML -> Defaults | `alacritty msg get-config` | N/A (terminal emulator) |
| **Jujutsu (`jj`)** | `~/.config/jj/config.toml` (`%APPDATA%\jj\config.toml`) | CLI -> Repo -> User TOML -> Defaults | `jj config list` | Immutable-commit guard on `jj git push` |
| **RSCode** | `port/product.json` (`extensions.stores`), `VSCODE_SRC` | Runtime Flags -> Product Config -> Defaults | Build/patch inventory | Unsandboxed Bun `1.4.5` host; telemetry stubbed |
| **Copilot CLI** | `~/.copilot/config.json`, `mcp-config.json`, `.mcp.json` | CLI (`--host`/`--global`) -> `COPILOT_HOME` -> Defaults | `copilot mcp add` | `trustedFolders` directory list |
| **Kilo Code** | `~/.config/kilo/kilo.jsonc`, `./kilo.jsonc`, `.kilo/agents/*.md` | CLI -> Project JSONC -> Global JSONC -> Defaults | `kilo serve` | `kilo.jsonc` glob/tool auto-approve rules |
| **Amp** | `~/.config/amp/settings.json`, `.amp/settings.json` | Workspace (to Git root) -> User JSON -> Defaults | `amp config edit` | Hosted `Orbs` / proprietary boundary |
| **Augment CLI (`auggie`)** | `~/.augment`, `.augment/agents/` | CLI Flags -> Workspace -> Cache Dir -> Defaults | `--augment-cache-dir` | Folder-trust gating; external sandbox advised |
| **Factory Droid** | `~/.factory/settings.json`, `settings.local.json`, `AGENTS.md` | CLI `--auto` -> Project Local -> User -> Defaults | `/settings` | Tiered `--auto low\|medium\|high` (app-level) |
| **OpenHands** | `config.toml`, `~/.openhands/` (`agent_settings.json`, `mcp.json`) | Env (`SANDBOX_*`) -> CLI -> `config.toml` -> Defaults | `sbx settings ls` | Opt-in Docker/K8s (`local` by default in V1) |
| **Pi** | `pi install` packs, `--mode rpc` | CLI Flags -> Extensions -> Minimal Defaults | `/tree`, `/fork` | None by default (external packs) |
| **Helix** | `~/.config/helix/config.toml`, `.helix/languages.toml` | Project `.helix/` -> User TOML -> Defaults | `hx --health` | N/A (LSP subprocess trust) |
| **cmux** | `~/.config/ghostty/config`, `~/.config/cmux/cmux.json` | CLI -> App JSON -> Ghostty Config -> Defaults | `cmux capabilities --json` | `CMUX_SOCKET_MODE=cmuxOnly` default |
| **CodeRabbit** | `.coderabbit.yaml`, `AGENTS.md`, `CLAUDE.md` | Org -> `.coderabbit.yaml` -> `Learnings` -> Defaults | `coderabbit review --agent` | Cloud egress; sandboxed static linters |
| **Graphite** | `gt` CLI, GitHub webhooks | CLI -> Cloud Stack State -> Defaults | `gt sync` | Proprietary SaaS account gate |
| **DevPod** | `.devcontainer/devcontainer.json`, `provider.yaml` | CLI Flags -> `devcontainer.json` -> Auto-detect | `devpod provider add` | Unsigned `/tmp/devpod/agent` injection |
| **Neovim** | `init.lua`, `vim.lsp.config.<server>` | CLI (`--headless`, `--listen`) -> `init.lua` -> Defaults | `nvim --headless` / `vim.lsp.config` | None (unsandboxed LuaJIT plugins) |
| **Kitty** | `kitty.conf` | CLI (`kitty @`) -> `kitty.conf` -> Defaults | `kitty @ --to` | `allow_remote_control socket` opt-in |
| **Rio** | `~/.config/rio/config.toml` | CLI -> User TOML (live reload) -> Defaults | Live config reload | N/A (terminal emulator) |
| **OpenClaw** | `~/.openclaw/openclaw.json` (JSON5 + strict Zod) | CLI (`--profile`, `--dry-run`) -> `openclaw.json` -> Defaults | `openclaw config validate` | `gateway.bind="127.0.0.1"` + channel allowlists |
| **`mistral.rs`** | `mistralrs serve` flags (`--isq`, `--port`) | CLI Flags -> Model Config -> Defaults | `mistralrs serve` endpoints | Built-in server tools disabled in Sharbh |
| **DeepSeek Harness (`dsh`)** | `Minimal`/`Standard`/`Code`/`Creator` presets, `Cordis` plugins | Preset -> `Cordis` Mounted Plugins -> Defaults | `tool-cordis` introspection | Swappable sandbox plugin risk |
| **GitHub Spec Kit (`specify`)** | `.specify/memory/constitution.md`, `.specify/templates/` | CLI (`--integration`, `--non-interactive`, `--script sh\|ps\|py`) -> `.specify/` | `specify init` | Unsandboxed `.specify/scripts/` helpers |
| **OpenSpec** | `openspec/specs/`, `openspec/changes/`, `openspec preset`, `openspec store` | Store / Preset -> Active Delta -> Specs | `openspec validate` / `view` | Manual archival discipline |
| **T3 Code (`t3`)** | `t3.json`, `<worktree>/.t3/userdata` | CLI (`t3 serve`) -> `T3CODE_PORT=3773`/`T3CODE_HOST` -> `t3.json` | `t3 status --json` | `Require approval for new devices` (hooks unsandboxed) |
| **Ollama** | `Modelfile`, `OLLAMA_MODELS` | `OLLAMA_HOST=127.0.0.1:11434`, `OLLAMA_NUM_PARALLEL`, `OLLAMA_MAX_QUEUE=512` | `ollama ps` | Loopback default (`launchctl`/`systemd` env) |
| **`llama.cpp` (`llama-server`)** | CLI flags + GGUF metadata | `--host 127.0.0.1`, `--port 8080`, `--ctx-size`, `--parallel`, `--n-gpu-layers`, `--jinja` | `llama-server --help` | Loopback recommended (no LAN auth) |
| **RTK (`rtk`)** | `~/.config/rtk/config.toml` (`exclude_commands`) | CLI (`rtk init -g --dry-run`) -> `PreToolUse` Hook -> `config.toml` | `rtk gain --history` | Shell-only (lossy truncation without raw CAS) |
| **Serena** | `~/.serena/serena_config.yml` | CLI (`--context`, `--project-from-cwd`, `--transport`) -> YAML -> Defaults | `serena start-mcp-server --help` | None (unsandboxed LSP edits) |
| **vLLM (`vllm serve`)** | CLI flags + env vars | `--structured-outputs-config.backend`, `--enable-prefix-caching`, `--api-key` | `/metrics` endpoint | Explicit `--api-key` or reverse-proxy mTLS |
| **Trivy / Gitleaks** | `.gitleaks.toml`, `.gitleaksignore` | CLI (`--offline-scan`, `--redact`, `--format sarif`) -> Repo Rules | `trivy --help` / `gitleaks --help` | `TrustRank::RepoUnverified` on suppressions |
| **Promptfoo / Langfuse** | `promptfooconfig.yaml`, env vars | `PROMPTFOO_DISABLE_TELEMETRY=1`; `OTEL_EXPORTER_OTLP_ENDPOINT=/api/public/otel` | `promptfoo view` | `x-langfuse-ingestion-version=4` + redaction |
| **`AGENTS.md` / EGM** | `AGENTS.md`, nested `<pkg>/AGENTS.md`, 7 `egm-*` skills | Root -> Nested Package -> Defaults | `cargo xtask flow agents check` | `TrustRank::RepoUnverified`; empty-transcript Goldfish |
| **Headroom / Caveman** | `headroom proxy` (`8787`), `@caveman-ai/cli` (`lite`/`full`/`ultra`) | CLI Flags (`--budget`, `--no-ccr`) -> Proxy -> Defaults | `headroom wrap` | SQLite `ccr` + `caveman_retrieve` (no proxy hop in Sharbh) |
| **Repomix** | `repomix.config.json`, `.repomixignore` | CLI (`--compress`, `--style`, `--no-security-check`) -> Config | `repomix --help` | `Secretlint` default-on (opt-out risk) |
| **Letta / Temporal** | `LETTA_PG_URI`, `LETTA_BASE_URL`; `DataConverter` codec | Env / CLI (`8283` / `start-dev`) -> DB Persistence | `letta server --help` | `Core Memory` poison risk; unencrypted history default |
| **Strix / DuckDB** | `STRIX_LLM`, `LLM_API_KEY`; `libduckdb-sys` features | CLI (`--target`, `--scan-mode -n`); Cargo `bundled` | `strix --help` | Isolated container PoC; `httpfs` disabled (no OpenSSL) |
| **`ast-grep` / `harper-core`** | `sgconfig.yml` (`ruleDirs`, `testConfigs`, `utilDirs`); `concurrent`, `harper-ignore` | CLI (`--rule` vs. `--config`, `-U`) -> YAML Rules; Dialect (`US`/`UK`/`CA`/`AU`/`IN`) | `sg scan --json=stream` / `harper-cli` | Mandatory `stopBy`/regex timeout; offline FST checks |
| **`wasmtime` / `rmcp`** | WIT contracts, `wasm32-wasip2`/`wasip3`; Cargo `server`/`client`/`macros`/`transport-*` | Host `Cedar` Grants -> Dual-World `0.3`/`0.2` -> Fuel/Memory Caps; `MSRV 1.88.0` | `wasmtime run` / `serve` | Realpath guard (`CVE-2026-138334`); single `AgentPolicyGate` |
| **`sherpa-onnx` / Silero / Kokoro** | Provider strings, `VADIterator` thresholds, `54+` preset voices | `ResourceLeaseBroker` -> `.srx/voice.yaml` -> Pinned `.onnx` SHA-256 | `srx-voice` lazy worker | Zero bundled `GPL-3.0` `espeak-ng`; local-only PCM |
| **`OSV-Scanner` / Z3** | `osv-scanner.toml`, offline DB; `-T:<sec>`, `-memory:<mb>`, tactics | `AirgapLocal` Offline Mirror -> `OSV-Scalibr` V2; Out-of-Process SMT Bounds | `osv-scanner scan` / `z3` | Zero `osv.dev` package leaks; dual-solver `cvc5` option |
| **`ort` / `fastembed-rs` / `Parakeet-TDT`** | `api-17..24`, `load-dynamic`, `ORT_DYLIB_PATH`, `INT8` cache | Single `srx-onnx` Pin -> Offline `libonnxruntime` -> `ResourceLeaseBroker` TTL | `srx-onnx` / `srx-voice` | `download-binaries` disabled; `CC-BY-4.0` external weights |
| **`AccessKit` / `webrtc-rs`** | `TreeUpdate` coalescing, `Role::PasswordInput`; ICE/DTLS/SCTP modes | Lazy OS AT Activation; `Srx::Peer` + `Cedar` -> `collab-livekit` split | `srx-ui` / `srx-collab` | `~10–30 Hz` AT throttle; airlocked `rustls` sockets |
| **`BAML`** | `.baml`, `baml-bridge`, `$BAML_HOME/bridges`, `BAML_BRIDGE_DISABLE_DOWNLOAD=1` | CI Pre-Warm -> Offline Lock -> `srx-llm` Single `LlmTransport` | `srx-agent` parser | Blocks runtime downloads; bypasses BAML HTTP client |
| **`RustSec` / `Proptest` / `Bolero` / `Turmoil` / `SQLx` / `async-nats` / `kube-rs`** | `deny.toml`, `PROPTEST_CASES`, `TURMOIL_SEED`, `SQLX_OFFLINE=true`, NKey/JWT, `KUBECONFIG` | Offline `advisory-db` -> Dev-Only DST -> Optional `srx-cluster` (`rustls`) | `cargo audit --no-fetch` / `srx verify --dst` | Zero `bolero-kani` CBMC; `cargo tree` keeps `srxd` clean |
| **`llguidance` / `genai`** | `toktrie`, `--grammar-backend llguidance`, `-DLLAMA_LLGUIDANCE=ON`; `AuthResolver`, `ServiceTargetResolver` | Schema Cap -> `GrammarConstraint` -> `AgentPolicyGate`; `rustls`-Only Proxy | `srx-llm` | Syntax-only decode; raw API keys blocked in workers |
| **`SCIP` / `LSP 3.18` / `DAP` / `OSC 133/7501/7577`** | `index.scip`, `positionEncoding: "utf-8"`, `textDocument/diagnostic`, `4,096`-byte OSC cap | `ResourceLeaseBroker` -> `srx-sandbox` -> Display-Only OSC Trust | `rust-analyzer scip .` / `srx-pty` | Never auto-exec `OSC 7577` or auth on `OSC 7501` |
| **`OTel GenAI` / `Sigstore` / `Hybrid BM25+Vec+RRF`** | `OTEL_EXPORTER_OTLP_ENDPOINT`, `--new-bundle-format`, `--certificate-identity`, `RRF k=60` | Local JSONL/`SSHSIG` Default -> Opt-In `OTLP`/`Rekor v2` -> `MATCH` Escaper | `weaver registry check` / `cosign` | Content events off; zero public log leak by default |
| **`Tear` / `LiveKit` / `Diesel` / `SeaORM`** | `TEAR_CHANNEL_*`, `--replay <token>`, `LK_CUSTOM_WEBRTC`, `diesel.toml`, `DATABASE_URL` | `[dev-dependencies]` DST -> Default-Off `collab-livekit` -> Ephemeral DB | `tear view` / `diesel_cli` / `sea-orm-cli` | Hermetic SDK; no sync Diesel or proc-macro ORM in `srxd` |
| **`rqbit` / Radicle / `DESIGN.md`** | `--upnp-port-forward`, `BEP 27` `private=1`; `refs/cobs/...`, `did:key`; `DESIGN.md` YAML (`colors`/`typography`/`rounded`/`spacing`) | `BlobSwarm` (`iroh-blobs` + `librqbit` `v9.1.0`); Signed CRDT `RID` Quorum; `DESIGN.md` Contract | `rqbit` / `rad` / `srx-lint` | No public `DHT`/`PEX` leak on private swarms; no official `DESIGN.md` linter |
| **`agtx` / `psychoscript` / `whisper-rs`** | `~/.config/agtx/`, `agtx mcp-serve`; `Runtime.make()`, `timeoutMs`, `maxOutputBytes`; Cargo `metal`/`cuda`/`vulkan`/`coreml` | SQLite Blackboard -> `tmux`; Zero-Ambient-Global Bytecode VM; `WhisperContext` + `Silero VAD` | `agtx` / `toBytes` / `whisper.cpp` | GitHub `whisper-rs` archived `2025-07-30` (Codeberg); prefer `sherpa-onnx` |
| **`opencode-pty` / Jan / Context Mode** | `packages/process-daemon/`, `8 KiB`/`1 ms`, `env` map; `v0.8.8` `Trusted Hosts`; `~/.context-mode/context.db`, `PreCompact` | Controller Order -> `user_title` -> `OSC 0/2`; `Trusted Hosts` -> `llama.cpp`; Hook -> `FTS5`/`BM25` | `@opencode/pty` / `jan.ai` / `ctx_doctor` | No Zig default in `srx-pty`; `Jan` SPDX `NOASSERTION`; `context-mode` `ELv2` |
| **LangGraph / OMC / OMX** | `langgraph 1.3.5` `interrupt()`, `DBOS` Postgres; `.omc`, `hooks/hooks.json`; `.omx/`, `.codex/hooks.json`, `$TMUX` | Graph State -> Checkpoints; `.omc-workspace` -> `/team`; `omx setup` -> `$deep-interview`/`$team` | `langgraph dev` / `omx doctor` | No Postgres sidecar, startup npm pings, or flat-file `.omx/` writer races |
| **Open Design / Codewhale / Paseo** | `DESIGN.md`, `manifest.json`, `tokens.css`, `OD_API_TOKEN`; `prefer_bwrap`, `codewhale exec`; `PASEO_PASSWORD`, `port 6767` | Contract -> `od` SSE; Seatbelt / Landlock + `bwrap`; Local Daemon -> Docker WS | `od mcp` / `codewhale exec` / `@getpaseo/cli` | No loopback bearer token or static `PASEO_PASSWORD`; Windows sandbox gap in Codewhale; Paseo SPDX `NOASSERTION` |
| **LazyVim / Doom Emacs / WaveTerm** | `lazyvim.json`, `lazy-lock.json`, `:Mason`; `init.el`, `packages.el`; `WAVETERM_HOME`, `waveterm.authkey` (`0600`), `widgets.json` | User Overrides -> `:LazyExtras`; `doom sync --env` -> `:pin`; `WAVETERM_HOME` -> `X-AuthKey` | `:LazyExtras` / `doom doctor` / `wsh editconfig` | No unverified `:Mason` pulls, `GPL-3.0` Emacs runtime, or flat `waveterm.authkey` RPC |
| **Compound Engineering / Skyvern / `jcode`** | `docs/solutions/`, `CLAUDE.md`; `skyvern run server`, JSON Schema; `crates/jcode-harness-api`, `agentgrep` | `/ce-plan` -> `docs/solutions/`; Vision Loop -> Schema; Socket NDJSON -> Daemon | `/ce-compound` / `skyvern run` / `agentgrep` | Human-gate `.srx/taste.md`; `AGPL-3.0` Skyvern excluded; ban live self-edit hot reloads |
| **Pipecat / Orchestrator.inc / Plandex** | `DAILY_API_KEY`, `LIVEKIT_URL`, `InterruptionFrame`; Worktree Kanban + QR mobile; `Docker Compose`, `PostgreSQL`, JSON model packs | Priority Control Frame -> FIFO Media; Coordinator -> 35+ CLIs; Model Pack -> Diff Sandbox | `pipecat` / Kanban UI / `plandex diff` | Local `srx-voice` offline default; no unmanaged CLI fleet or `Postgres` staging stack |
| **`llmfit` / `omlx` / `vllm-mlx` / `mlxcel`** | `~/.omlx/settings.json`; `llmfit recommend --json --use-case`; `vllm-mlx --kv-bits`; `mlxcel tune`, `/v1/settings` | CLI -> External App Config -> Defaults | `llmfit recommend` / `omlx serve` / `mlxcel tune` | Loopback-only probe (`crates/srx-llm/src/probe.rs`, `fit.rs`, `CalibrationStore` v2); external configs stay untrusted |
| **`ramalama` / `docker-model-runner` / `ktransformers` / `ik-llama-cpp`** | `ramalama -p 8080..8090` (`--host 127.0.0.1`); `docker model install-runner --port 12434 --tls-port 12444 --host 127.0.0.1`; `ktransformers config.yaml` (`mode: "long_context"`, `chunk_size`, `max_seq_len`); `ik-llama-cpp` (`-fa`, `-mla`, `--cuda-quantize`) | CLI / YAML -> Engine Defaults | `ramalama` / `docker model` / `ktransformers` | Loopback boundary and external process isolation |
| **`tantivy` / `ripgrep` / `lazygit` / `nushell`** | `tantivy 0.26.1` (`Cargo.toml` feature minimization); `ripgrep 16.0.0` (`MSRV 1.96`); `lazygit v0.68.0` (`xdg` config); `nushell 0.118.0` (`nu-config`, `nu-lsp`, `nu-dap`) | Workspace Manifest / XDG Config -> Defaults | `rg` / `lazygit` / `nu` | Pure-Rust `srx-index` feature trim; MSRV check; no required external `nu` binary |
| **Sharbh (`sr` / `srx`)** | `~/.srx/config.toml`, `.srx/config.local.toml`, `.srx/config.toml` | Managed -> CLI -> Allowlisted Env -> User -> Trusted Repo Local -> Trusted Repo Shared -> Defaults | `srx config inspect` | Fail-closed OS + `Cedar` + signed trust receipt |

---

## Sixteen-Category Settings Matrix (`Rivals -> .srx/config.toml`)

| # | Category | Observed Rival Controls | Canonical `.srx/config.toml` Key | Fail-Closed Default | Trust Scope | Owner Crate / Spec |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | **OS Sandbox Mode** | Codex `sandbox_mode`; Firecracker `v1.19` `virtio-mmio`; OpenHands Docker/K8s; Claude Desktop `VirtioFS` + guest `bwrap`/`seccomp`; DevPod `devcontainer.json`; E2B `userfaultfd` + CoW rootfs; Daytona closed-source microVM pivot (`DAYTONA_API_KEY`); DeepSeek Harness swappable `Cordis` sandbox risk; Strix `v1.8.1` isolated container PoC validation (`--scan-mode`); `WASI 0.3.3` / `wasmtime 46+` dual-world fuel/epoch limits & realpath guard (`CVE-2026-138334`); `ort v2.0.0-rc.15` `srx-onnx` worker isolation; `psychoscript v0.20.0` zero-ambient-global VM (`timeoutMs`, `maxOutputBytes`); Codewhale `v0.10.5` `seatbelt.rs`/`bwrap.rs` (`prefer_bwrap`)/`landlock.rs` credential guard | `[sandbox].mode` | `"workspace-write"` (`network = false`) | `managed-lock` | `srx-sandbox` ([sandbox.md](../specs/sandbox.md)) |
| 2 | **Tool Approval Policy** | Codex `approval_policy`; OpenCode `permissions[]`; Cedar `v4.16` `forbid`; Factory Droid `--auto`; Canario confirm-gated `canario://`; OMP `hashline` CAS edits; `Z3 z3-5.5.0` `-T`/`-memory` `cedar-policy-symcc` pre-flight check; `ast-grep` `stopBy` rule bounds; `kube-rs 5.3.0` least-privilege namespaced RBAC & SSA `field_manager`; Codewhale binary Full Access toggle lesson; Skyvern `v1.0.59` (`AGPL-3.0`) HITL portal gate | `[policy].approval` | `"on-request"` (`deny > ask > allow`) | `managed-lock` | `srx-policy` ([security.md](../features/security.md)) |
| 3 | **Network Egress & SSRF** | Cursor org domain allowlists; Claude `allowedHttpHookUrls`; MCP `2026-07-28` `RFC 8707`; Canario punycode hover guard; E2B `nftables` SNI/Host firewall; Trivy `--offline-scan`/`--skip-db-update`; Langfuse redacted `/api/public/otel`; Promptfoo `PROMPTFOO_DISABLE_TELEMETRY=1`; A2A `v1.0.1` signed `/.well-known/agent-card.json` + `agentgateway`; DuckDB `httpfs` disabled; LiteLLM 2026 supply-chain & `CVE-2026-42208`/`CVE-2026-42271` lessons; `OSV-Scanner v2.8.0` offline DB mirror (zero `osv.dev`/`deps.dev` leaks); `models.dev` vendored snapshot; `BAML_BRIDGE_DISABLE_DOWNLOAD=1`; `cargo audit --no-fetch`; `SQLX_OFFLINE=true`; `OTel GenAI v1.46.0` opt-in `OTLP` + redaction; `Sigstore v1.11.4` local `SSHSIG` default; `LK_CUSTOM_WEBRTC` | `[sandbox.network].allow` | `[]` (`AirgapLocal` zero egress) | `managed-lock` | `srx-proxy` ([sandbox.md](../specs/sandbox.md)) |
| 4 | **Untrusted Repo Hooks & Scripts** | Claude `allowManagedHooksOnly`; Kiro `.kiro/hooks/`; Gemini `BeforeTool` exit `2`; Copilot `trustedFolders`; cmux `CMUX_SOCKET_MODE=cmuxOnly`; Kitty `allow_remote_control socket`; OpenClaw strict Zod `openclaw.json`; T3 Code `t3.json` `runOnWorktreeCreate`/`runOnSettle`; GitHub Spec Kit `.specify/scripts/`; Agent Skills mutable `scripts/` TOCTOU; Gitleaks `.gitleaksignore`/`gitleaks:allow` warnings; `jcode v1.11.7` live self-edit hot-reload risk; LazyVim `:Mason` unverified pulls | `[trust].allow_repo_hooks` | `false` (require signed trust grant) | `user-only` | `srx-kernel` ([kernel.md](../specs/kernel.md)) |
| 5 | **MCP Server Budget & Trust** | Cursor `~40` tool cap; MCP `server/discover`; Auggie `--mcp`; CodeRabbit `CodeGraph` MCP (`150+` ops) & `.coderabbit.yaml` `path_filters`; Playwright MCP `--isolated`/`--headless`/`--browser`; Chrome DevTools MCP `--isolated`/`--headless` vs. `--autoConnect`; Context7 `--api-key` + `tokens` clamp (`1000`–`5000`); Serena `--context` + `--project-from-cwd`; Browser-Use isolated `user_data_dir`/`--headless` vs. `cdp_url`; `rmcp v3.16.0` (`MSRV 1.88.0`, `transport-io`/`transport-streamable-http-server`) single `AgentPolicyGate` | `[mcp].max_active_tools` | `40` (untrusted repo MCP disabled) | `user-only` | `srx-mcp` ([sandbox.md](../specs/sandbox.md)) |
| 6 | **Model Routing & Budgets** | Kepler spend caps; Aider `architect`; ACP `v2` Config Options; Amp `amp.showCosts`; TabbyML `tabby serve`; `mistral.rs` `--isq` + `PagedAttention` + `llguidance v1.11.0` (`~50 µs`/tok); Ollama `OLLAMA_NUM_PARALLEL`/`OLLAMA_MAX_QUEUE=512`; `llama-server` `--ctx-size`/`--parallel`/`--n-gpu-layers`/`--jinja`; vLLM `v0.35.0` `--enable-prefix-caching` + `xgrammar`/`guidance`; `models.dev` (`limit.context`/`cost.input`+cache, `use_models_dev`); `Candle 0.11.0` (`--features cuda\|metal\|flash-attn`, `safetensors`); `Parakeet-TDT` `INT8` idle TTL eviction (`RT`/`RTF` dual telemetry); `genai` `AuthResolver`/`ServiceTargetResolver`; Jan `v0.8.8` direct `llama.cpp` + `Trusted Hosts` (no `Cortex`) | `[llm].campaign_usd_cap` | `50.0` (local-first `AirgapLocal`) | `user-only` | `srx-llm` ([auth.md](../features/auth.md)) |
| 7 | **Context Compaction & Cache** | OpenCode `compaction.buffer = "20%"`; Hermes `MEMORY.md` cap; Pi `cacheRetention: "none"`; Replit `replit.nix` holistic checkpoints; Mem0 `Memory.from_config` + `MEM0_API_KEY` temporal memory; RTK `config.toml` `exclude_commands` + `rtk gain`; GSD `.planning/STATE.md` `<30%` fill budget; Tree-sitter `QueryCursor` viewport bounds; Headroom `SmartCrusher`/`CacheAligner`/`CCR`; Caveman `v5.1.0` `Trim-2` + SQLite `ccr`; Repomix `v1.19.0` `--compress`; Letta `Core`/`Recall`/`Archival` (`TrustRank` non-amplification); `fastembed-rs v8.0.0` local `sqlite-vec` + `FTS5` fallback; `BAML` SAP extraction; `SCIP v0.10.0` Merkle ingest + `RRF k=60` AST chunks; Context Mode `v2.2.22` (`ELv2`) `ctx_execute`/`FTS5`/`BM25` + `PreCompact` lesson; `jcode` `agentgrep` lexical + structural context; Compound Engineering `docs/solutions/` bloat lesson; `tantivy 0.26.1` / `ripgrep 16.0.0` lexical search | `[agent].compact_buffer` | `"20%"` (monotonic prefix pinning) | `repo-safe` | `srx-agent` ([tokens.md](../features/tokens.md)) |
| 8 | **Worktree Lifecycle & Ports** | Kepler `.worktreeinclude`; Vibe Kanban `DISABLE_WORKTREE_CLEANUP`; Jujutsu `git.colocate`; Graphite `gt restack`/`submit`; DevPod `provider.yaml`; OMP DAP (`dlv`, `debugpy`, `lldb-dap`); Orchestrator.inc `v0.16.2` per-worker worktrees; Plandex `cli/v2.2.1` cumulative diff review sandbox; `lazygit v0.68.0` interactive staging | `[worktree].isolation` | `"cow-clone"` (zero `.env` copy) | `user-only` | `srx-vcs` ([vcs.md](../features/vcs.md)) |
| 9 | **Terminal, Clipboard & Shell** | Ghostty `clipboard-read = ask`; Zellij `config.kdl`; Alacritty `alacritty.toml`; cmux `~/.config/ghostty/config`; Helix `.helix/languages.toml`; Kitty `APC _ G` / `CSI > flags u`; Rio live `config.toml`; Neovim `vim.lsp.config`; `OSC 133/7501/7577` (`4,096`-byte cap, `10–15 Hz` `AccessKit`, display-only trust); `opencode-pty` `v2.6.6` `8 KiB`/`1 ms` coalesce, `1 MiB` `read_rows`, `8 MiB` frame cap, `3 s` kill; WaveTerm `v0.14.5` `wsh` / `waveshell` / `widgets.json`; `nushell 0.118.0` structured shell | `[pty].clipboard_read` | `"ask"` (`paste_protection = true`) | `user-only` | `srx-pty` ([terminal.md](../features/terminal.md)) |
| 10 | **Follow-Up Delivery Mode** | JetBrains Air `Queue` vs. `Send now`; OpenCode `steer` vs. `queue` inbox modes; Pipecat `v1.19.0` out-of-band `InterruptionFrame` barge-in | `[agent].followup_mode` | `"queue"` (explicit `steer` opt-in) | `user-only` | `srxd` ([orchestration.md](../features/orchestration.md)) |
| 11 | **Remote Control & Sleep** | Cursor `Keep this computer awake`; JetBrains `Agent Hosts` kill switch; Orca E2EE v2; Iroh `v1.7` PQ `ALPN`; Devin bidirectional `/handoff`; OpenClaw `gateway.bind="127.0.0.1"` + `--dry-run`; T3 Code `T3 Connect` (`t3 up --connect`); Multica `multica setup --remote` + `daemon`; `Loro` strict `v1` shallow snapshots + `OpLog`/`DocState` (`RFC 9535` JSONPath, `~320 kB` WASM); `webrtc-rs v0.21.4` pure-Rust DataChannels (`collab-livekit` split); `livekit-webrtc v0.1.2` default-off SFU; `async-nats v0.53.0` JetStream/NKey `srx-cluster`; `rqbit v9.1.0` `BEP 27` `private=1` + `uTP`; `radicle-cob` `refs/cobs/...` `did:key` P2P CRDTs; Paseo `v0.22.1` `port 6767` / `PASEO_PASSWORD` lesson; Orchestrator.inc QR-paired mobile | `[remote].enabled` | `false` (`keep_awake = false`) | `user-only` | `srx-relay` ([collaboration.md](../features/collaboration.md)) |
| 12 | **Rules, Skills & Profiles** | Windsurf rules; Antigravity `.agents/`; Kiro `inclusion:`; Roo `.roomodes`; Kilo `.kilo/agents/*.md`; Factory `/droids`; Superpowers `v7.1.0` `SKILL.md` playbooks; GitHub Spec Kit `constitution.md`; OpenSpec `openspec preset`/`store`; Agent Skills 3-tier `SKILL.md` progressive disclosure; BMAD `v7.2.1` `_bmad/custom/` layered `TOML`; `AGENTS.md` `<= 1,000`-token Zone 0 cap; EGM `v0.2.0` stateless Goldfish `egm-review`/`egm-drift-report`; `ast-grep 0.51.4` `sgconfig.yml`; `harper-core v3.4.0` (`concurrent`, `harper-ignore`); `sherpa-onnx v2.0.4`/`Silero v6.3`/`Kokoro-82M` (no `espeak-ng`); `AccessKit v0.34.3` `Role::PasswordInput` + `10–30 Hz` coalescing; `proptest`/`turmoil`/`tear v0.4.0` dev-only gates; `LSP 3.18`/`DAP` sandboxed leases; `Diesel v2.4.1`/`SeaORM 2.0.4` target repos; `DESIGN.md` YAML front matter; `agtx v1.0.7` SQLite Kanban; `LangGraph 1.3.5` `interrupt()`/`DBOS`; `OMC v5.24.0` `/team`; `OMX v0.27.0` `.codex/hooks.json`; Open Design `open-design-v0.27.4` `tokens.css`; LazyVim `:LazyExtras`; Doom Emacs `init.el`; Compound Engineering `/ce-compound` | `[rules].activation` | Declarative only (zero exec hooks) | `repo-safe` | `srx-flow` ([agent.md](../specs/agent.md)) |
| 13 | **Hierarchical Instruction Overrides** | `kode-cli` and `Codex` `AGENTS.override.md > AGENTS.md` per directory (`1` active file); `.claude` compatibility layer; nested repo rules | `[rules].override_precedence` | `"fail-closed"` (cannot weaken sandbox) | `repo-safe` | `srx-flow` ([agent.md](../specs/agent.md)) |
| 14 | **Multi-Account OAuth Failover & Keyfile Routing** | `llxprt-code` `/auth` multi-account failover, `--keyfile`, and load-balancer profiles; `aichat` `models.yaml`; `simonw-llm` `llm keys set` | `[llm.accounts].failover` | `"local-first"` (`ByoProxyInjected` only) | `user-only` | `srx-router` ([auth.md](../features/auth.md)) |
| 15 | **Local Inference Residency & Adaptive Decoding** | `srx-llm` Two-Tier Residency (`Tier A` / `Tier B`); `llguidance` grammar budgets; `Cerberus` entropy-gated parallel decoding; `llmfit` `v1.1.27` sizing; `omlx` `v0.8.8` tiered RAM+SSD prefix KV cache; `vllm-mlx` `--kv-bits`; `docker-model-runner` port `12434`; `ramalama` `v0.26.0` rootless OCI serving; `ktransformers` `chunk_size`; `ik-llama-cpp` `-mla`; `mlxcel tune` | `[llm.local].adaptive_gate` | `"entropy"` (`AirgapLocal`, zero silent egress) | `user-only` | `srx-llm` ([inference.md](../principles/inference.md)) |
| 16 | **Eval Harnesses, Capture Privacy & Audit Redaction** | `deepeval` and `ragas` optional external CI `Interop`; `helicone` optional gateway sink; `screenpipe` local capture boundary; `simonw-llm` pre-DB secret scrubbing | `[telemetry].redact_before_write` | `true` (local SQLite/`OTLP`, capture off) | `managed-lock` | `srx-telemetry` ([verify.md](../specs/verify.md)) |

---

## Cross-Surface Keybindings and Ergonomic Shortcuts

| Action | Observed Rival Bindings | Sharbh Target Binding (Desktop / TUI) | Parity Note |
| :--- | :--- | :--- | :--- |
| **Quick fuzzy file / task jump** | Agentastic `Cmd+P` | `Mod+P` / `Ctrl+P` | Works across active CoW worktrees. |
| **Toggle Plan vs. Execute mode** | Verdent `Shift+Tab`, `Ctrl+.` | `Shift+Tab` | Enforced at OS/Cedar boundary, not prompt only. |
| **Toggle sidebar / workspace tree** | Codex CLI `Ctrl+X o` | `Ctrl+X o` / `Mod+B` | Shared across `srx-tui` and `srx-ui`. |
| **Rapid deny blocked prompt** | Claude Code `ctrl + x d` | `Ctrl+X d` | Records structured denial reason in `srx-audit.db`. |
| **Voice push-to-talk / steer** | Conductor `Option+V`; Codex App `F8`; Claude `Spacebar` | `Option+V` (hold) / `F8` (toggle) | Routes locally through `srx-voice` by default. |
| **Send vs. newline in composer** | OpenCode `Mod+Enter` send, `Enter` newline | `Mod+Enter` send / `Enter` newline | Prevents accidental half-written agent prompts. |
| **Quick terminal overlay** | Ghostty `global:ctrl+grave_accent` | `Ctrl+\`` (configurable global) | Drops down `srx-pty` surface on all 3 OSes. |
| **Live config reload** | Ghostty `Cmd+Shift+,` / `ghostty +reload` | `Mod+Shift+,` / `srx config reload` | Validates TOML schema before swapping state. |
| **Config precedence dump** | Grok Build `grok inspect`; Ghostty `+show-config` | `srx config inspect` | Prints exact winning layer per setting key. |
| **Environment health audit** | Claude `claude doctor`; Claw Code `/doctor` | `srx doctor` | Checks sandbox backend, keyring, LSP, and hooks. |
| **Inline prompt edit / refine** | Warp `Cmd + E` / `Cmd + R`, `/conversations` | `Mod+E` / `Mod+R` | Opens inline prompt editor and history palette. |
| **Mux config wizard / pin float** | Zellij `Ctrl+o` then `c`; `Ctrl+p` then `i` | `srx-tui` non-colliding leader | Keeps Neovim `Ctrl+o` free with unlock-first preset. |
| **Keyboard Copy Mode / QuickSelect** | WezTerm `CTRL-SHIFT-X` (`h/j/k/l`, `v`, `y`), `QuickSelect` | `Ctrl+Shift+X` / hint overlay | Copies paths and errors without a mouse. |
| **Vi scrollback motions** | Alacritty `Ctrl+Shift+Space`, `Y`, `{`/`}`, `*`/`#` | `Ctrl+Shift+Space` (Vi mode) | Disables IME automatically on X11. |
| **Context compress / rollback** | Hermes `/compress`, `/rollback` (`--checkpoints`) | `/compact`, `/rewind` | Prunes prompt bloat or rolls back turn edits. |
| **Session DAG branch / fork** | Pi `/tree`, `/fork` | `/tree`, `/fork` | Branches code worktree and session together. |
| **Local-to-remote session pivot** | Devin `/handoff` | `FencedSessionPivot` | Moves live session between local and remote hosts. |
| **File Explorer vs. fuzzy picker** | Helix `<space> e`, `<space> f` | `Mod+E` tree / `Mod+P` picker | Separates directory browsing from fuzzy jumps. |
| **Punycode link hints / unread jump** | Canario `Shift+Cmd+U`; cmux `Cmd+Shift+U` | `Mod+Shift+U` | Guards IDN phishing or jumps to blocked panes. |
| **Keyboard protocol enhancement** | Kitty `CSI > flags u` (press/repeat/release) | `srx-pty` progressive flags | Disambiguates chords cleanly across SSH and TUI. |
| **Voice dictation / grammar mode** | Wispr `Canto-2`; Talon `.talon`; Superwhisper local | `srx-voice` push-to-talk + grammar | Routes local STT and deterministic commands offline. |
| **Spec delta dashboard / validate** | OpenSpec `openspec view`, `openspec validate` | `srx flow status` | Checks delta specs alongside live Task DAG state. |
| **Spec-driven phase gates** | `/speckit-constitution`, `/speckit-tasks`, `/openspec-propose` | `/plan`, `/ship` | Ties phase gates to `srx-oracle` and Refinery merges. |
| **Token compression audit** | RTK `rtk gain --history` | `srx stats --tokens` | Tracks lossless `CAS` savings across shell and MCP. |
| **Local eval / red-team viewer** | Promptfoo `promptfoo view` | `srx verify report` | Shows offline assertions and `SARIF` baselines. |
| **Cold-context spec / drift review** | EGM `egm-review`, `egm-drift-report` | `/grill`, `srx verify drift` | Runs empty-transcript review grounded in `srx-index`. |
| **Lossless CAS span recovery** | `headroom_retrieve`, `caveman_retrieve` | `read_cas_span` | Fetches exact archived bytes without rerunning commands. |
| **Structural AST search / rewrite** | `sg run --pattern --rewrite`, `sg scan --rule` | `srx search --ast` | Previews byte-range AST rewrites before disk apply. |
| **Deterministic simulation & advisory gate** | `bolero`, `turmoil`, `cargo audit --no-fetch` | `srx verify --dst` | Replays `TURMOIL_SEED` and checks offline advisories. |
| **Semantic prompt & OSC jump** | `OSC 133` / `7501` / `7577` | `srx-pty` jump prev/next prompt | Navigates command blocks with `4,096`-byte safety cap. |
| **Context-budget & multi-agent skill mode** | Context Mode `ctx_search`/`ctx_stats`; OMC `/team`; OMX `$deep-interview`/`$ralplan`/`$team` | `srx-flow` / `read_cas_span` | Runs staged multi-agent gates and `FTS5`/`CAS` slicing without `ELv2` or `$TMUX`. |
| **Modal leader / visual canvas / voice pipeline** | LazyVim `<leader>`/`flash.nvim` `s`/`S`; Doom `SPC`/`Magit`; Open Design CSS sliders; Pipecat `InterruptionFrame` | `srx-editor` / `srx-design` / `srx-voice` | Unifies mnemonic leader HUDs, live `DESIGN.md` sliders, and sub-ms voice barge-in in pure Rust. |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Matrix |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar supplies formally analyzable, fail-closed policy precedence above repository settings. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Capability isolation stops untrusted repository configs from escalating agent permissions. |
| [`2406.18665v4`](https://arxiv.org/abs/2406.18665v4) | `adopt` | [decoding](../research/decoding.md) | `RouteLLM` grounds multi-tier model routing thresholds in `[llm.accounts]`. |
| [`2410.13344v1`](https://arxiv.org/abs/2410.13344v1) | `adopt` | [decoding](../research/decoding.md) | `Cerberus` motivates entropy-gated adaptive parallel decoding inside `[llm.local]`. |
| [`10.1145/3714983.3714987`](https://doi.org/10.1145/3714983.3714987) | `adopt` | [decoding](../research/decoding.md) | `AWQ` grounds activation-aware local weight quantization inside `[llm.local]`. |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | `threat` | [decoding](../research/decoding.md) | Grammar-constrained jailbreaks require post-decode policy gates beyond syntax settings. |

## Cross-References

* [End-to-End Developer Journeys](./journeys.md)
* [ADE Landscape Matrix](./landscape.md)
* [Sharbh Sensible Defaults](../features/defaults.md)
* [Design Directory Index](../dossiers/README.md)
