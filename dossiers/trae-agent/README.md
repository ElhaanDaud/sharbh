# Trae Agent

* **Category:** Section 4. Terminal & Headless Coding Agents & Model-Vendor CLIs
* **Source / Distribution:** [bytedance/trae-agent](https://github.com/bytedance/trae-agent) | [Technical Report (arXiv:2507.23370)](https://arxiv.org/abs/2507.23370)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** **Python 3.12+** (`uv` / `pip` CLI, YAML configuration, optional MCP client)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Trae Agent** (`bytedance/trae-agent`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bytedance/trae-agent` | SPDX `MIT` | stars `12,257` | pushed `2026-02-05` | verified `2026-12-21` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `trae-cli run`, `trae-cli interactive`, and `trae-cli show-config`. |
| **TUI** | Partial | Interactive terminal loop via `trae-cli interactive` without full pane management. |
| **Desktop GUI** | None | Separate from ByteDance's proprietary Electron IDE ([trae](../trae/README.md)). |
| **IDE** | None | Standalone Python CLI harness; repo contains `.vscode/` dev settings only. |
| **Web** | None | No browser workbench. |
| **Mobile** | None | No mobile companion app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No 10-foot wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Config precedence:** Resolves `CLI arguments > trae_config.yaml > environment variables > defaults`.
* **Provider env vars:** Reads `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GOOGLE_API_KEY`, `OPENROUTER_API_KEY`, and `DOUBAO_API_KEY` (plus `.env` files).
* **Legacy config path:** Retains backward compatibility notes for older JSON configuration in `docs/legacy_config.md` while pushing YAML.

---

## Core Concepts and Technical Mechanisms

* **Python 3.12 harness:** Runs an open-source `MIT` CLI agent inside a `Python 3.12+` `.venv` managed through `uv` or `pip`.
* **Three primary CLI subcommands:** Exposes `trae-cli run`, `trae-cli interactive`, and `trae-cli show-config` for batch, loop, and inspection flows.
* **Strict config precedence:** Resolves runtime settings in fixed order (`CLI arguments > trae_config.yaml > environment variables > defaults`).
* **YAML provider registry:** Declares `model`, `tools`, `model_providers`, `models`, and custom `base_url` overrides inside `trae_config.yaml`.
* **Legacy JSON migration:** Documents older configuration migration paths in `docs/legacy_config.md` while defaulting to `trae_config.yaml.example`.
* **Minimal core toolset:** Limits built-in agent actions to `str_replace_based_edit_tool`, bash execution, and sequential thinking tools.
* **Optional MCP client:** Connects external tool servers such as `@playwright/mcp@0.0.27` via the `mcp_servers` YAML block.
* **Broad model adapters:** Routes tasks across `Anthropic`, `OpenAI`, `Gemini`, `OpenRouter`, `Doubao`, and local `Ollama` endpoints.
* **Flag-level provider override:** Selects target backends per invocation with `--provider` and `--model` flags on `trae-cli run`.
* **Environment key loading:** Reads `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GOOGLE_API_KEY`, `OPENROUTER_API_KEY`, and `DOUBAO_API_KEY` from `.env` or shell state.
* **Research benchmark layout:** Separates benchmark drivers in `evaluation/` and helper utilities in `server/` per [arXiv:2507.23370](https://arxiv.org/abs/2507.23370).
* **Unconfined bash execution:** Executes shell commands directly on the host without `Landlock`, `Seatbelt`, or signed release tags.

```mermaid
flowchart LR
    Cli["trae-cli (run / interactive / show-config)"] --> Cfg["trae_config.yaml + Env Vars + Flags"]
    Cli --> Loop["Python 3.12 Modular Agent Loop"]
    Loop --> Tools["str_replace Edit + Bash + Sequential Thinking"]
    Loop --> Mcp["Optional mcp_servers (e.g. Playwright MCP)"]
    Loop --> Prov["Anthropic / OpenAI / Gemini / Doubao / Ollama"]
```

---

## Release Notes and Feature Evolution

* **Main branch (`pushed 2026-02-05`, no GitHub release tag, `12,257` stars, `1,372` forks, `MIT`):** Transitioned primary configuration from legacy JSON to `trae_config.yaml`, added `mcp_servers` support, expanded provider presets (OpenRouter, Doubao, Gemini, `Ollama`), and published technical report [arXiv:2507.23370](https://arxiv.org/abs/2507.23370).

---

## Application Settings, Keybindings, and Configuration Schema

* **Primary file:** `trae_config.yaml` (copied from `trae_config.yaml.example`; gitignored by default to reduce key commits).
* **Key sections:** `model` (active profile name), `tools` (allowlisted tool names), `model_providers` (keys and custom `base_url`), `models` (provider + model ID mapping), and `mcp_servers`.
* **Inspection command:** `trae-cli show-config` prints the merged runtime configuration across flags, YAML, and env vars.
* **Local endpoint override:** Setting `base_url` under any provider entry routes requests to OpenRouter or self-hosted gateways.

---

## Developer Workflow Analysis

1. **Create Python environment:** Developer activates `.venv` (`uv` / Python `3.12+`) and installs dependencies.
2. **Configure YAML:** Developer copies `trae_config.yaml.example` to `trae_config.yaml` or exports provider API keys.
3. **Verify configuration:** Developer runs `trae-cli show-config` to inspect merged precedence.
4. **Execute task:** Developer runs `trae-cli run "<task>" --provider <name> --model <id>` or enters `trae-cli interactive`.
5. **Run evaluations:** Researchers inspect `evaluation/` scripts and `server/` helpers for reproducible benchmarks.

---

## Empirical Metrics and Benchmarks

* **Technical report:** Detailed architecture and software-engineering benchmark methodology documented in [arXiv:2507.23370](https://arxiv.org/abs/2507.23370).
* **Idle RSS and cold start:** `Unmeasured` inside Sharbh's harness (Python `3.12+` interpreter startup).
* **GitHub traction:** `12,257` stars and `1,372` forks on `bytedance/trae-agent` (`MIT`), zero tagged GitHub releases.

---

## Security Posture, CVEs, and User Pain Points

* **Gitignored plaintext key files:** Stores API keys inside local `trae_config.yaml` or `.env` files rather than an OS keyring proxy.
* **Unpinned execution host:** Default README workflow executes bash tools inside the local developer environment without built-in `Landlock` or `Seatbelt` defaults.
* **CVEs and advisories:** No CVEs published in NVD inspected as of `2026-12-21`.
* **User pain points:** No versioned GitHub release tags, slowing push cadence (last push `2026-02-05`), and `281` open issues.

---

## Architectural Trade-offs and Limitations

* **Python runtime overhead:** Requires a virtual environment and `uv`/`pip` dependency management instead of one static binary.
* **No release engineering:** Shipping exclusively from `main` without tagged releases hinders pinned CI reproducibility.
* **Separate from IDE:** Provides no link to a native code editor, CoW worktrees, `Refinery` merge queue, or mobile surface.

---

## SWOT Analysis

* **Strengths:** Clean `MIT` modular Python design, transparent YAML config precedence with `show-config`, multi-provider + `Ollama` support, optional MCP, and strong research visibility (`12,257` stars, [arXiv:2507.23370](https://arxiv.org/abs/2507.23370)).
* **Weaknesses:** Zero tagged GitHub releases, slower 2026 commit cadence (`2026-02-05`), Python venv friction, plaintext YAML/env keys, and no OS sandbox default.
* **Opportunities:** Validates transparent config-precedence inspection (`show-config`) and clean modular tool/provider boundaries in `srx-agent` (`ADR-0006`).
* **Threats:** Research harnesses without tagged releases or active maintenance drift behind fast-moving SWE-bench and ADE standards.

---

## Competitive Positioning and TCO

| Dimension | Trae Agent (`main`) | Sharbh `srx` Target |
| --- | --- | --- |
| Primary license | `MIT` | Clean-room `MIT` core |
| Runtime & install | Python `3.12+` venv | Single pure-Rust binary (`srx`) |
| Release discipline | No tagged releases | SSH-signed SemVer releases (`VERSION`) |
| Config inspection | `trae-cli show-config` | `srx config show --explain` |
| Credential storage | YAML / `.env` / env vars | OS keyring + `ByoProxyInjected` |
| OS sandbox | None by default | `Landlock` / `Seatbelt` / `Cedar` (`ADR-0007`) |

* **Operational TCO:** A single signed Rust binary removes Python venv breakage, unpinned commit churn, and host credential leaks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SWE-bench researcher:** Wants a readable, modular harness with YAML configs and clear trajectory logs for ablation tests.
* **Multi-provider tinkerer:** Wants to swap Anthropic, OpenAI, Gemini, Doubao, OpenRouter, and `Ollama` with one flag.
* **Production team:** Needs signed releases, native sandboxing, and multi-agent worktree isolation.
* **Switching costs:** Low; YAML provider concepts map directly to `.srx/config.toml` with stronger secret isolation.

---

## STRIDE Threat Model

| Category | Risk in Trae Agent (`main`) | Mitigation in Sharbh (`srx` / `ADR-0007`) |
| --- | --- | --- |
| **Spoofing** | Unpinned `main` commits lack signed tags | SSH-signed SemVer tags + verified checksums |
| **Tampering** | Untrusted `trae_config.yaml` overrides `base_url` | Strict repo-vs-user config trust tiers |
| **Repudiation** | Local trajectory files lack signing | Tamper-evident `srx-audit.db` receipts |
| **Information Disclosure** | API keys in `trae_config.yaml` / `.env` | Host-side `ByoProxyInjected` keyring vault |
| **Denial of Service** | Unbounded bash or MCP execution | Timeout, CPU, and token caps inside `srxd` |
| **Elevation of Privilege** | Direct host bash execution | Default-deny `Landlock` / `Seatbelt` / `Cedar` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| --- | --- | --- | --- | --- |
| User accidentally commits `trae_config.yaml` | Multi-provider API key leak | High | Secret scanner in pre-commit | Forbid inline secrets in config files |
| Untrusted repo supplies `base_url` | Prompt exfiltration to attacker | High | Config trust gate alert | Ignore endpoint overrides from repo config |
| Python dependency mismatch | Broken `trae-cli` environment | Medium | Import error on startup | Distribute static Rust binaries |
| No release tag to pin | Non-reproducible CI evals | Medium | CI lockfile check | Pin signed SemVer releases |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Targets `SWE-bench` researchers, ablation experimenters, and multi-provider CLI tinkerers wanting a readable, YAML-driven `Python` agent harness. |
| **Positioning & Messaging** | Positions as a modular, research-friendly `MIT` CLI agent (`12,257` stars, `arXiv:2507.23370`) unifying `Anthropic`, `OpenAI`, `Gemini`, `OpenRouter`, `Doubao`, and `Ollama` under `trae_config.yaml`. |
| **Distribution & Acquisition Channels** | Distributes via `bytedance/trae-agent` `main` branch clones on `GitHub` (`uv`/`pip` setup, zero tagged releases) and academic benchmark citations. |
| **Pricing, Packaging & Monetization** | Ships `$0` under `MIT` (`Undisclosed` commercial plans; separate from ByteDance's proprietary `trae.ai` desktop IDE, using user-supplied API keys). |
| **Sales Motion & Adoption Loop** | Researchers clone `main`, set up `.venv`, copy `trae_config.yaml.example`, inspect precedence with `trae-cli show-config`, and run `evaluation/` scripts. |
| **Ecosystem, Partnerships & Moats** | Built on transparent `trae_config.yaml` provider `base_url` overrides, minimal `str_replace` plus bash tools, and optional `mcp_servers` (`@playwright/mcp`). |
| **Retention, Expansion & Risks** | Expands via reproducible evaluation scripts; risks include `0` tagged releases, slowing maintenance (`2026-02-05`, `281` open issues), plaintext `.env`/YAML keys, and un-sandboxed host bash execution. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge:** Target teams frustrated by `bytedance/trae-agent` shipping zero tagged SemVer releases and stalling commits (`2026-02-05`, `281` open issues). Flag plaintext YAML keys and un-sandboxed host bash tools.
* **Migration & proof-of-value:** Map `trae_config.yaml` to `.srx/config.toml` with `srx config show --explain`, `ByoProxyInjected` OS keyrings, and repo-vs-user `base_url` trust gates (`ADR-0006`). Isolate runs inside `Landlock`/`Seatbelt`/`Cedar` CoW worktrees (`ADR-0005`, `ADR-0007`).
* **Counter-messaging:** Ship one static `MIT` pure-Rust binary with SSH-signed `VERSION` releases, tamper-evident `srx-audit.db` receipts, and zero `Python` `.venv` drift.

---

## How Sharbh Surpasses or Uses This

### What Makes Trae Agent Effective Today

* Offers a clean, readable `MIT` harness with explicit config precedence (`flags > YAML > env > defaults`), `show-config` introspection, and broad provider plus `Ollama` support.
* Documents its architecture and evaluation setup openly in [the published technical report](https://arxiv.org/abs/2507.23370).

### How Sharbh Outperforms or Uses It

* **Static Rust binary with signed releases:** Eliminates Python venv overhead and unpinned `main` installs while preserving clean `show-config` introspection (`srx config show`).
* **Fail-closed trust hierarchy:** Prevents untrusted repository configs from overriding provider `base_url` values or security policies (`ADR-0006`, `ADR-0007`).
* **OS sandbox and worktree `Refinery`:** Upgrades host bash execution into `Landlock`/`Seatbelt`/`Cedar`-isolated CoW worktrees with deterministic merge validation (`ADR-0005`). Core Sharbh license stays `MIT`.

### Structural Weaknesses Sharbh Refuses to Inherit

* Shipping software without tagged, signed SemVer releases.
* Encouraging plaintext API keys inside local YAML or `.env` files.
* Running un-sandboxed bash tools directly on the developer host by default.

---

## Primary Sources

* [bytedance/trae-agent Repository (MIT)](https://github.com/bytedance/trae-agent)
* [bytedance/trae-agent README (MIT)](https://github.com/bytedance/trae-agent/blob/main/README.md)
* [bytedance/trae-agent Issues](https://github.com/bytedance/trae-agent/issues)
* [Trae Agent Technical Report (arXiv:2507.23370)](https://arxiv.org/abs/2507.23370)
* [Trae Dossier (Proprietary IDE)](../trae/README.md)

---

## Cross-References

* [Trae IDE Dossier](../trae/README.md)
* [Mini-SWE-Agent Dossier](../mini-swe-agent/README.md)
* [Agentless Dossier](../agentless/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 4)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
