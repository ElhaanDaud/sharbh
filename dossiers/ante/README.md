# Ante

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [AntigmaLabs/ante](https://github.com/AntigmaLabs/ante)
* **Access & License:** **Split License — Source `Apache-2.0`; Prebuilt Release Binaries Restricted (`BINARY-TERMS.md` Preview Terms — Binaries Disqualified)**
* **Language / Stack:** **Rust** single binary (`~15 MB`), **MCP**, local inference (`llama.cpp`), `12+` cloud LLM providers, structured `JSONL` CI logs
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Ante** (`AntigmaLabs/ante`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `AntigmaLabs/ante` | SPDX `Apache-2.0` | release `v0.4.11` | stars `2,435` | pushed `2026-12-21` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Native | Headless automation, CI mode, `JSONL` logs, `ante mcp add/list`, and `ante serve`. |
| **TUI** | Native | Interactive fullscreen terminal UI packed inside the single `~15 MB` binary. |
| **Desktop GUI** | None | No native graphical desktop client ships upstream. |
| **IDE** | Partial | Exposes `ante serve` for external editor integrations; no built-in code editor. |
| **Web** | None | No browser client or `wasm32` build. |
| **Mobile** | None | No native iOS or Android companion app. |
| **Tablet** | None | No native tablet layout. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Binary-license trap (`BINARY-TERMS.md`):** Although source code uses `Apache-2.0`, official prebuilt binaries ship under custom alpha preview terms allowing unilateral vendor changes—binaries are **Disqualified**.
* **Programmatic `JSONL` stream:** Designed to be scripted cleanly from shell pipelines, CI runners, and external orchestrators.
* **Built-in `MCP` CLI (`ante mcp add/list`):** Manages external tool server registrations directly without editing raw JSON configs.
* **Local inference flag (`llama.cpp`):** Runs offline local weights alongside `12+` cloud LLM providers.

---

## Core Concepts & Technical Mechanisms

Ante (`AntigmaLabs/ante`) is a compact `~15 MB` single-binary Rust agent harness with split licensing (`Apache-2.0` source vs restricted `BINARY-TERMS.md` prebuilt binaries) targeting terminal, CI, and `ante serve` editor integrations.

* **Compact single-binary footprint:** Compiles CLI, interactive TUI, headless CI mode, and `ante serve` into roughly `15 MB` with zero external runtime dependencies.
* **Three execution modes:** Switches cleanly between fullscreen interactive TUI, headless scripted CI (`JSONL` logs), and `ante serve` server mode.
* **Multi-provider cloud routing:** Connects across `12+` cloud LLM providers (`Anthropic`, `OpenAI`, `Gemini`, and compatible endpoints).
* **Offline local inference:** Embeds or drives `llama.cpp` local model execution for air-gapped or private runs.
* **First-class `MCP` CLI:** Ships `ante mcp add` and `ante mcp list` commands to register and inspect external `MCP` servers directly.
* **Structured `JSONL` logging:** Emits machine-readable event streams tailored for CI parsers and external orchestrators.
* **Split source-vs-binary license:** Source crates sit under `Apache-2.0`, while prebuilt GitHub Release binaries carry custom `BINARY-TERMS.md` alpha preview restrictions.
* **Opaque binary provenance:** Custom preview binary terms undermine reproducible open-source redistribution and air-gapped enterprise audits.
* **Narrow terminal scope:** Ships zero native code editor, Desktop GUI, Web, Mobile, Tablet, or TV surfaces.
* **Missing ADE orchestration:** Omits CoW worktree DAGs, `ChangeId` stacked diffs, `Cedar` tool gates, blind `srx-oracle` proofs, and P2P collaboration.

```mermaid
flowchart LR
    Src["Ante Source (Apache-2.0)"] --> Bin["Prebuilt Binary (BINARY-TERMS.md — Disqualified)"]
    Mode["CLI / TUI / ante serve"] --> Core["Rust Single-Binary Core (~15 MB)"]
    Core --> Cloud["12+ Cloud LLM Providers"]
    Core --> Local["llama.cpp Local Inference"]
    Core --> MCP["ante mcp add / list"]
    Sharbh["Sharbh Unified MIT + SLSA + SSH-Signed Releases"] -.supersedes.-> Core
```

---

## Release Notes and Feature Evolution

* **`v0.4.11` (verified `2026-12-20`, `2,398` stars):** Active pre-1.0 Rust release cadence preserving `~15 MB` single-binary distribution and `Apache-2.0` source.
* **`BINARY-TERMS.md` split:** Kept official prebuilt binaries under custom alpha preview terms separate from the `Apache-2.0` source repo.
* **`ante serve` & `MCP` CLI:** Added server mode for external editor plugins and built-in `ante mcp add/list` ergonomics.

---

## Application Settings, Keybindings, and Configuration Schema

| Control / Key | Scope | Default / Behavior | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| `ante` (interactive) | TUI | Launches fullscreen terminal UI | `srx-tui` (`Ratatui`) + `<50 MB` `srxd` |
| `ante serve` | Server mode | Serves external editor clients | `srxd` UDS RPC (`postcard`) + `ACP` |
| `ante mcp add` / `list` | CLI | Registers/lists `MCP` tool servers | `.srx/mcp.yaml` + `AgentPolicyGate` |
| `JSONL` log output | Headless CI | Structured event stream for scripts | `AdeSpanEvent` + `srx-audit.db` |
| `llama.cpp` backend | Local LLM | Runs local quantized weights offline | `srx-llm` / `srx-model` (`mistral.rs`, `llama-server`) |
| `BINARY-TERMS.md` | Distribution | Restricts official prebuilt binaries | **Rejected** — unified `MIT` source + binaries |

---

## Developer Workflow Analysis

1. **Source-only hygiene:** Teams wishing to inspect Ante must build from `Apache-2.0` source rather than downloading restricted `BINARY-TERMS.md` prebuilt binaries.
2. **Mode selection:** Operators run interactive TUI locally, invoke headless `JSONL` mode inside CI scripts, or attach editor plugins via `ante serve`.
3. **Tool & model setup:** Users register `MCP` servers via `ante mcp add` and pick between `12+` cloud providers or local `llama.cpp` weights.
4. **Sharbh upgrade:** Ships both source and signed release artifacts under one `MIT` license with SLSA attestations, SBOMs, `Cedar` tool gates, CoW worktrees, and all 6 device surfaces.

---

## Empirical Metrics and Benchmarks

* **Repository snapshot:** `2,398` GitHub stars on `AntigmaLabs/ante`, release `v0.4.11`, pushed `2026-12-20`, SPDX `Apache-2.0` (source only).
* **Binary size:** Upstream targets roughly `~15 MB` for the compiled single binary.
* **Cold start & RSS:** Exact idle RSS and tokens/sec versus Sharbh `<50 MB` `srxd` + `<40 MB` `srx-agent` remain `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Split-license binary hazard (pain point):** Downloading prebuilt GitHub Release binaries subjects teams to unilateral `BINARY-TERMS.md` preview terms that violate pure OSS redistribution policies.
* **CVEs and advisories:** No major NVD CVE entries disclosed specifically for `AntigmaLabs/ante` `v0.4.11` as of `2026-12-20`; track Rust HTTP/MCP transitive deps and unverified `llama.cpp` model loading.
* **Missing OS sandbox & `Cedar` gate (pain point):** Ships no `Landlock`/`seccompiler`/microVM policy layer or `AgentPolicyGate` around `MCP` tools and local shells.
* **Terminal-only ceiling (pain point):** Omits native code editor, Desktop GUI, Web, Mobile, Tablet, TV, CoW worktree DAGs, and blind `srx-oracle` checks.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Compact `~15 MB` pure-Rust binary (`2,398` stars, `v0.4.11`); combines CLI, TUI, headless `JSONL`, and `ante serve`; `12+` cloud providers + local `llama.cpp`; clean `ante mcp add/list` UX. |
| **Weaknesses** | Split license (`Apache-2.0` source vs **Disqualified** `BINARY-TERMS.md` prebuilt binaries); lacks OS sandboxing, `Cedar` gates, CoW worktree DAGs, editor, and non-terminal surfaces. |
| **Opportunities** | Matches developer appetite for lean single-binary Rust agents—which Sharbh fulfills cleanly under unified `MIT` with SLSA/SBOM attestations and 6 surfaces. |
| **Threats** | Enterprises accidentally deploying restricted preview binaries; trust erosion around split source-vs-binary terms. |

### Strategic Takeaways

* **SO:** Match Ante's compact Rust ergonomics and `JSONL`/headless scriptability natively inside `srx` and `srxd` under one unified `MIT` license.
* **WO:** Ship reproducible release binaries with SLSA attestations, CycloneDX SBOMs, and SSH-signed tags—zero preview-term carve-outs.
* **ST:** Wrap `llama.cpp` / `mistral.rs` and `MCP` tool servers behind `Cedar` `AgentPolicyGate`, `srx-sandbox`, and `srx-oracle`.
* **WT:** Never download, bundle, or redistribute `BINARY-TERMS.md`-restricted Ante binaries.

---

## Competitive Positioning and TCO

| Dimension | `Ante` (`v0.4.11`) | `Codex CLI` | `ForgeCode` (`v2.14.0`) | Sharbh (`srxd` + `srx`) |
| :--- | :--- | :--- | :--- | :--- |
| **Pricing / License** | `Apache-2.0` src / **Restricted bin** | `Apache-2.0` (`$0`) | `Apache-2.0` (`$0`) | **Unified `MIT`** src + bins |
| **Idle Footprint** | `~15 MB` binary (`Unmeasured` RSS) | Pure Rust | Pure Rust | `<50 MB` `srxd` + lazy workers |
| **Offline / Air-Gap** | Local `llama.cpp` | OpenAI-centric | OpenAI-compat | `AirgapLocal` + `mistral.rs`/`llama` |
| **Extensibility** | `ante mcp` + `ante serve` | `MCP` + `AGENTS.md` | `MCP` + `.forge/agents/` | `MCP` + `ACP` + `WASI 0.3` |
| **Supply-Chain Trust** | Custom `BINARY-TERMS.md` | Standard OSS release | Standard OSS release | SLSA + SBOM + SSH-signed tags |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **CI Automation Engineer** | Run a tiny dependency-free Rust agent emitting `JSONL`. | Prebuilt binaries carry `BINARY-TERMS.md` legal risk. | Low; `JSONL` + `MCP` map cleanly. | Pure `MIT` signed `srx` binary + `AdeSpanEvent`. |
| **Air-Gapped Developer** | Run local `llama.cpp` models without Node/Python stacks. | Lacks `Cedar` gates, worktrees, and editor integration. | Low; `srx-model` routes local weights. | Full ADE + `srx-sandbox` + offline `srx-llm`. |
| **Compliance Auditor** | Verify identical OSS terms on source and shipped binaries. | Split source/binary terms block redistribution. | High legal risk on prebuilt downloads. | Single `MIT` license + SBOM + SLSA receipts. |

---

## STRIDE Threat Model

| Category | Threat Scenario | Current Mitigation | Residual Gap |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Malicious binary download violates expected source build. | Build-from-source `Apache-2.0` path exists. | No SLSA provenance on restricted preview binaries. |
| **Tampering** | Vendor alters `BINARY-TERMS.md` unilaterally on release. | Source remains `Apache-2.0`. | Prebuilt binaries are **Disqualified** under Sharbh policy. |
| **Repudiation** | Headless CI run edits repo with no signed proof. | Emits `JSONL` event logs. | Needs append-only hash-chained `srx-audit.db`. |
| **Information Disclosure** | Unsandboxed `MCP` server or model call leaks env secrets. | Local execution keeps traffic on host. | Needs `srx-sandbox` + host credential-injecting proxy. |
| **Denial of Service** | Unbounded headless loop drains cloud API budgets. | Local `llama.cpp` option avoids API spend. | Needs persistent SQLite 5-breaker cost caps. |
| **Elevation of Privilege** | Unconfined agent runs shell/file ops with user rights. | Non-root user execution. | Add `Cedar` `AgentPolicyGate` + `srx-sandbox` tiers. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Preview binary license violation** | Critical | Medium | Compliance breach on redistribution | Supply-chain / legal audit | Disqualify prebuilt binaries; keep unified `MIT`. |
| **Unsandboxed `MCP` tool compromise** | High | Medium | Host FS / credential access | Policy audit | Confine inside `srx-sandbox` + `Cedar`. |
| **Headless `JSONL` loop burns API quota** | Medium | Medium | Elevated cloud token bill | CI timeout / billing alert | Add `srx-llm` 5-breaker budget caps. |
| **Missing multi-surface oversight** | Low | High | Manual SSH/terminal tailing only | User friction | Supervise across CLI, TUI, Desktop, Web, Mobile, TV. |
| **Unverified local model weight load** | High | Low | Corrupted/malicious model artifact | SHA-256 checksum check | Verify model digests before loading. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Terminal engineers and CI automation builders who want one `~15 MB` single-binary Rust harness with `JSONL` streaming and `MCP`. |
| **Positioning & Messaging** | Markets a zero-dependency Rust CLI/TUI/server agent that unifies `12+` cloud LLM providers, offline `llama.cpp`, and `ante mcp` management. |
| **Distribution & Acquisition Channels** | Acquires through GitHub (`AntigmaLabs/ante`, `v0.4.11`, `2,435` stars, pushed `2026-12-21`), prebuilt GitHub Releases, and Rust CLI communities. |
| **Pricing, Packaging & Monetization** | Uses split licensing: `Apache-2.0` source code paired with restricted `BINARY-TERMS.md` preview terms on official prebuilt binaries (`Undisclosed` future pricing). |
| **Sales Motion & Adoption Loop** | Self-serve terminal funnel: download binary or compile Rust crate, run `ante mcp add`, connect cloud keys or `llama.cpp`, and pipe `JSONL` in CI. |
| **Ecosystem, Partnerships & Moats** | Bridges `12+` commercial LLM providers (`Anthropic`, `OpenAI`, `Gemini`), offline `llama.cpp` weights, and external editors via `ante serve`. |
| **Retention, Expansion & Risks** | Restricted `BINARY-TERMS.md` prebuilts block OSS redistribution, missing `Cedar`/`Landlock` sandboxing exposes hosts, and terminal-only UX lacks an editor or worktrees. |

### Sharbh Counter-GTM Playbook

* Trigger displacement when enterprise compliance or security teams audit `BINARY-TERMS.md` preview binaries or miss OS sandboxing on `ante mcp` tools.
* Migrate CI `JSONL` loops and `MCP` configs onto `srx`, `srxd` (`<50 MB`), `srx-model` (`mistral.rs`/`llama-server`), and `srx-audit.db` (`AdeSpanEvent`) under `ADR-0001` and `ADR-0006`.
* Counter split source-versus-binary licensing: ship both source and SSH-signed, SLSA-attested binaries under one unified `MIT` license with `Cedar` `AgentPolicyGate` (`ADR-0007`).

---

## How Sharbh Surpasses or Uses This

### What Makes Ante Effective Today

* Packs an interactive TUI, headless `JSONL` CI runner, `ante serve` mode, and `MCP` CLI (`ante mcp add/list`) inside one `~15 MB` Rust binary supporting `12+` cloud providers and `llama.cpp` (`2,398` stars).

### How Sharbh Outperforms or Uses It

* **Unified `MIT` license & attested supply chain:** Ships source crates *and* release binaries under `MIT` with SLSA attestations, CycloneDX SBOMs, and SSH-signed tags—no `BINARY-TERMS.md` carve-outs.
* **Full 6-surface ADE stack:** One `<50 MB` `srxd` daemon drives CLI, TUI, Desktop, Web, Mobile, Tablet, and TV with `srx-editor`, CoW worktrees, and `ChangeId` stacked diffs (`ADR-0001`).
* **Hardened local inference & policy:** Routes `llama.cpp` / `mistral.rs` via `srx-model` / `srx-llm` behind `Cedar` tool gates, `srx-sandbox`, and blind `srx-oracle` checks (`ADR-0006`, `ADR-0007`).

### Structural Weaknesses Sharbh Refuses to Inherit

* Split source-versus-binary licensing (`Apache-2.0` source paired with restricted `BINARY-TERMS.md` preview binaries).
* Disqualified preview terms breaking reproducible open-source redistribution.
* Terminal-only scope missing native editor, stacked-diff VCS, and cross-device sync.

---

## Primary Sources

* [AntigmaLabs/ante GitHub repository](https://github.com/AntigmaLabs/ante)
* [Ante Releases (`v0.4.11`)](https://github.com/AntigmaLabs/ante/releases)
* [Ante `BINARY-TERMS.md`](https://github.com/AntigmaLabs/ante/blob/main/BINARY-TERMS.md)

---

## Cross-References

* [llama.cpp Dossier](../llama-cpp/README.md)
* [MCP Dossier](../mcp/README.md)
* [Codex CLI Dossier](../codex-cli/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
